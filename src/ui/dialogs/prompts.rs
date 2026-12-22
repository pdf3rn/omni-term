//! Diálogos pequeños: errores, contraseñas, confirmaciones y avisos.

use crate::i18n::t;
use super::*;

pub struct SnippetForm {
    pub id: Option<i64>,
    pub title: String,
    pub tag: String,
    pub body: String,
    pub error: Option<String>,
}

impl SnippetForm {
    pub fn new(body: String) -> Self {
        Self { id: None, title: String::new(), tag: String::new(), body, error: None }
    }

    pub fn from_snippet(snippet: &Snippet) -> Self {
        Self {
            id: snippet.id,
            title: snippet.title.clone(),
            tag: snippet.tag.clone(),
            body: snippet.body.clone(),
            error: None,
        }
    }

    pub fn to_snippet(&self) -> Result<Snippet, String> {
        let title = self.title.trim();
        if title.is_empty() {
            return Err(t("prompts-el-titulo-es-obligatorio").into());
        }
        if self.body.trim().is_empty() {
            return Err(t("prompts-el-contenido-no-puede-estar").into());
        }
        Ok(Snippet { id: self.id, title: title.into(), tag: self.tag.trim().into(), body: self.body.clone() })
    }
}

pub struct VarsPrompt {
    pub title: String,
    pub body: String,
    pub run: bool,
    /// Nombre y valor actual de cada variable, en orden de aparición.
    pub fields: Vec<(String, String)>,
}

impl VarsPrompt {
    pub fn new(snippet: &Snippet, run: bool) -> Self {
        let fields = crate::terminal::snippet_vars::variables(&snippet.body).into_iter().map(|v| (v.name, v.default)).collect();
        Self { title: snippet.title.clone(), body: snippet.body.clone(), run, fields }
    }

    pub fn rendered(&self) -> String {
        let values = self.fields.iter().cloned().collect();
        crate::terminal::snippet_vars::render(&self.body, &values)
    }
}

/// Dónde va un panel nuevo dentro de una pestaña de terminal.
#[derive(Clone, Copy)]
pub enum PaneTarget {
    /// Divide el panel con foco.
    Split(crate::terminal::layout::Dir),
    /// Sustituye la sesión de un panel (reconexión).
    Replace(u64),
}

/// Para qué se está abriendo una conexión.
#[derive(Clone)]
pub enum Purpose {
    Terminal,
    /// Un panel dentro de una pestaña de terminal existente.
    Pane { tab: u64, target: PaneTarget },
    /// Explorador de archivos, con las rutas (local, remota) a restaurar.
    Explorer(Option<String>, Option<String>),
}

pub struct SecretPrompt {
    pub purpose: Purpose,
    /// Conexión que se está abriendo.
    pub connection: Connection,
    /// Conexión a la que pertenece el secreto (puede ser un servidor de salto).
    pub asking: Connection,
    /// Pestaña a reemplazar al reconectar.
    pub slot: Option<u64>,
    pub kind: SecretKind,
    pub input: String,
    pub save: bool,
    pub reveal: bool,
}

/// Escribir una contraseña guardada en un panel concreto (gestor de contraseñas, Ctrl+Alt+P).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeRequest {
    pub source: crate::ui::palette::PasswordSource,
    /// Pestaña y panel que tenían el foco al pedirla: se escribe ahí aunque el foco cambie después.
    pub tab: u64,
    pub pane: u64,
    pub enter: bool,
    /// Ya se comprobó que el terminal la pide (o el usuario quiso escribirla igualmente).
    pub checked: bool,
}

/// Aviso antes de escribir una contraseña cuando el terminal no parece estar pidiéndola.
pub struct TypePasswordConfirm {
    pub request: TypeRequest,
    /// Nombre de la contraseña, para el texto del aviso.
    pub label: String,
    /// Lo que hay escrito en la línea del cursor.
    pub line: String,
}

/// Formulario de una contraseña del gestor.
pub struct PasswordForm {
    pub id: Option<i64>,
    pub name: String,
    pub user: String,
    /// Vacío al editar: se conserva la que hay guardada. Se borra de memoria al descartar el formulario.
    pub secret: Zeroizing<String>,
    pub reveal: bool,
    pub error: Option<String>,
    pub focus: bool,
}

impl PasswordForm {
    pub fn new() -> Self {
        Self { id: None, name: String::new(), user: String::new(), secret: Zeroizing::new(String::new()), reveal: false, error: None, focus: true }
    }

    pub fn from_saved(password: &crate::data::store::SavedPassword) -> Self {
        Self { id: password.id, name: password.name.clone(), user: password.user.clone(), ..Self::new() }
    }

    pub fn to_saved(&self) -> Result<crate::data::store::SavedPassword, String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err(t("prompts-el-nombre-es-obligatorio").into());
        }
        if self.id.is_none() && self.secret.is_empty() {
            return Err(t("prompts-escribe-la-contrasena").into());
        }
        Ok(crate::data::store::SavedPassword { id: self.id, name: name.into(), user: self.user.trim().into() })
    }
}

/// Qué hacer cuando el almacén de secretos queda desbloqueado.
pub enum Pending {
    Open(Connection, Option<u64>, Purpose),
    TypePassword(TypeRequest),
    Save { account: String, secret: Zeroizing<String> },
    Migrate(crate::data::secrets::MigrateFrom),
}

/// Cambio de almacén pendiente de confirmar.
pub struct SecretsModePrompt {
    pub to_master: bool,
    pub count: usize,
}

pub struct UnlockPrompt {
    pub creating: bool,
    pub reveal: bool,
    pub input: String,
    pub confirm: String,
    pub error: Option<String>,
    pub then: Pending,
    pub focus: bool,
    /// Respuesta del hilo que deriva la clave (Argon2 tarda): mientras llega, el diálogo espera sin congelar la ventana.
    pub busy: Option<std::sync::mpsc::Receiver<Result<(), crate::data::secrets::SecretError>>>,
}

/// Qué repetir cuando el usuario pulsa «Reintentar» en un error.
#[derive(Clone)]
pub enum Retry {
    Open(Connection, Option<u64>, Purpose),
}

/// Un fallo: qué no se pudo hacer, el detalle técnico y, si cabe, cómo reintentarlo.
pub struct ErrorInfo {
    pub title: String,
    pub detail: String,
    pub retry: Option<Retry>,
}

pub enum ErrorAction {
    None,
    Close,
    Retry,
}

/// Diálogo de error común a toda la app: detalle seleccionable, «Copiar detalle» y «Reintentar».
pub fn error_dialog(ctx: &egui::Context, info: &ErrorInfo) -> ErrorAction {
    let mut spec = Spec::new(info.title.clone()).width(440.0).cancel(t("pane-cerrar")).extra(t("prompts-copiar-detalle")).icon(DialogIcon::Error);
    if info.retry.is_some() {
        spec = spec.accept(t("view-reintentar"));
    }
    match shell(ctx, spec, |ui| {
        egui::ScrollArea::vertical().max_height(140.0).auto_shrink([false, true]).show(ui, |ui| {
            ui.label(RichText::new(info.detail.as_str()).monospace().color(theme::subtext()));
        });
        false
    }) {
        Action::Accept => ErrorAction::Retry,
        Action::Cancel => ErrorAction::Close,
        Action::Extra(_) => {
            ctx.copy_text(info.detail.clone());
            ErrorAction::None
        }
        Action::None => ErrorAction::None,
    }
}

/// Qué se cierra cuando se confirma (las pestañas se identifican por su id, no por su posición).
#[derive(Clone, Copy)]
pub enum CloseAction {
    Tab(u64),
    Others(u64),
    Right(u64),
    /// Un panel de una pestaña dividida.
    Pane { tab: u64, pane: u64 },
    Window,
}

pub struct RestorePrompt {
    pub tabs: usize,
    pub remote: usize,
    pub remember: bool,
}

pub struct CloseConfirm {
    pub action: CloseAction,
    pub lines: Vec<String>,
    pub dont_ask: bool,
}

/// Pegado con saltos de línea pendiente de confirmar, dirigido a un panel concreto.
pub struct PasteConfirm {
    pub tab: u64,
    pub pane: u64,
    pub text: String,
    pub dont_ask: bool,
}

/// Aviso previo al abrir una conexión Telnet: viaja todo en texto claro.
pub struct TelnetWarning {
    pub connection: Connection,
    pub slot: Option<u64>,
    pub purpose: Purpose,
    pub dont_ask: bool,
    /// Protocolo que no cifra: «Telnet» o «FTP sin cifrar».
    pub label: &'static str,
}

/// Detener o reiniciar un contenedor, pendiente de confirmar.
pub struct ContainerConfirm {
    pub endpoint: crate::containers::docker::Endpoint,
    pub container: crate::containers::docker::Container,
    pub action: crate::containers::docker::Action,
}

pub const MIN_MASTER_KEY: usize = 8;

pub(super) fn snippet_body(ui: &mut egui::Ui, form: &mut SnippetForm) -> bool {
    egui::Grid::new("snippet_form").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
        ui.label(t("prompts-titulo"));
        ui.add(TextEdit::singleline(&mut form.title).desired_width(f32::INFINITY));
        ui.end_row();
        ui.label(t("conn-edit-etiqueta"));
        ui.add(TextEdit::singleline(&mut form.tag).hint_text(t("hint-optional")).desired_width(200.0));
        ui.end_row();
    });
    ui.label(t("prompts-contenido"));
    ui.label(RichText::new(t("prompts-variables-help")).small().color(theme::subtext()));
    ui.add(
        TextEdit::multiline(&mut form.body)
            .font(egui::TextStyle::Monospace)
            .desired_rows(8)
            .desired_width(f32::INFINITY),
    );
    error_label(ui, &form.error);
    false
}

pub(super) fn password_body(ui: &mut egui::Ui, form: &mut PasswordForm) -> bool {
    let mut submitted = false;
    egui::Grid::new("password_form").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
        ui.label(t("conn-edit-nombre"));
        let name = ui.add(TextEdit::singleline(&mut form.name).desired_width(f32::INFINITY));
        if std::mem::take(&mut form.focus) {
            name.request_focus();
        }
        submitted |= entered(ui, &name);
        ui.end_row();
        ui.label(t("conn-edit-usuario"));
        let user = ui.add(TextEdit::singleline(&mut form.user).hint_text(t("hint-optional")).desired_width(f32::INFINITY));
        submitted |= entered(ui, &user);
        ui.end_row();
        ui.label(t("dialogs-contrasena"));
        let hint = if form.id.is_some() { t("prompts-vacia-no-se-cambia") } else { "" };
        let field = secret_field(ui, &mut form.secret, &mut form.reveal, hint);
        submitted |= entered(ui, &field);
        ui.end_row();
    });
    error_label(ui, &form.error);
    submitted
}

pub(super) fn vars_body(ui: &mut egui::Ui, prompt: &mut VarsPrompt) -> bool {
    let mut submitted = false;
    egui::Grid::new("snippet_vars").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
        for (index, (name, value)) in prompt.fields.iter_mut().enumerate() {
            ui.label(name.as_str());
            let field = ui.add(TextEdit::singleline(value).desired_width(f32::INFINITY));
            if index == 0 {
                field.request_focus();
            }
            submitted |= entered(ui, &field);
            ui.end_row();
        }
    });
    ui.add_space(theme::space::XS);
    ui.label(RichText::new(t("prompts-resultado")).small().color(theme::subtext()));
    egui::ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
        ui.label(RichText::new(prompt.rendered()).monospace().color(theme::subtext()));
    });
    submitted
}

pub(super) fn secret_body(ui: &mut egui::Ui, prompt: &mut SecretPrompt) -> bool {
    let field = secret_field(ui, &mut prompt.input, &mut prompt.reveal, "");
    field.request_focus();
    crate::ui::kit::switch_labeled(ui, &mut prompt.save, t("prompts-guardar-en-el-almacen-de"));
    ui.label(RichText::new(t("prompts-si-no-la-guardas-se")).small().color(theme::subtext()));
    entered(ui, &field)
}

pub(super) fn unlock_body(ui: &mut egui::Ui, prompt: &mut UnlockPrompt) -> bool {
    if prompt.creating {
        ui.label(t("prompts-no-hay-keyring-del-sistema"));
        ui.label(RichText::new(t("prompts-si-la-olvidas-no-se")).color(theme::subtext()));
    } else {
        ui.label(t("prompts-introduce-tu-clave-maestra"));
    }
    let field = secret_field(ui, &mut prompt.input, &mut prompt.reveal, t("prompts-clave-maestra"));
    if std::mem::take(&mut prompt.focus) {
        field.request_focus();
    }
    let mut submitted = entered(ui, &field);
    if prompt.creating {
        let confirm = secret_field(ui, &mut prompt.confirm, &mut prompt.reveal, t("prompts-repite-la-clave"));
        submitted |= entered(ui, &confirm);
        let length = prompt.input.chars().count();
        if length > 0 && length < MIN_MASTER_KEY {
            ui.label(RichText::new(crate::tf!("prompts-master-key-length", "min" => MIN_MASTER_KEY, "n" => length)).small().color(theme::red()));
        } else if !prompt.confirm.is_empty() && prompt.input != prompt.confirm {
            ui.label(RichText::new(t("prompts-las-dos-claves-no-coinciden")).small().color(theme::red()));
        }
    }
    if prompt.busy.is_some() {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new(t("prompts-unlocking")).color(theme::subtext()));
        });
    }
    error_label(ui, &prompt.error);
    submitted && prompt.busy.is_none()
}

pub(super) fn prompt_body(ui: &mut egui::Ui, request: &PromptRequest, answers: &mut Vec<String>) -> bool {
    answers.resize(request.prompts.len(), String::new());
    let mut submitted = false;
    for (index, ((question, echo), answer)) in request.prompts.iter().zip(answers.iter_mut()).enumerate() {
        ui.label(question.trim());
        let field = ui.add(TextEdit::singleline(answer).password(!echo).desired_width(f32::INFINITY));
        if index == 0 {
            field.request_focus();
        }
        submitted |= entered(ui, &field);
    }
    submitted
}

pub(super) fn host_key_body(ui: &mut egui::Ui, request: &HostKeyRequest) -> bool {
    ui.label(crate::tf!("prompts-host-unverified", "host" => request.host.to_string(), "port" => request.port as i64));
    ui.add_space(theme::space::XS);
    ui.label(RichText::new(format!("{} {}", request.algorithm, request.fingerprint)).monospace());
    ui.add_space(theme::space::XS);
    ui.label(t("prompts-si-confias-en-el-se"));
    false
}

pub(super) fn host_key_changed_body(ui: &mut egui::Ui, change: &HostKeyChange) -> bool {
    ui.label(
        RichText::new(t("prompts-omni-term-no-se-ha"))
            .color(theme::red()),
    );
    ui.add_space(theme::space::XS);
    egui::Grid::new("host_key_changed").num_columns(2).spacing([14.0, 6.0]).show(ui, |ui| {
        ui.label(t("conn-edit-servidor"));
        ui.label(RichText::new(format!("{}:{}", change.host, change.port)).monospace());
        ui.end_row();
        ui.label(crate::tf!("prompts-stored-line", "n" => change.line as i64));
        ui.label(RichText::new(change.stored.as_deref().unwrap_or(t("prompts-unknown"))).monospace().color(theme::subtext()));
        ui.end_row();
        ui.label(t("prompts-recibida"));
        ui.label(RichText::new(format!("{} ({})", change.received, change.algorithm)).monospace());
        ui.end_row();
    });
    ui.add_space(theme::space::XS);
    ui.label(t("prompts-si-sabes-que-el-servidor"));
    ui.label(RichText::new(change.forget_command()).monospace().color(theme::subtext()));
    false
}
