//! Yarn as rounded threads with a path through the cloth, on the loom and
//! after washing.
//!
//! The washed shape is a picture, not a forecast. Where a thread changes face
//! another thread stands between its neighbors and holds them apart; where it
//! floats, nothing does and they draw together. Letting every crossing settle
//! between those pulls gives waffle its cells, lace its holes and deflected
//! double weave its curves.
//!
//! Threads that only float past each other are not tied together there, so
//! each keeps its own place. That is what lets one layer of a deflected double
//! weave close over the patch of another.

use crate::draft::Draft;
use crate::drape::V3;
use std::collections::BTreeMap;
use std::ops::Range;

/// More crossings than this are too many to draw as yarn.
pub const MAX_CROSSINGS: usize = 400_000;
const PASSES: usize = 260;
/// Spacing where threads are held apart, and where they are free to close up.
const APART: f32 = 1.06;
const CLOSE: f32 = 0.52;
/// How strongly threads floating past each other still follow each other.
const FOLLOW: f32 = 0.004;
/// How strongly threads pull.
const PULL: f32 = 0.22;
/// How far apart, front to back, threads floating past each other come.
const LAYER: f32 = 2.0;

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
    /// The warp at each crossing after washing: across, up, and out of the
    /// cloth. Then the same for the weft. The last number is unused.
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

/// Crossings where threads of different layers float past each other.
///
/// A thread that goes over or under another by itself is tied to it, and
/// threads tied together, even through others, are one layer. Ties are followed
/// only nearby, so a border or a join elsewhere does not merge the layers.
fn free(c: &Cloth) -> Vec<bool> {
    const TILE: usize = 8;
    const AROUND: usize = 12;
    let (w, h) = (c.ends, c.picks);
    let warp: Vec<_> = (0..w).map(|e| floats(h, |p| c.up(e, p))).collect();
    let weft: Vec<_> = (0..h).map(|p| floats(w, |e| c.up(e, p))).collect();
    // A float cut off by the edge only looks short.
    let tied = |e: usize, p: usize| {
        warp[e][p].0 == 1 && p > 0 && p + 1 < h || weft[p][e].0 == 1 && e > 0 && e + 1 < w
    };
    let mut free = vec![false; w * h];
    let mut layer: Vec<usize> = Vec::new();
    for tile in 0..w.div_ceil(TILE) * h.div_ceil(TILE) {
        let wide = w.div_ceil(TILE);
        let reach = |t: usize, len: usize| {
            (t * TILE).saturating_sub(AROUND)..((t + 1) * TILE + AROUND).min(len)
        };
        let (ends, picks) = (reach(tile % wide, w), reach(tile / wide, h));
        // Each thread points at another of its layer, or at itself.
        layer.clear();
        layer.extend(0..ends.len() + picks.len());
        fn find(layer: &mut [usize], mut i: usize) -> usize {
            while layer[i] != i {
                layer[i] = layer[layer[i]];
                i = layer[i];
            }
            i
        }
        let pick = |p: usize| ends.len() + p - picks.start;
        for p in picks.clone() {
            for e in ends.clone().filter(|e| tied(*e, p)) {
                let a = find(&mut layer, e - ends.start);
                let b = find(&mut layer, pick(p));
                layer[a] = b;
            }
        }
        for i in 0..layer.len() {
            layer[i] = find(&mut layer, i);
        }
        // Layers are groups of threads, nearly all in plain weave with their own.
        // Satin and twill can look like several layers, but with loose ones.
        let mut own = vec![(0, 0); layer.len()];
        for p in picks.clone() {
            let l = layer[pick(p)];
            for e in ends.clone().filter(|e| layer[*e - ends.start] == l) {
                own[l].0 += usize::from(tied(e, p));
                own[l].1 += 1;
            }
        }
        let cloth = |i: usize| {
            let (tied, all) = own[layer[i]];
            all >= 4 && tied * 4 >= all * 3
        };
        // Layers trade faces. If none does, they lock each other in place.
        let mut faces = [0, 0];
        for p in picks.clone() {
            for e in ends.clone() {
                if layer[e - ends.start] != layer[pick(p)] {
                    faces[usize::from(c.up(e, p))] += 1;
                }
            }
        }
        if faces[0].min(faces[1]) * 5 < faces[0].max(faces[1]) {
            continue;
        }
        let grouped = |i: usize, len: usize, first: usize, t: usize| {
            [t.wrapping_sub(1), t + 1].map(|o| {
                let same = (first..first + len).contains(&o)
                    && layer[if o > t { i + 1 } else { i - 1 }] == layer[i];
                same.then_some(o)
            })
        };
        let cells = |t: usize, len: usize| t * TILE..((t + 1) * TILE).min(len);
        for p in cells(tile / wide, h) {
            for e in cells(tile % wide, w) {
                let (a, b) = (e - ends.start, pick(p));
                let up = c.up(e, p);
                let beside = grouped(a, ends.len(), ends.start, e);
                let along = grouped(b, picks.len(), picks.start, p);
                free[c.at(e, p)] = layer[a] != layer[b]
                    && cloth(a)
                    && cloth(b)
                    && beside.into_iter().flatten().any(|f| {
                        along
                            .into_iter()
                            .flatten()
                            .any(|q| c.up(f, p) == up && c.up(e, q) == up && c.up(f, q) == up)
                    });
            }
        }
    }
    free
}

/// Springs along a line: between two points, how long, and how strong.
#[derive(Default)]
struct Springs(BTreeMap<(usize, usize), (f32, f32)>);

impl Springs {
    fn add(&mut self, a: usize, b: usize, length: f32, strength: f32) {
        let s = self.0.entry((a, b)).or_default();
        s.0 += strength * length;
        s.1 += strength;
    }

    /// Where `n` points come to rest, by conjugate gradients.
    fn rest(&self, n: usize) -> Vec<f32> {
        let apply = |x: &[f64]| {
            let mut out = vec![0.0; n];
            for ((a, b), (_, k)) in &self.0 {
                let d = f64::from(*k) * (x[*b] - x[*a]);
                out[*a] -= d;
                out[*b] += d;
            }
            out
        };
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        let mut x: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let mut r = apply(&x);
        r.iter_mut().for_each(|v| *v = -*v);
        for ((a, b), (pull, _)) in &self.0 {
            r[*a] -= f64::from(*pull);
            r[*b] += f64::from(*pull);
        }
        let mut d = r.clone();
        let mut left = dot(&r, &r);
        let enough = left * 1e-14;
        for _ in 0..4 * n {
            if left <= enough.max(1e-12) {
                break;
            }
            let q = apply(&d);
            let step = left / dot(&d, &q);
            for i in 0..n {
                x[i] += step * d[i];
                r[i] -= step * q[i];
            }
            let now = dot(&r, &r);
            for i in 0..n {
                d[i] = r[i] + now / left * d[i];
            }
            left = now;
        }
        let mean = x.iter().sum::<f64>() / n.max(1) as f64;
        x.iter().map(|v| (v - mean) as f32).collect()
    }
}

/// Works out where each crossing settles after washing, a little at a time.
pub struct Settling {
    cloth: Cloth,
    colors: Vec<[u8; 4]>,
    free: Vec<bool>,
    /// Steps in the passage each step of the warp, then the weft, is part of.
    steps: [Vec<u16>; 2],
    /// The warp at each crossing, then the weft. Down is positive. They are
    /// the same place wherever a crossing is not free.
    at: Vec<V3>,
    pull: Vec<V3>,
    left: usize,
}

fn rest(held: bool) -> f32 {
    if held { APART } else { CLOSE }
}

/// Length and strength of each step of a thread that passes `steps` long free
/// of those it floats past. It draws its ends together until they touch. Longer
/// ones have more give.
fn passing(steps: usize) -> (f32, f32) {
    let n = steps as f32;
    (APART / n, PULL * (7.0 / n).powi(2).min(1.0))
}

/// How many steps each step of a thread is part of, between crossings where it
/// is tied.
fn passages(len: usize, free: impl Fn(usize) -> bool) -> Vec<u16> {
    let mut out = vec![1; len.saturating_sub(1)];
    let mut start = 0;
    for i in 1..len {
        if !free(i) || i + 1 == len {
            out[start..i].fill((i - start).min(usize::from(u16::MAX)) as u16);
            start = i;
        }
    }
    out
}

/// Where one set of threads would lie if every one of them stayed straight.
fn straight(
    n: usize,
    across: usize,
    up: impl Fn(usize, usize) -> bool,
    free: impl Fn(usize, usize) -> bool,
) -> Vec<f32> {
    let mut springs = Springs::default();
    for t in 0..across {
        let mut last = None;
        for i in 0..n {
            if free(i, t) {
                continue;
            }
            if let Some(from) = last {
                let steps = i - from;
                if steps == 1 {
                    springs.add(from, i, rest(up(from, t) != up(i, t)), PULL);
                } else {
                    let (length, strength) = passing(steps);
                    springs.add(from, i, length * steps as f32, strength / steps as f32);
                    for k in from + 1..i {
                        springs.add(from, k, 0.0, FOLLOW / 16.0);
                        springs.add(k, i, 0.0, FOLLOW / 16.0);
                    }
                }
            }
            last = Some(i);
        }
    }
    springs.rest(n)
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
        let free = free(&c);
        // The pulls act only between neighbors, so a change in overall size
        // would take forever to cross a large cloth. Start from the best that
        // straight threads can do, which leaves only local changes.
        let x = straight(w, h, |e, p| c.up(e, p), |e, p| free[c.at(e, p)]);
        let y = straight(h, w, |p, e| c.up(e, p), |p, e| free[c.at(e, p)]);
        let mut steps = [vec![1; w * h], vec![1; w * h]];
        for e in 0..w {
            for (p, n) in passages(h, |p| free[c.at(e, p)]).into_iter().enumerate() {
                steps[0][c.at(e, p)] = n;
            }
        }
        for p in 0..h {
            for (e, n) in passages(w, |e| free[c.at(e, p)]).into_iter().enumerate() {
                steps[1][c.at(e, p)] = n;
            }
        }
        let at: Vec<V3> = (0..2 * w * h)
            .map(|k| {
                let k = k % (w * h);
                [x[k % w], y[k / w], 0.0]
            })
            .collect();
        Self {
            pull: vec![[0.0; 3]; at.len()],
            at,
            cloth: c,
            colors,
            free,
            steps,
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
        let (c, at, pull, free) = (&self.cloth, &mut self.at, &mut self.pull, &self.free);
        let (w, h) = (c.ends, c.picks);
        let (n, steps) = (w * h, &self.steps);
        pull.fill([0.0; 3]);
        let mut link = |a: usize, b: usize, axis: usize, (length, pull_by): (f32, f32)| {
            // Along the thread: keep the distance. Across it: stay smooth.
            let along = pull_by * (at[b][axis] - at[a][axis] - length);
            let across = 0.05 * (at[b][1 - axis] - at[a][1 - axis]);
            let out = 0.12 * (at[b][2] - at[a][2]);
            pull[a][axis] += along;
            pull[a][1 - axis] += across;
            pull[a][2] += out;
            pull[b][axis] -= along;
            pull[b][1 - axis] -= across;
            pull[b][2] -= out;
        };
        for p in 0..h {
            for e in 0..w {
                let k = c.at(e, p);
                if e + 1 < w {
                    let spring = match steps[1][k] {
                        1 => (rest(c.up[k] != c.up[k + 1]), PULL),
                        n => passing(n.into()),
                    };
                    link(n + k, n + k + 1, 0, spring);
                }
                if p + 1 < h {
                    let spring = match steps[0][k] {
                        1 => (rest(c.up[k] != c.up[k + w]), PULL),
                        n => passing(n.into()),
                    };
                    link(k, k + w, 1, spring);
                }
            }
        }
        for k in 0..n {
            let (mut a, mut b) = (pull[k], pull[n + k]);
            if free[k] {
                for axis in 0..2 {
                    let d = FOLLOW * (at[n + k][axis] - at[k][axis]);
                    a[axis] += d;
                    b[axis] -= d;
                }
                let side = if c.up[k] { LAYER } else { -LAYER };
                let d = 0.12 * (at[n + k][2] + side - at[k][2]);
                a[2] += d;
                b[2] -= d;
            } else {
                for axis in 0..3 {
                    a[axis] += b[axis];
                }
                b = a;
            }
            for axis in 0..3 {
                at[k][axis] += a[axis];
                at[n + k][axis] += b[axis];
            }
        }
    }

    /// The threads as settled so far.
    pub fn threads(&self) -> Threads {
        let c = &self.cloth;
        let (w, h) = (c.ends, c.picks);
        // Floats between layers are placed already, and would count twice.
        let settled = |run: Vec<(usize, f32)>, free: &dyn Fn(usize) -> bool| {
            let mut run = run;
            let mut i = 0;
            while i < run.len() {
                let n = run[i].0;
                if (i..i + n).any(free) {
                    run[i..i + n].iter_mut().for_each(|r| r.0 = 1);
                }
                i += n;
            }
            run
        };
        let warp_floats: Vec<_> = (0..w)
            .map(|e| settled(floats(h, |p| c.up(e, p)), &|p| self.free[c.at(e, p)]))
            .collect();
        let weft_floats: Vec<_> = (0..h)
            .map(|p| settled(floats(w, |e| c.up(e, p)), &|e| self.free[c.at(e, p)]))
            .collect();
        let relief = relief(c, &warp_floats, &weft_floats);
        let arch = |(n, at): (usize, f32)| {
            0.11 * (n.min(9) as f32 - 1.0) * (at * std::f32::consts::PI).sin()
        };
        let washed = (0..2 * w * h)
            .map(|i| {
                let k = i % (w * h);
                let (e, p) = (k % w, k / w);
                let side = if c.up[k] { 1.0 } else { -1.0 };
                let bow = match i < w * h {
                    true => side * arch(warp_floats[e][p]),
                    false => -side * arch(weft_floats[p][e]),
                };
                let [x, y, z] = self.at[i];
                [x, -y, z + bow + relief[k], 0.0]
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

    fn settle(c: Cloth) -> Vec<V3> {
        let mut s = Settling::of(c, Vec::new());
        while !s.done() {
            s.step();
        }
        s.at.truncate(s.cloth.up.len());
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
            assert_eq!((t.up.len(), t.washed.len()), (480, 960));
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

    #[test]
    fn only_layered_weaves_come_apart() {
        for (id, layered) in [
            ("ddw-4", true),
            ("ddw-8", true),
            ("ddw-8-two-wide", true),
            ("ddw-16-twill", true),
            ("plain", false),
            ("basket-3", false),
            ("rosepath", false),
            ("satin-8", false),
            ("waffle-8", false),
            ("waffle-16", false),
            ("canvas-4", false),
        ] {
            let n = free(&cloth(id, 60)).iter().filter(|f| **f).count();
            assert_eq!(n > 1200, layered, "{id} {n}");
            assert!(layered || n == 0, "{id} {n}");
        }
    }

    /// Three layers as in a woolen throw: a ground of sixes closes over a
    /// hidden patch of red on one face and of white on the other.
    fn three_layers(n: usize) -> Cloth {
        let layer = |i: usize| match i % 22 {
            0..6 => (0, i % 22), // red
            12..16 => (2, i % 22 - 12),
            k => (1, k % 2),
        };
        let up = (0..n * n)
            .map(|k| {
                let ((a, i), (b, j)) = (layer(k % n), layer(k / n));
                match (a, b) {
                    (a, b) if a == b => (i + j) % 2 == 0,
                    (0, 1) | (1, 2) | (2, 0) => true,
                    _ => false,
                }
            })
            .collect();
        Cloth {
            ends: n,
            picks: n,
            up,
        }
    }

    #[test]
    fn the_ground_closes_over_hidden_patches() {
        let n = 154;
        let at = settle(three_layers(n));
        // Along a row through the ground, the last end before a patch and the
        // first after it, for red and white patches in the middle.
        let row = (66 + 8) * n;
        for (a, b) in [(65, 72), (77, 82)] {
            let gap = at[row + b][0] - at[row + a][0];
            assert!((0.4..1.8).contains(&gap), "{a} {b} {gap}");
        }
        // The patch keeps its size, so it ends up behind the ground.
        let patch = 69 * n;
        assert!(at[patch + 71][0] - at[patch + 66][0] > 3.0);
        // Hidden: red and ground lie at different depths there.
        assert!((at[patch + 69][2] - at[row + 74][2]).abs() > 0.5);
    }
}
