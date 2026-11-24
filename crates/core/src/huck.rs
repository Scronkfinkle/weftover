//! Huck lace from a block design.
//!
//! The design is a grid of half-units, each lace or plain. Half-units take
//! ground shafts 1 and 2 in turn, and every different column needs a pattern
//! shaft of its own. A pick inside a half-unit is plain weave with the shafts
//! of its lace blocks reversed, which makes floats exactly one unit long.

use crate::draft::*;
use crate::ops;
use std::collections::HashMap;

pub const MAX_SIDE: usize = 48;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Design {
    cols: usize,
    rows: usize,
    /// Threads in a half-unit: 3, 5 or 7.
    pub unit: usize,
    lace: Vec<bool>,
}

fn even(n: usize) -> usize {
    n.clamp(2, MAX_SIDE).next_multiple_of(2)
}

impl Design {
    /// An all-plain design. Sides are made even so that it repeats.
    pub fn new(cols: usize, rows: usize, unit: usize) -> Self {
        let (cols, rows) = (even(cols), even(rows));
        Self {
            cols,
            rows,
            unit,
            lace: vec![false; cols * rows],
        }
    }

    pub fn fill(mut self, f: impl Fn(usize, usize) -> bool) -> Self {
        for row in 0..self.rows {
            for col in 0..self.cols {
                self.lace[row * self.cols + col] = f(col, row);
            }
        }
        self
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn get(&self, col: usize, row: usize) -> bool {
        self.lace[row * self.cols + col]
    }

    /// Sets a cell. With `mirror`, also its reflections, which keep their
    /// place in the order of half-units and so need no more shafts.
    pub fn set(&mut self, col: usize, row: usize, on: bool, mirror: bool) {
        let (c, r) = (self.cols, self.rows);
        let spots = match mirror {
            true => vec![
                (col, row),
                ((c - col) % c, row),
                (col, (r - row) % r),
                ((c - col) % c, (r - row) % r),
            ],
            false => vec![(col, row)],
        };
        for (x, y) in spots {
            self.lace[y * c + x] = on;
        }
    }

    /// Keeps what fits.
    pub fn resize(&mut self, cols: usize, rows: usize) {
        let old = self.clone();
        *self = Self::new(cols, rows, old.unit)
            .fill(|c, r| c < old.cols && r < old.rows && old.get(c, r));
    }

    /// The pattern shaft (from 0) of each column, and how many there are.
    fn blocks(&self) -> (Vec<usize>, usize) {
        let mut seen: HashMap<(usize, Vec<bool>), usize> = HashMap::new();
        let of = (0..self.cols)
            .map(|c| {
                let column = (0..self.rows).map(|r| self.get(c, r)).collect();
                let next = seen.len();
                *seen.entry((c % 2, column)).or_insert(next)
            })
            .collect();
        (of, seen.len())
    }

    pub fn shafts(&self) -> usize {
        2 + self.blocks().1
    }

    /// One repeat, or the number of shafts if a loom cannot have so many.
    pub fn draft(&self) -> Result<Draft, usize> {
        let (blocks, count) = self.blocks();
        let shafts = count + 2;
        if shafts > LOOM_SHAFTS {
            return Err(shafts);
        }
        // Each block stands with its own ground shaft's neighbors: blocks on
        // ground 1 rise with ground 2, and the other way round.
        let mut tabby = [1u64, 2u64];
        for (c, b) in blocks.iter().enumerate() {
            tabby[1 - c % 2] |= 4 << b;
        }
        let mut d = Draft::new(shafts, 1, self.cols * self.unit, self.rows * self.unit);
        d.title = "Huck lace".into();
        d.mode = Mode::Liftplan;
        for (i, t) in d.warp.iter_mut().enumerate() {
            let c = i / self.unit;
            let ground = (i % self.unit).is_multiple_of(2);
            t.set = match ground {
                true => 1 << (c % 2),
                false => 4 << blocks[c],
            };
        }
        for (i, t) in d.weft.iter_mut().enumerate() {
            let r = i / self.unit;
            let outer = (i % self.unit).is_multiple_of(2);
            let lace = (0..self.cols)
                .filter(|c| self.get(*c, r))
                .fold(0, |acc, c| acc | 4 << blocks[c]);
            t.set = match outer {
                true => tabby[1 - r % 2],
                false => tabby[r % 2] ^ lace,
            };
        }
        // Too many different lifts for treadles is fine: it stays a liftplan.
        let mut treadled = d.clone();
        if ops::to_treadled(&mut treadled).is_ok() {
            d = treadled;
        }
        Ok(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{layers, longest_floats_repeating};

    #[test]
    fn every_design_is_sound_huck() {
        let mut seed = 7u64;
        let mut random = move || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 40) as usize
        };
        let mut made = 0;
        for _ in 0..600 {
            let unit = [3, 5, 7][random() % 3];
            let cells: Vec<usize> = (0..MAX_SIDE * MAX_SIDE).map(|_| random()).collect();
            let design = Design::new(random() % 22 + 2, random() % 30 + 2, unit)
                .fill(|c, r| cells[r * MAX_SIDE + c].is_multiple_of(3));
            let Ok(d) = design.draft() else { continue };
            made += 1;
            let (warp, weft) = longest_floats_repeating(&d);
            assert!(warp.max(weft) <= unit, "{warp} {weft}");
            assert_eq!(layers(&d), 1);
            assert_eq!(d.shafts, design.shafts());
        }
        assert!(made > 300);
    }

    #[test]
    fn plain_cells_are_plain_and_lace_cells_float() {
        let design = Design::new(6, 6, 5).fill(|c, r| c == 2 && r == 3);
        let d = design.draft().unwrap();
        for e in 0..29 {
            for p in 0..30 {
                let lace = e / 5 == 2 && p / 5 == 3;
                let next = (e + 1) / 5 == 2 && p / 5 == 3;
                if !lace && !next {
                    assert_ne!(d.warp_up(e, p), d.warp_up(e + 1, p), "{e} {p}");
                }
            }
        }
        let inside = (10..14).any(|e| (15..20).any(|p| d.warp_up(e, p) == d.warp_up(e + 1, p)));
        assert!(inside);
    }

    #[test]
    fn mirrored_drawing_saves_shafts_and_resizing_keeps_the_drawing() {
        let mut design = Design::new(16, 16, 5);
        for i in 0..9 {
            design.set(i, 8 - i, true, true);
        }
        assert!(design.shafts() <= 2 + 9);
        let mut small = design.clone();
        small.resize(9, 8);
        assert_eq!((small.cols(), small.rows()), (10, 8));
        assert_eq!(small.get(2, 6), design.get(2, 6));
    }

    #[test]
    fn too_many_shafts_is_reported() {
        let d = Design::new(40, 48, 5).fill(|c, r| c == r);
        assert_eq!(d.draft(), Err(42));
    }
}
