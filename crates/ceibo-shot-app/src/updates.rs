//! In-app updates (Settings > Actualizaciones). The decisions (install source, state, version
//! comparison, whether a signing key is usable) live in `ceibo_shot_core::update`; this file
//! owns the Tauri updater, the state and the commands.
//!
//! The updater plugin is registered only when `plugins.updater` of `tauri.conf.json` has a
//! usable minisign public key ([`configured`]). A build without it (an empty or placeholder
//! key, or no section at all) still starts: the state is `Disabled` and nothing is contacted.
//! The key is never in the code, only in `tauri.conf.json`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use ceibo_shot_core::shortcut::Platform;
use ceibo_shot_core::update::{self, Info, InstallSource, PackageKind, UpdateState};
use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

/// The event the Settings window listens to for a new [`Info`].
const EVENT: &str = "update-state";

/// How long a check waits for GitHub.
const CHECK_TIMEOUT: Duration = Duration::from_secs(20);

pub struct State {
    /// This build has a usable key and the updater plugin is registered.
    enabled: bool,
    source: InstallSource,
    state: Mutex<UpdateState>,
    /// The release found by the last check, for "Instalar".
    found: Mutex<Option<Update>>,
    /// The startup check already ran in this launch.
    startup_ran: AtomicBool,
}

/// Whether the updater plugin may be registered: the `plugins.updater` section deserializes the
/// way the plugin reads it (so the plugin cannot fail its setup) and its key is a real one.
pub fn configured(section: Option<&serde_json::Value>) -> bool {
    section
        .and_then(|v| tauri_plugin_updater::Config::deserialize(v.clone()).ok())
        .is_some_and(|c| {
            // The updater refuses plain-http endpoints when it checks: leave it off instead.
            update::pubkey_usable(&c.pubkey) && c.endpoints.iter().all(|u| u.scheme() == "https")
        })
}

/// The `plugins.updater` section of the compiled `tauri.conf.json`.
pub fn config_section(config: &tauri::Config) -> Option<&serde_json::Value> {
    config.plugins.0.get("updater")
}

/// The format of the package this binary was built into (tauri-cli marks each one), if any.
fn package_mark() -> Option<PackageKind> {
    use tauri::utils::config::BundleType;
    match tauri::utils::platform::bundle_type() {
        Some(BundleType::Deb) => Some(PackageKind::Deb),
        Some(BundleType::Rpm) => Some(PackageKind::Rpm),
        _ => None,
    }
}

/// Where this copy was installed from, from the executable's real path and its package mark.
fn detect_source(os: Platform) -> InstallSource {
    let exe: PathBuf = std::env::current_exe()
        .and_then(|p| p.canonicalize())
        .unwrap_or_default();
    let source = InstallSource::detect(&exe.to_string_lossy(), os);
    // A cask copies the .app to /Applications: its Caskroom entry is what says it is Homebrew's.
    let caskroom = [
        "/opt/homebrew/Caskroom/ceibo-shot",
        "/usr/local/Caskroom/ceibo-shot",
    ]
    .iter()
    .any(|p| std::path::Path::new(p).is_dir());
    source
        .with_caskroom(os, caskroom)
        .with_package(os, package_mark())
}

/// Manages the update state. `enabled` is [`configured`].
pub fn init(app: &AppHandle, enabled: bool) {
    let os = Platform::current();
    let source = detect_source(os);
    app.manage(State {
        enabled,
        source,
        state: Mutex::new(update::initial_state(enabled, source, os)),
        found: Mutex::new(None),
        startup_ran: AtomicBool::new(false),
    });
}

fn info(app: &AppHandle) -> Info {
    let state = app.state::<State>();
    let current = state
        .state
        .lock()
        .map(|s| s.clone())
        .unwrap_or(UpdateState::Disabled);
    let latest = state
        .found
        .lock()
        .ok()
        .and_then(|f| f.as_ref().map(|u| u.version.clone()));
    let info = Info::new(
        env!("CARGO_PKG_VERSION"),
        state.source,
        Platform::current(),
        state.enabled,
        current,
        latest.as_deref(),
    );
    with_installed_note(info, state.source)
}

#[cfg(target_os = "linux")]
fn with_installed_note(info: Info, source: InstallSource) -> Info {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok();
    Info {
        installed_note: update::installed_note(
            source,
            crate::capture::wayland(),
            ceibo_shot_core::requirements::is_gnome(desktop.as_deref()),
        ),
        ..info
    }
}

#[cfg(not(target_os = "linux"))]
fn with_installed_note(info: Info, _source: InstallSource) -> Info {
    info
}

/// The version of a release waiting to be installed, for the tray.
pub fn available_version(app: &AppHandle) -> Option<String> {
    let state = app.try_state::<State>()?;
    let guard = state.state.lock().ok()?;
    guard.available_version().map(str::to_string)
}

fn set(app: &AppHandle, next: UpdateState) {
    if let Ok(mut guard) = app.state::<State>().state.lock() {
        *guard = next;
    }
    // The pane (if open) and the tray menu follow the state.
    let _ = app.emit(EVENT, info(app));
    if let Err(e) = crate::tray::refresh(app) {
        eprintln!("ceibo-shot: cannot refresh the tray menu: {e}");
    }
}

/// Moves to `Checking` unless a check may not start now.
fn begin_check(app: &AppHandle) -> bool {
    let state = app.state::<State>();
    let started = match state.state.lock() {
        Ok(mut guard) if guard.can_start_check() => {
            *guard = UpdateState::Checking;
            true
        }
        _ => false,
    };
    if started {
        set(app, UpdateState::Checking);
    }
    started
}

/// Asks the update endpoint; the release found is kept for [`install_update`].
async fn fetch(app: &AppHandle) -> Result<Option<(String, Option<String>)>, String> {
    let mut builder = app.updater_builder().timeout(CHECK_TIMEOUT);
    let source = app.state::<State>().source;
    if let Some(target) = source.manifest_target(Platform::current()) {
        builder = builder.target(target);
    }
    let updater = builder.build().map_err(|e| e.to_string())?;
    let found = updater.check().await.map_err(|e| e.to_string())?;
    let summary = found.as_ref().map(|u| (u.version.clone(), u.body.clone()));
    if let Ok(mut slot) = app.state::<State>().found.lock() {
        *slot = found;
    }
    Ok(summary)
}

/// One check, start to end. Failures only set the `Error` state: no notification, no dialog.
async fn run_check(app: &AppHandle) {
    if !begin_check(app) {
        return;
    }
    let result = fetch(app).await;
    set(
        app,
        UpdateState::from_check(env!("CARGO_PKG_VERSION"), result),
    );
}

/// The single check at launch: only when the setting is on, this build can update, the install
/// can ask and none ran yet. It runs in the background and never delays the start.
pub fn startup_check(app: &AppHandle, setting_on: bool) {
    let state = app.state::<State>();
    let ran = state.startup_ran.swap(true, Ordering::SeqCst);
    if !update::startup_check_due(
        setting_on,
        state.enabled,
        state.source,
        Platform::current(),
        ran,
    ) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move { run_check(&app).await });
}

#[tauri::command]
pub fn get_update_info(app: AppHandle) -> Info {
    info(&app)
}

/// "Buscar actualizaciones": one check; asked while one runs it just answers the state.
#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> Info {
    let state = app.state::<State>();
    if state.enabled && state.source.can_check(Platform::current()) {
        run_check(&app).await;
    }
    info(&app)
}

/// Puts the state back to an error if an install task ends without reporting (dropped or
/// panicked), so the pane is not stuck on "Instalando" and later checks are not refused.
struct InstallGuard<'a> {
    app: &'a AppHandle,
    finished: bool,
}

impl Drop for InstallGuard<'_> {
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        let still_installing = self
            .app
            .try_state::<State>()
            .and_then(|s| {
                s.state
                    .lock()
                    .ok()
                    .map(|g| matches!(*g, UpdateState::Installing))
            })
            .unwrap_or(false);
        if still_installing {
            set(self.app, UpdateState::interrupted());
        }
    }
}

/// Downloads the release, verifies its signature against the key in the app and installs it.
#[cfg(target_os = "linux")]
async fn download_and_install(source: InstallSource, release: &Update) -> Result<(), String> {
    let InstallSource::LinuxPackage(kind) = source else {
        return Err("Esta copia no se actualiza sola.".into());
    };
    // `download` returns the bytes only once their signature verifies.
    let bytes = release
        .download(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())?;
    // The root helper checks it again: it is the one that installs.
    let signature = release.signature.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let pkexec = std::process::Command::new(crate::linux_install::PKEXEC);
        crate::linux_install::install(pkexec, kind, &signature, &bytes)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(not(target_os = "linux"))]
async fn download_and_install(_source: InstallSource, release: &Update) -> Result<(), String> {
    release
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| e.to_string())
}

/// "Instalar": download, verify and install the release found, for self-updating installs only.
/// The app then asks for a restart; it never restarts by itself. The state moves to
/// `Installing` in the same step that checks it, so a second click cannot start a second install.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<Info, String> {
    let state = app.state::<State>();
    if !state.enabled || !state.source.self_updates() {
        return Err("Esta copia no se actualiza sola.".into());
    }
    let release = {
        let mut guard = state.state.lock().map_err(|_| "Estado no disponible.")?;
        if !guard.can_start_install() {
            return Err("No hay una actualización para instalar: buscá de nuevo.".into());
        }
        let release = state
            .found
            .lock()
            .ok()
            .and_then(|f| f.clone())
            .ok_or("No hay una actualización para instalar: buscá de nuevo.")?;
        // Second check, independent of the signature: never install a release that is not newer.
        if let Err(why) = guard.install_check(env!("CARGO_PKG_VERSION"), &release.version) {
            *guard = UpdateState::UpToDate;
            return Err(why.into());
        }
        *guard = UpdateState::Installing;
        release
    };
    let mut interrupt = InstallGuard {
        app: &app,
        finished: false,
    };
    set(&app, UpdateState::Installing);
    let result = download_and_install(state.source, &release).await;
    set(&app, UpdateState::from_install(&release.version, result));
    interrupt.finished = true;
    Ok(info(&app))
}

/// "Reiniciar ahora" after an install.
#[tauri::command]
pub fn restart_app(app: AppHandle) {
    app.restart();
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // A throwaway minisign public key file, base64 as `tauri signer generate` prints it.
    const KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEE0OUVGNDc0NkZBNkU2RDcKUldUWDVxWnZkUFNlcERHV2cyYno4bjZBclFuQk13Z1FLMWdlVm9zb3JjYkx6Y3VuRCtLSitjWWU=";

    fn section(pubkey: &str) -> serde_json::Value {
        json!({"pubkey": pubkey, "endpoints": ["https://example.com/latest.json"]})
    }

    #[test]
    fn a_missing_or_placeholder_key_leaves_the_updater_off() {
        assert!(!configured(None));
        for key in [
            "",
            "  ",
            "REPLACE_WITH_PUBLIC_KEY",
            "TODO",
            "not base64 at all!",
        ] {
            assert!(!configured(Some(&section(key))), "{key:?}");
        }
    }

    #[test]
    fn a_section_the_plugin_could_not_read_leaves_the_updater_off() {
        // Missing pubkey, a plain-http endpoint and a non-object: the plugin setup would fail
        // on these, so it is not registered.
        assert!(!configured(Some(
            &json!({"endpoints": ["https://example.com/l.json"]})
        )));
        assert!(!configured(Some(
            &json!({"pubkey": KEY, "endpoints": ["http://example.com/l.json"]})
        )));
        assert!(!configured(Some(&json!(null))));
        assert!(!configured(Some(&json!("x"))));
    }

    #[test]
    fn a_real_key_with_https_endpoints_turns_the_updater_on() {
        assert!(configured(Some(&section(KEY))));
    }

    #[test]
    fn the_repository_config_turns_the_updater_on() {
        // The committed public key and https endpoint: the updater is registered in release builds.
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).expect("tauri.conf.json");
        assert!(configured(conf.pointer("/plugins/updater")));
    }

    #[test]
    fn the_real_tauri_conf_gives_an_answer_and_a_placeholder_key_is_off() {
        // Whatever tauri.conf.json holds today (no section, an empty key, or the real key
        // later) reading it must not fail, and an empty key in that same section is off.
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).expect("tauri.conf.json");
        let section = conf.pointer("/plugins/updater");
        let _ = configured(section);
        if let Some(section) = section {
            let mut blank = section.clone();
            blank["pubkey"] = json!("");
            assert!(!configured(Some(&blank)));
        }
    }
}
