//! Whether the game is the window in front, by its title: the only code of the
//! app that asks which window is in front and reads a window's title
//! (`tests/test_expedition_helper_guard.py` pins it). Crafting Helper tells the
//! game the same way.
//!
//! The title is compared where it is read and dropped: another window's title
//! is never stored, returned or logged, and only the game's handle leaves this
//! file. A window of this process is never the game, and its title is not read:
//! that would send a message to the main thread and wait for it. A window of
//! another process has its title read from the system's copy, which sends that
//! program nothing. The game's process is not opened, nor any of its files.

use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
};

const TITLE: &str = "Path of Exile 2";

/// The handle of the window in front when it is the game's, as an integer;
/// `None` when another window, or none, is in front.
pub fn game_in_front() -> Option<isize> {
    // SAFETY: takes nothing; returns the window in front, or null.
    let window = unsafe { GetForegroundWindow() };
    if window.is_null() {
        return None;
    }
    let mut pid = 0u32;
    // SAFETY: `window` is a window handle (a stale one leaves `pid` 0); `pid` is
    // a local that the call writes.
    unsafe { GetWindowThreadProcessId(window, &mut pid) };
    if pid == 0 || pid == std::process::id() {
        return None;
    }
    let want: Vec<u16> = TITLE.encode_utf16().collect();
    // SAFETY: as above; reads the title's length only.
    let long = unsafe { GetWindowTextLengthW(window) };
    if usize::try_from(long) != Ok(want.len()) {
        return None;
    }
    let mut title = vec![0u16; want.len() + 1];
    let room = i32::try_from(title.len()).ok()?;
    // SAFETY: `title` holds `room` u16s, the count passed; the call writes at
    // most that many, its terminating zero included.
    let got = unsafe { GetWindowTextW(window, title.as_mut_ptr(), room) };
    let same = usize::try_from(got) == Ok(want.len()) && title[..want.len()] == want[..];
    same.then_some(window as isize)
}
