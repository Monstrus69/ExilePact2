//! The screen watch's real backend: `ch_app::ScreenBackend` over the quest
//! tracker's Windows capture (`qt-capture`, by path and unchanged) and
//! `ch-watch`'s reader.
//!
//! - The game's window: the window in front when it is the game's
//!   ([`crate::game_window`]), and its client area in physical screen
//!   pixels from `qt-capture` (none while minimized).
//! - Whether Windows' OCR reads English, from `qt-capture`.
//! - The item tooltips in the game's client area: `ch-watch`'s reader over
//!   `qt-capture`'s calls (a GDI copy of the client, the overlay's own rect
//!   and visibility from the handle the backend is built with, and the
//!   OCR). Copies, crops and lines stay in memory, inside the read.
//! - The game's reveal window (the Well of Souls), when `ch-app` asks for it,
//!   which is at a guided craft's reveal step alone: `ch-watch`'s look over
//!   the same calls, one copy for it and, when it is not there, the tooltips.
//!
//! **The reveal labels' own window** is in the copies too, over the game, and
//! a second backend built with its handle says where it is and whether it is
//! shown. `ch-app` tells each look where the labels stand, but it posts their
//! window's moves to the main thread, which may not have made one yet. So
//! while that window is shown anywhere else its whole place is ignored as
//! well, and an option whose text reaches it is unread for that look: the
//! text may go on underneath. `ch-app` is told which options those are, so
//! that its log does not blame the OCR. A tooltip under it is covered, as one
//! under the overlay is.
//!
//! `ch-app` moves the backend to its watch thread and calls it there alone,
//! never with the app's lock held: `qt-capture` reads both windows' rects with
//! Win32 calls, so a read never waits on Tauri's main thread. A failed
//! call's error names the call and the system's error, never OCR text or a
//! pixel.

use ch_app::ScreenSetup;

/// The screen backend for the app, built with the handles of the overlay's
/// window and the reveal labels' (each an `HWND` as an integer, read at setup
/// on the main thread) so a read can tell what of the copy is the app's own.
/// `None` off Windows: the overlay then never shows and nothing is read.
#[cfg(windows)]
pub fn setup(overlay: Option<isize>, labels: Option<isize>) -> Option<ScreenSetup> {
    Some(ScreenSetup::new(Box::new(win::GameScreen::new(overlay, labels))))
}

#[cfg(not(windows))]
pub fn setup(_overlay: Option<isize>, _labels: Option<isize>) -> Option<ScreenSetup> {
    None
}

#[cfg(windows)]
mod win {
    use ch_app::ch_watch::{Reader, RevealRead, RevealWindow};
    use ch_app::{
        ClientRect, GameWindow, OcrReadiness, ReadCounts, RevealAsk, RevealLook, RevealOptions,
        RevealPanel, RevealRect, ScreenBackend, TooltipRead, WatchFailure,
    };
    use qt_capture::WindowsBackend;
    use qt_screen::{BackendError, OverlayState, PixelRect, ScreenBackend as _, WindowHandle};

    use crate::game_window::game_in_front;

    /// `qt-capture`'s backend and the reader that runs over it.
    pub struct GameScreen {
        capture: WindowsBackend,
        /// The same over the reveal labels' window, asked for that window's
        /// place and visibility alone.
        labels: WindowsBackend,
        reader: Reader,
    }

    impl GameScreen {
        pub fn new(overlay: Option<isize>, labels: Option<isize>) -> Self {
            GameScreen {
                capture: WindowsBackend::new(overlay),
                labels: WindowsBackend::new(labels),
                reader: Reader::new(),
            }
        }

        /// The reveal labels' window in the client at `area`, while shown.
        fn labels_in(&mut self, area: PixelRect) -> Result<Option<PixelRect>, WatchFailure> {
            match self.labels.overlay() {
                Ok(window) => Ok(shown_in(window, area)),
                Err(e) => {
                    let mut f = failure("the reveal labels' window", e);
                    f.call = f.call.replace("(overlay)", "(reveal labels)");
                    Err(f)
                }
            }
        }
    }

    fn pixels(r: &RevealRect) -> PixelRect {
        PixelRect::new(r.left, r.top, r.right, r.bottom)
    }

    fn reveal_rect(r: &PixelRect) -> RevealRect {
        RevealRect::new(r.left, r.top, r.right, r.bottom)
    }

    /// `window`, a place on the screen, in the pixels of the client at `area`;
    /// `None` when it is not shown or lies outside that client.
    fn shown_in(window: Option<OverlayState>, area: PixelRect) -> Option<PixelRect> {
        let rect = window.filter(|w| w.visible)?.rect;
        rect.intersects(&area).then(|| {
            PixelRect::new(
                rect.left - area.left,
                rect.top - area.top,
                rect.right - area.left,
                rect.bottom - area.top,
            )
        })
    }

    /// The labels' window when it is shown where `badges`, the labels' places
    /// as `ch-app` knows them, do not account for it. That it is no larger than
    /// the box around them is an assumption: `ch-app` asks for that place and
    /// size, and what Windows made of it was not measured. A larger one would
    /// be astray at every look while the labels are shown, and the options it
    /// reaches unread, which [`RevealOptions::under_labels`] then says.
    fn astray(labels: Option<PixelRect>, badges: &[PixelRect]) -> Option<PixelRect> {
        let around = badges.iter().copied().reduce(|a, b| {
            PixelRect::new(
                a.left.min(b.left),
                a.top.min(b.top),
                a.right.max(b.right),
                a.bottom.max(b.bottom),
            )
        });
        labels.filter(|l| {
            !around.is_some_and(|a| {
                a.left <= l.left && a.top <= l.top && a.right >= l.right && a.bottom >= l.bottom
            })
        })
    }

    /// `read`, unless a tooltip of it lies under the labels' window: their
    /// pixels are not the tooltip's, and a line they hide would read as a lost
    /// modifier.
    fn clear_of(read: TooltipRead, labels: Option<PixelRect>) -> TooltipRead {
        match (&read, labels) {
            (TooltipRead::Boxes(boxes), Some(labels))
                if boxes.iter().any(|b| b.rect.intersects(&labels)) =>
            {
                TooltipRead::Covered
            }
            _ => read,
        }
    }

    /// The reader's answer in `ch-app`'s terms, with the labels' window at
    /// `labels` and, where `ch-app` does not know of it, `astray`.
    fn answer(read: RevealRead, labels: Option<PixelRect>, astray: Option<PixelRect>) -> RevealLook {
        match read {
            RevealRead::NoWindow { gave_up, tooltips } => {
                RevealLook::NoWindow(clear_of(tooltips, labels), Some(gave_up))
            }
            // Never the answer today: every look asks for the tooltips. Not
            // `NoTooltip`, which would say that none is there; this one says
            // that nothing was read.
            RevealRead::NotThere { gave_up } => {
                RevealLook::NoWindow(TooltipRead::Covered, Some(gave_up))
            }
            RevealRead::Black => RevealLook::NoWindow(TooltipRead::Black, None),
            RevealRead::There => RevealLook::There,
            RevealRead::Covered => RevealLook::Covered,
            RevealRead::Options(window) => RevealLook::Options(options(window, astray)),
        }
    }

    /// The window's options. One with a line that reaches `astray`, whose
    /// pixels the reader ignored, has no lines: the reader ends such a line at
    /// its edge and leaves it to who asked to know that it does, and a line cut
    /// short may be another modifier's whole text. It is one of the
    /// `under_labels`, as is one without a line whose row `astray` lies in: all
    /// of its text may be underneath.
    fn options(window: RevealWindow, astray: Option<PixelRect>) -> RevealOptions {
        let mut set = window.set;
        let mut under_labels = Vec::new();
        if let Some(a) = astray {
            // A line cut by it touches its edge.
            let near = PixelRect::new(a.left - 1, a.top, a.right + 1, a.bottom);
            for (k, option) in set.options.iter_mut().enumerate() {
                let under = if option.lines.is_empty() {
                    option.rect.intersects(&a)
                } else {
                    option.lines.iter().any(|l| l.bbox.intersects(&near))
                };
                if under {
                    option.lines.clear();
                    under_labels.push(k);
                }
            }
        }
        RevealOptions {
            set,
            rows: window
                .rows
                .iter()
                .map(|row| row.as_ref().map(reveal_rect))
                .collect(),
            panel: Some(RevealPanel {
                rect: reveal_rect(&window.panel),
                keep_clear: window.keep_clear.iter().map(reveal_rect).collect(),
            }),
            under_labels,
        }
    }

    /// A `qt-capture` error as the watch logs it, `error: watch: <call>
    /// failed: <error>`: its own `<call> failed: <error>` split there, else
    /// `during` and the whole message.
    fn failure(during: &str, e: BackendError) -> WatchFailure {
        match e.message.split_once(" failed: ") {
            Some((call, error)) => WatchFailure {
                call: call.to_string(),
                error: error.to_string(),
            },
            None => WatchFailure {
                call: during.to_string(),
                error: e.message,
            },
        }
    }

    impl ScreenBackend for GameScreen {
        fn game_window(&mut self) -> Result<GameWindow, WatchFailure> {
            let Some(handle) = game_in_front() else {
                return Ok(GameWindow::NotInFront);
            };
            let client = self
                .capture
                .client_rect(WindowHandle(handle))
                .map_err(|e| failure("the game's client area", e))?;
            Ok(match client {
                None => GameWindow::Minimized,
                Some(r) => GameWindow::InFront {
                    handle,
                    client: ClientRect {
                        left: r.left,
                        top: r.top,
                        right: r.right,
                        bottom: r.bottom,
                    },
                },
            })
        }

        fn ocr_readiness(&mut self) -> Result<OcrReadiness, WatchFailure> {
            match self.capture.ocr_readiness() {
                Ok(qt_screen::OcrReadiness::Ready { language }) => Ok(OcrReadiness::Ready { language }),
                Ok(qt_screen::OcrReadiness::NoEnglish) => Ok(OcrReadiness::NoEnglish),
                Err(e) => Err(failure("the OCR", e)),
            }
        }

        fn read_tooltips(
            &mut self,
            handle: isize,
            client: ClientRect,
        ) -> Result<TooltipRead, WatchFailure> {
            let area = PixelRect::new(client.left, client.top, client.right, client.bottom);
            let labels = self.labels_in(area)?;
            self.reader
                .read(&mut self.capture, WindowHandle(handle), area)
                .map(|read| clear_of(read, labels))
                .map_err(|e| failure("the tooltip read", e))
        }

        fn read_reveal(
            &mut self,
            handle: isize,
            client: ClientRect,
            ask: &RevealAsk,
        ) -> Result<RevealLook, WatchFailure> {
            let area = PixelRect::new(client.left, client.top, client.right, client.bottom);
            let labels = self.labels_in(area)?;
            let mut ours: Vec<PixelRect> = ask.badges.iter().map(pixels).collect();
            let astray = astray(labels, &ours);
            ours.extend(astray);
            self.reader
                .look(&mut self.capture, WindowHandle(handle), area, &ours, ask.text, true)
                .map(|read| answer(read, labels, astray))
                .map_err(|e| failure("the reveal window's read", e))
        }

        fn take_counts(&mut self) -> ReadCounts {
            self.reader.take_counts()
        }
    }

    #[cfg(test)]
    mod tests {
        use ch_app::{OptionBox, OptionSet, TooltipBox};
        use qt_screen::PixelLine;

        use super::*;

        const CLIENT: PixelRect = PixelRect::new(100, 50, 2660, 1490);

        fn window(rect: PixelRect, visible: bool) -> Option<OverlayState> {
            Some(OverlayState { rect, visible })
        }

        /// Two options in rows at the left of the client, the text of each on
        /// one line.
        fn read() -> RevealWindow {
            let row = |k: i32| PixelRect::new(900, 400 + 80 * k, 1660, 470 + 80 * k);
            let option = |k: i32| OptionBox {
                rect: row(k),
                lines: vec![PixelLine::new(
                    "+1 to Level",
                    PixelRect::new(1100, 425 + 80 * k, 1460, 445 + 80 * k),
                )],
            };
            RevealWindow {
                set: OptionSet {
                    options: vec![option(0), option(1)],
                    complete: true,
                },
                rows: vec![Some(row(0)), None],
                panel: PixelRect::new(890, 390, 1670, 560),
                keep_clear: vec![PixelRect::new(1100, 100, 1400, 160)],
            }
        }

        /// How many lines each option has, and which are under the labels.
        fn lines(look: RevealLook) -> (Vec<usize>, Vec<usize>) {
            match look {
                RevealLook::Options(o) => {
                    let lines = o.set.options.iter().map(|o| o.lines.len()).collect();
                    (lines, o.under_labels)
                }
                other => panic!("not the options: {other:?}"),
            }
        }

        #[test]
        fn the_labels_window_counts_only_while_shown_over_the_client() {
            let rect = PixelRect::new(1700, 450, 1798, 610);
            assert_eq!(
                shown_in(window(rect, true), CLIENT),
                Some(PixelRect::new(1600, 400, 1698, 560))
            );
            assert_eq!(shown_in(window(rect, false), CLIENT), None);
            assert_eq!(shown_in(None, CLIENT), None);
            let beside = PixelRect::new(-500, 450, -402, 610);
            assert_eq!(shown_in(window(beside, true), CLIENT), None);
        }

        #[test]
        fn the_labels_window_is_astray_where_the_badges_are_not() {
            let badges = [
                PixelRect::new(1550, 410, 1642, 438),
                PixelRect::new(1550, 480, 1642, 544),
            ];
            let around = PixelRect::new(1550, 410, 1642, 544);
            assert_eq!(astray(Some(around), &badges), None);
            // Not shown: nothing of the app's is in the copy.
            assert_eq!(astray(None, &badges), None);
            assert_eq!(astray(None, &[]), None);
            // Still where the last set's labels were, or shown with none.
            let before = PixelRect::new(1550, 330, 1642, 464);
            assert_eq!(astray(Some(before), &badges), Some(before));
            assert_eq!(astray(Some(around), &[]), Some(around));
        }

        #[test]
        fn the_options_come_with_their_rows_and_the_panel() {
            let RevealLook::Options(got) = answer(RevealRead::Options(read()), None, None) else {
                panic!("not the options");
            };
            assert_eq!(got.set, read().set);
            assert_eq!(got.rows, [Some(RevealRect::new(900, 400, 1660, 470)), None]);
            let panel = got.panel.expect("a panel");
            assert_eq!(panel.rect, RevealRect::new(890, 390, 1670, 560));
            assert_eq!(panel.keep_clear, [RevealRect::new(1100, 100, 1400, 160)]);
        }

        #[test]
        fn an_option_that_reaches_the_astray_window_is_unread() {
            let look = |astray| lines(answer(RevealRead::Options(read()), astray, astray));
            let none = vec![];
            assert_eq!(look(None), (vec![1, 1], none.clone()));
            // The first option's text ends at its left edge, where the reader
            // cuts it; the second's is clear of it.
            let over_the_first = PixelRect::new(1460, 400, 1552, 470);
            assert_eq!(look(Some(over_the_first)), (vec![0, 1], vec![0]));
            // On its other side.
            let before_it = PixelRect::new(1000, 400, 1100, 470);
            assert_eq!(look(Some(before_it)), (vec![0, 1], vec![0]));
            // Beside both texts.
            let beside = PixelRect::new(1550, 400, 1642, 560);
            assert_eq!(look(Some(beside)), (vec![1, 1], none.clone()));

            // An option the reader found no line of: all of its text may be
            // under the window that lies in its row, and is not where none does.
            let lost = |astray| {
                let mut window = read();
                window.set.options[1].lines.clear();
                lines(answer(RevealRead::Options(window), astray, astray))
            };
            assert_eq!(lost(Some(beside)), (vec![1, 0], vec![1]));
            assert_eq!(lost(Some(over_the_first)), (vec![0, 0], vec![0]));
            assert_eq!(lost(None), (vec![1, 0], none));
        }

        #[test]
        fn a_look_without_the_window_says_how_far_it_got() {
            let tooltips = TooltipRead::NoTooltip;
            let no_window = |tooltips| RevealRead::NoWindow {
                gave_up: "no top edge",
                tooltips,
            };
            assert_eq!(
                answer(no_window(tooltips.clone()), None, None),
                RevealLook::NoWindow(tooltips, Some("no top edge"))
            );
            assert_eq!(
                answer(RevealRead::Black, None, None),
                RevealLook::NoWindow(TooltipRead::Black, None)
            );
            assert_eq!(answer(RevealRead::There, None, None), RevealLook::There);
            assert_eq!(answer(RevealRead::Covered, None, None), RevealLook::Covered);
        }

        #[test]
        fn a_tooltip_under_the_labels_is_covered() {
            let tooltip = TooltipBox {
                rect: PixelRect::new(1000, 300, 1500, 900),
                ..TooltipBox::from_text(&["Vaal Mitts"], &["+5 to Strength"], None)
            };
            let boxes = TooltipRead::Boxes(vec![tooltip]);
            assert_eq!(clear_of(boxes.clone(), None), boxes);
            let beside = Some(PixelRect::new(1500, 300, 1598, 400));
            assert_eq!(clear_of(boxes.clone(), beside), boxes);
            let over = Some(PixelRect::new(1450, 300, 1548, 400));
            assert_eq!(clear_of(boxes, over), TooltipRead::Covered);
            assert_eq!(clear_of(TooltipRead::Black, over), TooltipRead::Black);
            assert_eq!(clear_of(TooltipRead::NoTooltip, over), TooltipRead::NoTooltip);
        }

        #[test]
        fn without_a_labels_window_none_is_in_the_copy() {
            let mut screen = GameScreen::new(None, None);
            assert_eq!(screen.labels_in(CLIENT), Ok(None));
        }
    }
}
