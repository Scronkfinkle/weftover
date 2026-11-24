//! Rasterizes the drawdown. Shared by the screen and image export.

use crate::draft::*;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// Dark where warp is on top.
    Structure,
    /// Flat thread colors.
    Color,
    /// Thread colors, shaded to show over and under.
    Cloth,
}

pub struct Image {
    pub width: usize,
    pub height: usize,
    /// Tightly packed RGB rows.
    pub rgb: Vec<u8>,
}

/// Draws the given ends and picks. End 1 is at the right and pick 1 at the top.
/// `back` shows the underside without mirroring, so columns still line up
/// with the threading.
pub fn drawdown(
    d: &Draft,
    view: View,
    back: bool,
    ends: Range<usize>,
    picks: Range<usize>,
    cell: usize,
) -> Image {
    let (width, height) = (ends.len() * cell, picks.len() * cell);
    let mut rgb = vec![0; width * height * 3];
    for (row, pick) in picks.enumerate() {
        let raised = d.raised(pick);
        for (col, end) in ends.clone().rev().enumerate() {
            let warp = (d.warp[end].set & raised != 0) != back;
            let base = surface(d, view, warp, end, pick);

            for y in 0..cell {
                for x in 0..cell {
                    let c = if view == View::Cloth && cell >= 4 {
                        // Round the thread off across its width.
                        let across = if warp { x } else { y };
                        let t = (across as f32 + 0.5) / cell as f32 * 2.0 - 1.0;
                        shade(base, 1.0 - 0.45 * t * t)
                    } else {
                        base
                    };
                    let i = ((row * cell + y) * width + col * cell + x) * 3;
                    rgb[i..i + 3].copy_from_slice(&[c.0, c.1, c.2]);
                }
            }
        }
    }
    Image { width, height, rgb }
}

/// What the weaver sees where an end and a pick cross.
fn surface(d: &Draft, view: View, warp: bool, end: usize, pick: usize) -> Rgb {
    match (view, warp) {
        (View::Structure, true) => Rgb(38, 38, 42),
        (View::Structure, false) => Rgb(250, 249, 246),
        (_, true) => d.color(d.warp[end].color),
        (_, false) => d.color(d.weft[pick].color),
    }
}

/// The whole cloth scaled to `width` by `height`. Each pixel averages a few
/// samples, so the cost does not depend on the size of the draft.
pub fn thumbnail(d: &Draft, view: View, back: bool, width: usize, height: usize) -> Image {
    let mut rgb = Vec::with_capacity(width * height * 3);
    let samples = |i: usize, size: usize, len: usize| -> Vec<usize> {
        let (a, b) = (i * len / size, ((i + 1) * len / size).min(len));
        let b = b.max(a + 1);
        (a..b).step_by((b - a).div_ceil(4)).collect()
    };
    let columns: Vec<_> = (0..width)
        .map(|x| samples(width - 1 - x, width, d.warp.len()))
        .collect();
    for y in 0..height {
        let picks: Vec<_> = samples(y, height, d.weft.len())
            .into_iter()
            .map(|p| (p, d.raised(p)))
            .collect();
        for ends in &columns {
            let mut sum = [0u32; 3];
            for &(pick, raised) in &picks {
                for &end in ends {
                    let warp = (d.warp[end].set & raised != 0) != back;
                    let c = surface(d, view, warp, end, pick);
                    for (s, v) in sum.iter_mut().zip([c.0, c.1, c.2]) {
                        *s += v as u32;
                    }
                }
            }
            let n = (picks.len() * ends.len()) as u32;
            rgb.extend(sum.map(|s| (s / n) as u8));
        }
    }
    Image { width, height, rgb }
}

fn shade(c: Rgb, k: f32) -> Rgb {
    let f = |v: u8| (v as f32 * k) as u8;
    Rgb(f(c.0), f(c.1), f(c.2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumbnail_matches_drawdown_at_full_size_and_survives_any_scale() {
        let d = Draft::sample();
        let full = drawdown(&d, View::Color, false, 0..56, 0..56, 1);
        assert_eq!(thumbnail(&d, View::Color, false, 56, 56).rgb, full.rgb);
        for (w, h) in [(1, 1), (100, 30), (7, 200)] {
            assert_eq!(thumbnail(&d, View::Color, true, w, h).rgb.len(), w * h * 3);
        }
    }

    #[test]
    fn end_one_is_rightmost_and_back_inverts() {
        let mut d = Draft::new(2, 1, 2, 1);
        d.warp[0].set = 1;
        d.warp[1].set = 2;
        d.tieup[0] = 1;
        d.weft[0].set = 1;
        let front = drawdown(&d, View::Structure, false, 0..2, 0..1, 1);
        assert_eq!((front.width, front.height), (2, 1));
        assert_eq!(front.rgb[3], 38);
        assert_eq!(front.rgb[0], 250);
        let back = drawdown(&d, View::Structure, true, 0..2, 0..1, 1);
        assert_eq!(back.rgb[0], 38);
    }
}
