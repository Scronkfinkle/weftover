//! How long to wind the warp: the finished cloth, plus what weaving, the
//! fringes, finishing and the loom itself take. Lengths are in centimetres.

/// What the weaver plans to make.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Plan {
    /// Finished length of each piece.
    pub finished: f32,
    pub pieces: u32,
    /// Headings and hems for one piece, both ends together.
    pub hems: f32,
    /// Woven first, to check the threading and the beat.
    pub test_piece: f32,
    /// Percent of the length lost as the warp bends over and under the weft.
    pub take_up: f32,
    /// Length of each fringe.
    pub fringe: f32,
    /// Twisted or braided fringes need about half again.
    pub twisted: bool,
    /// The loom waste at the very start and end makes those two fringes.
    pub waste_fringes: bool,
    /// Percent the cloth shrinks in wet finishing.
    pub shrinkage: f32,
    /// Extra for trying other wefts after the main piece.
    pub experiments: f32,
    /// Warp that cannot be woven: tied to the rods and behind the shafts.
    pub loom_waste: f32,
}

pub const TABLE_LOOM_WASTE: f32 = 70.0;
pub const FLOOR_LOOM_WASTE: f32 = 90.0;
pub const TEST_PIECE: f32 = 15.0;
pub const EXPERIMENTS: f32 = 50.0;

impl Default for Plan {
    fn default() -> Self {
        Self {
            finished: 200.0,
            pieces: 1,
            hems: 10.0,
            test_piece: TEST_PIECE,
            take_up: 10.0,
            fringe: 0.0,
            twisted: false,
            waste_fringes: true,
            shrinkage: 10.0,
            experiments: 0.0,
            loom_waste: FLOOR_LOOM_WASTE,
        }
    }
}

/// The running totals, lettered as weavers' worksheets often are.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Totals {
    /// Finished pieces, their hems, and the test piece.
    pub a: f32,
    /// With take-up.
    pub b: f32,
    /// With fringes.
    pub c: f32,
    /// With shrinkage.
    pub d: f32,
    /// With experiments and loom waste: the warp to wind.
    pub e: f32,
    pub take_up: f32,
    /// Fringes that need warp of their own, and all of them together.
    pub fringes: u32,
    pub fringe_total: f32,
    pub shrinkage: f32,
}

impl Plan {
    pub fn fringes(&self) -> u32 {
        if self.fringe <= 0.0 {
            return 0;
        }
        let all = 2 * self.pieces;
        if self.waste_fringes {
            all.saturating_sub(2)
        } else {
            all
        }
    }

    pub fn totals(&self) -> Totals {
        let pieces = self.pieces as f32;
        let a = pieces * (self.finished + self.hems) + self.test_piece;
        let take_up = a * self.take_up / 100.0;
        let b = a + take_up;
        let fringes = self.fringes();
        let each = if self.twisted {
            self.fringe * 1.5
        } else {
            self.fringe
        };
        let fringe_total = fringes as f32 * each;
        let c = b + fringe_total;
        let shrinkage = c * self.shrinkage / 100.0;
        let d = c + shrinkage;
        let e = d + self.experiments + self.loom_waste;
        Totals {
            a,
            b,
            c,
            d,
            e,
            take_up,
            fringes,
            fringe_total,
            shrinkage,
        }
    }
}

/// Rounds a length up, never down, to a whole number of `step`s.
pub fn round_up(length: f32, step: f32) -> f32 {
    // A hair of slack, so 200.00001 from float sums is not 210.
    ((length - 1e-3) / step).ceil().max(0.0) * step
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_worked_example() {
        // Two 150 cm scarves, 5 cm of hem each, 15 cm fringes knotted at
        // both ends, woven on a floor loom.
        let plan = Plan {
            finished: 150.0,
            pieces: 2,
            hems: 5.0,
            test_piece: 15.0,
            take_up: 10.0,
            fringe: 15.0,
            twisted: false,
            waste_fringes: true,
            shrinkage: 10.0,
            experiments: 0.0,
            loom_waste: 90.0,
        };
        let t = plan.totals();
        assert_eq!(t.a, 325.0);
        assert!((t.b - 357.5).abs() < 1e-3);
        // Two fringes between the scarves; the outer two are loom waste.
        assert_eq!(t.fringes, 2);
        assert!((t.c - 387.5).abs() < 1e-3);
        assert!((t.d - 426.25).abs() < 1e-3);
        assert!((t.e - 516.25).abs() < 1e-3);
        assert_eq!(round_up(t.e, 1.0), 517.0);
    }

    #[test]
    fn twisted_fringes_need_half_again_and_their_own_warp_if_asked() {
        let plan = Plan {
            fringe: 20.0,
            twisted: true,
            waste_fringes: false,
            ..Plan::default()
        };
        let t = plan.totals();
        assert_eq!(t.fringes, 2);
        assert!((t.fringe_total - 60.0).abs() < 1e-3);
    }

    #[test]
    fn rounding_goes_up_only() {
        assert_eq!(round_up(200.0, 10.0), 200.0);
        assert_eq!(round_up(200.4, 10.0), 210.0);
        assert_eq!(round_up(0.0, 1.0), 0.0);
    }
}
