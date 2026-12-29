//! The label window, over the game: put in its place by Tauri, shown and
//! hidden without activating it, each time by the main thread, which owns it.
//!
//! Tauri's calls to move and size a window, and to let clicks through it, do
//! not say whether Windows did it. So each outcome is read back from the
//! window: its place and size after a move, whether clicks go through it right
//! before it is shown, and whether it is shown.

use std::sync::{Arc, Mutex};

use eh_app::eh_watch::PixelRect;
use eh_app::CallFailed;
use tauri::{AppHandle, Manager as _, PhysicalPosition, PhysicalSize};

use crate::main_thread::MainThread;
use crate::{lock, LABELS};

pub struct LabelWindow {
    main: MainThread,
    /// The window's handle, or why there is none to show.
    handle: Result<isize, CallFailed>,
    /// The place it was last put at. The main thread alone writes and reads it,
    /// in the order of the moves.
    place: Arc<Mutex<Option<PixelRect>>>,
}

impl LabelWindow {
    /// The window as the configuration made it, with every click going through
    /// it from now on. Called on the main thread, at setup.
    pub fn new(app: &AppHandle) -> LabelWindow {
        LabelWindow {
            main: MainThread::new(app),
            handle: prepare(app),
            place: Arc::default(),
        }
    }

    /// Whether it can be shown.
    pub fn ready(&self) -> Result<(), CallFailed> {
        win::harmless(self.handle.clone()?)
    }

    pub fn show(&self, at: PixelRect) -> Result<(), CallFailed> {
        self.put(at, true)
    }

    pub fn move_to(&self, at: PixelRect) -> Result<(), CallFailed> {
        self.put(at, false)
    }

    pub fn hide(&self) -> Result<(), CallFailed> {
        let handle = self.handle.clone()?;
        self.main.call(move |_| win::set_shown(handle, false))
    }

    /// Where it is on the screen, `None` while it is not shown. Asks Windows
    /// on the calling thread and waits for no other.
    pub fn shown_at(&self) -> Result<Option<PixelRect>, CallFailed> {
        match self.handle {
            Ok(handle) if win::is_shown(handle) => win::place_of(handle).map(Some),
            // A window that does not exist is not shown.
            _ => Ok(None),
        }
    }

    /// Puts it back where it was last put. Tauri keeps a window's size at scale
    /// 1, so it resizes one that came to a display of another scale, or whose
    /// display's scale changed, once it has said so; this window's size is
    /// already in that display's own pixels.
    pub fn put_back(&self) -> Result<(), CallFailed> {
        let handle = self.handle.clone()?;
        let place = Arc::clone(&self.place);
        self.main.call(move |app| {
            let last = *lock(&place);
            last.map_or(Ok(()), |at| put(app, handle, at))
        })
    }

    fn put(&self, at: PixelRect, show: bool) -> Result<(), CallFailed> {
        let handle = self.handle.clone()?;
        let place = Arc::clone(&self.place);
        self.main.call(move |app| {
            *lock(&place) = Some(at);
            put(app, handle, at)?;
            if !show {
                return Ok(());
            }
            win::harmless(handle)?;
            win::set_shown(handle, true)
        })
    }
}

/// The window's handle as an integer (a raw one is not `Send`).
fn prepare(app: &AppHandle) -> Result<isize, CallFailed> {
    let window = app
        .get_webview_window(LABELS)
        .ok_or_else(|| CallFailed::new("get_webview_window", "the window was not created"))?;
    window
        .set_ignore_cursor_events(true)
        .map_err(|e| CallFailed::new("set_ignore_cursor_events", e.to_string()))?;
    win::handle_of(&window)
}

/// Moves the window to `at` and makes it that large, in physical pixels. The
/// size comes last: Tauri resizes a window that a move takes to a display of
/// another scale.
fn put(app: &AppHandle, handle: isize, at: PixelRect) -> Result<(), CallFailed> {
    let window = app
        .get_webview_window(LABELS)
        .ok_or_else(|| CallFailed::new("get_webview_window", "the window is gone"))?;
    let size = PhysicalSize::new(at.width().unsigned_abs(), at.height().unsigned_abs());
    window
        .set_position(PhysicalPosition::new(at.left, at.top))
        .map_err(|e| CallFailed::new("set_position", e.to_string()))?;
    window
        .set_size(size)
        .map_err(|e| CallFailed::new("set_size", e.to_string()))?;
    is_at(win::place_of(handle)?, at)
}

/// Whether the window is where it was put: the call that did not do it, if not.
fn is_at(is: PixelRect, at: PixelRect) -> Result<(), CallFailed> {
    if (is.left, is.top) != (at.left, at.top) {
        let error = format!(
            "the window is at {},{} and not at {},{}",
            is.left, is.top, at.left, at.top
        );
        return Err(CallFailed::new("set_position", error));
    }
    if (is.width(), is.height()) != (at.width(), at.height()) {
        let error = format!(
            "the window is {}x{} and not {}x{}",
            is.width(),
            is.height(),
            at.width(),
            at.height()
        );
        return Err(CallFailed::new("set_size", error));
    }
    Ok(())
}

#[cfg(windows)]
mod win {
    use std::io::Error;

    use eh_app::eh_watch::PixelRect;
    use eh_app::CallFailed;
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, GetWindowRect, IsWindowVisible, ShowWindow, GWL_EXSTYLE, SW_HIDE,
        SW_SHOWNOACTIVATE, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TRANSPARENT,
    };

    pub fn handle_of(window: &tauri::WebviewWindow) -> Result<isize, CallFailed> {
        window
            .hwnd()
            .map(|h| h.0 as isize)
            .map_err(|e| CallFailed::new("hwnd", e.to_string()))
    }

    /// The window's place on the screen, in physical pixels.
    pub fn place_of(handle: isize) -> Result<PixelRect, CallFailed> {
        let mut r = RECT::default();
        // SAFETY: the app's own window (a stale handle makes the call fail) and
        // a local that the call writes.
        if unsafe { GetWindowRect(handle as HWND, &mut r) } == 0 {
            let error = Error::last_os_error().to_string();
            return Err(CallFailed::new("GetWindowRect", error));
        }
        Ok(PixelRect::new(r.left, r.top, r.right, r.bottom))
    }

    pub fn is_shown(handle: isize) -> bool {
        // SAFETY: takes a handle; a stale one answers no.
        unsafe { IsWindowVisible(handle as HWND) != 0 }
    }

    /// Shows the window so that the game keeps the focus, or hides it, and
    /// looks whether it is. On the thread that owns it.
    pub fn set_shown(handle: isize, shown: bool) -> Result<(), CallFailed> {
        let how = if shown { SW_SHOWNOACTIVATE } else { SW_HIDE };
        // SAFETY: the app's own window; a stale handle makes the call do nothing.
        unsafe { ShowWindow(handle as HWND, how) };
        if is_shown(handle) == shown {
            return Ok(());
        }
        let still = if shown { "hidden" } else { "shown" };
        let error = format!("the window is still {still}");
        Err(CallFailed::new("ShowWindow", error))
    }

    /// Whether a click on the window reaches the game below it, and the window
    /// never takes the keyboard.
    pub fn harmless(handle: isize) -> Result<(), CallFailed> {
        // SAFETY: takes a handle; a stale one gives 0, which has no style.
        styled(unsafe { GetWindowLongPtrW(handle as HWND, GWL_EXSTYLE) } as u32)
    }

    /// By the window's extended style. Windows hands a click on to another
    /// program's window only below one that is both layered and transparent.
    fn styled(style: u32) -> Result<(), CallFailed> {
        let through = WS_EX_LAYERED | WS_EX_TRANSPARENT;
        if style & through != through {
            let error = "clicks would not go through the window";
            return Err(CallFailed::new("set_ignore_cursor_events", error));
        }
        if style & WS_EX_NOACTIVATE == 0 {
            let error = "the window would take the keyboard";
            return Err(CallFailed::new("focusable", error));
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_window_is_shown_only_when_it_takes_no_click_and_no_key() {
            let all = [WS_EX_LAYERED, WS_EX_TRANSPARENT, WS_EX_NOACTIVATE];
            let style = all.iter().fold(0, |a, b| a | b);
            assert_eq!(styled(style), Ok(()));
            assert_eq!(styled(style | 0x88), Ok(()), "whatever else it has");
            let call = |style| styled(style).unwrap_err().call;
            assert_eq!(call(style & !WS_EX_LAYERED), "set_ignore_cursor_events");
            assert_eq!(call(style & !WS_EX_TRANSPARENT), "set_ignore_cursor_events");
            assert_eq!(call(style & !WS_EX_NOACTIVATE), "focusable");
            assert_eq!(call(0), "set_ignore_cursor_events", "a window that is gone");
        }
    }
}

/// The app is a Windows app; this keeps the workspace building elsewhere.
#[cfg(not(windows))]
mod win {
    use eh_app::eh_watch::PixelRect;
    use eh_app::CallFailed;

    fn none<T>(call: &str) -> Result<T, CallFailed> {
        Err(CallFailed::new(call, "only on Windows"))
    }
    pub fn handle_of(_window: &tauri::WebviewWindow) -> Result<isize, CallFailed> {
        none("hwnd")
    }
    pub fn place_of(_handle: isize) -> Result<PixelRect, CallFailed> {
        none("GetWindowRect")
    }
    pub fn is_shown(_handle: isize) -> bool {
        false
    }
    pub fn set_shown(_handle: isize, _shown: bool) -> Result<(), CallFailed> {
        none("ShowWindow")
    }
    pub fn harmless(_handle: isize) -> Result<(), CallFailed> {
        none("set_ignore_cursor_events")
    }
}
