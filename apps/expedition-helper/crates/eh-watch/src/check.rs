//! Is the list open? The mean colours of a few patches in one small copy.
//!
//! The panel's art is the same every time (measured: between the owner's short
//! and long list a few pixels in ten thousand differ, by 1; at the other two
//! sizes the means are the same). Five patches lie in the dark band above the parchment, where the
//! Runeshape Tome has its tabs; they tell the two apart. One lies in the
//! parchment below, and one stands on its right edge: that one matches only
//! where the panel is where [`crate::layout`] expects it.
//!
//! All of them have to match. What stands behind a closed panel is the game's
//! world, which has these colours in these places only by an odd chance; the
//! list's own read is then the second opinion.

use qt_screen::{Image, PanelProbe, ProbeStats, Rect};

use crate::layout::SMALL;

/// A patch and the colour it has while the list is open.
struct Patch {
    /// As [`SMALL`]: pixels of a client 1440 high.
    at: [i32; 4],
    /// Mean blue, green and red.
    bgr: [f64; 3],
    /// The spread of its brightness (standard deviation).
    spread: f64,
}

const PATCHES: [Patch; 7] = [
    patch([390, 82, 430, 100], [54.6, 63.2, 68.2], 9.6),
    patch([450, 82, 480, 100], [59.2, 68.2, 70.3], 12.5),
    patch([500, 82, 540, 100], [58.7, 66.1, 68.5], 9.9),
    patch([560, 82, 600, 100], [52.2, 61.5, 70.4], 10.7),
    patch([620, 82, 660, 100], [46.4, 55.9, 67.6], 16.7),
    patch([560, 134, 700, 150], [99.5, 124.5, 137.8], 11.3),
    patch([752, 136, 768, 160], [106.2, 123.1, 134.6], 16.1),
];
/// How far a mean may stray. In the seven lists it strayed by 1 at most; the
/// Tome's tabs are off by 14 and more in every patch of the band.
const TOLERANCE: f64 = 7.0;
/// How much more a patch may be spread than measured.
const MORE_SPREAD: f64 = 5.0;

const fn patch(at: [i32; 4], bgr: [f64; 3], spread: f64) -> Patch {
    Patch { at, bgr, spread }
}

impl Patch {
    /// The quest tracker's probe, placed in the small area instead of in the
    /// client: both scale with the client's height, so the fractions hold.
    fn probe(&self) -> PanelProbe {
        let [left, top, right, bottom] = SMALL.map(f64::from);
        let across = |x: i32| (f64::from(x) - left) / (right - left);
        let down = |y: i32| (f64::from(y) - top) / (bottom - top);
        let [l, t, r, b] = self.at;
        PanelProbe {
            rect: Rect::new(across(l), down(t), across(r), down(b)),
            bgr: self.bgr,
            tolerance: [TOLERANCE; 3],
            max_luma_std: self.spread + MORE_SPREAD,
        }
    }
}

/// Whether `small`, a copy of the small area, shows the open list.
pub(crate) fn is_open(small: &Image) -> bool {
    PATCHES.iter().all(|patch| {
        let probe = patch.probe();
        probe.matches(&ProbeStats::of_frame(small, probe.rect))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The small area at a client height of 1440 with every patch in its own
    /// colour, but for `patch`, which is `off` in all three.
    fn small(off: f64, patch: usize) -> Image {
        let [left, top, right, bottom] = SMALL;
        let (width, height) = ((right - left) as usize, (bottom - top) as usize);
        let mut bgra = vec![0; width * height * 4];
        for (k, p) in PATCHES.iter().enumerate() {
            let [l, t, r, b] = p.at;
            let off = if k == patch { off } else { 0.0 };
            for y in t - top..b - top {
                for x in l - left..r - left {
                    let at = (y as usize * width + x as usize) * 4;
                    for (c, mean) in p.bgr.iter().enumerate() {
                        bgra[at + c] = (mean + off).round() as u8;
                    }
                }
            }
        }
        Image {
            width: width as u32,
            height: height as u32,
            bgra,
        }
    }

    #[test]
    fn every_patch_has_to_match() {
        assert!(is_open(&small(0.0, 0)));
        for patch in 0..PATCHES.len() {
            for off in [-6.0, 6.0] {
                assert!(is_open(&small(off, patch)), "patch {patch}, {off} off");
            }
            // The least any patch of the band is off in the Tome.
            for off in [-14.0, 14.0] {
                assert!(!is_open(&small(off, patch)), "patch {patch}, {off} off");
            }
        }
    }

    #[test]
    fn a_patch_of_two_colours_with_the_right_mean_does_not_match() {
        let mut copy = small(0.0, 0);
        let width = copy.width as usize;
        for (k, pixel) in copy.bgra.chunks_exact_mut(4).enumerate() {
            let up = (k % width + k / width) & 1 == 0;
            for c in &mut pixel[..3] {
                *c = if up {
                    c.saturating_add(40)
                } else {
                    c.saturating_sub(40)
                };
            }
        }
        assert!(!is_open(&copy));
    }

    #[test]
    fn nothing_to_see_is_not_open() {
        let copy = small(0.0, 0);
        let black = Image {
            bgra: vec![0; copy.bgra.len()],
            ..copy
        };
        assert!(!is_open(&black));
        let none = Image {
            width: 0,
            height: 0,
            bgra: Vec::new(),
        };
        assert!(!is_open(&none));
    }
}
