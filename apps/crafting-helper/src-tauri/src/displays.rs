//! The displays and their scales, for the reveal labels: `ch-app` sizes each
//! label by the scale of the display the game is on, and asks for it on its
//! watch thread, which must not wait on the main thread.
//!
//! Tauri reads the displays on the main thread alone, so they are read there
//! and kept: at setup, then again each time the overlay is placed and each
//! time the scale is asked for, posted and never waited on. An answer is
//! therefore of the read before it. `ch-app` asks at each look at the game's
//! window while there are labels to show (`ch_app::WINDOW_EVERY`), so labels
//! sized by a scale that has just changed are sized again at the next one.

use std::sync::{Arc, Mutex};

use ch_app::ClientRect;
use tauri::AppHandle;

/// One display: its place on the screen in physical pixels and its scale
/// (1.0, 1.25, 1.5).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Display {
    rect: ClientRect,
    scale: f64,
}

/// The displays as the main thread last read them, or why it could not.
pub struct Displays(Arc<Mutex<Result<Vec<Display>, String>>>);

impl Displays {
    /// Reads them now, on the main thread (at setup).
    pub fn new(app: &AppHandle) -> Displays {
        Displays(Arc::new(Mutex::new(read(app))))
    }

    /// Has the main thread read them again, without waiting for it.
    pub fn refresh(&self, app: &AppHandle) {
        let kept = Arc::clone(&self.0);
        let app2 = app.clone();
        let posted = app.run_on_main_thread(move || keep(&kept, read(&app2)));
        if let Err(e) = posted {
            keep(&self.0, Err(e.to_string()));
        }
    }

    /// The scale of the display the game's client area is on, as last read.
    pub fn scale_at(&self, client: ClientRect) -> Result<f64, String> {
        match &*self.0.lock().unwrap_or_else(|p| p.into_inner()) {
            Ok(displays) => scale_at(displays, client)
                .ok_or_else(|| "the game is on no display that was read".to_string()),
            Err(e) => Err(format!("the displays could not be read: {e}")),
        }
    }
}

fn keep(kept: &Mutex<Result<Vec<Display>, String>>, read: Result<Vec<Display>, String>) {
    *kept.lock().unwrap_or_else(|p| p.into_inner()) = read;
}

fn read(app: &AppHandle) -> Result<Vec<Display>, String> {
    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    let side = |from: i32, by: u32| from.saturating_add(i32::try_from(by).unwrap_or(i32::MAX));
    Ok(monitors
        .iter()
        .map(|m| {
            let (at, size) = (m.position(), m.size());
            Display {
                rect: ClientRect {
                    left: at.x,
                    top: at.y,
                    right: side(at.x, size.width),
                    bottom: side(at.y, size.height),
                },
                scale: m.scale_factor(),
            }
        })
        .collect())
}

/// The scale of the display that holds the most of `client`, as Windows
/// picks a window's own display; `None` when none holds any of it.
fn scale_at(displays: &[Display], client: ClientRect) -> Option<f64> {
    let shared = |d: &Display| {
        let side = |a: i32, b: i32| (i64::from(b) - i64::from(a)).max(0);
        side(client.left.max(d.rect.left), client.right.min(d.rect.right))
            * side(client.top.max(d.rect.top), client.bottom.min(d.rect.bottom))
    };
    displays
        .iter()
        .map(|d| (shared(d), d.scale))
        .filter(|(area, _)| *area > 0)
        .max_by_key(|(area, _)| *area)
        .map(|(_, scale)| scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> ClientRect {
        ClientRect {
            left,
            top,
            right,
            bottom,
        }
    }

    fn two() -> Vec<Display> {
        vec![
            Display {
                rect: rect(0, 0, 2560, 1440),
                scale: 1.0,
            },
            // Left of the first one: its places are negative.
            Display {
                rect: rect(-3840, -200, 0, 1960),
                scale: 1.5,
            },
        ]
    }

    #[test]
    fn the_scale_is_that_of_the_display_the_game_is_on() {
        assert_eq!(scale_at(&two(), rect(0, 0, 2560, 1440)), Some(1.0));
        assert_eq!(scale_at(&two(), rect(-3840, -200, 0, 1960)), Some(1.5));
        // Over both: the one with more of it.
        assert_eq!(scale_at(&two(), rect(-1000, 100, 900, 1100)), Some(1.5));
        assert_eq!(scale_at(&two(), rect(-900, 100, 1000, 1100)), Some(1.0));
    }

    #[test]
    fn a_client_on_no_display_has_no_scale() {
        assert_eq!(scale_at(&two(), rect(2560, 0, 4480, 1080)), None);
        assert_eq!(scale_at(&two(), rect(100, 100, 100, 100)), None);
        assert_eq!(scale_at(&[], rect(0, 0, 2560, 1440)), None);
        // And says why, as a failed read of the displays does.
        let of = |read| Displays(Arc::new(Mutex::new(read))).scale_at(rect(0, 0, 9, 9));
        assert_eq!(
            of(Ok(Vec::new())),
            Err("the game is on no display that was read".to_string())
        );
        assert_eq!(
            of(Err("closed".to_string())),
            Err("the displays could not be read: closed".to_string())
        );
        assert_eq!(of(Ok(two())), Ok(1.0));
    }
}
