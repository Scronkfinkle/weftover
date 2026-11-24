//! Yarn as rounded threads with a path through the cloth, on the loom and
//! after washing.
//!
//! The washed shape is a picture, not a forecast. Where a thread changes face
//! another thread stands between its neighbors and holds them apart; where it
//! floats, nothing does and they draw together. Letting every crossing settle
//! between those pulls gives waffle its cells, lace its holes and deflected
//! double weave its curves.

use crate::draft::{Draft, Rgb};

use crate::drape::{V3, cross, sub, unit};
use std::ops::Range;

pub const MAX_SIDE: usize = 96;
const SIDES: usize = 7;
const PARTS: usize = 3;
const PASSES: usize = 260;
/// Spacing where threads are held apart, and where they are free to close up.
const APART: f32 = 1.06;
const CLOSE: f32 = 0.52;
const BLOOM: f32 = 1.14;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Yarn {
    /// Thickness compared with the spacing on the loom.
    pub warp: f32,
    pub weft: f32,
}

/// Interleaved for the graphics card: the place and normal on the loom, the
/// same after washing, color, shade, and where on the yarn it is.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub loom: V3,
    pub loom_normal: V3,
    pub washed: V3,
    pub washed_normal: V3,
    pub color: V3,
    pub shade: f32,
    pub twist: f32,
}

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    /// Width and height on the loom, in threads.
    pub size: [f32; 2],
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

/// Where each crossing settles after washing, centered on zero.
fn settle(c: &Cloth) -> Vec<[f32; 2]> {
    let (w, h) = (c.ends, c.picks);
    let mut at: Vec<[f32; 2]> = (0..w * h)
        .map(|k| {
            [
                (k % w) as f32 - (w - 1) as f32 / 2.0,
                (k / w) as f32 - (h - 1) as f32 / 2.0,
            ]
        })
        .collect();
    let rest = |held: bool| if held { APART } else { CLOSE };
    for _ in 0..PASSES {
        let mut pull = vec![[0.0f32; 2]; at.len()];
        let mut link = |a: usize, b: usize, axis: usize, length: f32| {
            // Along the thread: keep the distance. Across it: stay smooth.
            let along = at[b][axis] - at[a][axis] - length;
            let across = at[b][1 - axis] - at[a][1 - axis];
            for (k, sign) in [(a, 1.0), (b, -1.0)] {
                pull[k][axis] += sign * 0.22 * along;
                pull[k][1 - axis] += sign * 0.05 * across;
            }
        };
        for p in 0..h {
            for e in 0..w {
                let k = c.at(e, p);
                if e + 1 < w {
                    link(k, k + 1, 0, rest(c.up(e, p) != c.up(e + 1, p)));
                }
                if p + 1 < h {
                    link(k, k + w, 1, rest(c.up(e, p) != c.up(e, p + 1)));
                }
            }
        }
        for (a, d) in at.iter_mut().zip(pull) {
            a[0] += d[0];
            a[1] += d[1];
        }
    }
    let n = at.len() as f32;
    let mean = at
        .iter()
        .fold([0.0, 0.0], |m, a| [m[0] + a[0] / n, m[1] + a[1] / n]);
    at.iter_mut().for_each(|a| {
        a[0] -= mean[0];
        a[1] -= mean[1];
    });
    at
}

/// The cloth as tubes. End 1 is at the right and pick 1 at the top. At most
/// [`MAX_SIDE`] threads each way are used.
pub fn mesh(d: &Draft, ends: Range<usize>, picks: Range<usize>, yarn: Yarn) -> Mesh {
    let ends = ends.start..ends.end.min(ends.start + MAX_SIDE).min(d.warp.len());
    let picks = picks.start..picks.end.min(picks.start + MAX_SIDE).min(d.weft.len());
    let (w, h) = (ends.len(), picks.len());
    let mut up = Vec::with_capacity(w * h);
    for p in picks.clone() {
        let raised = d.raised(p);
        up.extend(ends.clone().rev().map(|e| d.warp[e].set & raised != 0));
    }
    let c = Cloth {
        ends: w,
        picks: h,
        up,
    };
    let warp_floats: Vec<_> = (0..w).map(|e| floats(h, |p| c.up(e, p))).collect();
    let weft_floats: Vec<_> = (0..h).map(|p| floats(w, |e| c.up(e, p))).collect();
    let washed = settle(&c);
    let relief = relief(&c, &warp_floats, &weft_floats);

    // Two threads on top of each other are each half a thread off center.
    let lift = [yarn.weft * 0.5, yarn.warp * 0.5];
    let arch =
        |(n, at): (usize, f32)| 0.11 * (n.min(9) as f32 - 1.0) * (at * std::f32::consts::PI).sin();
    let mut mesh = Mesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        size: [w as f32, h as f32],
    };
    for e in 0..w {
        let path: Vec<_> = (0..h)
            .map(|p| {
                let k = c.at(e, p);
                let side = if c.up(e, p) { 1.0 } else { -1.0 };
                let x = e as f32 - (w - 1) as f32 / 2.0;
                let y = p as f32 - (h - 1) as f32 / 2.0;
                let z = side * lift[0];
                let bow = side * arch(warp_floats[e][p]);
                (
                    [x, -y, z],
                    [washed[k][0], -washed[k][1], z + bow + relief[k]],
                )
            })
            .collect();
        let rgb = d.color(d.warp[ends.end - 1 - e].color);
        tube(&mut mesh, &path, yarn.warp * 0.5, rgb, [0.0, 1.0, 0.0]);
    }
    for p in 0..h {
        let path: Vec<_> = (0..w)
            .map(|e| {
                let k = c.at(e, p);
                let side = if c.up(e, p) { -1.0 } else { 1.0 };
                let x = e as f32 - (w - 1) as f32 / 2.0;
                let y = p as f32 - (h - 1) as f32 / 2.0;
                let z = side * lift[1];
                let bow = side * arch(weft_floats[p][e]);
                (
                    [x, -y, z],
                    [washed[k][0], -washed[k][1], z + bow + relief[k]],
                )
            })
            .collect();
        let rgb = d.color(d.weft[picks.start + p].color);
        tube(&mut mesh, &path, yarn.weft * 0.5, rgb, [-1.0, 0.0, 0.0]);
    }
    mesh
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

/// A smooth curve through the points, with loose ends past the first and last.
fn curve(points: &[V3], outward: V3) -> Vec<V3> {
    let (first, last) = (points[0], points[points.len() - 1]);
    let mut all = Vec::with_capacity(points.len() + 4);
    for k in [1.6, 0.8] {
        let mut v = first;
        (0..3).for_each(|c| v[c] += outward[c] * k);
        all.push([v[0], v[1], v[2] * (1.0 - k / 2.4)]);
    }
    all.extend_from_slice(points);
    for k in [0.8, 1.6] {
        let mut v = last;
        (0..3).for_each(|c| v[c] -= outward[c] * k);
        all.push([v[0], v[1], v[2] * (1.0 - k / 2.4)]);
    }
    let mut out = Vec::with_capacity((all.len() - 1) * PARTS + 1);
    for i in 0..all.len() - 1 {
        let get = |k: isize| all[(i as isize + k).clamp(0, all.len() as isize - 1) as usize];
        let (a, b, c, d) = (get(-1), get(0), get(1), get(2));
        for part in 0..PARTS {
            let t = part as f32 / PARTS as f32;
            let mut v = [0.0; 3];
            for k in 0..3 {
                let m0 = (c[k] - a[k]) * 0.5;
                let m1 = (d[k] - b[k]) * 0.5;
                let (t2, t3) = (t * t, t * t * t);
                v[k] = (2.0 * t3 - 3.0 * t2 + 1.0) * b[k]
                    + (t3 - 2.0 * t2 + t) * m0
                    + (3.0 * t2 - 2.0 * t3) * c[k]
                    + (t3 - t2) * m1;
            }
            out.push(v);
        }
    }
    out.push(all[all.len() - 1]);
    out
}

fn tube(mesh: &mut Mesh, path: &[(V3, V3)], radius: f32, rgb: Rgb, outward: V3) {
    let linear = |v: u8| (v as f32 / 255.0).powf(2.2);
    let color = [linear(rgb.0), linear(rgb.1), linear(rgb.2)];
    let loom = curve(&path.iter().map(|p| p.0).collect::<Vec<_>>(), outward);
    let washed = curve(&path.iter().map(|p| p.1).collect::<Vec<_>>(), outward);
    let frame = |line: &[V3], i: usize| {
        let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
        let side = unit(cross(unit(sub(b, a)), [0.0, 0.0, 1.0]));
        (side, unit(cross(side, unit(sub(b, a)))))
    };
    let start = mesh.vertices.len() as u32;
    let rings = loom.len();
    for i in 0..rings {
        // Yarn plumps up in the wash.
        let frames = [
            (&loom, frame(&loom, i), radius),
            (&washed, frame(&washed, i), radius * BLOOM),
        ];
        for s in 0..=SIDES {
            let angle = s as f32 / SIDES as f32 * std::f32::consts::TAU;
            let (sin, cos) = angle.sin_cos();
            let [(p0, n0), (p1, n1)] = frames.map(|(line, (side, up), radius)| {
                let mut n = [0.0; 3];
                let mut p = line[i];
                for c in 0..3 {
                    n[c] = side[c] * cos + up[c] * sin;
                    p[c] += n[c] * radius;
                }
                (p, n)
            });
            // The middle of the cloth sees little light.
            let height = (p0[2].abs() / (2.2 * radius)).min(1.0);
            mesh.vertices.push(Vertex {
                loom: p0,
                loom_normal: n0,
                washed: p1,
                washed_normal: n1,
                color,
                shade: 0.45 + 0.55 * height,
                twist: i as f32 / PARTS as f32 + angle / std::f32::consts::TAU,
            });
        }
    }
    let row = SIDES as u32 + 1;
    for i in 0..rings as u32 - 1 {
        for s in 0..SIDES as u32 {
            let k = start + i * row + s;
            mesh.indices
                .extend([k, k + 1, k + row, k + 1, k + row + 1, k + row]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structures;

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
        let at = settle(&cloth(id, n));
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
    fn every_weave_makes_a_finite_mesh() {
        for s in structures::all() {
            let m = mesh(
                &s.draft(24, 20),
                0..24,
                0..20,
                Yarn {
                    warp: 0.8,
                    weft: 0.8,
                },
            );
            assert!(!m.indices.is_empty());
            assert!(m.indices.iter().all(|i| (*i as usize) < m.vertices.len()));
            for v in &m.vertices {
                let all = [v.loom, v.washed, v.loom_normal, v.washed_normal];
                assert!(all.iter().flatten().all(|x| x.is_finite()), "{}", s.id);
            }
        }
    }

    #[test]
    fn sizes_are_limited() {
        let d = structures::find("plain").unwrap().draft(500, 300);
        let m = mesh(
            &d,
            450..500,
            0..300,
            Yarn {
                warp: 0.8,
                weft: 0.8,
            },
        );
        assert_eq!(m.size, [50.0, MAX_SIDE as f32]);
    }
}
