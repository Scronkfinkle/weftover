//! A hanging or draped sheet: particles joined by threads that do not stretch.

#![allow(clippy::needless_range_loop)] // Coordinates read best by index.

pub type V3 = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Flat,
    Hang,
    Drape,
}

/// Particles along the longer side.
const GRID: usize = 41;
const STEP: f32 = 1.0 / 120.0;
const PASSES: usize = 14;
const BALL: f32 = 0.5;
const BALL_Y: f32 = -0.1;
const FLOOR: f32 = -0.75;

pub struct Sheet {
    pub nx: usize,
    pub ny: usize,
    pub points: Vec<V3>,
    old: Vec<V3>,
    pinned: Vec<bool>,
    /// Two particles, their distance, and how firmly to hold it.
    links: Vec<(u32, u32, f32, f32)>,
    pose: Pose,
    time: f32,
    spare: f32,
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn length(a: V3) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

pub fn unit(a: V3) -> V3 {
    let l = length(a).max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}

impl Sheet {
    /// `size` is the width and height of the flat sheet.
    pub fn new(size: [f32; 2], pose: Pose) -> Self {
        let long = size[0].max(size[1]).max(1e-3);
        let count = |s: f32| ((s / long * (GRID - 1) as f32).round() as usize + 1).clamp(5, GRID);
        let (nx, ny) = (count(size[0]), count(size[1]));
        let mut points = Vec::with_capacity(nx * ny);
        for j in 0..ny {
            for i in 0..nx {
                let x = (i as f32 / (nx - 1) as f32 - 0.5) * size[0];
                let y = (0.5 - j as f32 / (ny - 1) as f32) * size[1];
                points.push(match pose {
                    Pose::Flat => [x, y, 0.0],
                    // Gathered a little, so it hangs in folds.
                    Pose::Hang => {
                        let fold = (i as f32 / (nx - 1) as f32 * std::f32::consts::TAU * 3.0).sin();
                        [x * 0.88, y, 0.033 * size[0] * fold]
                    }
                    // A tilt and a ripple break the symmetry, as a hand would.
                    Pose::Drape => [x, 0.55 + 0.03 * (3.0 * x + 2.0 * y).sin(), -y],
                });
            }
        }
        let rest = [size[0] / (nx - 1) as f32, size[1] / (ny - 1) as f32];
        let mut links = Vec::new();
        for j in 0..ny as i32 {
            for i in 0..nx as i32 {
                for (di, dj, hold) in [
                    (1, 0, 1.0),
                    (0, 1, 1.0),
                    (1, 1, 0.25),
                    (1, -1, 0.25),
                    (2, 0, 0.06),
                    (0, 2, 0.06),
                ] {
                    let (a, b) = (i + di, j + dj);
                    if a < nx as i32 && (0..ny as i32).contains(&b) {
                        let at = |i: i32, j: i32| (j as usize * nx + i as usize) as u32;
                        let d = (di as f32 * rest[0]).hypot(dj as f32 * rest[1]);
                        links.push((at(i, j), at(a, b), d, hold));
                    }
                }
            }
        }
        let pinned = (0..points.len())
            .map(|k| pose == Pose::Hang && k < nx)
            .collect();
        Self {
            nx,
            ny,
            old: points.clone(),
            points,
            pinned,
            links,
            pose,
            time: 0.0,
            spare: 0.0,
        }
    }

    /// Lets real time pass. Long gaps are cut short rather than caught up.
    pub fn advance(&mut self, seconds: f32, breeze: f32) {
        if self.pose == Pose::Flat {
            return;
        }
        self.spare = (self.spare + seconds.max(0.0)).min(0.05);
        while self.spare >= STEP {
            self.spare -= STEP;
            self.step(breeze);
        }
    }

    fn step(&mut self, breeze: f32) {
        self.time += STEP;
        let t = self.time;
        let damping = if self.pose == Pose::Hang { 0.992 } else { 0.97 };
        for k in 0..self.points.len() {
            if self.pinned[k] {
                continue;
            }
            let p = self.points[k];
            let mut push = [0.0, -4.0, 0.0];
            if self.pose == Pose::Hang {
                let gust = (1.1 * t + 2.2 * p[0] + 1.3 * p[1]).sin()
                    + 0.6 * (1.9 * t - 1.7 * p[0] + 2.4 * p[1]).sin();
                push[2] += breeze * 1.6 * gust;
                push[0] += breeze * 0.25 * (0.7 * t).sin();
            }
            for c in 0..3 {
                let v = (p[c] - self.old[k][c]) * damping;
                self.points[k][c] = p[c] + v + push[c] * STEP * STEP;
            }
            self.old[k] = p;
        }
        for _ in 0..PASSES {
            for &(a, b, rest, hold) in &self.links {
                let (a, b) = (a as usize, b as usize);
                let (wa, wb) = (!self.pinned[a] as u8 as f32, !self.pinned[b] as u8 as f32);
                if wa + wb == 0.0 {
                    continue;
                }
                let d = sub(self.points[b], self.points[a]);
                let l = length(d).max(1e-6);
                let k = hold * (l - rest) / l / (wa + wb);
                for c in 0..3 {
                    self.points[a][c] += wa * k * d[c];
                    self.points[b][c] -= wb * k * d[c];
                }
            }
            if self.pose == Pose::Drape {
                self.collide();
            }
        }
    }

    fn collide(&mut self) {
        for (p, old) in self.points.iter_mut().zip(&mut self.old) {
            let from = sub(*p, [0.0, BALL_Y, 0.0]);
            let l = length(from);
            if l < BALL {
                let n = unit(from);
                for c in 0..3 {
                    p[c] += n[c] * (BALL - l);
                    // Friction, or it would slide off.
                    old[c] += (p[c] - old[c]) * 0.5;
                }
            }
            if p[1] < FLOOR {
                p[1] = FLOOR;
                for c in 0..3 {
                    old[c] += (p[c] - old[c]) * 0.5;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloth_moves_without_stretching_or_flying_off() {
        for pose in [Pose::Hang, Pose::Drape] {
            for size in [[2.0, 1.2], [0.6, 2.0]] {
                let mut s = Sheet::new(size, pose);
                let start = s.points.clone();
                for _ in 0..600 {
                    s.advance(1.0 / 60.0, 1.0);
                }
                assert_ne!(start, s.points);
                assert!(s.points.iter().flatten().all(|v| v.abs() < 2.5));
                for &(a, b, rest, hold) in &s.links {
                    if hold == 1.0 {
                        let l = length(sub(s.points[a as usize], s.points[b as usize]));
                        assert!(l < rest * 1.25, "{pose:?} stretched {}", l / rest);
                    }
                }
                if pose == Pose::Hang {
                    assert_eq!(start[..s.nx], s.points[..s.nx]);
                } else {
                    assert!(s.points.iter().all(|p| p[1] >= FLOOR - 1e-3));
                }
            }
        }
    }

    #[test]
    fn a_long_pause_does_not_blow_up() {
        let mut s = Sheet::new([2.0, 2.0], Pose::Hang);
        s.advance(1e6, 1.0);
        assert!(s.points.iter().flatten().all(|v| v.is_finite()));
    }
}
