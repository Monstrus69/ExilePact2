//! The expedition helper's Tauri glue around `eh-app`, which holds every
//! decision. This file only connects it:
//!
//! - **Shell**: [`TauriShell`] implements `eh_app::Shell`: the `eh:view` event
//!   to both windows, the label window over the game ([`label_window`]), the
//!   price request ([`feed`]) and the clocks.
//! - **Screen**: `screen::GameScreen` implements `eh_app::Screen` on Windows:
//!   the game when it is the window in front (`game_window`), copies of its
//!   client area and their OCR, the display's scale ([`displays`]). `eh-app`'s
//!   watch thread calls it, only with *Label the combinations* on.
//! - **The main thread** owns the windows; what the other threads ask of it goes
//!   through [`main_thread`].
//! - **Commands**: `get_view` and the async `update_settings`.
//! - **Single instance**: a second launch exits and brings this window up.
//! - **Windows**: `main`, ordinary, in the taskbar; closing it quits the app.
//!   `labels`, transparent, always on top, off the taskbar, never focused and
//!   hidden until there is something to show; every click goes through it to
//!   the window below, and it is never shown while that is not so.
//! - **The end** stops the watch thread before the app exits.
//!
//! The app sends the game nothing: no key, no click, no movement, no window
//! message, no focus change. It opens no other process and reads no memory.
//! Its other effects outside its windows are its own folder and, only with *Get
//! prices* on, which it is not at first, a request to GGG's public exchange data
//! when that goes on and at each start.

#[cfg_attr(not(windows), allow(dead_code))]
mod displays;
#[cfg(windows)]
mod game_window;
mod label_window;
mod main_thread;
#[cfg(windows)]
mod screen;

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eh_app::eh_watch::PixelRect;
use eh_app::{Answer, App, AppConfig, AskError, CallFailed, Looking, Shell, Store, View};
use serde_json::Value;
use tauri::{AppHandle, Emitter as _, Manager, RunEvent, WindowEvent};

use crate::label_window::LabelWindow;

/// The windows' labels (`tauri.conf.json`).
const MAIN: &str = "main";
const LABELS: &str = "labels";
/// The event that carries a fresh view to both pages.
const VIEW_EVENT: &str = "eh:view";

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
        feed::ask(hour)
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

/// The app's one network call. `eh-app` decides when it is made, by the
/// switch *Get prices*; nothing here calls it but the [`Shell`].
mod feed {
    use eh_app::{Answer, AskError};
    use ep_net::{fetch_exchange_hour_for_expedition_helper, ExchangeError, FetchError};

    /// GGG's exchange data for the hour starting at `hour`: one request, on
    /// the calling thread, never retried.
    pub fn ask(hour: u64) -> Result<Answer, AskError> {
        match fetch_exchange_hour_for_expedition_helper(hour) {
            Ok(r) => Ok(Answer {
                status: r.status,
                body: r.body,
            }),
            Err(ExchangeError::Fetch(FetchError::TooLarge)) => Err(AskError::TooLarge),
            Err(e) => Err(AskError::NoAnswer(e.to_string())),
        }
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

/// Runs the app until its main window is closed.
pub fn run() {
    let app = tauri::Builder::default()
        // First, so a second launch exits before it sets anything up.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            bring_up(app);
        }))
        .setup(|app| {
            let labels = Arc::new(LabelWindow::new(app.handle()));
            let shell = App::new(AppConfig {
                store: Store::open_default(),
                shell: Arc::new(TauriShell {
                    app: app.handle().clone(),
                    labels: Arc::clone(&labels),
                    since: Instant::now(),
                }),
                version: app.package_info().version.to_string(),
                looking: looking(app.handle(), &labels),
            });
            // Managed the moment it exists: the windows are already loading
            // their pages, and a command they send before this line is refused
            // with "state not managed" (the pages then ask again; `bridge.ts`'s
            // `untilManaged`).
            app.manage(Arc::clone(&shell));
            app.manage(Arc::clone(&labels));
            shell.start();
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
        .invoke_handler(tauri::generate_handler![get_view, update_settings])
        .build(tauri::generate_context!())
        .expect("expedition-helper: the Tauri application failed to start");

    app.run(|app, event| {
        if let RunEvent::Exit = event {
            if let Some(shell) = app.try_state::<Arc<App>>() {
                shell.shutdown();
            }
        }
    });
}
