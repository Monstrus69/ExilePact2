//! The screen for `eh-app`, over the quest tracker's Windows capture
//! (`qt-capture`, by path and unchanged): the game's client area, copies of it
//! and Windows' OCR. Beside it the pointer's place, the scale of the game's
//! display, the watch thread's CPU time and where the label window is.
//!
//! `eh-app` calls it from its watch thread alone. Copies and what was read of
//! them stay in memory. A call's error names the call and gives the system's
//! error, never a text off the screen.

use std::io::Error;
use std::sync::Arc;
use std::time::Duration;

use eh_app::eh_watch::{BackendError, Image, PixelLine, PixelRect};
use eh_app::{CallFailed, Client, Screen};
use qt_capture::WindowsBackend;
use qt_screen::{OcrReadiness, ScreenBackend as _, WindowHandle};
use windows_sys::Win32::Foundation::{FILETIME, POINT};
use windows_sys::Win32::System::Threading::{GetCurrentThread, GetThreadTimes};
use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

use crate::displays;
use crate::game_window::game_in_front;
use crate::label_window::LabelWindow;
use crate::main_thread::MainThread;

pub struct GameScreen {
    capture: WindowsBackend,
    main: MainThread,
    labels: Arc<LabelWindow>,
}

impl GameScreen {
    pub fn new(main: MainThread, labels: Arc<LabelWindow>) -> GameScreen {
        GameScreen {
            capture: WindowsBackend::new(None),
            main,
            labels,
        }
    }

    fn client_of(&mut self, window: isize) -> Result<Option<PixelRect>, CallFailed> {
        let area = self.capture.client_rect(WindowHandle(window));
        area.map_err(|e| named("GetClientRect", e))
    }
}

impl Screen for GameScreen {
    fn game_in_front(&mut self) -> Result<Option<Client>, CallFailed> {
        let Some(window) = game_in_front() else {
            return Ok(None);
        };
        let area = self.client_of(window)?;
        Ok(area.map(|area| Client { window, area }))
    }

    fn scale_percent(&mut self, client: &Client) -> Result<u32, CallFailed> {
        displays::scale_percent(&self.main, client.area)
    }

    fn copy(&mut self, client: &Client, area: PixelRect) -> Result<Option<Image>, CallFailed> {
        let on_screen = PixelRect::new(
            client.area.left + area.left,
            client.area.top + area.top,
            client.area.left + area.right,
            client.area.top + area.bottom,
        );
        let window = WindowHandle(client.window);
        let copied = self.capture.capture(window, on_screen);
        // Another window's pixels are not looked at, whatever came of the copy.
        let there = game_in_front() == Some(client.window)
            && self.client_of(client.window)? == Some(client.area);
        if !there {
            return Ok(None);
        }
        let image = copied.map_err(|e| named("BitBlt", e))?;
        // `qt-capture` cuts a copy off at the client's edge.
        let whole = (area.width().unsigned_abs(), area.height().unsigned_abs());
        if (image.width, image.height) != whole {
            let error = "the area reaches out of the game's window";
            return Err(CallFailed::new("BitBlt", error));
        }
        Ok(Some(image))
    }

    fn reads_english(&mut self) -> Result<bool, CallFailed> {
        match self.capture.ocr_readiness() {
            Ok(OcrReadiness::Ready { .. }) => Ok(true),
            Ok(OcrReadiness::NoEnglish) => Ok(false),
            Err(e) => Err(named("OcrEngine", e)),
        }
    }

    fn read_text(&mut self, image: &Image) -> Result<Vec<PixelLine>, CallFailed> {
        let lines = self.capture.ocr(image);
        lines.map_err(|e| named("OcrEngine::RecognizeAsync", e))
    }

    fn pointer(&mut self) -> Result<(i32, i32), CallFailed> {
        let mut at = POINT::default();
        // SAFETY: `at` is a local that the call writes.
        if unsafe { GetCursorPos(&mut at) } == 0 {
            return Err(last_error("GetCursorPos"));
        }
        Ok((at.x, at.y))
    }

    fn cpu_time(&mut self) -> Result<Duration, CallFailed> {
        cpu_time()
    }

    fn labels_place(&mut self) -> Result<Option<PixelRect>, CallFailed> {
        self.labels.shown_at()
    }
}

/// The CPU time of the calling thread. Windows counts it in steps of its timer,
/// 15.6 ms, by who runs when it ticks: right on average, not for one look.
/// Measured 2026-12-29 against known busy times, the count was between a third
/// under and three quarters over for work in pieces of 0.3 to 3 ms.
fn cpu_time() -> Result<Duration, CallFailed> {
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut created, mut ended, mut kernel, mut user) = (zero, zero, zero, zero);
    // SAFETY: the pseudo handle of this thread, and four locals that the call
    // writes.
    let done = unsafe {
        GetThreadTimes(
            GetCurrentThread(),
            &mut created,
            &mut ended,
            &mut kernel,
            &mut user,
        )
    };
    if done == 0 {
        return Err(last_error("GetThreadTimes"));
    }
    let steps = |t: FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
    // In steps of 100 ns.
    Ok(Duration::from_nanos(100 * (steps(kernel) + steps(user))))
}

fn last_error(call: &str) -> CallFailed {
    CallFailed::new(call, Error::last_os_error().to_string())
}

/// A `qt-capture` error by the call that failed. Most say `<call> failed:
/// <error>` and some only `<call> failed`; the rest are sentences, which happen
/// `during` a call.
fn named(during: &str, e: BackendError) -> CallFailed {
    let message = e.message;
    if let Some((call, error)) = message.split_once(" failed: ") {
        return CallFailed::new(call, error);
    }
    match message.strip_suffix(" failed") {
        Some(call) => CallFailed::new(call, "no reason given"),
        None => CallFailed::new(during, message),
    }
}

#[cfg(test)]
mod tests {
    use std::thread;
    use std::time::Instant;

    use super::*;

    #[test]
    fn a_capture_error_is_named_by_its_call() {
        let of = |message: &str| named("during", BackendError::new(message));
        let split = CallFailed::new("BitBlt", "Access is denied. (0x80070005)");
        assert_eq!(of("BitBlt failed: Access is denied. (0x80070005)"), split);
        let bare = CallFailed::new("GetDC (screen)", "no reason given");
        assert_eq!(of("GetDC (screen) failed"), bare);
        let sentence = "the game window is gone or minimized; nothing was copied";
        assert_eq!(of(sentence), CallFailed::new("during", sentence));
    }

    /// Works until this thread's clock says 100 ms, for 20 s at most.
    fn work() -> Duration {
        let (since, start) = (Instant::now(), cpu_time().unwrap());
        let used = || cpu_time().unwrap() - start;
        while used() < Duration::from_millis(100) && since.elapsed() < Duration::from_secs(20) {
            std::hint::spin_loop();
        }
        used()
    }

    #[test]
    fn the_cpu_clock_counts_this_threads_work_and_no_other() {
        let tenth = Duration::from_millis(100);
        assert!(work() >= tenth, "the control: work moves it");
        let before = cpu_time().unwrap();
        assert!(thread::spawn(work).join().unwrap() >= tenth);
        thread::sleep(tenth);
        let used = cpu_time().unwrap() - before;
        assert!(used < tenth / 2, "waiting does not: {used:?}");
    }
}
