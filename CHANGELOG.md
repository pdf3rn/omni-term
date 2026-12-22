# Changelog

Todos los cambios notables de omni-term. A partir de la 0.1.0 este archivo lo actualiza release-plz a partir de los commits convencionales.
El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y el proyecto usa [versionado semántico](https://semver.org/lang/es/).

## [0.1.17](https://github.com/pdf3rn/omni-term/compare/v0.1.16...v0.1.17) - 2026-12-22

### Fixed

- *(files)* allow the deprecated ring TLS provider for FTPS
- *(deps)* update serde_json, url and p521 for security advisories
- *(store)* wait for the database when another window is writing
- *(ssh)* keep trying agent keys after one fails to sign
- *(ssh)* route remote tunnels on the port the server assigns
- *(i18n)* translate adb errors, field hints and docs menu names
- *(update)* stage downloads in a new private folder
- *(files)* stop recursive transfers from looping through links
- *(files)* reject server file names that leave the download folder

### Other

- *(deps)* bump the cargo-minor-and-patch group across 1 directory with 11 updates ([#61](https://github.com/pdf3rn/omni-term/pull/61))
- *(deps)* bump rfd from 0.17.2 to 0.18.0 ([#47](https://github.com/pdf3rn/omni-term/pull/47))
- *(deps)* bump rusqlite from 0.41.1 to 0.43.0 ([#46](https://github.com/pdf3rn/omni-term/pull/46))
- *(deps)* bump suppaftp from 12.2.1 to 13.0.0 ([#45](https://github.com/pdf3rn/omni-term/pull/45))
- *(audit)* ignore the AVX-512 advisory for the older curve25519-dalek
- check formatting and clippy on every push
- format the code with rustfmt
- fix the clippy warnings
- *(release)* verify the appimagetool download checksum
- *(ui)* unlock the master key off the UI thread
- *(files)* reuse listing sizes when planning downloads
- *(release)* build linux binary on ubuntu-22.04

## [0.1.16](https://github.com/pdf3rn/omni-term/compare/v0.1.15...v0.1.16) - 2026-11-20

### Added

- *(tabs)* drag tabs to reorder or merge them into another

### Other

- *(deps)* bump the cargo-minor-and-patch group across 1 directory with 5 updates ([#40](https://github.com/pdf3rn/omni-term/pull/40))

## [0.1.15](https://github.com/pdf3rn/omni-term/compare/v0.1.14...v0.1.15) - 2026-11-09

### Added

- *(updates)* download and install new versions with minisign check
- *(updates)* sign releases with minisign and ship app tarball
- *(updates)* check github releases for new versions

### Fixed

- *(dialogs)* wrap long status messages in scrollable area

## [0.1.14](https://github.com/pdf3rn/omni-term/compare/v0.1.13...v0.1.14) - 2026-11-08

### Added

- *(menu)* compact file menu and add separators between groups
- *(welcome)* add terminal theme picker and clarify secrets step
- *(welcome)* add first-run onboarding guide
- *(import)* pick which ~/.ssh/config hosts to import
- *(i18n)* add fluent catalogs and interface translation lookups
- *(terminal)* apply theme surface only when the theme sets one
- *(sidebar)* remove compact mode and redesign row layout
- *(sidebar)* consolidate focus stroke and improve layout
- *(terminal)* smooth scroll with fractional line accumulation
- *(terminal)* add twelve terminal color themes
- *(sidebar)* always group connections and add fold-all control
- *(ui)* add keyboard-friendly select component and dialog focus fixes
- *(ui)* add roving focus for option groups and a focus ring

## [0.1.13](https://github.com/pdf3rn/omni-term/compare/v0.1.12...v0.1.13) - 2026-11-04

### Added

- *(shortcuts)* use Cmd for app shortcuts on macOS
- *(passwords)* add a password manager to type into the terminal

### Other

- *(passwords)* remove the automatic link to the password manager

## [0.1.12](https://github.com/pdf3rn/omni-term/compare/v0.1.11...v0.1.12) - 2026-11-03

### Added

- *(ui)* ajusta menús, pestañas y listas del panel lateral

### Other

- *(deps)* bump muda from 0.17.2 to 0.21.2 ([#30](https://github.com/pdf3rn/omni-term/pull/30))
- *(deps)* bump rusqlite from 0.40.2 to 0.41.1 ([#29](https://github.com/pdf3rn/omni-term/pull/29))
- *(deps)* bump russh from 0.64.1 to 0.65.0 ([#28](https://github.com/pdf3rn/omni-term/pull/28))

## [0.1.11](https://github.com/pdf3rn/omni-term/compare/v0.1.10...v0.1.11) - 2026-11-02

### Added

- *(pane)* add drag-and-drop to rearrange and move panes
- *(pane)* add zoom, neighbor navigation, resize and close-pane

## [0.1.10](https://github.com/pdf3rn/omni-term/compare/v0.1.9...v0.1.10) - 2026-11-01

### Added

- *(pane)* autoscroll and shift-click extend when selecting

## [0.1.9](https://github.com/pdf3rn/omni-term/compare/v0.1.8...v0.1.9) - 2026-11-01

### Other

- *(release)* split artifact uploads per format and add deb recommends
- *(release)* install desktop-file-utils for release builds

## [0.1.8](https://github.com/pdf3rn/omni-term/compare/v0.1.7...v0.1.8) - 2026-11-01

### Added

- *(release)* add deb, appimage, windows installer and uninstall

## [0.1.7](https://github.com/pdf3rn/omni-term/compare/v0.1.6...v0.1.7) - 2026-11-01

### Added

- *(sidebar)* Replaces empty state with a discreet prompt containing a link

## [0.1.6](https://github.com/pdf3rn/omni-term/compare/v0.1.5...v0.1.6) - 2026-11-01

### Fixed

- *(ci)* bump macos-arm64 runner and update deps

### Other

- *(audit)* ignore RUSTSEC-2026-0387 in crypto-bigint

## [0.1.5](https://github.com/pdf3rn/omni-term/compare/v0.1.4...v0.1.5) - 2026-10-31

### Added

- *(containers)* reach remote docker and podman engines over ssh
- *(macos)* add native menu bar and fullsize titlebar
- *(containers)* detect podman machine socket on macos
- *(containers)* support docker and podman named pipes on windows
- *(ui)* make dialog submit keys explicit per spec
- *(terminal)* enable ime input and route ime commits

### Fixed

- *(ui)* add focus flag to unlock prompt and fix status margin
- *(terminal)* close pty when shell exits so tab closes on windows
- *(terminal)* send each pasted line break once as carriage return
- *(main)* prefer dx12 backend on windows to avoid window flicker
- *(ui)* ask before pasting multi-line text into the terminal
- *(smb)* release client inside tokio runtime on drop

### Other

- *(release)* build macos dmg with applications shortcut
- *(release)* ad-hoc sign macos app bundle
- *(deps)* bump the cargo-minor-and-patch group with 3 updates ([#12](https://github.com/pdf3rn/omni-term/pull/12))
- *(deps)* bump softprops/action-gh-release from 2 to 3 ([#11](https://github.com/pdf3rn/omni-term/pull/11))

## [0.1.4](https://github.com/pdf3rn/omni-term/compare/v0.1.3...v0.1.4) - 2026-10-24

### Added

- *(local)* add configurable local terminal profiles
- *(dialogs)* replace the connection type rail with a grouped side list

### Fixed

- *(ui)* make the title bar drag zone work beneath menus and buttons

### Other

- *(ui)* move the tab strip and central area into their own modules
- *(ui)* split the app into topic modules
- reorganize source tree into domain modules

## [0.1.3](https://github.com/pdf3rn/omni-term/compare/v0.1.2...v0.1.3) - 2026-10-22

### Fixed

- *(ui)* keep egui visuals in sync with the app theme

## [0.1.2](https://github.com/pdf3rn/omni-term/compare/v0.1.1...v0.1.2) - 2026-10-22

### Added

- *(secrets)* switch between keyring and master key with optional migration
- *(ui)* replace checkboxes with toggle switches
- *(ui)* add an integrated title bar with window controls and menu

### Other

- *(packaging)* add app icons and a macOS app bundle

## [0.1.1](https://github.com/pdf3rn/omni-term/compare/v0.1.0...v0.1.1) - 2026-10-22

### Added

- *(ui)* add inline password reveal and clipboard shortcuts in text fields
- *(settings)* ask whether to restore the previous session at startup
- *(settings)* pick any installed monospace font for the terminal
- *(theme)* add ANSI palette selection and styled rendering
- *(ui)* enrich no-tabs screen with actions, recents and shortcuts
- *(settings)* move settings into a tabbed page with cards
- *(sidebar)* enrich connection rows with type icon, env pill and relative time

### Fixed

- *(sidebar)* open new connection directly from the plus button
- *(tabs)* prevent renaming the settings tab
- *(sidebar)* truncate connection name and detail to fit their space

### Other

- *(release)* enable git-only releases in release-plz
- *(ui)* extract reusable components into a ui_kit module
- *(ui)* unify button styles with solid and outline helpers

## [0.1.0]

Primera versión.

### Añadido
- Emulador de terminal nativo con pestañas, paneles divididos, búsqueda, zoom, selección por palabra y línea, y menú contextual.
- Conexiones guardadas en SQLite: SSH (claves, agente, salto, túneles), Telnet y puerto serie.
- Conexiones de archivos SFTP, FTP/FTPS y SMB con explorador de dos paneles y transferencias.
- Secretos en el llavero del sistema, con clave maestra como respaldo.
- Hosts conocidos, snippets con variables, paleta de comandos, menú superior, temas y acentos.
- Restauración de sesión, de tamaño y posición de la ventana.
