//! Yarn as rounded threads with a path through the cloth, on the loom and
//! after washing.
//!
//! The washed shape is a picture, not a forecast. Where a thread changes face
//! another thread stands between its neighbors and holds them apart; where it
//! floats, nothing does and they draw together. Letting every crossing settle
//! between those pulls gives waffle its cells, lace its holes and deflected
//! double weave its curves.

use crate::draft::Draft;
use std::ops::Range;

/// More crossings than this are too many to draw as yarn.
pub const MAX_CROSSINGS: usize = 400_000;
const PASSES: usize = 260;
/// Spacing where threads are held apart, and where they are free to close up.
const APART: f32 = 1.06;
const CLOSE: f32 = 0.52;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Yarn {
    /// Thickness compared with the spacing on the loom.
    pub warp: f32,
    pub weft: f32,
}

/// Threads ready to draw. Thickness is left to whoever draws them, so changing
/// it costs nothing. The first end is at the left, the last one of the draft.
pub struct Threads {
    pub ends: usize,
    pub picks: usize,
    /// 255 where warp is on top, row by row.
    pub up: Vec<u8>,
    /// Each end, then each pick.
    pub colors: Vec<[u8; 4]>,
    /// Each crossing after washing: across, up, and how far the warp and the
    /// weft bow out of the cloth there.
    pub washed: Vec<[f32; 4]>,
}

/// Which thread is on top at each crossing.
struct Cloth {
    ends: usize,
    picks: usize,
    up: Vec<bool>,
}

impl Cloth {
    fn at(&self, e: usize, p: usize) -> usize {
        p * self.ends + e
    }

    fn up(&self, e: usize, p: usize) -> bool {
        self.up[self.at(e, p)]
    }
}

/// Lengths of the float each crossing is part of, and how far along it is
/// (0 to 1), following one thread.
fn floats(len: usize, up: impl Fn(usize) -> bool) -> Vec<(usize, f32)> {
    let mut out = Vec::with_capacity(len);
    let mut i = 0;
    while i < len {
        let n = (i..len).take_while(|k| up(*k) == up(i)).count();
        out.extend((0..n).map(|k| (n, (k as f32 + 0.5) / n as f32)));
        i += n;
    }
    out
}

/// Works out where each crossing settles after washing, a little at a time.
pub struct Settling {
    cloth: Cloth,
    colors: Vec<[u8; 4]>,
    at: Vec<[f32; 2]>,
    pull: Vec<[f32; 2]>,
    left: usize,
}

fn rest(held: bool) -> f32 {
    if held { APART } else { CLOSE }
}

/// Places for `n` threads, each `gap` from the one before, around zero.
fn spaced(n: usize, gap: impl Fn(usize) -> f32) -> Vec<f32> {
    let mut out = vec![0.0; n];
    for i in 1..n {
        out[i] = out[i - 1] + gap(i - 1);
    }
    let mean = out.iter().sum::<f32>() / n.max(1) as f32;
    out.iter_mut().for_each(|v| *v -= mean);
    out
}

impl Settling {
    pub fn new(d: &Draft, ends: Range<usize>, picks: Range<usize>) -> Self {
        let ends = ends.start..ends.end.min(d.warp.len());
        let picks = picks.start..picks.end.min(d.weft.len());
        let mut up = Vec::with_capacity(ends.len() * picks.len());
        for p in picks.clone() {
            let raised = d.raised(p);
            up.extend(ends.clone().rev().map(|e| d.warp[e].set & raised != 0));
        }
        let warp = d.warp[ends.clone()].iter().rev();
        let colors = warp
            .chain(&d.weft[picks.clone()])
            .map(|t| {
                let c = d.color(t.color);
                [c.0, c.1, c.2, 255]
            })
            .collect();
        let cloth = Cloth {
            ends: ends.len(),
            picks: picks.len(),
            up,
        };
        Self::of(cloth, colors)
    }

    fn of(c: Cloth, colors: Vec<[u8; 4]>) -> Self {
        let (w, h) = (c.ends, c.picks);
        // The pulls act only between neighbors, so a change in overall size
        // would take forever to cross a large cloth. On average, though, each
        // gap must end up at the average of its rests, so start there.
        let x = spaced(w, |e| {
            (0..h)
                .map(|p| rest(c.up(e, p) != c.up(e + 1, p)))
                .sum::<f32>()
                / h as f32
        });
        let y = spaced(h, |p| {
            (0..w)
                .map(|e| rest(c.up(e, p) != c.up(e, p + 1)))
                .sum::<f32>()
                / w as f32
        });
        let at: Vec<_> = (0..w * h).map(|k| [x[k % w], y[k / w]]).collect();
        Self {
            pull: vec![[0.0; 2]; at.len()],
            at,
            cloth: c,
            colors,
            left: PASSES,
        }
    }

    pub fn done(&self) -> bool {
        self.left == 0
    }

    /// One step closer.
    pub fn step(&mut self) {
        let Some(left) = self.left.checked_sub(1) else {
            return;
        };
        self.left = left;
        let (c, at, pull) = (&self.cloth, &mut self.at, &mut self.pull);
        let (w, h) = (c.ends, c.picks);
        pull.fill([0.0; 2]);
        let mut link = |a: usize, b: usize, axis: usize, length: f32| {
            // Along the thread: keep the distance. Across it: stay smooth.
            let along = 0.22 * (at[b][axis] - at[a][axis] - length);
            let across = 0.05 * (at[b][1 - axis] - at[a][1 - axis]);
            pull[a][axis] += along;
            pull[a][1 - axis] += across;
            pull[b][axis] -= along;
            pull[b][1 - axis] -= across;
        };
        for p in 0..h {
            for e in 0..w {
                let k = c.at(e, p);
                if e + 1 < w {
                    link(k, k + 1, 0, rest(c.up[k] != c.up[k + 1]));
                }
                if p + 1 < h {
                    link(k, k + w, 1, rest(c.up[k] != c.up[k + w]));
                }
            }
        }
        for (a, d) in at.iter_mut().zip(pull) {
            a[0] += d[0];
            a[1] += d[1];
        }
    }

    /// The threads as settled so far.
    pub fn threads(&self) -> Threads {
        let c = &self.cloth;
        let (w, h) = (c.ends, c.picks);
        let warp_floats: Vec<_> = (0..w).map(|e| floats(h, |p| c.up(e, p))).collect();
        let weft_floats: Vec<_> = (0..h).map(|p| floats(w, |e| c.up(e, p))).collect();
        let relief = relief(c, &warp_floats, &weft_floats);
        let arch = |(n, at): (usize, f32)| {
            0.11 * (n.min(9) as f32 - 1.0) * (at * std::f32::consts::PI).sin()
        };
        let washed = (0..w * h)
            .map(|k| {
                let (e, p) = (k % w, k / w);
                let side = if c.up[k] { 1.0 } else { -1.0 };
                let [x, y] = self.at[k];
                [
                    x,
                    -y,
                    side * arch(warp_floats[e][p]) + relief[k],
                    -side * arch(weft_floats[p][e]) + relief[k],
                ]
            })
            .collect();
        Threads {
            ends: w,
            picks: h,
            up: c.up.iter().map(|u| if *u { 255 } else { 0 }).collect(),
            colors: self.colors.clone(),
            washed,
        }
    }
}

/// How far the whole cloth bulges: toward whichever face has longer floats.
fn relief(c: &Cloth, warp: &[Vec<(usize, f32)>], weft: &[Vec<(usize, f32)>]) -> Vec<f32> {
    let mut z: Vec<f32> = (0..c.up.len())
        .map(|k| {
            let (e, p) = (k % c.ends, k / c.ends);
            let (a, b) = (warp[e][p].0.min(9) as f32, weft[p][e].0.min(9) as f32);
            let toward = if c.up(e, p) { a - b } else { b - a };
            0.5 * toward
        })
        .collect();
    for _ in 0..3 {
        let old = z.clone();
        for (k, v) in z.iter_mut().enumerate() {
            let (e, p) = (k % c.ends, k / c.ends);
            let mut sum = 2.0 * old[k];
            let mut n = 2.0;
            for (on, o) in [
                (e > 0, k.wrapping_sub(1)),
                (e + 1 < c.ends, k + 1),
                (p > 0, k.wrapping_sub(c.ends)),
                (p + 1 < c.picks, k + c.ends),
            ] {
                if on {
                    sum += old[o];
                    n += 1.0;
                }
            }
            *v = sum / n;
        }
    }
    z
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structures;

    fn settle(c: Cloth) -> Vec<[f32; 2]> {
        let mut s = Settling::of(c, Vec::new());
        while !s.done() {
            s.step();
        }
        s.at
    }

    fn cloth(id: &str, n: usize) -> Cloth {
        let d = structures::find(id).unwrap().draft(n, n);
        let up = (0..n * n).map(|k| d.warp_up(k % n, k / n)).collect();
        Cloth {
            ends: n,
            picks: n,
            up,
        }
    }

    /// Mean and spread of the gaps between neighbors across the cloth.
    fn gaps(id: &str) -> (f32, f32) {
        let n = 40;
        let at = settle(cloth(id, n));
        let g: Vec<f32> = (8..32)
            .flat_map(|p| (8..31).map(move |e| (p, e)))
            .map(|(p, e)| at[p * n + e + 1][0] - at[p * n + e][0])
            .collect();
        let mean = g.iter().sum::<f32>() / g.len() as f32;
        let var = g.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / g.len() as f32;
        (mean, var.sqrt())
    }

    #[test]
    fn plain_weave_stays_even_and_floats_draw_in() {
        let (plain, even) = gaps("plain");
        assert!(even < 0.01 && plain > 0.95, "{plain} {even}");
        for s in structures::all() {
            if s.family == structures::Family::DeflectedDouble {
                let (mean, spread) = gaps(s.id);
                assert!(spread > 0.05 && mean < plain, "{} {mean} {spread}", s.id);
            }
        }
    }

    #[test]
    fn every_weave_makes_finite_threads() {
        for s in structures::all() {
            let mut t = Settling::new(&s.draft(24, 20), 0..24, 0..20);
            while !t.done() {
                t.step();
            }
            let t = t.threads();
            assert_eq!((t.ends, t.picks, t.colors.len()), (24, 20, 44));
            assert_eq!((t.up.len(), t.washed.len()), (480, 480));
            assert!(t.washed.iter().flatten().all(|x| x.is_finite()), "{}", s.id);
        }
    }

    #[test]
    fn threads_run_from_the_last_end_to_the_first() {
        let mut d = structures::find("plain").unwrap().draft(500, 300);
        d.palette[0] = crate::draft::Rgb(1, 2, 3);
        d.warp.iter_mut().for_each(|t| t.color = 1);
        d.warp[459].color = 0;
        let t = Settling::new(&d, 450..460, 290..999).threads();
        assert_eq!((t.ends, t.picks), (10, 10));
        assert_eq!(t.colors[0], [1, 2, 3, 255]);
        assert_eq!(t.up[0] == 255, d.warp_up(459, 290));
    }

    #[test]
    fn a_large_cloth_draws_in_all_over() {
        let n = 300;
        let at = settle(cloth("waffle-8", n));
        let width = |a: usize, b: usize| {
            (0..n)
                .map(|p| at[p * n + b][0] - at[p * n + a][0])
                .sum::<f32>()
                / (n * (b - a)) as f32
        };
        // The middle as much as the sides.
        assert!((width(140, 156) - width(12, 28)).abs() < 0.02);
        assert!(width(140, 156) < 0.95);
    }
}
