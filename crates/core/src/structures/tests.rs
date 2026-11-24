use super::*;
use crate::analysis::{layers, longest_floats_repeating};
use std::collections::HashSet;

/// One repeat of interlacement: `cloth[end][pick]` is true where warp is up.
fn cloth(d: &Draft) -> Vec<Vec<bool>> {
    (0..d.warp.len())
        .map(|e| (0..d.weft.len()).map(|p| d.warp_up(e, p)).collect())
        .collect()
}

fn unit(id: &str) -> Draft {
    let s = find(id).unwrap_or_else(|| panic!("{id}"));
    let (ends, picks) = s.unit();
    s.draft(ends, picks)
}

/// Whether the ends and picks, taken alone, alternate strictly both ways.
fn plain(c: &[Vec<bool>], ends: &[usize], picks: &[usize]) -> bool {
    let first = c[ends[0]][picks[0]];
    ends.iter().enumerate().all(|(i, e)| {
        picks
            .iter()
            .enumerate()
            .all(|(j, p)| c[*e][*p] == (((i + j) % 2 == 0) == first))
    })
}

fn all_indexes(n: usize) -> Vec<usize> {
    (0..n).collect()
}

#[test]
fn every_structure_is_sound() {
    let mut ids = HashSet::new();
    let mut seen = Vec::new();
    assert!(all().len() >= 80);
    for s in all() {
        let id = s.id;
        assert!(ids.insert(id), "{id} is repeated");
        assert!(!s.about.is_empty() && !s.name.is_empty(), "{id}");
        let d = unit(id);
        let (ends, picks) = s.unit();
        assert_eq!((d.warp.len(), d.weft.len()), (ends, picks), "{id}");
        let threaded = d.warp.iter().fold(0, |a, t| a | t.set);
        let pressed = d.weft.iter().fold(0, |a, t| a | t.set);
        assert_eq!(threaded, low_bits(s.shafts), "{id} shafts");
        assert_eq!(pressed, low_bits(s.treadles()), "{id} treadles");
        for t in d.warp.iter().chain(&d.weft) {
            assert_eq!(t.set.count_ones(), 1, "{id}");
        }
        let used: HashSet<_> = d.warp.iter().chain(&d.weft).map(|t| t.color).collect();
        assert_eq!(used.len(), s.colors.len(), "{id} colors");
        let c = cloth(&d);
        for end in &c {
            assert!(end.contains(&true) && end.contains(&false), "{id} end");
        }
        for p in 0..picks {
            assert!(
                c.iter().any(|e| e[p]) && c.iter().any(|e| !e[p]),
                "{id} pick {p}"
            );
        }
        let (warp, weft) = longest_floats_repeating(&d);
        assert_eq!(warp.max(weft), s.max_float, "{id} floats {warp}/{weft}");
        assert_eq!(layers(&d), s.layers, "{id} layers");

        // No two entries are the same cloth in the same colors.
        let look = |ts: &[Thread]| ts.iter().map(|t| d.color(t.color)).collect::<Vec<_>>();
        let entry = (c, look(&d.warp), look(&d.weft));
        assert!(
            !seen.contains(&entry),
            "{id} looks the same as another entry"
        );
        seen.push(entry);
    }
    for f in Family::ALL {
        assert!(all().iter().any(|s| s.family == *f), "{f:?} is empty");
    }
}

#[test]
fn applying_gives_the_same_cloth_either_shed_and_with_or_without_colors() {
    for s in all() {
        let want = s.draft(37, 41);
        for rising in [true, false] {
            for colors in [true, false] {
                let mut d = Draft::sample();
                d.rising_shed = rising;
                ops::to_liftplan(&mut d);
                ops::resize(&mut d, Axis::Warp, 37);
                ops::resize(&mut d, Axis::Weft, 41);
                let before = d.clone();
                s.apply(&mut d, colors);
                assert_eq!(cloth(&d), cloth(&want), "{}", s.id);
                assert_eq!((&d.title, d.rising_shed), (&before.title, rising));
                for axis in [Axis::Warp, Axis::Weft] {
                    for (i, t) in d.threads(axis).iter().enumerate() {
                        if colors {
                            let w = want.color(want.threads(axis)[i].color);
                            assert_eq!(d.color(t.color), w, "{}", s.id);
                        } else {
                            assert_eq!(t.color, before.threads(axis)[i].color);
                        }
                    }
                }
                if !colors {
                    assert_eq!(d.palette, before.palette);
                }
            }
        }
    }
}

#[test]
fn applying_colors_reuses_the_palette_and_respects_its_limit() {
    let s = find("houndstooth").unwrap();
    let mut d = Draft::sample();
    s.apply(&mut d, true);
    let after = d.palette.len();
    s.apply(&mut d, true);
    assert_eq!(d.palette.len(), after);
    d.palette = vec![Rgb(0, 0, 0); MAX_COLORS];
    d.palette[7] = Rgb(255, 255, 255);
    s.apply(&mut d, true);
    assert_eq!(d.palette.len(), MAX_COLORS);
    assert!(d.warp.iter().any(|t| t.color == 7));
}

#[test]
fn searching() {
    assert_eq!(search("").len(), all().len());
    assert!(search("DEFLECTED 16").iter().any(|s| s.id == "ddw-16"));
    assert!(search("goose eye").iter().any(|s| s.id == "twill-diamond"));
    assert!(search("no such cloth").is_empty());
    assert!(find("nope").is_none());
}

#[test]
fn satins_never_tie_side_by_side() {
    for id in [
        "satin-5", "sateen-5", "satin-6", "satin-7", "satin-8", "sateen-8", "satin-10",
    ] {
        let c = cloth(&unit(id));
        let n = c.len();
        let face = id.starts_with("satin");
        let mut ties = Vec::new();
        for (e, end) in c.iter().enumerate() {
            let at: Vec<_> = (0..n).filter(|p| end[*p] != face).collect();
            assert_eq!(at.len(), 1, "{id}");
            ties.push((e, at[0]));
        }
        for (i, a) in ties.iter().enumerate() {
            for b in &ties[..i] {
                let gap = |x: usize, y: usize| x.abs_diff(y).min(n - x.abs_diff(y));
                assert_ne!(a.1, b.1, "{id}");
                assert!(gap(a.0, b.0) > 1 || gap(a.1, b.1) > 1, "{id}");
            }
        }
    }
}

#[test]
fn damask_blocks_cut_cleanly_and_exchange() {
    for (id, n) in [("damask-5", 15), ("damask-8", 16), ("false-damask", 12)] {
        let c = cloth(&unit(id));
        let m = c.len();
        assert_eq!(m, 2 * n);
        for (i, _) in c.iter().enumerate() {
            // Neighbors across a block edge always oppose.
            assert_ne!(c[n - 1][i], c[n][i], "{id}");
        }
        for end in &c {
            assert_ne!(end[n - 1], end[n], "{id}");
        }
        let ups = |ends: std::ops::Range<usize>, picks: std::ops::Range<usize>| {
            ends.map(|e| c[e][picks.clone()].iter().filter(|u| **u).count())
                .sum::<usize>()
        };
        let sparse = ups(0..n, 0..n);
        assert!(sparse * 2 < n * n);
        assert_eq!(ups(n..m, n..m), sparse);
        assert_eq!(ups(n..m, 0..n), n * n - sparse);
        assert_eq!(ups(0..n, n..m), n * n - sparse);
    }
}

#[test]
fn tabby_wefts_weave_plain_under_the_pattern() {
    for id in [
        "overshot-diagonal",
        "overshot-diamond",
        "overshot-star",
        "overshot-rose",
        "monks-belt",
        "crackle",
        "sw-singles",
        "sw-pairs",
        "sw-dukagang",
        "sw-8",
        "half-satin",
        "bergman",
        "quigley",
        "beiderwand",
        "rosepath-border",
    ] {
        let d = unit(id);
        let c = cloth(&d);
        // The tabby is the weft in the warp's color.
        let tabby: Vec<_> = (0..d.weft.len())
            .filter(|p| d.weft[*p].color == d.warp[0].color)
            .collect();
        assert!(tabby.len() * 2 >= d.weft.len(), "{id}");
        assert!(plain(&c, &all_indexes(d.warp.len()), &tabby), "{id}");
    }
    // Laces have a tabby too, though not always as consecutive picks.
    for id in [
        "huck-spot",
        "huck-lace",
        "swedish-lace",
        "bronson-lace",
        "bronson-overall",
        "spot-bronson",
    ] {
        let d = unit(id);
        let odd: u64 = d.warp.iter().step_by(2).fold(0, |a, t| a | t.set);
        let even: u64 = d.warp.iter().skip(1).step_by(2).fold(0, |a, t| a | t.set);
        assert_eq!(odd & even, 0, "{id}");
    }
}

#[test]
fn summer_and_winter_blocks_exchange_faces() {
    let d = unit("sw-singles");
    let c = cloth(&d);
    // Pattern picks float over block A's inner ends, then over block B's.
    for p in (0..d.weft.len()).filter(|p| d.weft[*p].color != d.warp[0].color) {
        let first_half = p < d.weft.len() / 2;
        for (e, t) in d.warp.iter().enumerate() {
            match t.set {
                0b0100 => assert_eq!(c[e][p], !first_half),
                0b1000 => assert_eq!(c[e][p], first_half),
                _ => {}
            }
        }
    }
}

#[test]
fn weft_faced_compounds_show_one_weft_and_hide_the_other() {
    for (id, ties) in [("taquete", 2), ("samitum", 3)] {
        let d = unit(id);
        let c = cloth(&d);
        for p in (0..d.weft.len()).step_by(2) {
            for (e, t) in d.warp.iter().enumerate() {
                let up = (c[e][p], c[e][p + 1]);
                if t.set < 1 << ties {
                    // A tie treats both wefts of a pass alike.
                    assert_eq!(up.0, up.1, "{id}");
                } else {
                    assert_ne!(up.0, up.1, "{id}");
                }
            }
        }
    }
}

#[test]
fn turned_structures_are_the_originals_turned() {
    for (id, turned) in [
        ("monks-belt", "turned-monks-belt"),
        ("sw-singles", "turned-sw"),
    ] {
        let (a, b) = (cloth(&unit(id)), cloth(&unit(turned)));
        for (e, end) in a.iter().enumerate() {
            for (p, up) in end.iter().enumerate() {
                assert_ne!(*up, b[p][e], "{turned}");
            }
        }
    }
}

/// Ends and picks of each color.
fn by_color(d: &Draft, color: usize) -> (Vec<usize>, Vec<usize>) {
    let of = |ts: &[Thread]| (0..ts.len()).filter(|i| ts[*i].color == color).collect();
    (of(&d.warp), of(&d.weft))
}

#[test]
fn deflected_double_weave() {
    let ids: Vec<_> = all()
        .iter()
        .filter(|s| s.family == Family::DeflectedDouble)
        .map(|s| s.id)
        .collect();
    assert!(ids.len() >= 8);
    for id in ids {
        let d = unit(id);
        let c = cloth(&d);
        for own in [0, 1] {
            let (ends, picks) = by_color(&d, own);
            let (others, other_picks) = by_color(&d, 1 - own);
            // Each color, alone, is an unbroken plain weave.
            assert!(plain(&c, &ends, &picks), "{id} color {own}");
            // Its wefts pass whole groups of the other color's ends.
            for p in &picks {
                for pair in others.windows(2).filter(|w| w[1] == w[0] + 1) {
                    let same_block = d.warp[pair[0]].set.trailing_zeros() / 2
                        == d.warp[pair[1]].set.trailing_zeros() / 2;
                    if same_block {
                        assert_eq!(c[pair[0]][*p], c[pair[1]][*p], "{id}");
                    }
                }
            }
            // It is partly above and partly below the other color, which is
            // what holds the two together.
            let over = |e: &[usize], p: &[usize]| {
                let n = e
                    .iter()
                    .flat_map(|e| p.iter().map(|p| c[*e][*p]))
                    .filter(|up| *up)
                    .count();
                (n, e.len() * p.len())
            };
            let (warp_up, warp_all) = over(&ends, &other_picks);
            let (other_up, weft_all) = over(&others, &picks);
            let above = warp_up + weft_all - other_up;
            assert!(above > 0 && above < warp_all + weft_all, "{id}");
        }
    }
}

#[test]
fn waffle_floats_shrink_from_ridge_to_hollow() {
    let d = unit("waffle-4");
    let c = cloth(&d);
    let run = |cells: Vec<bool>, face: bool| {
        let twice: Vec<_> = cells.iter().chain(&cells).copied().collect();
        twice
            .split(|u| *u != face)
            .map(<[bool]>::len)
            .max()
            .unwrap()
    };
    let weft = |shaft: u64| {
        let p = d.weft.iter().position(|t| t.set == 1 << (shaft - 1));
        run(c.iter().map(|e| e[p.unwrap()]).collect(), false)
    };
    assert_eq!([weft(4), weft(3), weft(2)], [5, 3, 1]);
    for (id, warp, weft) in [("waffle-4", 5, 5), ("waffle-5", 7, 7), ("waffle-8", 9, 9)] {
        assert_eq!(longest_floats_repeating(&unit(id)), (warp, weft));
    }
}

#[test]
fn double_weave_layers_are_each_plain() {
    for (id, n) in [("double-two", 2), ("triple", 3), ("quadruple", 4)] {
        let d = unit(id);
        let c = cloth(&d);
        for l in 0..n {
            let (ends, picks) = by_color(&d, l);
            assert!(plain(&c, &ends, &picks), "{id} layer {l}");
            for lower in l + 1..n {
                let (ends_below, picks_below) = by_color(&d, lower);
                assert!(ends_below.iter().all(|e| picks.iter().all(|p| !c[*e][*p])));
                assert!(ends.iter().all(|e| picks_below.iter().all(|p| c[*e][*p])));
            }
        }
    }
    for id in ["double-blocks", "double-stripes", "double-bands"] {
        let d = unit(id);
        let c = cloth(&d);
        for color in [0, 1] {
            let (ends, picks) = by_color(&d, color);
            assert!(plain(&c, &ends, &picks), "{id}");
        }
        assert_eq!(layers(&d), 1, "{id}");
    }
    assert_eq!(find("double-stitched").unwrap().layers, 1);
    for id in ["double-tube", "double-width"] {
        assert_eq!(find(id).unwrap().layers, 2);
    }
}

#[test]
fn color_and_weave_effects() {
    let seen = |id: &str| -> Vec<Vec<usize>> {
        let d = unit(id);
        (0..d.warp.len())
            .map(|e| {
                (0..d.weft.len())
                    .map(|p| {
                        if d.warp_up(e, p) {
                            d.warp[e].color
                        } else {
                            d.weft[p].color
                        }
                    })
                    .collect()
            })
            .collect()
    };
    // Hairlines: every end's column is a single color, alternating.
    for (e, column) in seen("cw-columns").iter().enumerate() {
        assert!(column.iter().all(|c| *c == e % 2));
    }
    // Houndstooth: four solid squares' worth, plus diagonal teeth between.
    let h = seen("houndstooth");
    assert_eq!((h.len(), h[0].len()), (8, 8));
    for i in 0..4 {
        for j in 0..4 {
            assert_eq!((h[i][j], h[i + 4][j + 4]), (0, 1));
        }
    }
    let dark = |v: &[usize]| v.iter().filter(|c| **c == 0).count();
    assert!(
        h.iter()
            .all(|column| dark(column) == 6 || dark(column) == 2)
    );
    // Log cabin: neighboring blocks run in opposite directions.
    let l = seen("log-cabin");
    let upright = |e: usize, p: usize| l[e][p] == l[e][p + 1] && l[e][p] != l[e + 1][p];
    assert_ne!(upright(4, 4), upright(20, 4));
    assert_ne!(upright(4, 4), upright(4, 20));
    assert_eq!(upright(4, 4), upright(20, 20));
    // Shadow weave: each dark end is the opposite of the light end beside it.
    for id in ["shadow-4", "shadow-8", "shadow-8-zigzag"] {
        for pair in cloth(&unit(id)).chunks(2) {
            assert!(pair[0].iter().zip(&pair[1]).all(|(a, b)| a != b), "{id}");
        }
    }
}

#[test]
fn twills_step_by_one_and_breaks_do_not() {
    for id in [
        "twill-2-2",
        "twill-1-3",
        "twill-3-1",
        "twill-2-1",
        "twill-1-2",
        "twill-3-3",
        "twill-6-fancy",
        "twill-8-fancy",
        "twill-8-shaded",
    ] {
        let c = cloth(&unit(id));
        let n = c.len();
        for e in 0..n {
            for p in 0..n {
                assert_eq!(c[e][p], c[(e + 1) % n][(p + 1) % n], "{id}");
            }
        }
    }
    for id in ["herringbone", "herringbone-6", "dornick"] {
        // At each turn the next end is the exact opposite of the last.
        let c = cloth(&unit(id));
        let half = c.len() / 2;
        for turn in [half, c.len()] {
            let (a, b) = (&c[turn - 1], &c[turn % c.len()]);
            assert!(a.iter().zip(b).all(|(x, y)| x != y), "{id}");
        }
    }
}

/// Every warp color follows the first, the same number of shafts behind.
#[test]
fn echo_weaves_are_parallel_threadings() {
    let echoes: Vec<_> = all().iter().filter(|s| s.family == Family::Echo).collect();
    assert!(echoes.len() >= 12);
    for s in echoes
        .iter()
        .filter(|s| s.id.starts_with("echo-") && s.id != "echo-adv")
    {
        let d = unit(s.id);
        let ways = s.colors.len() - 1;
        let lifts: HashSet<_> = d.tieup.iter().collect();
        assert_eq!(lifts.len(), s.shafts, "{} wastes shafts", s.id);
        for group in d.warp.chunks(ways) {
            let first = group[0].set.trailing_zeros() as usize;
            for (k, t) in group.iter().enumerate() {
                let want = (first + k * s.shafts / ways) % s.shafts;
                assert_eq!(t.set.trailing_zeros() as usize, want, "{}", s.id);
                assert_eq!(t.color, k, "{}", s.id);
            }
        }
    }
}
