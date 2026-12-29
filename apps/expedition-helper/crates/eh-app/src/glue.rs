//! What the app needs of the world, as two traits the Tauri glue implements.
//!
//! [`Shell`] is everything but the screen: the pages, the label window, the
//! price request, the clocks and the way out for a restart. The requests about
//! updates are `ep-update`'s own trait ([`crate::UpdateSetup`]). [`Screen`] is everything about the screen; the
//! app takes it as an option ([`crate::Looking`]), and without one it never
//! looks. Tests implement both with fakes.
//!
//! Neither is ever called with the app's own lock held, so an implementation
//! may wait on the window thread.

use std::fmt;
use std::time::Duration;

use eh_watch::{ClientSize, Image, PixelLine, PixelRect};
use ep_update::AppSettingsView;

/// A system call that failed: its own name (`BitBlt`), which the status line
/// gives, and the system's error, for the log. Neither ever holds text read
/// off the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallFailed {
    pub call: String,
    pub error: String,
}

impl CallFailed {
    pub fn new(call: impl Into<String>, error: impl Into<String>) -> CallFailed {
        CallFailed {
            call: call.into(),
            error: error.into(),
        }
    }
}

impl fmt::Display for CallFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} failed: {}", self.call, self.error)
    }
}

impl std::error::Error for CallFailed {}

/// An answer to a price request, whatever its status.
#[derive(Clone, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
}

impl fmt::Debug for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Answer({}, {} bytes)", self.status, self.body.len())
    }
}

/// Why the request gave no [`Answer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AskError {
    /// GGG answered, and the body is larger than any answer of the feed.
    TooLarge,
    /// No answer came: no connection, no time left, or nothing could be sent.
    /// The text is for the log; it names no address.
    NoAnswer(String),
}

/// Everything but the screen. Called from the app's threads and from the
/// threads its commands run on.
///
/// A call about the label window that failed has no effect afterwards: what was
/// reported as not shown does not come up later.
pub trait Shell: Send + Sync {
    /// Sends the view to both windows. The app calls it one view at a time,
    /// the newest last.
    fn send_view(&self, view: &crate::View);
    /// Sends what the section *Updates* shows to the main window, and to no
    /// other. One at a time, the newest last.
    fn send_app_settings(&self, view: &AppSettingsView);

    /// Puts the label window at `at`, physical pixels of the screen, and shows
    /// it there without activating it. `Ok` only when it is up, there and that
    /// large.
    fn show_labels(&self, at: PixelRect) -> Result<(), CallFailed>;
    /// Moves the label window, shown or not, to `at` and makes it that large.
    /// `Ok` only when it is.
    fn move_labels(&self, at: PixelRect) -> Result<(), CallFailed>;
    /// Hides the label window. `Ok` only when it is gone.
    fn hide_labels(&self) -> Result<(), CallFailed>;

    /// Asks GGG's exchange data for the hour starting at `hour` (unix
    /// seconds): one request, no retry. Blocks; the app calls it on a thread of
    /// its own, only while *Get prices* is on and never twice at once.
    fn ask_for_hour(&self, hour: u64) -> Result<Answer, AskError>;

    /// Quits the app as closing its main window does. After
    /// [`crate::App::shutdown`] the new version has to be started
    /// ([`crate::App::restart_requested`]).
    fn quit_to_restart(&self);

    /// The time now in UTC, as seconds since the Unix epoch.
    fn now_utc(&self) -> u64;
    /// A clock that never goes back, from any fixed start.
    fn steady(&self) -> Duration;
}

/// The game's window, in front.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Client {
    /// The window, as only the [`Screen`] that gave it understands it.
    pub window: isize,
    /// Its client area, in physical pixels of the screen; never empty.
    pub area: PixelRect,
}

impl Client {
    /// The client area's size.
    pub fn size(&self) -> ClientSize {
        ClientSize {
            width: self.area.width().unsigned_abs(),
            height: self.area.height().unsigned_abs(),
        }
    }
}

/// Everything about the screen. The app moves it to its watch thread and
/// calls it there alone.
pub trait Screen: Send {
    /// The game's window if it is the one in front and not minimised, by its
    /// exact title.
    fn game_in_front(&mut self) -> Result<Option<Client>, CallFailed>;
    /// The scale of the display `client` is on, in percent: 100, 125, 150.
    fn scale_percent(&mut self, client: &Client) -> Result<u32, CallFailed>;
    /// A copy of `area`, in the client's own pixels and as large as it, or
    /// `None` when the client is not in front or not where `client` says any
    /// more: nothing failed then, and what was copied is of something else.
    fn copy(&mut self, client: &Client, area: PixelRect) -> Result<Option<Image>, CallFailed>;
    /// Whether Windows' OCR reads English. Asked once, before the first look.
    fn reads_english(&mut self) -> Result<bool, CallFailed>;
    /// The lines the OCR finds in `image`, their boxes in its own pixels.
    fn read_text(&mut self, image: &Image) -> Result<Vec<PixelLine>, CallFailed>;
    /// The mouse pointer, in physical pixels of the screen.
    fn pointer(&mut self) -> Result<(i32, i32), CallFailed>;
    /// The CPU time the calling thread has used, and no other thread's.
    fn cpu_time(&mut self) -> Result<Duration, CallFailed>;
    /// Where the label window really is, in physical pixels of the screen;
    /// `None` while it is not shown. Never waits on the window thread: it is
    /// asked for while no view can go out.
    fn labels_place(&mut self) -> Result<Option<PixelRect>, CallFailed>;
}
