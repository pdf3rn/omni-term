//! Pestañas: su estado, la barra de pestañas y el menú de «+».

use super::*;
use crate::i18n::t;

pub(super) enum Body {
    Terminal {
        panes: Tree<Pane>,
        focused: u64,
        next_pane: u64,
        /// Túneles de la conexión de la pestaña (los paneles divididos no repiten los túneles).
        tunnels: Option<Tunnels>,
        /// Panel ampliado a toda la pestaña (Ctrl+Shift+Z); los demás siguen abiertos, ocultos.
        zoomed: Option<u64>,
    },
    Explorer(Box<Explorer>),
    Containers(Box<ContainersView>),
    Settings(dialogs::SettingsTab),
}

pub(super) struct Tab {
    pub(super) id: u64,
    pub(super) kind: TabKind,
    pub(super) label: String,
    /// Nombre puesto por el usuario; manda sobre el título del terminal.
    pub(super) custom: Option<String>,
    /// Hubo actividad en segundo plano que el usuario aún no ha visto.
    pub(super) attention: bool,
    pub(super) body: Body,
}

impl Body {
    pub(super) fn terminal(pane: Pane, tunnels: Option<Tunnels>) -> Self {
        let id = 1;
        Body::Terminal { panes: Tree::new(id, pane), focused: id, next_pane: id + 1, tunnels, zoomed: None }
    }
}

/// Si cerrar el panel perdería algo en marcha.
pub(super) fn pane_busy(pane: &Pane) -> bool {
    let session = &pane.session;
    if session.has_exited() || session.is_disconnected() {
        return false;
    }
    match session.is_busy() {
        Some(busy) => busy,
        // SSH: no hay forma de saberlo; salida reciente se toma como «ocupado».
        None => session.activity.lock().unwrap().recent(Duration::from_secs(3)),
    }
}

impl Tab {
    /// Qué está haciendo la pestaña que se perdería al cerrarla, si algo.
    pub(super) fn busy_reason(&self) -> Option<String> {
        match &self.body {
            Body::Containers(_) | Body::Settings(_) => None,
            Body::Explorer(explorer) => {
                let n = explorer.running_transfers();
                (n > 0).then(|| crate::tf!("tabs-transfers-running", "n" => n))
            }
            Body::Terminal { panes, .. } => {
                let mut busy = false;
                panes.for_each(&mut |_, pane| busy |= pane_busy(pane));
                busy.then(|| t("tabs-proceso-en-ejecucion").to_string())
            }
        }
    }

    pub(super) fn pane_mut(&mut self) -> Option<&mut Pane> {
        match &mut self.body {
            Body::Terminal { panes, focused, .. } => panes.get_mut(*focused),
            Body::Explorer(_) | Body::Containers(_) | Body::Settings(_) => None,
        }
    }

    /// El panel con foco de una pestaña de terminal.
    pub(super) fn pane(&self) -> Option<&Pane> {
        match &self.body {
            Body::Terminal { panes, focused, .. } => panes.get(*focused),
            Body::Explorer(_) | Body::Containers(_) | Body::Settings(_) => None,
        }
    }

    pub(super) fn tunnels(&self) -> Option<Tunnels> {
        match &self.body {
            Body::Terminal { tunnels, .. } => tunnels.clone(),
            Body::Explorer(_) | Body::Containers(_) | Body::Settings(_) => None,
        }
    }

    /// Título mostrado: el del terminal con foco si lo ha fijado, y si no la etiqueta de la pestaña.
    pub(super) fn title(&self) -> String {
        if let Some(custom) = &self.custom {
            return custom.clone();
        }
        match &self.body {
            Body::Terminal { .. } => {
                let title = self.pane().map(Pane::title).unwrap_or_default();
                if title.is_empty() { self.label.clone() } else { title }
            }
            Body::Explorer(explorer) => explorer.label(),
            Body::Containers(view) => view.label(),
            Body::Settings(_) => t("sessions-ajustes").to_string(),
        }
    }
}

pub(super) fn tab(
    ui: &mut egui::Ui,
    label: &str,
    selected: bool,
    index: usize,
    identity: Option<Color32>,
    attention: bool,
    insecure: bool,
    count: usize,
    can_duplicate: bool,
    can_rename: bool,
    max_width: f32,
    menu: &mut Option<(usize, TabAction)>,
) -> TabOutcome {
    let regular = FontId::new(theme::size::BODY, FontFamily::Proportional);
    let strong = FontId::new(theme::size::BODY, strong_family());
    // Un candado abierto rojo avisa de las conexiones sin cifrar (Telnet).
    let lock = if insecure { 16.0 } else { 0.0 };
    let chrome = 12.0 + 8.0 + 20.0 + 8.0 + lock;
    // Hasta 24 caracteres de ancho natural; si no caben todas las pestañas, el texto se corta con «…».
    let natural: String = label.chars().take(24).collect();
    let wrap = (max_width - chrome).max(24.0);
    let layout = |font: FontId| {
        let mut job = egui::text::LayoutJob::simple_singleline(natural.clone(), font, Color32::PLACEHOLDER);
        job.wrap = egui::text::TextWrapping::truncate_at_width(wrap);
        ui.painter().layout_job(job)
    };
    // El ancho se mide siempre con la seminegrita de la pestaña activa: al activarse no cambia de tamaño
    // ni empuja a las de al lado.
    let measured = layout(strong.clone());
    let galley = if selected { measured.clone() } else { layout(regular) };
    let size = Vec2::new(measured.size().x + chrome, TAB_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let response = response.hand();

    // Por geometría: con la X encima, `response.hovered()` se apagaría y la X desaparecería a fotogramas alternos.
    let hovered = response.hovered() || ui.rect_contains_pointer(rect);
    let fill = if selected {
        theme::base()
    } else if hovered {
        theme::hover()
    } else {
        Color32::TRANSPARENT
    };
    let tab_radius = theme::radius::CARD;
    let corner = CornerRadius { nw: tab_radius, ne: tab_radius, sw: 0, se: 0 };
    ui.painter().rect_filled(rect, corner, fill);
    // La línea superior marca la pestaña activa; con identidad, usa el color del servidor y se ve siempre.
    // Empieza y acaba donde termina la curva de las esquinas, para no asomar fuera de la pestaña.
    let line_color = match (selected, identity) {
        (true, Some(color)) => Some(color),
        (true, None) => Some(theme::accent()),
        (false, Some(color)) => Some(color.gamma_multiply(0.55)),
        (false, None) => None,
    };
    if let Some(color) = line_color {
        let inset = f32::from(tab_radius) - 2.0;
        let line = Rect::from_min_max(Pos2::new(rect.min.x + inset, rect.min.y), Pos2::new(rect.max.x - inset, rect.min.y + 2.0));
        ui.painter().rect_filled(line, CornerRadius::same(theme::radius::TINY), color);
    }
    // Las pestañas inactivas se separan con una línea corta a la derecha.
    if !selected && !hovered {
        let x = rect.max.x - 0.5;
        ui.painter().vline(x, rect.center().y - 8.0..=rect.center().y + 8.0, Stroke::new(theme::stroke::HAIRLINE, theme::surface()));
    }

    let color = if selected { theme::text() } else { theme::subtext() };
    if insecure {
        ui.painter().text(Pos2::new(rect.min.x + 18.0, rect.center().y + 1.0), Align2::CENTER_CENTER, icons::LOCK_OPEN, FontId::proportional(theme::size::LABEL), theme::red());
    }
    ui.painter().galley(Pos2::new(rect.min.x + 12.0 + lock, rect.center().y - galley.size().y / 2.0 + 1.0), galley, color);

    let close_rect = Rect::from_center_size(Pos2::new(rect.max.x - 18.0, rect.center().y + 1.0), Vec2::splat(20.0));
    if attention && !selected && !hovered {
        ui.painter().circle_filled(close_rect.center(), 3.5, theme::accent());
    }
    let mut close_clicked = false;
    if selected || hovered {
        let close = crate::ui::kit::IconButton::new(icons::X).small().size(theme::size::LABEL).color(color).show_at(ui, close_rect, ("tab-close", index));
        close_clicked = close.on_hover_text(t("native-menu-cerrar-pestana")).clicked();
    }
    response.context_menu(|ui| {
        for (label, action, enabled) in [
            (t("explorer-renombrar"), TabAction::Rename, can_rename),
            (t("sidebar-duplicar"), TabAction::Duplicate, can_duplicate),
            (t("tabs-cerrar-otras"), TabAction::CloseOthers, count > 1),
            (t("tabs-cerrar-a-la-derecha"), TabAction::CloseRight, index + 1 < count),
            (t("pane-cerrar"), TabAction::Close, true),
        ] {
            if ui.add_enabled(enabled, Button::new(label)).clicked() {
                *menu = Some((index, action));
                ui.close();
            }
        }
    });
    TabOutcome {
        clicked: response.clicked() && !close_clicked,
        closed: close_clicked,
        drag_started: response.drag_started() && !close_clicked,
        rename: can_rename && response.double_clicked() && !close_clicked,
        rect,
    }
}

/// Pestaña con trazo de acento arriba cuando está activa; el cierre aparece al pasar el ratón.
#[derive(Clone, Copy)]
pub(super) enum TabAction {
    Rename,
    Duplicate,
    CloseOthers,
    CloseRight,
    Close,
}

pub(super) struct TabOutcome {
    pub(super) clicked: bool,
    pub(super) closed: bool,
    pub(super) drag_started: bool,
    pub(super) rename: bool,
    pub(super) rect: Rect,
}

/// Contenido del menú del «+»: terminal local primero, luego conexiones recientes y «Ver todas».
pub(super) fn plus_menu(ui: &mut egui::Ui, recents: &[Connection], selected: &mut usize, choice: &mut Option<PlusChoice>) {
    ui.set_width(310.0);
    let rows = recents.len() + 3;
    let (down, up, enter) =
        ui.ctx().input_mut(|i| (i.consume_key(Modifiers::NONE, Key::ArrowDown), i.consume_key(Modifiers::NONE, Key::ArrowUp), i.consume_key(Modifiers::NONE, Key::Enter)));
    if down {
        *selected = (*selected + 1) % rows;
    }
    if up {
        *selected = (*selected + rows - 1) % rows;
    }
    *selected = (*selected).min(rows - 1);
    let mut picked: Option<usize> = enter.then_some(*selected);
    let mut files_for: Option<usize> = None;
    ui.spacing_mut().item_spacing.y = 2.0;

    let row = |ui: &mut egui::Ui, index: usize, selected: &mut usize| -> (Rect, bool) {
        let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
        let response = response.hand();
        if response.hovered() && ui.input(|i| i.pointer.delta() != Vec2::ZERO) {
            *selected = index;
        }
        if *selected == index {
            ui.painter().rect_filled(rect, CornerRadius::same(theme::radius::CONTROL), theme::selection());
        }
        (rect, response.clicked())
    };

    let (rect, clicked) = row(ui, 0, selected);
    ui.painter().text(rect.min + Vec2::new(20.0, 20.0), Align2::CENTER_CENTER, icons::TERMINAL, FontId::proportional(theme::size::ICON_LG), theme::text());
    ui.painter().text(rect.min + Vec2::new(42.0, 13.0), Align2::LEFT_CENTER, t("sessions-terminal-local"), FontId::new(theme::size::BODY, strong_family()), theme::text());
    ui.painter().text(
        rect.min + Vec2::new(42.0, 29.0),
        Align2::LEFT_CENTER,
        t("explorer-este-equipo"),
        FontId::new(theme::size::SMALL, FontFamily::Proportional),
        theme::subtext(),
    );
    if clicked {
        picked = Some(0);
    }

    if !recents.is_empty() {
        ui.add_space(theme::space::S);
        ui.label(RichText::new(t("empty-recientes")).small().color(theme::subtext()));
    }
    for (offset, connection) in recents.iter().enumerate() {
        let index = offset + 1;
        let (rect, clicked) = row(ui, index, selected);
        let badge = Rect::from_min_size(rect.min + Vec2::new(6.0, 6.0), Vec2::splat(28.0));
        let fill = connection.color.map_or_else(theme::surface, theme::identity);
        let ink = if connection.color.is_some() { theme::base() } else { theme::text() };
        ui.painter().rect_filled(badge, CornerRadius::same(theme::radius::CONTROL), fill);
        let initial = connection.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
        ui.painter().text(badge.center(), Align2::CENTER_CENTER, initial, FontId::new(theme::size::BODY, strong_family()), ink);
        ui.painter().text(rect.min + Vec2::new(44.0, 13.0), Align2::LEFT_CENTER, &connection.name, FontId::new(theme::size::BODY, strong_family()), theme::text());
        ui.painter().text(rect.min + Vec2::new(44.0, 29.0), Align2::LEFT_CENTER, connection.target(), FontId::new(theme::size::SMALL, FontFamily::Proportional), theme::subtext());
        let files_slot = Rect::from_center_size(Pos2::new(rect.max.x - 20.0, rect.center().y), Vec2::splat(26.0));
        let files_response = crate::ui::kit::IconButton::new(icons::FOLDER).color(theme::subtext()).show_at(ui, files_slot, ("plus-files", index));
        if files_response.on_hover_text(t("tabs-abrir-el-explorador-de-archivos")).clicked() {
            files_for = Some(index);
        } else if clicked {
            picked = Some(index);
        }
    }

    ui.add_space(theme::space::XS);
    let containers_index = rows - 2;
    let (rect, clicked) = row(ui, containers_index, selected);
    ui.painter().text(rect.min + Vec2::new(20.0, 20.0), Align2::CENTER_CENTER, icons::DOTS, FontId::proportional(theme::size::ICON), theme::subtext());
    ui.painter().text(rect.min + Vec2::new(42.0, 20.0), Align2::LEFT_CENTER, t("conn-edit-contenedores"), FontId::new(theme::size::BODY, FontFamily::Proportional), theme::text());
    if clicked {
        picked = Some(containers_index);
    }
    let index = rows - 1;
    let (rect, clicked) = row(ui, index, selected);
    ui.painter().text(rect.min + Vec2::new(20.0, 20.0), Align2::CENTER_CENTER, icons::SEARCH, FontId::proportional(theme::size::ICON), theme::subtext());
    ui.painter().text(rect.min + Vec2::new(42.0, 20.0), Align2::LEFT_CENTER, t("tabs-ver-todas"), FontId::new(theme::size::BODY, FontFamily::Proportional), theme::text());
    ui.painter().text(
        rect.max - Vec2::new(10.0, 20.0),
        Align2::RIGHT_CENTER,
        shortcuts::label("Ctrl+Shift+P"),
        FontId::new(theme::size::SMALL, FontFamily::Proportional),
        theme::subtext(),
    );
    if clicked {
        picked = Some(index);
    }

    let result = match (files_for, picked) {
        (Some(index), _) => recents.get(index - 1).cloned().map(PlusChoice::Files),
        (None, Some(0)) => Some(PlusChoice::Local),
        (None, Some(index)) if index == rows - 2 => Some(PlusChoice::Containers),
        (None, Some(index)) if index == rows - 1 => Some(PlusChoice::All),
        (None, Some(index)) => recents.get(index - 1).cloned().map(PlusChoice::Connect),
        (None, None) => None,
    };
    if result.is_some() {
        *choice = result;
        ui.close();
    }
}

pub(super) enum PlusChoice {
    Local,
    Connect(Connection),
    Files(Connection),
    Containers,
    All,
}

/// Una línea por túnel: punto de estado, resumen y número de conexiones atendidas.
pub(super) fn tunnel_line(ui: &mut egui::Ui, status: &ssh::TunnelStatus) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
    let (color, tip) = match &status.state {
        TunnelState::Starting => (theme::subtext(), t("tabs-iniciando").to_string()),
        TunnelState::Active => (theme::accent(), t("tabs-activo").to_string()),
        TunnelState::Failed(reason) => (theme::red(), reason.clone()),
        TunnelState::Stopped => (theme::selection(), t("tabs-detenido").to_string()),
    };
    ui.painter().circle_filled(Pos2::new(rect.min.x + 14.0, rect.center().y), 3.0, color);
    ui.painter().text(
        Pos2::new(rect.min.x + 26.0, rect.center().y),
        Align2::LEFT_CENTER,
        status.forward.summary(),
        FontId::new(theme::size::SMALL, FontFamily::Proportional),
        theme::subtext(),
    );
    if status.served > 0 {
        ui.painter().text(
            Pos2::new(rect.max.x - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            status.served.to_string(),
            FontId::new(theme::size::SMALL, FontFamily::Proportional),
            theme::subtext(),
        );
    }
    response.on_hover_text(tip);
}

impl App {
    pub(super) fn tab_strip(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut activate = None;
        let mut close = None;
        let mut toggle_sidebar_button = false;
        let mut open_settings_button = false;
        let mut files_tab: Option<i64> = None;
        let mut split: Option<Dir> = None;
        let mut close_pane = false;
        let mut pane_command: Option<Command> = None;
        let tab_labels: Vec<(String, Option<Color32>, bool, bool)> = self
            .tabs
            .iter()
            .map(|t| {
                let insecure = matches!(t.kind, TabKind::Connection(id) if self.connections.iter().any(|c| c.id == Some(id) && c.insecure_protocol().is_some()));
                (t.title(), self.identity_for(t.kind), t.attention, insecure)
            })
            .collect();
        let mut renaming = self.renaming.take();
        let mut rename_done: Option<(usize, Option<String>)> = None;
        let mut tab_menu: Option<(usize, TabAction)> = None;
        let mut tab_rects: Vec<Rect> = Vec::new();
        let mut overflowing = false;
        let mut strip_scrolled_to: Option<u64> = None;
        let plus_recents = self.recent_connections();
        let mut plus_selected = self.plus_selected;
        let mut plus_choice: Option<PlusChoice> = None;
        let mut open_plus_menu = std::mem::take(&mut self.open_plus_menu);
        let mut drag_start: Option<(u64, Pos2)> = None;
        let bar = Panel::top("tabs")
            .exact_size(TAB_BAR_HEIGHT)
            .show_separator_line(false)
            .frame(Frame::NONE.fill(theme::mantle()).inner_margin(Margin { left: 8, right: 8, top: 6, bottom: 0 }))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let hint = shortcuts::label(if self.sidebar_collapsed { t("tabs-mostrar-la-barra-lateral-ctrl") } else { t("tabs-ocultar-la-barra-lateral-ctrl") });
                    let toggle = crate::ui::kit::icon_button(ui, icons::SIDEBAR, theme::size::ICON_LG, theme::subtext());
                    if toggle.on_hover_text(hint).clicked() {
                        toggle_sidebar_button = true;
                    }
                    // Reserva sitio para «+», el menú de pestañas y las acciones de la derecha.
                    let strip_width = (ui.available_width() - 150.0).max(120.0);
                    let tab_cap = (strip_width / tab_labels.len().max(1) as f32).max(MIN_TAB_WIDTH);
                    overflowing = tab_labels.len() as f32 * (MIN_TAB_WIDTH + 2.0) > strip_width;
                    egui::ScrollArea::horizontal()
                        .id_salt("tab-strip")
                        .max_width(strip_width)
                        .auto_shrink([true, false])
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| {
                            // La rueda del ratón sobre las pestañas las desplaza de lado.
                            if ui.rect_contains_pointer(ui.clip_rect()) {
                                let delta = ui.input(|i| i.smooth_scroll_delta.y);
                                if delta != 0.0 {
                                    ui.scroll_with_delta(Vec2::new(delta, 0.0));
                                }
                            }
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                for (i, (title, identity, attention, insecure)) in tab_labels.iter().enumerate() {
                                    if let Some((index, text, focus)) = renaming.as_mut().filter(|(index, _, _)| *index == i) {
                                        let _ = index;
                                        let field = ui.add_sized([150.0, TAB_HEIGHT - 8.0], egui::TextEdit::singleline(text).hint_text(t("tabs-nombre-de-la-pestana")));
                                        if std::mem::take(focus) {
                                            field.request_focus();
                                        }
                                        // Se consumen para que el terminal, que recupera el foco, no reciba Enter ni Esc.
                                        let enter = field.has_focus() && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter));
                                        let escape = field.has_focus() && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
                                        if escape {
                                            rename_done = Some((i, None));
                                        } else if enter || field.lost_focus() {
                                            rename_done = Some((i, Some(text.trim().to_string())));
                                        }
                                        tab_rects.push(field.rect);
                                        continue;
                                    }
                                    let can_duplicate = !matches!(self.tabs[i].kind, TabKind::Explorer(_) | TabKind::Settings | TabKind::Containers);
                                    let can_rename = self.tabs[i].kind != TabKind::Settings;
                                    // El id del widget sigue a la pestaña, no a su posición: así el arrastre no se confunde al reordenar.
                                    let outcome = ui
                                        .push_id(self.tabs[i].id, |ui| {
                                            tab(
                                                ui,
                                                title,
                                                i == self.active,
                                                i,
                                                *identity,
                                                *attention,
                                                *insecure,
                                                self.tabs.len(),
                                                can_duplicate,
                                                can_rename,
                                                tab_cap,
                                                &mut tab_menu,
                                            )
                                        })
                                        .inner;
                                    tab_rects.push(outcome.rect);
                                    if i == self.active && self.tabs.get(i).is_some_and(|t| t.id != self.tab_strip_seen) {
                                        ui.scroll_to_rect(outcome.rect.expand2(Vec2::new(24.0, 0.0)), None);
                                        strip_scrolled_to = self.tabs.get(i).map(|t| t.id);
                                    }
                                    if outcome.clicked {
                                        activate = Some(i);
                                    }
                                    if outcome.closed {
                                        close = Some(i);
                                    }
                                    if outcome.drag_started {
                                        drag_start = self.tabs.get(i).map(|t| t.id).zip(ctx.input(|input| input.pointer.press_origin()));
                                    }
                                    if outcome.rename {
                                        tab_menu = Some((i, TabAction::Rename));
                                    }
                                }
                            });
                        });
                    ui.add_space(theme::space::S);
                    let plus = crate::ui::kit::icon_button(ui, icons::PLUS, theme::size::ICON, theme::text());
                    let plus = plus.on_hover_text(shortcuts::label(t("tabs-nueva-pestana-ctrl-shift-t")));
                    let popup_id = egui::Popup::default_response_id(&plus);
                    if std::mem::take(&mut open_plus_menu) {
                        egui::Popup::open_id(ui.ctx(), popup_id);
                    }
                    if !egui::Popup::is_id_open(ui.ctx(), popup_id) {
                        plus_selected = 0;
                    }
                    egui::Popup::menu(&plus).width(330.0).show(|ui| {
                        plus_menu(ui, &plus_recents, &mut plus_selected, &mut plus_choice);
                    });
                    if overflowing {
                        let list = crate::ui::kit::icon_button(ui, icons::CARET_DOWN, theme::size::ICON_SM, theme::subtext());
                        let list = list.on_hover_text(t("tabs-todas-las-pestanas"));
                        egui::Popup::menu(&list).width(260.0).show(|ui| {
                            for (i, (title, _, _, _)) in tab_labels.iter().enumerate() {
                                let shown: String = title.chars().take(32).collect();
                                if ui.selectable_label(i == self.active, shown).clicked() {
                                    activate = Some(i);
                                    ui.close();
                                }
                            }
                        });
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        // Con la barra de título integrada el engranaje ya está en ella; con la del sistema va aquí, arriba a la derecha.
                        if self.settings.system_titlebar
                            && crate::ui::kit::IconButton::new(icons::GEAR)
                                .size(theme::size::ICON_LG)
                                .color(theme::subtext())
                                .show(ui)
                                .on_hover_text(shortcuts::label(t("tabs-ajustes-ctrl")))
                                .clicked()
                        {
                            open_settings_button = true;
                        }
                        if self.tabs.get(self.active).is_some_and(|t| matches!(t.body, Body::Terminal { .. })) {
                            // Botón de icono como los demás de la barra; el menú se abre debajo, con los atajos a la derecha.
                            let menu_open = ui.data(|d| d.get_temp::<bool>(egui::Id::NULL.with("split-menu-open"))).unwrap_or(false);
                            let split_button = crate::ui::kit::IconButton::new(icons::SPLIT).size(theme::size::ICON_LG).color(theme::subtext()).active(menu_open).show(ui);
                            let popup = egui::Popup::menu(&split_button).show(|ui| {
                                let entry = |ui: &mut egui::Ui, label: &str, shortcut: &str| ui.add(Button::new(label).shortcut_text(shortcuts::label(shortcut))).clicked();
                                if entry(ui, t("tabs-a-la-derecha"), "Ctrl+Shift+D") {
                                    split = Some(Dir::Horizontal);
                                }
                                if entry(ui, t("tabs-hacia-abajo"), "Ctrl+Shift+E") {
                                    split = Some(Dir::Vertical);
                                }
                                if entry(ui, t("settings-ampliar-o-restaurar-el-panel"), "Ctrl+Shift+Z") {
                                    pane_command = Some(Command::TogglePaneZoom);
                                }
                                if entry(ui, t("native-menu-igualar-paneles"), "") {
                                    pane_command = Some(Command::EqualizePanes);
                                }
                                ui.separator();
                                if entry(ui, t("tabs-cerrar-panel"), "Ctrl+Shift+W") {
                                    close_pane = true;
                                }
                            });
                            ui.data_mut(|d| d.insert_temp(egui::Id::NULL.with("split-menu-open"), popup.is_some()));
                            if popup.is_none() {
                                split_button.on_hover_text(t("tabs-dividir-el-panel"));
                            }
                        }
                        if let Some(TabKind::Connection(id)) = self.tabs.get(self.active).map(|t| t.kind)
                            && self.active_has_explorer()
                            && crate::ui::kit::icon_button(ui, icons::FOLDER, theme::size::ICON_LG, theme::subtext())
                                .on_hover_text(t("tabs-abrir-el-explorador-de-archivos-2"))
                                .clicked()
                        {
                            files_tab = Some(id);
                        }
                        if let Some(session) = self.tabs.get(self.active).and_then(|t| t.pane()).map(|p| &p.session).filter(|s| s.serial_status().is_some())
                            && let Some(status) = session.serial_status()
                        {
                            let menu = ui.menu_button(RichText::new(format!("{} {}", status.baud, t("conn-edit-baud-unit"))).small().color(theme::subtext()), |ui| {
                                ui.menu_button(t("conn-edit-velocidad"), |ui| {
                                    for rate in store::BAUD_RATES {
                                        if ui.selectable_label(rate == status.baud, rate.to_string()).clicked() {
                                            session.control(term::Control::Baud(rate));
                                            ui.close();
                                        }
                                    }
                                });
                                if ui.button(t("tabs-enviar-break")).clicked() {
                                    session.control(term::Control::Break);
                                    ui.close();
                                }
                                ui.separator();
                                let mut dtr = status.dtr;
                                if crate::ui::kit::switch_labeled(ui, &mut dtr, t("tabs-dtr")).clicked() {
                                    session.control(term::Control::Dtr(dtr));
                                }
                                let mut rts = status.rts;
                                if crate::ui::kit::switch_labeled(ui, &mut rts, t("tabs-rts")).clicked() {
                                    session.control(term::Control::Rts(rts));
                                }
                            });
                            menu.response.on_hover_text(t("tabs-ajustes-del-puerto-serie"));
                        }
                    });
                });
            });

        // Destinos para soltar un panel arrastrado (antes de reordenar, con las mismas posiciones que se ven).
        self.drop_targets.tab_bar = bar.response.rect;
        self.drop_targets.tabs = self.tabs.iter().map(|t| t.id).zip(tab_rects.iter().copied()).collect();
        if let Some(id) = strip_scrolled_to {
            self.tab_strip_seen = id;
        }
        self.renaming = renaming;
        self.plus_selected = plus_selected;
        match plus_choice {
            Some(PlusChoice::Local) => self.open_queue.push_back(SavedTab::plain(TabKind::Local)),
            Some(PlusChoice::Connect(connection)) => self.begin_open(connection, None, Purpose::Terminal),
            Some(PlusChoice::Files(connection)) => self.begin_open(connection, None, Purpose::Explorer(None, None)),
            Some(PlusChoice::Containers) => self.open_containers(),
            Some(PlusChoice::All) => self.palette = Some(Palette::default()),
            None => {}
        }
        if let Some((i, name)) = rename_done {
            self.renaming = None;
            if let (Some(tab), Some(name)) = (self.tabs.get_mut(i), name) {
                tab.custom = if name.is_empty() { None } else { Some(name) };
            }
        }
        if let Some((tab, origin)) = drag_start {
            self.start_tab_drag(tab, origin);
        }
        if let Some((i, action)) = tab_menu {
            match action {
                TabAction::Rename => {
                    if let Some(tab) = self.tabs.get(i) {
                        self.renaming = Some((i, tab.title(), true));
                    }
                }
                TabAction::Duplicate => match self.tabs.get(i).map(|t| t.kind) {
                    Some(TabKind::Local) => self.open_queue.push_back(SavedTab::plain(TabKind::Local)),
                    Some(TabKind::Connection(id)) => {
                        if let Some(connection) = self.connections.iter().find(|c| c.id == Some(id)).cloned() {
                            self.begin_open(connection, None, Purpose::Terminal);
                        }
                    }
                    _ => {}
                },
                TabAction::CloseOthers => {
                    if let Some(id) = self.tabs.get(i).map(|t| t.id) {
                        self.request_close(CloseAction::Others(id));
                    }
                }
                TabAction::CloseRight => {
                    if let Some(id) = self.tabs.get(i).map(|t| t.id) {
                        self.request_close(CloseAction::Right(id));
                    }
                }
                TabAction::Close => close = Some(i),
            }
        }
        if toggle_sidebar_button {
            self.set_sidebar_collapsed(!self.sidebar_collapsed);
        }
        if open_settings_button {
            self.run_command(Command::Settings);
        }
        if let Some(i) = activate {
            self.active = i;
        }
        if let Some(dir) = split {
            self.split_active(dir);
        }
        if close_pane {
            self.request_close_focused_pane();
        }
        if let Some(command) = pane_command {
            self.run_command(command);
        }
        if let Some(id) = files_tab
            && let Some(connection) = self.connections.iter().find(|c| c.id == Some(id)).cloned()
        {
            self.begin_open(connection, None, Purpose::Explorer(None, None));
        }
        if let Some(i) = close
            && let Some(id) = self.tabs.get(i).map(|t| t.id)
        {
            self.request_close(CloseAction::Tab(id));
        }
    }
}
