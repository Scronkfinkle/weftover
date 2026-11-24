//! Weaving one structure inside part of another.
//!
//! A loom has one threading and one treadling, so two weaves side by side need
//! shafts that can do both jobs. Ends that behave alike on every pick share a
//! shaft, and picks that lift the same shafts share a treadle.

use crate::draft::*;
use crate::{ops, structures};
use std::collections::HashMap;
use std::hash::Hash;
use std::ops::Range;

/// The ends and picks given, as a draft of their own.
pub fn crop(d: &Draft, ends: Range<usize>, picks: Range<usize>) -> Draft {
    let mut out = d.clone();
    out.warp = d.warp[ends].to_vec();
    out.weft = d.weft[picks].to_vec();
    out
}

/// Weaves `pattern`, repeated, over the given ends and picks. The rest of the
/// cloth is unchanged. `colors` also takes the pattern's thread colors.
pub fn weave_region(
    d: &Draft,
    ends: Range<usize>,
    picks: Range<usize>,
    pattern: &Draft,
    colors: bool,
) -> Result<Draft, String> {
    let ends = ends.start.min(d.warp.len())..ends.end.min(d.warp.len());
    let picks = picks.start.min(d.weft.len())..picks.end.min(d.weft.len());
    if ends.is_empty() || picks.is_empty() {
        return Err("Select some threads first.".into());
    }
    let inside =
        |r: &Range<usize>, i: usize, len: usize| r.contains(&i).then(|| (i - r.start) % len);
    let pattern_lifts: Vec<u64> = (0..pattern.weft.len()).map(|p| pattern.raised(p)).collect();
    let (end_kinds, end_of) = kinds(d.warp.iter().enumerate().map(|(e, t)| {
        let at = inside(&ends, e, pattern.warp.len());
        (t.set, at.map(|i| pattern.warp[i].set))
    }));
    let (pick_kinds, pick_of) = kinds((0..d.weft.len()).map(|p| {
        let at = inside(&picks, p, pattern_lifts.len());
        (d.raised(p), at.map(|i| pattern_lifts[i]))
    }));
    let up = |end: (u64, Option<u64>), pick: (u64, Option<u64>)| match (end.1, pick.1) {
        (Some(e), Some(p)) => e & p != 0,
        _ => end.0 & pick.0 != 0,
    };

    // Ends outside the region keep their order, then the ones inside follow.
    let mut order: Vec<usize> = (0..end_kinds.len())
        .filter(|k| end_kinds[*k].0 != 0 || end_kinds[*k].1.unwrap_or(0) != 0)
        .collect();
    order.sort_by_key(|k| (end_kinds[*k].1, end_kinds[*k].0));
    let mut shaft_of: HashMap<Vec<bool>, usize> = HashMap::new();
    let mut columns = Vec::new();
    let mut kind_shaft = vec![None; end_kinds.len()];
    for k in order {
        let column: Vec<bool> = pick_kinds.iter().map(|p| up(end_kinds[k], *p)).collect();
        let shaft = *shaft_of.entry(column.clone()).or_insert_with(|| {
            columns.push(column);
            columns.len() - 1
        });
        kind_shaft[k] = Some(shaft);
    }
    if columns.len() > LOOM_SHAFTS {
        return Err(format!(
            "That needs {} shafts, and {LOOM_SHAFTS} is the most there are. \
             Line the block up with the repeats around it, or choose a simpler weave.",
            columns.len()
        ));
    }

    let mut out = d.clone();
    out.shafts = d.shafts.max(columns.len()).min(MAX_SHAFTS);
    for (t, k) in out.warp.iter_mut().zip(end_of) {
        t.set = kind_shaft[k].map_or(0, |s| 1 << s);
    }
    out.mode = Mode::Liftplan;
    for (t, k) in out.weft.iter_mut().zip(pick_of) {
        let raised = columns
            .iter()
            .enumerate()
            .filter(|(_, c)| c[k])
            .fold(0, |acc, (s, _)| acc | 1 << s);
        t.set = if d.rising_shed {
            raised
        } else {
            !raised & low_bits(out.shafts)
        };
    }
    out.tieup = vec![0; out.treadles];
    if d.mode == Mode::Treadled {
        let mut treadled = out.clone();
        treadled.treadles = 1;
        // Too many different lifts for treadles is fine: it stays a liftplan.
        if ops::to_treadled(&mut treadled).is_ok() {
            out = treadled;
        }
    }
    if colors {
        for (axis, r) in [(Axis::Warp, ends), (Axis::Weft, picks)] {
            let from = pattern.threads(axis);
            for i in r.clone() {
                let rgb = pattern.color(from[(i - r.start) % from.len()].color);
                out.threads_mut(axis)[i].color = structures::place(&mut out, rgb);
            }
        }
    }
    Ok(out)
}

/// Distinct values, and which of them each item is.
fn kinds<T: Copy + Eq + Hash>(items: impl Iterator<Item = T>) -> (Vec<T>, Vec<usize>) {
    let mut seen = HashMap::new();
    let mut list = Vec::new();
    let of = items
        .map(|item| {
            *seen.entry(item).or_insert_with(|| {
                list.push(item);
                list.len() - 1
            })
        })
        .collect();
    (list, of)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis;

    fn weave(id: &str, ends: usize, picks: usize) -> Draft {
        structures::find(id).unwrap().draft(ends, picks)
    }

    fn check(d: &Draft, ends: Range<usize>, picks: Range<usize>, pattern: &Draft, out: &Draft) {
        for e in 0..d.warp.len() {
            for p in 0..d.weft.len() {
                let want = if ends.contains(&e) && picks.contains(&p) {
                    pattern.warp_up(
                        (e - ends.start) % pattern.warp.len(),
                        (p - picks.start) % pattern.weft.len(),
                    )
                } else {
                    d.warp_up(e, p)
                };
                assert_eq!(out.warp_up(e, p), want, "end {e} pick {p}");
            }
        }
    }

    #[test]
    fn plain_border_around_deflected_double_weave() {
        for s in structures::all()
            .iter()
            .filter(|s| s.family == structures::Family::DeflectedDouble)
        {
            let d = weave("plain", 120, 110);
            let (e, p) = s.unit();
            let pattern = s.draft(e, p);
            match weave_region(&d, 12..108, 10..100, &pattern, true) {
                Ok(out) => {
                    check(&d, 12..108, 10..100, &pattern, &out);
                    assert!(out.shafts <= LOOM_SHAFTS);
                    assert_eq!(analysis::layers(&out), 1, "{}", s.id);
                    assert_eq!(
                        out.color(out.warp[12].color),
                        pattern.color(pattern.warp[0].color)
                    );
                    assert_eq!(out.warp[0].color, d.warp[0].color);
                }
                Err(e) => assert!(s.shafts > 8, "{}: {e}", s.id),
            }
        }
    }

    #[test]
    fn every_mode_and_shed_keeps_the_cloth() {
        let pattern = weave("plain", 2, 2);
        for liftplan in [true, false] {
            for rising in [true, false] {
                let mut d = Draft::sample();
                if liftplan {
                    ops::to_liftplan(&mut d);
                }
                d.rising_shed = rising;
                let out = weave_region(&d, 8..20, 0..56, &pattern, false).unwrap();
                check(&d, 8..20, 0..56, &pattern, &out);
                assert_eq!(out.mode, d.mode);
                assert_eq!(out.palette, d.palette);
            }
        }
    }

    #[test]
    fn a_region_already_in_that_weave_needs_no_more_shafts() {
        let d = weave("plain", 40, 40);
        let out = weave_region(&d, 10..20, 10..20, &weave("plain", 2, 2), false).unwrap();
        assert_eq!(out.shafts, 2);
        assert_eq!(out.treadles, 2);
    }

    #[test]
    fn too_many_shafts_is_refused() {
        let mut busy = Draft::new(40, 40, 40, 40);
        ops::fill_straight(&mut busy, Axis::Warp, None, false);
        ops::fill_straight(&mut busy, Axis::Weft, None, false);
        busy.tieup = (0..40).map(|i| 1 << i).collect();
        let d = weave("plain", 40, 40);
        assert!(
            weave_region(&d, 0..40, 0..40, &busy, false)
                .unwrap_err()
                .contains("40 shafts")
        );
    }
}
