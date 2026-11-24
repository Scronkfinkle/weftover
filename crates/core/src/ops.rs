//! Editing operations. A `range` of `None` means the whole axis.

use crate::draft::*;
use std::ops::Range;

type Sel = Option<Range<usize>>;

fn resolve(d: &Draft, axis: Axis, range: Sel) -> Range<usize> {
    let len = d.threads(axis).len();
    let r = range.unwrap_or(0..len);
    r.start.min(len)..r.end.min(len)
}

fn fill(d: &mut Draft, axis: Axis, range: Sel, slot: impl Fn(usize) -> usize) {
    let r = resolve(d, axis, range);
    for (i, t) in d.threads_mut(axis)[r].iter_mut().enumerate() {
        t.set = 1 << slot(i);
    }
}

pub fn fill_straight(d: &mut Draft, axis: Axis, range: Sel, descending: bool) {
    let n = d.slots(axis);
    fill(d, axis, range, |i| {
        if descending { n - 1 - i % n } else { i % n }
    });
}

pub fn fill_point(d: &mut Draft, axis: Axis, range: Sel) {
    let n = d.slots(axis);
    let period = (2 * n).saturating_sub(2).max(1);
    fill(d, axis, range, |i| {
        let p = i % period;
        if p < n { p } else { period - p }
    });
}

/// Assigns a sequence, repeated along the range.
pub fn fill_sequence(d: &mut Draft, axis: Axis, range: Sel, sets: &[u64]) {
    if sets.is_empty() {
        return;
    }
    let r = resolve(d, axis, range);
    for (i, t) in d.threads_mut(axis)[r].iter_mut().enumerate() {
        t.set = sets[i % sets.len()];
    }
}

pub fn clear(d: &mut Draft, axis: Axis, range: Sel) {
    let r = resolve(d, axis, range);
    d.threads_mut(axis)[r].iter_mut().for_each(|t| t.set = 0);
}

pub fn reverse(d: &mut Draft, axis: Axis, range: Sel) {
    let r = resolve(d, axis, range);
    d.threads_mut(axis)[r].reverse();
}

/// Moves every thread up by `by` slots, wrapping around.
pub fn shift(d: &mut Draft, axis: Axis, range: Sel, by: isize) {
    let n = d.slots(axis);
    let r = resolve(d, axis, range);
    for t in &mut d.threads_mut(axis)[r] {
        t.set = bits(t.set).fold(0, |acc, b| {
            acc | 1 << (b as isize + by).rem_euclid(n as isize)
        });
    }
}

/// Inserts threads, failing if the axis would exceed `MAX_THREADS`.
pub fn insert(d: &mut Draft, axis: Axis, at: usize, new: &[Thread]) -> Result<(), String> {
    if d.threads(axis).len() + new.len() > MAX_THREADS {
        return Err(format!(
            "A draft can have at most {MAX_THREADS} threads each way."
        ));
    }
    let mask = low_bits(d.slots(axis));
    let colors = d.palette.len();
    let at = at.min(d.threads(axis).len());
    let new = new.iter().map(|t| Thread {
        set: t.set & mask,
        color: t.color.min(colors.saturating_sub(1)),
    });
    d.threads_mut(axis).splice(at..at, new);
    Ok(())
}

/// Deletes threads, always leaving at least one.
pub fn delete(d: &mut Draft, axis: Axis, range: Range<usize>) {
    let r = resolve(d, axis, Some(range));
    let threads = d.threads_mut(axis);
    let first = threads[0];
    threads.drain(r);
    if threads.is_empty() {
        threads.push(Thread {
            set: 0,
            color: first.color,
        });
    }
}

/// Adds `copies` copies of the range directly after it.
pub fn add_copies(
    d: &mut Draft,
    axis: Axis,
    range: Range<usize>,
    copies: usize,
) -> Result<(), String> {
    let r = resolve(d, axis, Some(range));
    if r.len().saturating_mul(copies) > MAX_THREADS {
        return Err(format!(
            "A draft can have at most {MAX_THREADS} threads each way."
        ));
    }
    let new = d.threads(axis)[r.clone()].repeat(copies);
    insert(d, axis, r.end, &new)
}

/// Overwrites `target` with repeats of `source`, staying in step with it.
/// The axis grows if `target` runs past its end. `source` itself is unchanged.
pub fn repeat_into(
    d: &mut Draft,
    axis: Axis,
    source: Range<usize>,
    target: Range<usize>,
    colors: bool,
) {
    let source = resolve(d, axis, Some(source));
    if source.is_empty() {
        return;
    }
    let end = target.end.min(MAX_THREADS);
    if end > d.threads(axis).len() {
        resize(d, axis, end);
    }
    let pattern = d.threads(axis)[source.clone()].to_vec();
    let n = pattern.len();
    for i in (target.start..end).filter(|i| !source.contains(i)) {
        // Adding whole repeats keeps this non-negative before the source.
        let from = pattern[(i + n - source.start % n) % n];
        let t = &mut d.threads_mut(axis)[i];
        t.set = from.set;
        if colors {
            t.color = from.color;
        }
    }
}

/// Adds a mirror image after the range, without doubling the turning thread.
pub fn mirror(d: &mut Draft, axis: Axis, range: Sel) -> Result<(), String> {
    let r = resolve(d, axis, range);
    let copy: Vec<_> = d.threads(axis)[r.clone()]
        .iter()
        .rev()
        .skip(1)
        .copied()
        .collect();
    insert(d, axis, r.end, &copy)
}

/// Grows (with blank threads) or shrinks an axis.
pub fn resize(d: &mut Draft, axis: Axis, len: usize) {
    let threads = d.threads_mut(axis);
    let color = threads.last().map_or(0, |t| t.color);
    threads.resize(len.clamp(1, MAX_THREADS), Thread { set: 0, color });
}

pub fn set_shafts(d: &mut Draft, n: usize) {
    d.shafts = n.clamp(1, MAX_SHAFTS);
    let mask = low_bits(d.shafts);
    d.warp.iter_mut().for_each(|t| t.set &= mask);
    d.tieup.iter_mut().for_each(|s| *s &= mask);
    if d.mode == Mode::Liftplan {
        d.weft.iter_mut().for_each(|t| t.set &= mask);
    }
}

pub fn set_treadles(d: &mut Draft, n: usize) {
    d.treadles = n.clamp(1, MAX_SHAFTS);
    d.tieup.resize(d.treadles, 0);
    if d.mode == Mode::Treadled {
        let mask = low_bits(d.treadles);
        d.weft.iter_mut().for_each(|t| t.set &= mask);
    }
}

/// Weave as drawn in: the treadling follows the threading order.
pub fn treadle_as_drawn_in(d: &mut Draft) {
    let mask = low_bits(d.slots(Axis::Weft));
    let color = d.weft[0].color;
    let old: Vec<_> = d.weft.iter().map(|t| t.color).collect();
    d.weft = d
        .warp
        .iter()
        .enumerate()
        .map(|(i, t)| Thread {
            set: t.set & mask,
            color: old.get(i).copied().unwrap_or(color),
        })
        .collect();
}

/// Repeats a color order along the range.
pub fn color_sequence(d: &mut Draft, axis: Axis, range: Sel, colors: &[usize]) {
    if colors.is_empty() {
        return;
    }
    let r = resolve(d, axis, range);
    for (i, t) in d.threads_mut(axis)[r].iter_mut().enumerate() {
        t.color = colors[i % colors.len()];
    }
}

pub fn tieup_plain(d: &mut Draft) {
    for t in 0..d.treadles {
        d.tieup[t] = (0..d.shafts)
            .filter(|s| s % 2 == t % 2)
            .fold(0, |acc, s| acc | 1 << s);
    }
}

/// Parses a twill such as `2/2` or `3/1/1/3`: ups and downs alternating.
pub fn parse_twill(text: &str) -> Result<Vec<usize>, String> {
    let ratio: Vec<usize> = text
        .split('/')
        .map(|p| {
            p.trim()
                .parse()
                .ok()
                .filter(|n| (1..=MAX_SHAFTS).contains(n))
        })
        .collect::<Option<_>>()
        .ok_or("Write a twill as numbers like 2/2 or 3/1.")?;
    if !ratio.len().is_multiple_of(2) {
        return Err("A twill needs matching ups and downs, like 2/2.".into());
    }
    Ok(ratio)
}

pub fn tieup_twill(d: &mut Draft, ratio: &[usize]) -> Result<(), String> {
    let total: usize = ratio.iter().sum();
    if total == 0 || !d.shafts.is_multiple_of(total) {
        return Err(format!(
            "This twill repeats over {total} shafts, which does not divide evenly into {}.",
            d.shafts
        ));
    }
    let mut cycle = Vec::with_capacity(total);
    for (i, &n) in ratio.iter().enumerate() {
        cycle.extend(std::iter::repeat_n(i % 2 == 0, n));
    }
    for t in 0..d.treadles {
        d.tieup[t] = (0..d.shafts)
            .filter(|s| cycle[(s + total - t % total) % total])
            .fold(0, |acc, s| acc | 1 << s);
    }
    Ok(())
}

pub fn tieup_invert(d: &mut Draft) {
    let mask = low_bits(d.shafts);
    d.tieup.iter_mut().for_each(|s| *s = !*s & mask);
}

pub fn tieup_clear(d: &mut Draft) {
    d.tieup.iter_mut().for_each(|s| *s = 0);
}

/// Changes to a liftplan. The cloth does not change.
pub fn to_liftplan(d: &mut Draft) {
    if d.mode == Mode::Liftplan {
        return;
    }
    for p in 0..d.weft.len() {
        d.weft[p].set = d.named_shafts(p);
    }
    d.tieup = vec![0; d.treadles];
    d.mode = Mode::Liftplan;
}

/// Changes to a tie-up, one treadle per distinct lift. The cloth does not change.
pub fn to_treadled(d: &mut Draft) -> Result<(), String> {
    if d.mode == Mode::Treadled {
        return Ok(());
    }
    let mut lifts: Vec<u64> = Vec::new();
    let mut weft = d.weft.clone();
    for t in weft.iter_mut().filter(|t| t.set != 0) {
        let i = lifts.iter().position(|l| *l == t.set).unwrap_or_else(|| {
            lifts.push(t.set);
            lifts.len() - 1
        });
        if i >= MAX_SHAFTS {
            return Err(format!(
                "This liftplan uses more than {MAX_SHAFTS} different lifts, too many for a tie-up."
            ));
        }
        t.set = 1 << i;
    }
    d.treadles = d.treadles.max(lifts.len());
    lifts.resize(d.treadles, 0);
    d.tieup = lifts;
    d.weft = weft;
    d.mode = Mode::Treadled;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sets(d: &Draft, a: Axis) -> Vec<u64> {
        d.threads(a)
            .iter()
            .map(|t| t.set.trailing_zeros() as u64 + 1)
            .collect()
    }

    #[test]
    fn fills() {
        let mut d = Draft::new(4, 4, 8, 8);
        fill_point(&mut d, Axis::Warp, None);
        assert_eq!(sets(&d, Axis::Warp), [1, 2, 3, 4, 3, 2, 1, 2]);
        fill_straight(&mut d, Axis::Weft, Some(0..5), true);
        assert_eq!(sets(&d, Axis::Weft)[..5], [4, 3, 2, 1, 4]);
        shift(&mut d, Axis::Warp, None, 1);
        assert_eq!(sets(&d, Axis::Warp)[..4], [2, 3, 4, 1]);
    }

    #[test]
    fn one_shaft_point_fill_does_not_panic() {
        let mut d = Draft::new(1, 1, 3, 3);
        fill_point(&mut d, Axis::Warp, None);
        assert_eq!(sets(&d, Axis::Warp), [1, 1, 1]);
    }

    #[test]
    fn mirror_does_not_double_the_point() {
        let mut d = Draft::new(4, 4, 4, 4);
        fill_straight(&mut d, Axis::Warp, None, false);
        mirror(&mut d, Axis::Warp, None).unwrap();
        assert_eq!(sets(&d, Axis::Warp), [1, 2, 3, 4, 3, 2, 1]);
    }

    #[test]
    fn repeat_into_stays_in_step_both_ways_and_grows() {
        let mut d = Draft::new(4, 4, 8, 4);
        for (i, t) in d.warp[3..6].iter_mut().enumerate() {
            *t = Thread {
                set: 1 << i,
                color: i,
            };
        }
        let mut plain = d.clone();
        repeat_into(&mut d, Axis::Warp, 3..6, 0..10, true);
        assert_eq!(sets(&d, Axis::Warp), [1, 2, 3, 1, 2, 3, 1, 2, 3, 1]);
        assert_eq!(d.warp[8].color, 2);
        repeat_into(&mut plain, Axis::Warp, 3..6, 0..8, false);
        assert_eq!(plain.warp[1].set, 2);
        assert_eq!(plain.warp[1].color, 0);
    }

    #[test]
    fn adding_copies_inserts_and_respects_the_limit() {
        let mut d = Draft::new(4, 4, 4, 4);
        fill_straight(&mut d, Axis::Warp, None, false);
        add_copies(&mut d, Axis::Warp, 1..3, 2).unwrap();
        assert_eq!(sets(&d, Axis::Warp), [1, 2, 3, 2, 3, 2, 3, 4]);
        assert!(add_copies(&mut d, Axis::Warp, 0..8, usize::MAX).is_err());
        assert_eq!(d.warp.len(), 8);
    }

    #[test]
    fn deleting_everything_keeps_one_thread() {
        let mut d = Draft::new(4, 4, 4, 4);
        delete(&mut d, Axis::Warp, 0..4);
        assert_eq!(d.warp.len(), 1);
    }

    #[test]
    fn liftplan_conversion_preserves_cloth() {
        for rising in [true, false] {
            let mut d = Draft::sample();
            d.rising_shed = rising;
            d.weft[3].set = 0;
            let cloth = |d: &Draft| (0..d.weft.len()).map(|p| d.raised(p)).collect::<Vec<_>>();
            let before = cloth(&d);
            to_liftplan(&mut d);
            assert_eq!(cloth(&d), before);
            to_treadled(&mut d).unwrap();
            assert_eq!(cloth(&d), before);
        }
    }

    #[test]
    fn twill_parsing_and_fit() {
        assert!(parse_twill("2").is_err());
        assert!(parse_twill("2/x").is_err());
        assert!(parse_twill("0/2").is_err());
        let mut d = Draft::new(6, 4, 4, 4);
        assert!(tieup_twill(&mut d, &[2, 2]).is_err());
        tieup_twill(&mut d, &[2, 1]).unwrap();
        assert_eq!(d.tieup[0], 0b011011);
        assert_eq!(d.tieup[1], 0b110110);
    }

    #[test]
    fn shrinking_drops_bits_out_of_range() {
        let mut d = Draft::sample();
        set_shafts(&mut d, 4);
        set_treadles(&mut d, 2);
        assert!(d.warp.iter().all(|t| t.set < 16));
        assert!(d.weft.iter().all(|t| t.set < 4));
        assert_eq!(d.tieup.len(), 2);
    }
}
