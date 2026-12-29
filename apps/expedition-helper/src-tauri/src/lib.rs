//! The expedition helper's Tauri glue around `eh-app`, which holds every
//! decision. This file only connects it:
//!
//! - **Shell**: [`TauriShell`] implements `eh_app::Shell`: the `eh:view` event
//!   to both windows and `eh:app-settings`, the section *Updates*, to the main
//!   one alone, the label window over the game ([`label_window`]), the price
//!   request ([`net`]), the clocks and the way out for a restart.
//! - **Network**: [`net`], every request the app can send. `eh-app` decides when
//!   one goes out.
//! - **Screen**: `screen::GameScreen` implements `eh_app::Screen` on Windows:
//!   the game when it is the window in front (`game_window`), copies of its
//!   client area and their OCR, the display's scale ([`displays`]). `eh-app`'s
//!   watch thread calls it, only with *Label the combinations* on.
//! - **The main thread** owns the windows; what the other threads ask of it goes
//!   through [`main_thread`].
//! - **Commands**: `get_view` and `get_app_settings`, and the async
//!   `update_settings`, `check_for_updates`, `install_update` and
//!   `cancel_update`, each the `App`'s method of that name.
//! - **Single instance**: a second launch exits and brings this window up.
//! - **Windows**: `main`, ordinary, in the taskbar; closing it quits the app.
//!   `labels`, transparent, always on top, off the taskbar, never focused and
//!   hidden until there is something to show; every click goes through it to
//!   the window below, and it is never shown while that is not so.
//! - **The end** stops the watch thread before the app exits. After an install
//!   the new version is started then, at the path taken at the start
//!   ([`restart`]); the next start removes what the install left.
//!
//! The app sends the game nothing: no key, no click, no movement, no window
//! message, no focus change. It opens no other process and reads no memory. Its
//! other effects outside its windows are:
//!
//! - its own folder;
//! - with *Get prices* on, a request to GGG's public exchange data when that goes
//!   on and at each start;
//! - one request to GitHub for each press of *Check now*, and with *Automatically
//!   check for updates* on one whenever a check is due: when that goes on and at
//!   each start, if no check has started in this run yet; a day after the last
//!   check started, whichever kind it was; and an hour after the last one failed,
//!   if that was an automatic one. None starts while a check or an install runs,
//!   and an automatic one looks at the switch again right before it sends;
//! - on the press of the install button alone, the download of the new version,
//!   which takes its exe's place, and its start.
//!
//! Both switches are off at first.

#[cfg_attr(not(windows), allow(dead_code))]
mod displays;
#[cfg(windows)]
mod game_window;
mod label_window;
mod main_thread;
mod net;
mod restart;
#[cfg(windows)]
mod screen;

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eh_app::eh_watch::PixelRect;
use eh_app::ep_update::{AppSettingsView, UpdateConfig};
use eh_app::{
    Answer, App, AppConfig, AskError, CallFailed, Looking, Shell, Store, UpdateSetup, View,
};
use serde_json::Value;
use tauri::{AppHandle, Emitter as _, Manager, RunEvent, WindowEvent};

use crate::label_window::LabelWindow;
use crate::restart::OwnExe;

/// The windows' labels (`tauri.conf.json`).
const MAIN: &str = "main";
const LABELS: &str = "labels";
/// The event that carries a fresh view to both pages.
const VIEW_EVENT: &str = "eh:view";
/// The event that carries the section *Updates* to the main window's page.
const APP_SETTINGS_EVENT: &str = "eh:app-settings";

type Shared<'a> = tauri::State<'a, Arc<App>>;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

// ---------------------------------------------------------------------------
// The shell, for eh-app.

struct TauriShell {
    app: AppHandle,
    labels: Arc<LabelWindow>,
    since: Instant,
}

impl Shell for TauriShell {
    fn send_view(&self, view: &View) {
        for window in [MAIN, LABELS] {
            let _ = self.app.emit_to(window, VIEW_EVENT, view);
        }
    }

    fn send_app_settings(&self, view: &AppSettingsView) {
        let _ = self.app.emit_to(MAIN, APP_SETTINGS_EVENT, view);
    }

    fn show_labels(&self, at: PixelRect) -> Result<(), CallFailed> {
        self.labels.show(at)
    }

    fn move_labels(&self, at: PixelRect) -> Result<(), CallFailed> {
        self.labels.move_to(at)
    }

    fn hide_labels(&self) -> Result<(), CallFailed> {
        self.labels.hide()
    }

    fn ask_for_hour(&self, hour: u64) -> Result<Answer, AskError> {
        net::exchange_hour(hour)
    }

    fn quit_to_restart(&self) {
        self.app.exit(0);
    }

    fn now_utc(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }

    fn steady(&self) -> Duration {
        self.since.elapsed()
    }
}

/// How the app looks at the game.
#[cfg(windows)]
fn looking(app: &AppHandle, labels: &Arc<LabelWindow>) -> Option<Looking> {
    let main = main_thread::MainThread::new(app);
    Some(Looking {
        screen: Box::new(screen::GameScreen::new(main, Arc::clone(labels))),
        reader: Box::new(eh_app::eh_watch::PanelReader),
    })
}

/// Not at all off Windows; this keeps the workspace building elsewhere.
#[cfg(not(windows))]
fn looking(_app: &AppHandle, _labels: &Arc<LabelWindow>) -> Option<Looking> {
    None
}

/// Puts the label window back where it was last put. A task posts it for after
/// the event that asked for it.
fn put_labels_back(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (Some(labels), Some(shell)) = (
            app.try_state::<Arc<LabelWindow>>(),
            app.try_state::<Arc<App>>(),
        ) else {
            return;
        };
        if let (Err(e), false) = (labels.put_back(), shell.stopped()) {
            shell.diag(&format!("error: {LABELS} window: {e}"));
        }
    });
}

/// Brings the main window up: shown, restored and focused.
fn bring_up(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(MAIN) {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

// ---------------------------------------------------------------------------
// The commands.

/// The view as it stands: a page's first question.
#[tauri::command]
fn get_view(app: Shared<'_>) -> View {
    app.view()
}

/// A change of a switch, the league or the theme; refused whole, with the
/// reason, when it does not fit. Off the main thread: it writes a file.
#[tauri::command(async)]
fn update_settings(app: Shared<'_>, patch: Value) -> Result<(), String> {
    app.update_settings(&patch)
}

/// What the section *Updates* shows as it stands: the main window's second
/// question.
#[tauri::command]
fn get_app_settings(app: Shared<'_>) -> AppSettingsView {
    app.app_settings()
}

/// *Check now*. What it comes to is pushed, as it is for the two below.
#[tauri::command(async)]
fn check_for_updates(app: Shared<'_>) {
    app.check_for_updates();
}

/// The install button and *Try again*; refused with the reason.
#[tauri::command(async)]
fn install_update(app: Shared<'_>) -> Result<(), String> {
    app.install_update()
}

/// *Cancel*, while the download runs.
#[tauri::command(async)]
fn cancel_update(app: Shared<'_>) {
    app.cancel_update();
}

/// Runs the app until its main window is closed.
pub fn run() {
    let app = tauri::Builder::default()
        // First, so a second launch exits before it sets anything up.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            bring_up(app);
        }))
        .setup(|app| {
            let labels = Arc::new(LabelWindow::new(app.handle()));
            let exe = OwnExe::taken_now();
            let shell = App::new(AppConfig {
                store: Store::open_default(),
                shell: Arc::new(TauriShell {
                    app: app.handle().clone(),
                    labels: Arc::clone(&labels),
                    since: Instant::now(),
                }),
                version: app.package_info().version.to_string(),
                looking: looking(app.handle(), &labels),
                updates: UpdateSetup {
                    config: UpdateConfig {
                        transport: Some(Box::new(net::GitHub)),
                        exe_path: exe.path(),
                        ..UpdateConfig::default()
                    },
                    ..UpdateSetup::default()
                },
            });
            // Managed the moment it exists: the windows are already loading
            // their pages, and a command they send before this line is refused
            // with "state not managed" (the pages then ask again; `bridge.ts`'s
            // `untilManaged`).
            app.manage(Arc::clone(&shell));
            app.manage(Arc::clone(&labels));
            shell.start();
            exe.clean_up(&shell);
            app.manage(exe);
            match labels.ready() {
                Ok(()) => shell.diag(&format!("{LABELS}: click-through, hidden")),
                Err(e) => shell.diag(&format!("error: {LABELS} window: {e}")),
            }
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // Closing the main window quits the app, the label window with it.
            WindowEvent::CloseRequested { api, .. } if window.label() == MAIN => {
                api.prevent_close();
                window.app_handle().exit(0);
            }
            WindowEvent::ScaleFactorChanged { .. } if window.label() == LABELS => {
                put_labels_back(window.app_handle());
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            get_view,
            update_settings,
            get_app_settings,
            check_for_updates,
            install_update,
            cancel_update,
        ])
        .build(tauri::generate_context!())
        .expect("expedition-helper: the Tauri application failed to start");

    app.run(|app, event| {
        if let RunEvent::Exit = event {
            if let Some(shell) = app.try_state::<Arc<App>>() {
                shell.shutdown();
                if let Some(exe) = app.try_state::<OwnExe>() {
                    exe.start_the_new_version(&shell);
                }
            }
        }
    });
}
