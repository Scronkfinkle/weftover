//! A library of weave structures, ready to apply to a draft.

mod collected;
mod library;

use crate::draft::*;
use crate::{ops, sequence};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Plain,
    Twill,
    Satin,
    Crepe,
    ColorAndWeave,
    Huck,
    Lace,
    Overshot,
    BlockWeave,
    Tied,
    Compound,
    Echo,
    DoubleWeave,
    DeflectedDouble,
    Texture,
}

impl Family {
    pub const ALL: &'static [Family] = &[
        Family::Plain,
        Family::Twill,
        Family::Satin,
        Family::Crepe,
        Family::ColorAndWeave,
        Family::Huck,
        Family::Lace,
        Family::Overshot,
        Family::BlockWeave,
        Family::Tied,
        Family::Compound,
        Family::Echo,
        Family::DoubleWeave,
        Family::DeflectedDouble,
        Family::Texture,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Family::Plain => "Plain weave and ribs",
            Family::Twill => "Twill",
            Family::Satin => "Satin and damask",
            Family::ColorAndWeave => "Color and weave",
            Family::Crepe => "Crepe",
            Family::Huck => "Huck lace",
            Family::Lace => "Other lace",
            Family::Overshot => "Overshot",
            Family::BlockWeave => "Block weaves",
            Family::Tied => "Tied weaves",
            Family::Compound => "Compound weaves",
            Family::Echo => "Echo weave",
            Family::DoubleWeave => "Double weave",
            Family::DeflectedDouble => "Deflected double weave",
            Family::Texture => "Texture and relief",
        }
    }

    /// One sentence for a weaver choosing where to look.
    pub fn about(self) -> &'static str {
        match self {
            Family::Plain => "Over one, under one, singly or in groups.",
            Family::Twill => "The interlacement steps over each pick, drawing diagonal lines.",
            Family::Satin => {
                "Long floats with scattered ties, for smooth lustrous cloth and damask blocks."
            }
            Family::ColorAndWeave => {
                "Simple weaves where the order of dark and light threads makes the pattern."
            }
            Family::Crepe => "Irregular, pebbly surfaces with no clear lines.",
            Family::Huck => "Short floats on a plain ground that open into lace when washed.",
            Family::Overshot => {
                "Pattern weft floating over a tabby ground, as in colonial coverlets."
            }
            Family::Lace => "Plain weave with grouped floats that open into holes when washed.",
            Family::BlockWeave => "Areas of pattern and ground that can be arranged freely.",
            Family::Tied => "Block weaves where dedicated ends tie down the pattern weft.",
            Family::Compound => {
                "Two or more sets of warp or weft share the cloth, one showing and one hidden."
            }
            Family::Echo => {
                "Parallel threadings, where each warp color repeats the curve of the one before it."
            }
            Family::DoubleWeave => {
                "Two or more layers woven at once, separate, joined or trading places."
            }
            Family::DeflectedDouble => {
                "Two colors weave with themselves and float past each other, then curve after washing."
            }
            Family::Texture => "Cells, ridges, pile and weft-faced rugs.",
        }
    }
}

/// Atwater died in 1956, so her book is protected until 2027 in countries that
/// count seventy years from an author's death. A build for the whole world
/// waits for that.
const HELD_BACK: &str = "Atwater";

/// A weave structure in the notation read by [`sequence`].
#[derive(Clone, Copy)]
pub struct Structure {
    pub id: &'static str,
    pub name: &'static str,
    pub family: Family,
    /// What it is or looks like.
    pub about: &'static str,
    /// Practical advice, possibly empty.
    pub tip: &'static str,
    /// Other names to search by.
    pub keywords: &'static str,
    /// The book or rules it came from, possibly empty.
    pub source: &'static str,
    pub shafts: usize,
    pub threading: &'static str,
    /// One item per treadle: the shafts that rise.
    pub tieup: &'static str,
    /// One treadle per pick, so the tie-up can be complemented.
    pub treadling: &'static str,
    /// Color numbers count from 1 into `colors`.
    pub warp_colors: &'static str,
    pub weft_colors: &'static str,
    pub colors: &'static [Rgb],
    /// The longest float on either face.
    pub max_float: usize,
    /// How many separate cloths it falls into.
    pub layers: usize,
}

pub fn all() -> &'static [Structure] {
    static ALL: LazyLock<Vec<Structure>> = LazyLock::new(|| {
        let mut list = [library::LIBRARY, collected::COLLECTED].concat();
        if cfg!(feature = "public") {
            list.retain(|s| !s.source.contains(HELD_BACK));
        }
        list
    });
    &ALL
}

pub fn find(id: &str) -> Option<&'static Structure> {
    all().iter().find(|s| s.id == id)
}

/// Structures matching every word of the query. A blank query matches all.
pub fn search(query: &str) -> Vec<&'static Structure> {
    let query = query.to_lowercase();
    let words: Vec<_> = query.split_whitespace().collect();
    all()
        .iter()
        .filter(|s| {
            let text = [s.name, s.family.name(), s.keywords, s.about]
                .join(" ")
                .to_lowercase();
            words.iter().all(|w| text.contains(w))
        })
        .collect()
}

fn sets(text: &str, max: usize) -> Vec<u64> {
    sequence::parse_sets(text, max).expect("library text is checked by tests")
}

fn color_order(text: &str, colors: usize) -> Vec<usize> {
    sequence::parse(text, colors)
        .expect("library text is checked by tests")
        .into_iter()
        .map(|item| item[0] - 1)
        .collect()
}

fn lcm(a: usize, b: usize) -> usize {
    let (mut x, mut y) = (a, b);
    while y > 0 {
        (x, y) = (y, x % y);
    }
    a / x * b
}

impl Structure {
    pub fn treadles(&self) -> usize {
        sets(self.tieup, self.shafts).len()
    }

    /// Ends and picks in one full repeat, colors included.
    pub fn unit(&self) -> (usize, usize) {
        let colors = |text| color_order(text, self.colors.len()).len();
        (
            lcm(
                sets(self.threading, self.shafts).len(),
                colors(self.warp_colors),
            ),
            lcm(
                sets(self.treadling, self.treadles()).len(),
                colors(self.weft_colors),
            ),
        )
    }

    /// A new draft of this structure in its own colors.
    pub fn draft(&self, ends: usize, picks: usize) -> Draft {
        let mut d = Draft::new(self.shafts, self.treadles(), ends, picks);
        d.title = self.name.into();
        d.palette = self.colors.to_vec();
        self.apply(&mut d, true);
        d
    }

    /// Reweaves a draft in this structure, keeping its size, title, notes and
    /// shed direction, and any spare shafts and treadles. Without `colors`, every thread keeps its color.
    pub fn apply(&self, d: &mut Draft, colors: bool) {
        let treadles = d.treadles.max(self.treadles());
        d.shafts = d.shafts.max(self.shafts);
        d.mode = Mode::Treadled;
        d.tieup = sets(self.tieup, self.shafts);
        if !d.rising_shed {
            ops::tieup_invert(d);
        }
        let (threading, treadling) = (
            sets(self.threading, d.shafts),
            sets(self.treadling, self.treadles()),
        );
        ops::set_treadles(d, treadles);
        ops::fill_sequence(d, Axis::Warp, None, &threading);
        ops::fill_sequence(d, Axis::Weft, None, &treadling);
        if !colors {
            return;
        }
        let map: Vec<usize> = self.colors.iter().map(|c| place(d, *c)).collect();
        for (axis, text) in [
            (Axis::Warp, self.warp_colors),
            (Axis::Weft, self.weft_colors),
        ] {
            let order: Vec<_> = color_order(text, map.len())
                .into_iter()
                .map(|c| map[c])
                .collect();
            ops::color_sequence(d, axis, None, &order);
        }
    }
}

/// Finds a color in the palette, adding it if there is room.
pub fn place(d: &mut Draft, color: Rgb) -> usize {
    if let Some(i) = d.palette.iter().position(|c| *c == color) {
        return i;
    }
    if d.palette.len() < MAX_COLORS {
        d.palette.push(color);
        return d.palette.len() - 1;
    }
    let distance = |c: &Rgb| {
        [(c.0, color.0), (c.1, color.1), (c.2, color.2)]
            .iter()
            .map(|(a, b)| (*a as i32 - *b as i32).pow(2))
            .sum::<i32>()
    };
    (0..d.palette.len())
        .min_by_key(|i| distance(&d.palette[*i]))
        .expect("the palette is full, so not empty")
}

#[cfg(test)]
mod tests;
