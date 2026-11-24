//! Facts a weaver needs before warping.

use crate::draft::*;

/// Number of ends on each shaft, i.e. heddles needed.
pub fn heddles(d: &Draft) -> Vec<usize> {
    (0..d.shafts)
        .map(|s| d.warp.iter().filter(|t| t.set >> s & 1 == 1).count())
        .collect()
}

/// Thread counts by palette index as `(color, ends, picks)`, unused omitted.
pub fn color_counts(d: &Draft) -> Vec<(usize, usize, usize)> {
    (0..d.palette.len())
        .map(|c| {
            let n = |ts: &[Thread]| ts.iter().filter(|t| t.color == c).count();
            (c, n(&d.warp), n(&d.weft))
        })
        .filter(|(_, e, p)| e + p > 0)
        .collect()
}

/// Longest float seen on either face, as `(warp, weft)` thread counts.
pub fn longest_floats(d: &Draft) -> (usize, usize) {
    let raised: Vec<u64> = (0..d.weft.len()).map(|p| d.raised(p)).collect();
    let warp = d
        .warp
        .iter()
        .map(|t| longest_run(raised.iter().map(|r| t.set & r != 0)));
    let weft = raised
        .iter()
        .map(|r| longest_run(d.warp.iter().map(move |t| t.set & r != 0)));
    (warp.max().unwrap_or(0), weft.max().unwrap_or(0))
}

/// Like [`longest_floats`], but as if the draft repeated forever both ways.
/// A thread that never interlaces floats for `usize::MAX`.
pub fn longest_floats_repeating(d: &Draft) -> (usize, usize) {
    let raised: Vec<u64> = (0..d.weft.len()).map(|p| d.raised(p)).collect();
    let warp = d
        .warp
        .iter()
        .map(|t| cyclic_run(raised.iter().map(|r| t.set & r != 0)));
    let weft = raised
        .iter()
        .map(|r| cyclic_run(d.warp.iter().map(move |t| t.set & r != 0)));
    (warp.max().unwrap_or(0), weft.max().unwrap_or(0))
}

fn cyclic_run(cells: impl Iterator<Item = bool> + Clone) -> usize {
    let mut rest = cells.clone();
    let first = rest.next();
    if rest.all(|c| Some(c) == first) {
        return usize::MAX;
    }
    longest_run(cells.clone().chain(cells))
}

/// How many cloths the draft falls apart into: 1 if it hangs together, 2 for
/// a double weave with separate layers, and so on. A thread that only floats
/// counts as a layer by itself.
///
/// Draw an arrow from the upper thread to the lower one at every crossing. A
/// group of threads is inseparable exactly when arrows lead from each of its
/// threads to every other, so the layers are the strongly connected
/// components (Kosaraju's algorithm). Identical threads are taken together
/// and arrows are worked out on demand, so memory use stays small.
pub fn layers(d: &Draft) -> usize {
    let warp = classes(d.warp.iter().map(|t| t.set));
    let weft = classes((0..d.weft.len()).map(|p| d.raised(p)));
    let (ends, total) = (warp.len(), warp.len() + weft.len());

    // Crossings between `node` and the other axis, where `node` is on top
    // (or underneath). `from` is where the last search stopped.
    let next = |node: usize, on_top: bool, from: usize, seen: &[bool]| {
        if node < ends {
            (from.max(ends)..total)
                .find(|o| !seen[*o] && (warp[node].0 & weft[o - ends].0 != 0) == on_top)
        } else {
            (from..ends).find(|o| !seen[*o] && (warp[*o].0 & weft[node - ends].0 == 0) == on_top)
        }
    };
    // Adds everything reachable from `root` to `done`, deepest first.
    let visit = |root: usize, on_top: bool, seen: &mut [bool], done: &mut Vec<usize>| {
        let mut stack = vec![(root, 0)];
        seen[root] = true;
        while let Some(top) = stack.last_mut() {
            if let Some(o) = next(top.0, on_top, top.1, seen) {
                top.1 = o + 1;
                seen[o] = true;
                stack.push((o, 0));
            } else {
                done.push(top.0);
                stack.pop();
            }
        }
    };

    let mut order = Vec::with_capacity(total);
    let mut seen = vec![false; total];
    for root in 0..total {
        if !seen[root] {
            visit(root, true, &mut seen, &mut order);
        }
    }
    seen.fill(false);
    let mut count = 0;
    let mut group = Vec::new();
    for root in order.into_iter().rev() {
        if seen[root] {
            continue;
        }
        group.clear();
        visit(root, false, &mut seen, &mut group);
        // Identical threads never cross each other, so a class on its own is
        // that many loose threads.
        count += match group[..] {
            [only] if only < ends => warp[only].1,
            [only] => weft[only - ends].1,
            _ => 1,
        };
    }
    count
}

/// Distinct masks with how often each occurs.
fn classes(masks: impl Iterator<Item = u64>) -> Vec<(u64, usize)> {
    let mut masks: Vec<_> = masks.collect();
    masks.sort_unstable();
    masks
        .chunk_by(|a, b| a == b)
        .map(|c| (c[0], c.len()))
        .collect()
}

fn longest_run(cells: impl Iterator<Item = bool>) -> usize {
    let (mut best, mut run, mut last) = (0, 0, None);
    for c in cells {
        run = if last == Some(c) { run + 1 } else { 1 };
        last = Some(c);
        best = best.max(run);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_weave_floats_are_one() {
        let mut d = Draft::new(2, 2, 10, 10);
        crate::ops::fill_straight(&mut d, Axis::Warp, None, false);
        crate::ops::fill_straight(&mut d, Axis::Weft, None, false);
        crate::ops::tieup_plain(&mut d);
        assert_eq!(longest_floats(&d), (1, 1));
        assert_eq!(heddles(&d), [5, 5]);
        assert_eq!(color_counts(&d), [(0, 10, 0), (1, 0, 10)]);
    }

    #[test]
    fn twill_floats() {
        let mut d = Draft::new(4, 4, 16, 16);
        crate::ops::fill_straight(&mut d, Axis::Warp, None, false);
        crate::ops::fill_straight(&mut d, Axis::Weft, None, false);
        crate::ops::tieup_twill(&mut d, &[3, 1]).unwrap();
        assert_eq!(longest_floats(&d), (3, 3));
    }

    /// Layers by transitive closure over every thread.
    fn layers_slowly(d: &Draft) -> usize {
        let (e, n) = (d.warp.len(), d.warp.len() + d.weft.len());
        let mut reach = vec![vec![false; n]; n];
        for i in 0..e * d.weft.len() {
            let (end, pick) = (i % e, i / e);
            let up = d.warp_up(end, pick);
            reach[end][e + pick] = up;
            reach[e + pick][end] = !up;
        }
        for k in 0..n {
            for i in 0..n {
                for j in 0..n {
                    reach[i][j] |= reach[i][k] && reach[k][j];
                }
            }
        }
        // A thread starts a new component unless an earlier one shares it.
        (0..n)
            .filter(|i| !(0..*i).any(|j| reach[*i][j] && reach[j][*i]))
            .count()
    }

    /// A small repeatable random sequence.
    fn random(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    #[test]
    fn layers_agree_with_brute_force_on_random_drafts() {
        let mut state = 0x9E37_79B9_7F4A_7C15;
        let mut r = |n: usize| (random(&mut state) >> 20) as usize % n;
        let mut kinds = [0; 5];
        for i in 0..4000 {
            let shafts = 1 + r(6);
            let mut d = Draft::new(shafts, shafts, 1 + r(9), 1 + r(9));
            d.mode = Mode::Liftplan;
            d.rising_shed = r(2) == 0;
            for t in &mut d.warp {
                t.set = if i % 2 == 0 {
                    1 << r(shafts)
                } else {
                    r(1 << shafts) as u64
                };
            }
            for t in &mut d.weft {
                t.set = r(1 << shafts) as u64;
            }
            let n = layers(&d);
            assert_eq!(n, layers_slowly(&d), "{d:?}");
            kinds[n.min(4)] += 1;
        }
        assert!(kinds[1..].iter().all(|k| *k > 50), "{kinds:?}");
    }

    #[test]
    fn layers_are_quick_on_the_largest_drafts() {
        // Every thread different, a warp that is never on top, and two cloths.
        let mut state = 88172645463325252;
        let mut d = Draft::new(64, 64, MAX_THREADS, MAX_THREADS);
        d.mode = Mode::Liftplan;
        let start = std::time::Instant::now();
        assert_eq!(layers(&d), 2 * MAX_THREADS);
        for (i, t) in d.warp.iter_mut().chain(d.weft.iter_mut()).enumerate() {
            t.set = random(&mut state) & random(&mut state) & random(&mut state) | 1 << (i % 64);
        }
        assert_eq!(layers(&d), 1);
        for (i, t) in d.warp.iter_mut().enumerate() {
            let half = if i % 2 == 0 {
                0xFFFF_FFFF
            } else {
                !0xFFFF_FFFF
            };
            t.set &= half;
        }
        layers(&d);
        assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
    }

    #[test]
    fn repeating_floats_wrap_around() {
        let mut d = Draft::new(2, 1, 4, 4);
        d.mode = Mode::Liftplan;
        for (t, s) in d.warp.iter_mut().zip([1, 2, 2, 1]) {
            t.set = s;
        }
        for (t, s) in d.weft.iter_mut().zip([1, 1, 2, 1]) {
            t.set = s;
        }
        assert_eq!(longest_floats(&d), (2, 2));
        assert_eq!(longest_floats_repeating(&d), (3, 2));
        d.weft[2].set = 1;
        assert_eq!(longest_floats_repeating(&d).0, usize::MAX);
    }
}
