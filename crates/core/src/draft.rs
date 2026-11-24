//! The draft: everything needed to weave a cloth.

/// Shafts and treadles are stored as bits of a `u64`.
pub const MAX_SHAFTS: usize = 64;
/// The most shafts offered for a new loom. Files may still hold more.
pub const LOOM_SHAFTS: usize = 32;
pub const MAX_THREADS: usize = 10_000;
pub const MAX_COLORS: usize = 1024;

/// A mask with the lowest `n` bits set.
pub fn low_bits(n: usize) -> u64 {
    if n >= 64 { u64::MAX } else { (1 << n) - 1 }
}

/// Indices of the set bits, ascending and zero-based.
pub fn bits(set: u64) -> impl Iterator<Item = usize> {
    (0..64).filter(move |i| set >> i & 1 == 1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb(pub u8, pub u8, pub u8);

/// One warp end or one weft pick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thread {
    /// Warp: the shafts this end is threaded on. Weft: the treadles pressed,
    /// or the shafts listed when the draft is a liftplan.
    pub set: u64,
    /// Index into the palette.
    pub color: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Warp,
    Weft,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Picks name treadles, and a tie-up connects treadles to shafts.
    Treadled,
    /// Picks name shafts directly (table and dobby looms).
    Liftplan,
}

/// A WIF section kept verbatim because this program does not model it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraSection {
    pub name: String,
    pub entries: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub title: String,
    pub author: String,
    pub notes: String,
    pub shafts: usize,
    pub treadles: usize,
    pub mode: Mode,
    /// Whether the listed shafts rise (jack) or sink (counterbalance).
    pub rising_shed: bool,
    pub warp: Vec<Thread>,
    pub weft: Vec<Thread>,
    /// For each treadle, the shafts tied to it. Unused in liftplan mode.
    pub tieup: Vec<u64>,
    pub palette: Vec<Rgb>,
    pub extras: Vec<ExtraSection>,
}

pub fn default_palette() -> Vec<Rgb> {
    vec![
        Rgb(32, 45, 74),
        Rgb(245, 239, 224),
        Rgb(0, 0, 0),
        Rgb(255, 255, 255),
        Rgb(176, 58, 46),
        Rgb(217, 138, 61),
        Rgb(230, 196, 92),
        Rgb(74, 122, 82),
        Rgb(53, 127, 140),
        Rgb(112, 76, 120),
        Rgb(138, 106, 80),
        Rgb(150, 150, 150),
    ]
}

impl Draft {
    /// An empty draft. Sizes are clamped to the supported limits.
    pub fn new(shafts: usize, treadles: usize, ends: usize, picks: usize) -> Self {
        let shafts = shafts.clamp(1, MAX_SHAFTS);
        let treadles = treadles.clamp(1, MAX_SHAFTS);
        Self {
            title: String::new(),
            author: String::new(),
            notes: String::new(),
            shafts,
            treadles,
            mode: Mode::Treadled,
            rising_shed: true,
            warp: vec![Thread { set: 0, color: 0 }; ends.clamp(1, MAX_THREADS)],
            weft: vec![Thread { set: 0, color: 1 }; picks.clamp(1, MAX_THREADS)],
            tieup: vec![0; treadles],
            palette: default_palette(),
            extras: Vec::new(),
        }
    }

    /// The draft shown on first launch.
    pub fn sample() -> Self {
        let mut d = Self::new(8, 8, 56, 56);
        d.title = "Point twill".into();
        crate::ops::fill_point(&mut d, Axis::Warp, None);
        crate::ops::fill_straight(&mut d, Axis::Weft, None, false);
        crate::ops::tieup_twill(&mut d, &[2, 2]).expect("2/2 fits 8 shafts");
        d
    }

    pub fn threads(&self, axis: Axis) -> &Vec<Thread> {
        match axis {
            Axis::Warp => &self.warp,
            Axis::Weft => &self.weft,
        }
    }

    pub fn threads_mut(&mut self, axis: Axis) -> &mut Vec<Thread> {
        match axis {
            Axis::Warp => &mut self.warp,
            Axis::Weft => &mut self.weft,
        }
    }

    /// How many positions a thread on this axis can be assigned to.
    pub fn slots(&self, axis: Axis) -> usize {
        match (axis, self.mode) {
            (Axis::Weft, Mode::Treadled) => self.treadles,
            _ => self.shafts,
        }
    }

    /// Shafts named by a pick, before shed direction is applied.
    pub fn named_shafts(&self, pick: usize) -> u64 {
        let set = self.weft[pick].set;
        match self.mode {
            Mode::Liftplan => set,
            Mode::Treadled => bits(set)
                .filter_map(|t| self.tieup.get(t))
                .fold(0, |acc, shafts| acc | shafts),
        }
    }

    /// Shafts physically up for a pick.
    pub fn raised(&self, pick: usize) -> u64 {
        let named = self.named_shafts(pick);
        if self.rising_shed {
            named
        } else {
            !named & low_bits(self.shafts)
        }
    }

    /// Whether the warp end is on top of the pick, seen from the face.
    pub fn warp_up(&self, end: usize, pick: usize) -> bool {
        self.warp[end].set & self.raised(pick) != 0
    }

    pub fn color(&self, index: usize) -> Rgb {
        self.palette
            .get(index)
            .copied()
            .unwrap_or(Rgb(128, 128, 128))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interlacement_follows_threading_tieup_treadling() {
        let mut d = Draft::new(2, 2, 2, 2);
        d.warp[0].set = 1;
        d.warp[1].set = 2;
        d.weft[0].set = 1;
        d.weft[1].set = 2;
        d.tieup = vec![1, 2];
        assert!(d.warp_up(0, 0) && !d.warp_up(1, 0));
        assert!(!d.warp_up(0, 1) && d.warp_up(1, 1));
        d.rising_shed = false;
        assert!(!d.warp_up(0, 0) && d.warp_up(1, 0));
    }

    #[test]
    fn pressing_two_treadles_combines_them() {
        let mut d = Draft::new(4, 2, 1, 1);
        d.tieup = vec![0b0001, 0b1000];
        d.weft[0].set = 0b11;
        assert_eq!(d.raised(0), 0b1001);
    }

    #[test]
    fn all_64_shafts_work() {
        let mut d = Draft::new(64, 64, 1, 1);
        d.warp[0].set = 1 << 63;
        d.tieup[63] = 1 << 63;
        d.weft[0].set = 1 << 63;
        assert!(d.warp_up(0, 0));
        assert_eq!(low_bits(64), u64::MAX);
    }
}
