//! The expedition helper's Tauri glue around `eh-app`, which holds every
//! decision. This file only connects it:
//!
//! - **Shell**: [`TauriShell`] implements `eh_app::Shell`: the `eh:view` event
//!   to both windows, the label window over the game ([`over_game`]), the one
//!   price request ([`feed`]) and the clocks.
//! - **Screen**: none yet, so the app looks at nothing.
//! - **Commands**: `get_view` and the async `update_settings`.
//! - **Single instance**: a second launch exits and brings this window up.
//! - **Windows**: `main`, ordinary, in the taskbar; closing it quits the app.
//!   `labels`, transparent, always on top, off the taskbar, never focused and
//!   hidden until there is something to show; every click goes through it to
//!   the window below, and it is never shown while that is not so.
//!
//! The app sends the game nothing: no key, no click, no movement, no window
//! message, no focus change. It opens no other process and reads no memory.
//! Its other effects outside its windows are its own folder and one request a
//! run to GGG's public exchange data.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eh_app::eh_watch::PixelRect;
use eh_app::{Answer, App, AppConfig, AskError, CallFailed, Shell, Store, View};
use serde_json::Value;
use tauri::{AppHandle, Emitter as _, Manager, RunEvent, WindowEvent};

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

/// The label window as setup found it.
struct LabelWindow {
    /// Its handle, or why it may not be shown: it is not there, or a click on
    /// it would not reach the game.
    handle: Result<isize, CallFailed>,
    /// The place it was last put at.
    place: Mutex<Option<PixelRect>>,
}

impl Shell for TauriShell {
    fn send_view(&self, view: &View) {
        for window in [MAIN, LABELS] {
            let _ = self.app.emit_to(window, VIEW_EVENT, view);
        }
    }

    fn show_labels(&self, at: PixelRect) -> Result<(), CallFailed> {
        let handle = self.labels.handle.clone()?;
        self.move_labels(at)?;
        over_game::show(&self.app, handle, true)
    }

    fn move_labels(&self, at: PixelRect) -> Result<(), CallFailed> {
        self.labels.handle.clone()?;
        *lock(&self.labels.place) = Some(at);
        over_game::place(&self.app, at)
    }

    fn hide_labels(&self) -> Result<(), CallFailed> {
        over_game::show(&self.app, self.labels.handle.clone()?, false)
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

/// The app's one network call.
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

/// The label window, over the game: placed and sized by Tauri, shown and
/// hidden without activating it, always on the main thread, which owns it. Each
/// call waits for its outcome, so that `eh-app` can say which one failed.
mod over_game {
    use std::sync::mpsc::sync_channel;
    use std::time::Duration;

    use eh_app::eh_watch::PixelRect;
    use eh_app::CallFailed;
    use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize};

    use super::LABELS;

    /// How long a call waits for the main thread, which only runs the windows.
    const PATIENCE: Duration = Duration::from_secs(2);

    /// Runs `call` on the main thread (at once, when it is the calling one)
    /// and gives its outcome.
    fn on_main(
        app: &AppHandle,
        call: impl FnOnce() -> Result<(), CallFailed> + Send + 'static,
    ) -> Result<(), CallFailed> {
        let failed = |error: String| CallFailed::new("run_on_main_thread", error);
        let (outcome, wait) = sync_channel(1);
        app.run_on_main_thread(move || {
            let _ = outcome.send(call());
        })
        .map_err(|e| failed(e.to_string()))?;
        wait.recv_timeout(PATIENCE)
            .unwrap_or_else(|_| Err(failed(format!("no outcome in {} s", PATIENCE.as_secs()))))
    }

    /// Moves the window to `at` and makes it that large, in physical pixels.
    /// The size comes last: Tauri resizes a window that a move takes to a
    /// display of another scale.
    pub fn place(app: &AppHandle, at: PixelRect) -> Result<(), CallFailed> {
        let windows = app.clone();
        on_main(app, move || {
            let window = windows
                .get_webview_window(LABELS)
                .ok_or_else(|| CallFailed::new("get_webview_window", "the window is gone"))?;
            let size = PhysicalSize::new(at.width().unsigned_abs(), at.height().unsigned_abs());
            window
                .set_position(PhysicalPosition::new(at.left, at.top))
                .map_err(|e| CallFailed::new("set_position", e.to_string()))?;
            window
                .set_size(size)
                .map_err(|e| CallFailed::new("set_size", e.to_string()))
        })
    }

    /// Shows the window so that the game keeps the focus, or hides it, and
    /// looks whether it is.
    #[cfg(windows)]
    pub fn show(app: &AppHandle, handle: isize, shown: bool) -> Result<(), CallFailed> {
        use windows_sys::Win32::Foundation::HWND;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            IsWindowVisible, ShowWindow, SW_HIDE, SW_SHOWNOACTIVATE,
        };
        on_main(app, move || {
            // SAFETY: the app's own window, on the thread that owns it; a stale
            // handle makes both calls answer no.
            let visible = unsafe {
                ShowWindow(
                    handle as HWND,
                    if shown { SW_SHOWNOACTIVATE } else { SW_HIDE },
                );
                IsWindowVisible(handle as HWND) != 0
            };
            if visible == shown {
                return Ok(());
            }
            let still = if shown { "hidden" } else { "shown" };
            Err(CallFailed::new(
                "ShowWindow",
                format!("the window is still {still}"),
            ))
        })
    }

    #[cfg(not(windows))]
    pub fn show(_app: &AppHandle, _handle: isize, _shown: bool) -> Result<(), CallFailed> {
        Err(CallFailed::new("ShowWindow", "only on Windows"))
    }

    /// The window's handle as an integer, once every click goes through the
    /// window; read on the main thread, at setup.
    #[cfg(windows)]
    pub fn prepare(app: &tauri::App) -> Result<isize, CallFailed> {
        let window = app
            .get_webview_window(LABELS)
            .ok_or_else(|| CallFailed::new("get_webview_window", "the window was not created"))?;
        window
            .set_ignore_cursor_events(true)
            .map_err(|e| CallFailed::new("set_ignore_cursor_events", e.to_string()))?;
        // A raw handle is not `Send`; its value is carried instead.
        window
            .hwnd()
            .map(|h| h.0 as isize)
            .map_err(|e| CallFailed::new("hwnd", e.to_string()))
    }

    #[cfg(not(windows))]
    pub fn prepare(_app: &tauri::App) -> Result<isize, CallFailed> {
        Err(CallFailed::new("hwnd", "only on Windows"))
    }
}

/// Puts the label window back where it was last put. Tauri keeps a window's
/// size at scale 1, so it resizes one that came to a display of another scale,
/// or whose display's scale changed, once it has said so; this window's size is
/// already in that display's own pixels. A task posts it for after the event.
fn place_labels_again(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let last = app
            .try_state::<Arc<LabelWindow>>()
            .and_then(|w| *lock(&w.place));
        let Some(at) = last else { return };
        if let Err(e) = over_game::place(&app, at) {
            if let Some(shell) = app.try_state::<Arc<App>>() {
                shell.diag(&format!("error: {LABELS} window: {e}"));
            }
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

/// A change of the switch, the league or the theme; refused whole, with the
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
            let labels = Arc::new(LabelWindow {
                handle: over_game::prepare(app),
                place: Mutex::default(),
            });
            let shell = App::new(AppConfig {
                store: Store::open_default(),
                shell: Arc::new(TauriShell {
                    app: app.handle().clone(),
                    labels: Arc::clone(&labels),
                    since: Instant::now(),
                }),
                version: app.package_info().version.to_string(),
                looking: None,
            });
            // Managed the moment it exists: the windows are already loading
            // their pages, and a command they send before this line is refused
            // with "state not managed" (the pages then ask again; `bridge.ts`'s
            // `untilManaged`).
            app.manage(Arc::clone(&shell));
            app.manage(Arc::clone(&labels));
            shell.start();
            match &labels.handle {
                Ok(_) => shell.diag(&format!("{LABELS}: click-through, hidden")),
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
                place_labels_again(window.app_handle());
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
