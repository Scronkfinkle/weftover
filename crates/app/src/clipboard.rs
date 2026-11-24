//! Threads as plain text, so copy and paste works between windows.

use weftover_core::draft::{MAX_THREADS, bits};
use weftover_core::{Axis, Thread};

const HEADER: &str = "weftover";

pub fn to_text(axis: Axis, threads: &[Thread]) -> String {
    let name = if axis == Axis::Warp { "warp" } else { "weft" };
    let mut s = format!("{HEADER} {name}\n");
    for t in threads {
        let set: Vec<_> = bits(t.set).map(|b| (b + 1).to_string()).collect();
        let set = if set.is_empty() {
            "-".into()
        } else {
            set.join("+")
        };
        s += &format!("{set} {}\n", t.color + 1);
    }
    s
}

pub fn from_text(text: &str) -> Option<(Axis, Vec<Thread>)> {
    let mut lines = text.lines();
    let axis = match lines.next()?.trim().strip_prefix(HEADER)?.trim() {
        "warp" => Axis::Warp,
        "weft" => Axis::Weft,
        _ => return None,
    };
    let threads = lines
        .take(MAX_THREADS + 1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (set, color) = l.trim().split_once(' ')?;
            let mut mask = 0;
            if set != "-" {
                for n in set.split('+') {
                    let n: u32 = n.parse().ok().filter(|n| (1..=64).contains(n))?;
                    mask |= 1 << (n - 1);
                }
            }
            let color = color.parse::<usize>().ok()?.checked_sub(1)?;
            Some(Thread { set: mask, color })
        })
        .collect::<Option<Vec<_>>>()?;
    (!threads.is_empty()).then_some((axis, threads))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_rejects_junk() {
        let t = vec![
            Thread {
                set: 0b101,
                color: 3,
            },
            Thread { set: 0, color: 0 },
        ];
        assert_eq!(from_text(&to_text(Axis::Weft, &t)), Some((Axis::Weft, t)));
        assert_eq!(from_text("hello"), None);
        assert_eq!(from_text("weftover warp\n65 1\n"), None);
        assert_eq!(from_text("weftover warp\n1 0\n"), None);
    }
}
