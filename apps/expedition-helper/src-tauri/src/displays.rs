//! The scale of the display the game is on, by which the labels are sized: the
//! watch asks each time it has labels to put somewhere. Tauri reads the
//! displays on the main thread alone, so they are read there and waited for.

use eh_app::eh_watch::PixelRect;
use eh_app::CallFailed;

use crate::main_thread::MainThread;

/// One display: its place on the screen in physical pixels and its scale (1.0,
/// 1.25, 1.5).
#[derive(Clone, Copy)]
struct Display {
    rect: PixelRect,
    scale: f64,
}

/// The scale at `client`, a place on the screen, in per cent.
pub fn scale_percent(main: &MainThread, client: PixelRect) -> Result<u32, CallFailed> {
    let failed = |e: String| CallFailed::new("available_monitors", e);
    let displays = main.call(move |app| {
        let monitors = app
            .available_monitors()
            .map_err(|e| failed(e.to_string()))?;
        let read = monitors.iter().map(|m| {
            let (at, size) = (m.position(), m.size());
            Display {
                rect: PixelRect::new(
                    at.x,
                    at.y,
                    at.x.saturating_add_unsigned(size.width),
                    at.y.saturating_add_unsigned(size.height),
                ),
                scale: m.scale_factor(),
            }
        });
        Ok(read.collect::<Vec<_>>())
    })?;
    percent_at(&displays, client)
        .ok_or_else(|| failed("the game is on none of the displays".to_string()))
}

/// That of the display that holds the most of `client`, as Windows picks a
/// window's own display; `None` when none holds any of it.
fn percent_at(displays: &[Display], client: PixelRect) -> Option<u32> {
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
        .map(|(_, scale)| (scale * 100.0).round() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_is_that_of_the_display_the_game_is_on() {
        let display = |rect, scale| Display { rect, scale };
        let two = [
            display(PixelRect::new(0, 0, 2560, 1440), 1.0),
            // Left of the first one: its places are negative.
            display(PixelRect::new(-3840, -200, 0, 1960), 1.25),
        ];
        let at = |l, t, r, b| percent_at(&two, PixelRect::new(l, t, r, b));
        assert_eq!(at(0, 0, 2560, 1440), Some(100));
        assert_eq!(at(-3840, -200, 0, 1960), Some(125));
        // Over both: the one with more of it.
        assert_eq!(at(-1000, 100, 900, 1100), Some(125));
        assert_eq!(at(-900, 100, 1000, 1100), Some(100));
        // On none, or without a size.
        assert_eq!(at(2560, 0, 4480, 1080), None);
        assert_eq!(at(100, 100, 100, 100), None);
    }
}
