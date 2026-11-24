//! Bracketed thread sequences, the shorthand weavers write by hand.
//!
//! `1-4, 3x(5-8, 7, 6), 1+3, 0`: runs, nested repeats, several shafts on one
//! thread, and a blank thread.

use crate::draft::{MAX_THREADS, bits};
use std::iter::Peekable;
use std::str::CharIndices;

const MAX_DEPTH: usize = 16;

type Items = Vec<Vec<usize>>;

struct Parser<'a> {
    chars: Peekable<CharIndices<'a>>,
    /// Largest number allowed.
    max: usize,
}

/// Parses to one list of 1-based numbers per thread; blanks are empty lists.
pub fn parse(text: &str, max: usize) -> Result<Items, String> {
    let mut p = Parser {
        chars: text.char_indices().peekable(),
        max,
    };
    let out = p.items(0)?;
    if p.chars.peek().is_some() {
        return Err("There is a ) without a matching (.".into());
    }
    if out.is_empty() {
        return Err("Write some numbers, like 1-4 or 3x(1-4, 3, 2).".into());
    }
    Ok(out)
}

/// Parses to bit sets, ready to use as thread assignments.
pub fn parse_sets(text: &str, max: usize) -> Result<Vec<u64>, String> {
    Ok(parse(text, max)?
        .into_iter()
        .map(|t| t.into_iter().fold(0, |acc, n| acc | 1 << (n - 1)))
        .collect())
}

impl Parser<'_> {
    fn peek(&mut self) -> Option<char> {
        self.chars.peek().map(|c| c.1)
    }

    fn eat(&mut self, options: &[char]) -> bool {
        let found = self.peek().is_some_and(|c| options.contains(&c));
        if found {
            self.chars.next();
        }
        found
    }

    fn spaces(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.chars.next();
        }
    }

    fn number(&mut self) -> Result<usize, String> {
        let mut digits = String::new();
        while let Some(c) = self.peek().filter(char::is_ascii_digit) {
            digits.push(c);
            self.chars.next();
        }
        match (digits.parse(), self.peek()) {
            (Ok(n), _) => Ok(n),
            (Err(_), _) if !digits.is_empty() => Err(format!("{digits} is too large.")),
            (Err(_), Some(c)) => Err(format!("Expected a number but found “{c}”.")),
            (Err(_), None) => Err("This ends where a number was expected.".into()),
        }
    }

    fn check(&self, n: usize) -> Result<usize, String> {
        if (1..=self.max).contains(&n) {
            Ok(n)
        } else {
            Err(format!("{n} is not between 1 and {}.", self.max))
        }
    }

    fn items(&mut self, depth: usize) -> Result<Items, String> {
        let mut out = Items::new();
        loop {
            while self.peek().is_some_and(|c| c.is_whitespace() || c == ',') {
                self.chars.next();
            }
            match self.peek() {
                None | Some(')') => return Ok(out),
                Some('(') => {
                    let group = self.group(depth)?;
                    self.spaces();
                    let times = if self.eat(&['x', 'X', '×', '*']) {
                        self.spaces();
                        self.number()?
                    } else {
                        1
                    };
                    extend(&mut out, &group, times)?;
                }
                _ => self.thread(depth, &mut out)?,
            }
        }
    }

    fn group(&mut self, depth: usize) -> Result<Items, String> {
        if depth >= MAX_DEPTH {
            return Err("The brackets are nested too deeply.".into());
        }
        self.eat(&['(']);
        let group = self.items(depth + 1)?;
        if !self.eat(&[')']) {
            return Err("There is a ( without a matching ).".into());
        }
        if self.peek().is_some_and(|c| c.is_ascii_digit()) {
            return Err("After a ), write x before the number of repeats.".into());
        }
        Ok(group)
    }

    fn thread(&mut self, depth: usize, out: &mut Items) -> Result<(), String> {
        let n = self.number()?;
        // `3(…)` and `3x(…)` repeat; `3 (…)` is thread 3 and then a group.
        if self.peek() == Some('(') {
            let group = self.group(depth)?;
            return extend(out, &group, n);
        }
        self.spaces();
        if self.eat(&['x', 'X', '×', '*']) {
            self.spaces();
            if self.peek() != Some('(') {
                return Err("After x, put what to repeat in brackets, like 3x(1-4).".into());
            }
            let group = self.group(depth)?;
            return extend(out, &group, n);
        }
        if self.eat(&['-', '–']) {
            self.spaces();
            let (a, b) = (self.check(n)?, self.number()?);
            let b = self.check(b)?;
            let run: Items = if a <= b {
                (a..=b).map(|i| vec![i]).collect()
            } else {
                (b..=a).rev().map(|i| vec![i]).collect()
            };
            return extend(out, &run, 1);
        }
        if n == 0 {
            return extend(out, &[Vec::new()], 1);
        }
        let mut set = vec![self.check(n)?];
        while self.eat(&['+']) {
            self.spaces();
            let next = self.number()?;
            let next = self.check(next)?;
            if !set.contains(&next) {
                set.push(next);
            }
        }
        extend(out, &[set], 1)
    }
}

fn extend(out: &mut Items, items: &[Vec<usize>], times: usize) -> Result<(), String> {
    if items.len().saturating_mul(times).saturating_add(out.len()) > MAX_THREADS {
        return Err(format!("That makes more than {MAX_THREADS} threads."));
    }
    for _ in 0..times {
        out.extend_from_slice(items);
        if items.is_empty() {
            break;
        }
    }
    Ok(())
}

/// Length of the shortest unit that, repeated, gives the whole. The last
/// repeat may be partial. `None` unless it fits at least twice.
pub fn period<T: PartialEq>(items: &[T]) -> Option<usize> {
    let n = items.len();
    let mut border = vec![0; n];
    for i in 1..n {
        let mut k = border[i - 1];
        while k > 0 && items[i] != items[k] {
            k = border[k - 1];
        }
        border[i] = if items[i] == items[k] { k + 1 } else { 0 };
    }
    let p = n - border.last()?;
    (p * 2 <= n).then_some(p)
}

/// Writes thread assignments in the notation `parse_sets` reads.
pub fn format(sets: &[u64]) -> String {
    if let Some(p) = period(sets) {
        let (times, rest) = (sets.len() / p, sets.len() % p);
        let mut s = format!("{times}x({})", runs(&sets[..p]));
        if rest > 0 {
            s += ", ";
            s += &runs(&sets[..rest]);
        }
        return s;
    }
    runs(sets)
}

fn runs(sets: &[u64]) -> String {
    let single = |i: usize| {
        let s: u64 = *sets.get(i)?;
        s.is_power_of_two().then(|| s.trailing_zeros() as i64 + 1)
    };
    let mut parts = Vec::new();
    let mut i = 0;
    while i < sets.len() {
        let mut j = i + 1;
        if let (Some(a), Some(b)) = (single(i), single(i + 1))
            && (b - a).abs() == 1
        {
            let mut last = b;
            while single(j + 1) == Some(last + b - a) {
                last += b - a;
                j += 1;
            }
            if j - i >= 2 {
                parts.push(format!("{a}-{last}"));
                i = j + 1;
                continue;
            }
        }
        let names: Vec<_> = bits(sets[i]).map(|b| (b + 1).to_string()).collect();
        parts.push(if names.is_empty() {
            "0".into()
        } else {
            names.join("+")
        });
        i += 1;
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(text: &str) -> Vec<usize> {
        parse(text, 8)
            .unwrap()
            .into_iter()
            .map(|t| t.first().copied().unwrap_or(0))
            .collect()
    }

    #[test]
    fn notation() {
        assert_eq!(flat("1-4, 3 2"), [1, 2, 3, 4, 3, 2]);
        assert_eq!(flat("4-1"), [4, 3, 2, 1]);
        assert_eq!(flat("2x(1 2) 8"), [1, 2, 1, 2, 8]);
        assert_eq!(flat("2 x (1 2)"), [1, 2, 1, 2]);
        assert_eq!(flat("2(1 2)"), [1, 2, 1, 2]);
        assert_eq!(flat("5 (1 2) x 2"), [5, 1, 2, 1, 2]);
        assert_eq!(flat("2x(1, 2x(3))"), [1, 3, 3, 1, 3, 3]);
        assert_eq!(flat("1, 0, 2"), [1, 0, 2]);
        assert_eq!(parse_sets("1+3", 8).unwrap(), [0b101]);
    }

    #[test]
    fn mistakes_are_explained_and_bombs_refused() {
        for bad in [
            "",
            "9",
            "1-9",
            "0-3",
            "(1",
            "1)",
            "3x1",
            "(1)3",
            "a",
            "1-",
            "()",
            "9999x(9999x(1))",
            "99999999999999999999x(1)",
            "99999999999x()",
        ] {
            assert!(parse(bad, 8).is_err(), "{bad}");
        }
        assert!(parse(&"(".repeat(10_000), 8).is_err());
    }

    #[test]
    fn period_detection() {
        assert_eq!(period(&[1, 2, 3, 1, 2, 3, 1]), Some(3));
        assert_eq!(period(&[1, 2, 3, 1]), None);
        assert_eq!(period(&[7, 7, 7]), Some(1));
        assert_eq!(period::<u8>(&[]), None);
    }

    #[test]
    fn format_round_trips() {
        for text in [
            "1-4, 3, 2",
            "8-1",
            "25x(1-4, 3, 2)",
            "3x(1-8), 1-5",
            "1+3, 0, 2, 2, 1",
            "9x(1)",
            "1, 2",
        ] {
            let sets = parse_sets(text, 8).unwrap();
            assert_eq!(parse_sets(&format(&sets), 8).unwrap(), sets, "{text}");
        }
        assert_eq!(
            format(&parse_sets("25x(1-4,3,2)", 8).unwrap()),
            "25x(1-4, 3, 2)"
        );
    }
}
