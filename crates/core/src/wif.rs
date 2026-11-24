//! Reading and writing WIF, the weaving world's interchange format.
//!
//! The reader is forgiving: anything it can work around becomes a warning.
//! Sections it does not model are kept and written back.

use crate::draft::*;
use std::collections::BTreeMap;
use std::fmt::Write;

pub struct Import {
    pub draft: Draft,
    pub warnings: Vec<String>,
}

type Sections = Vec<ExtraSection>;

/// Section keys this program models; other keys in them are preserved.
const PARTIAL: &[(&str, &[&str])] = &[
    ("TEXT", &["title", "author"]),
    ("WEAVING", &["shafts", "treadles", "rising shed"]),
    ("WARP", &["threads", "color"]),
    ("WEFT", &["threads", "color"]),
];

/// Sections this program models completely.
const OWNED: &[&str] = &[
    "WIF",
    "CONTENTS",
    "NOTES",
    "THREADING",
    "TIEUP",
    "TREADLING",
    "LIFTPLAN",
    "COLOR PALETTE",
    "COLOR TABLE",
    "WARP COLORS",
    "WEFT COLORS",
];

fn decode(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.trim_start_matches('\u{feff}').to_owned(),
        // Older programs wrote the Windows code page; Latin-1 is close.
        Err(_) => bytes.iter().map(|b| *b as char).collect(),
    }
}

fn parse_ini(text: &str) -> Sections {
    let mut out: Sections = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.split(']').next()) {
            let name = name.trim().to_uppercase();
            out.push(ExtraSection {
                name,
                entries: Vec::new(),
            });
        } else if let (Some(section), Some((k, v))) = (out.last_mut(), line.split_once('=')) {
            section
                .entries
                .push((k.trim().to_owned(), v.trim().to_owned()));
        }
    }
    out
}

struct Reader {
    sections: Sections,
    warnings: Vec<String>,
}

impl Reader {
    fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.sections
            .iter()
            .filter(|s| s.name == section)
            .flat_map(|s| &s.entries)
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }

    fn number(&self, section: &str, key: &str) -> Option<usize> {
        numbers(self.get(section, key)?).first().copied()
    }

    /// Present, and not switched off in CONTENTS.
    fn has(&self, section: &str) -> bool {
        self.sections.iter().any(|s| s.name == section)
            && self.get("CONTENTS", section).and_then(parse_bool) != Some(false)
    }

    /// Numbered entries as zero-based index to values.
    fn table(&mut self, section: &str, limit: usize) -> BTreeMap<usize, Vec<usize>> {
        let mut out = BTreeMap::new();
        if !self.has(section) {
            return out;
        }
        let mut skipped = 0;
        for (k, v) in self
            .sections
            .iter()
            .filter(|s| s.name == section)
            .flat_map(|s| &s.entries)
        {
            match k.parse::<usize>() {
                Ok(i) if (1..=limit).contains(&i) => {
                    out.insert(i - 1, numbers(v));
                }
                _ => skipped += 1,
            }
        }
        if skipped > 0 {
            self.warnings.push(format!(
                "[{section}]: skipped {skipped} entries out of range."
            ));
        }
        out
    }

    /// Like `table`, with each value list packed into a bit set.
    fn sets(&mut self, section: &str, limit: usize, slots: usize) -> Vec<u64> {
        let mut out = vec![0; limit];
        let mut bad = 0;
        for (i, values) in self.table(section, limit) {
            // Zero is commonly written for "none".
            for v in values.into_iter().filter(|v| *v != 0) {
                if v <= slots {
                    out[i] |= 1 << (v - 1);
                } else {
                    bad += 1;
                }
            }
        }
        if bad > 0 {
            self.warnings
                .push(format!("[{section}]: ignored {bad} values above {slots}."));
        }
        out
    }

    /// Highest index used as a key or, with `values`, as a value.
    fn highest(&self, section: &str, values: bool) -> usize {
        self.sections
            .iter()
            .filter(|s| s.name == section)
            .flat_map(|s| &s.entries)
            .flat_map(|(k, v)| if values { numbers(v) } else { numbers(k) })
            .max()
            .unwrap_or(0)
    }
}

fn numbers(text: &str) -> Vec<usize> {
    let text = text.split(';').next().unwrap_or("");
    text.split(',')
        .filter_map(|p| p.trim().parse().ok())
        .collect()
}

fn parse_bool(text: &str) -> Option<bool> {
    match text.split(';').next()?.trim().to_lowercase().as_str() {
        "true" | "on" | "yes" | "1" => Some(true),
        "false" | "off" | "no" | "0" => Some(false),
        _ => None,
    }
}

pub fn read(bytes: &[u8]) -> Result<Import, String> {
    let mut r = Reader {
        sections: parse_ini(&decode(bytes)),
        warnings: Vec::new(),
    };
    if !["WIF", "WEAVING", "THREADING"]
        .iter()
        .any(|n| r.sections.iter().any(|s| s.name == *n))
    {
        return Err("This does not look like a WIF file.".into());
    }

    let size = |declared: Option<usize>, used: usize, max: usize, what: &str| {
        let n = declared.filter(|n| *n > 0).unwrap_or(used);
        match n {
            0 => Err(format!("The file does not say how many {what} it has.")),
            n if n > max => Err(format!(
                "The file has {n} {what}; the most supported is {max}."
            )),
            n => Ok(n),
        }
    };
    let ends = size(
        r.number("WARP", "Threads"),
        r.highest("THREADING", false),
        MAX_THREADS,
        "warp threads",
    )?;
    let used = r
        .highest("TREADLING", false)
        .max(r.highest("LIFTPLAN", false));
    let picks = size(
        r.number("WEFT", "Threads"),
        used,
        MAX_THREADS,
        "weft threads",
    )?;
    let used = r
        .highest("THREADING", true)
        .max(r.highest("TIEUP", true))
        .max(r.highest("LIFTPLAN", true));
    let shafts = size(r.number("WEAVING", "Shafts"), used, MAX_SHAFTS, "shafts")?;

    let has_treadling = r.has("TREADLING") && r.highest("TREADLING", true) > 0;
    let liftplan = r.has("LIFTPLAN") && !has_treadling;
    let treadles = if liftplan {
        r.number("WEAVING", "Treadles")
            .unwrap_or(0)
            .clamp(1, MAX_SHAFTS)
    } else {
        let used = r
            .highest("TREADLING", true)
            .max(r.highest("TIEUP", false))
            .max(1);
        size(
            r.number("WEAVING", "Treadles"),
            used,
            MAX_SHAFTS,
            "treadles",
        )?
    };

    let mut d = Draft::new(shafts, treadles, ends, picks);
    d.title = r.get("TEXT", "Title").unwrap_or("").to_owned();
    d.author = r.get("TEXT", "Author").unwrap_or("").to_owned();
    d.rising_shed = r
        .get("WEAVING", "Rising Shed")
        .and_then(parse_bool)
        .unwrap_or_else(|| {
            r.warnings
                .push("The file does not give a shed direction; assuming rising shed.".into());
            true
        });
    if r.has("NOTES") {
        let mut lines: Vec<(usize, String)> = r
            .sections
            .iter()
            .filter(|s| s.name == "NOTES")
            .flat_map(|s| &s.entries)
            .filter_map(|(k, v)| Some((k.parse().ok()?, v.clone())))
            .collect();
        lines.sort();
        d.notes = lines
            .into_iter()
            .map(|l| l.1)
            .collect::<Vec<_>>()
            .join("\n");
    }

    for (t, set) in d.warp.iter_mut().zip(r.sets("THREADING", ends, shafts)) {
        t.set = set;
    }
    let weft = if liftplan {
        d.mode = Mode::Liftplan;
        r.sets("LIFTPLAN", picks, shafts)
    } else {
        d.tieup = r.sets("TIEUP", treadles, shafts);
        r.sets("TREADLING", picks, treadles)
    };
    for (t, set) in d.weft.iter_mut().zip(weft) {
        t.set = set;
    }
    if has_treadling && r.has("LIFTPLAN") {
        let lifts = r.sets("LIFTPLAN", picks, shafts);
        if (0..picks).any(|p| lifts[p] != d.named_shafts(p)) {
            r.warnings.push(
                "The file has a liftplan that differs from its treadling; using the treadling."
                    .into(),
            );
        }
    }

    read_colors(&mut r, &mut d);

    for s in &r.sections {
        if OWNED.contains(&s.name.as_str()) {
            continue;
        }
        let known = PARTIAL
            .iter()
            .find(|(n, _)| *n == s.name)
            .map_or(&[][..], |(_, k)| k);
        let entries: Vec<_> = s
            .entries
            .iter()
            .filter(|(k, _)| !known.contains(&k.to_lowercase().as_str()))
            .cloned()
            .collect();
        if !entries.is_empty() {
            d.extras.push(ExtraSection {
                name: s.name.clone(),
                entries,
            });
        }
    }
    if d.extras
        .iter()
        .any(|s| s.name.ends_with("THICKNESS") || s.name.ends_with("SPACING"))
    {
        r.warnings.push(
            "Per-thread thickness or spacing is kept in the file but not shown or adjusted yet."
                .into(),
        );
    }
    Ok(Import {
        draft: d,
        warnings: r.warnings,
    })
}

fn read_colors(r: &mut Reader, d: &mut Draft) {
    let table = r.table("COLOR TABLE", MAX_COLORS);
    if table.is_empty() {
        return; // Keep the default palette and its contrasting defaults.
    }
    let range = r
        .get("COLOR PALETTE", "Range")
        .map(numbers)
        .unwrap_or_default();
    let (lo, hi) = match range[..] {
        [lo, hi] if hi > lo => (lo, hi),
        _ => (0, 255),
    };
    let scale = |v: usize| ((v.clamp(lo, hi) - lo) as f64 / (hi - lo) as f64 * 255.0).round() as u8;
    let count = table.keys().max().map_or(0, |m| m + 1);
    d.palette = vec![Rgb(128, 128, 128); count];
    for (i, v) in table {
        match v[..] {
            [red, green, blue] => d.palette[i] = Rgb(scale(red), scale(green), scale(blue)),
            _ => r
                .warnings
                .push(format!("[COLOR TABLE]: color {} is unreadable.", i + 1)),
        }
    }
    for (axis, header, section, fallback) in [
        (Axis::Warp, "WARP", "WARP COLORS", 1),
        (Axis::Weft, "WEFT", "WEFT COLORS", 2),
    ] {
        let default = r.number(header, "Color").unwrap_or(fallback);
        let len = d.threads(axis).len();
        let colors = r.table(section, len);
        for (i, t) in d.threads_mut(axis).iter_mut().enumerate() {
            let c = colors
                .get(&i)
                .and_then(|v| v.first())
                .copied()
                .unwrap_or(default);
            t.color = c.clamp(1, count) - 1;
        }
    }
}

fn line(text: &str) -> String {
    text.replace(['\r', '\n'], " ").trim().to_owned()
}

fn list(set: u64) -> String {
    bits(set)
        .map(|b| (b + 1).to_string())
        .collect::<Vec<_>>()
        .join(",")
}

fn numbered(values: impl Iterator<Item = u64>) -> Vec<(String, String)> {
    values
        .enumerate()
        .filter(|(_, set)| *set != 0)
        .map(|(i, set)| ((i + 1).to_string(), list(set)))
        .collect()
}

pub fn write(d: &Draft) -> String {
    let pair = |k: &str, v: String| (k.to_owned(), v);
    let mut out: Sections = Vec::new();
    let mut add = |name: &str, entries: Vec<(String, String)>| {
        out.push(ExtraSection {
            name: name.to_owned(),
            entries,
        });
    };

    let mut text = vec![pair("Title", line(&d.title))];
    if !d.author.trim().is_empty() {
        text.push(pair("Author", line(&d.author)));
    }
    add("TEXT", text);
    if !d.notes.is_empty() {
        add(
            "NOTES",
            d.notes
                .lines()
                .enumerate()
                .map(|(i, l)| pair(&(i + 1).to_string(), line(l)))
                .collect(),
        );
    }
    add(
        "WEAVING",
        vec![
            pair("Shafts", d.shafts.to_string()),
            pair("Treadles", d.treadles.to_string()),
            pair("Rising Shed", d.rising_shed.to_string()),
        ],
    );
    for (axis, name) in [(Axis::Warp, "WARP"), (Axis::Weft, "WEFT")] {
        let ts = d.threads(axis);
        add(
            name,
            vec![
                pair("Threads", ts.len().to_string()),
                pair("Color", (ts[0].color + 1).to_string()),
            ],
        );
    }
    add(
        "COLOR PALETTE",
        vec![
            pair("Entries", d.palette.len().to_string()),
            pair("Form", "RGB".into()),
            pair("Range", "0,255".into()),
        ],
    );
    add(
        "COLOR TABLE",
        d.palette
            .iter()
            .enumerate()
            .map(|(i, c)| pair(&(i + 1).to_string(), format!("{},{},{}", c.0, c.1, c.2)))
            .collect(),
    );
    add("THREADING", numbered(d.warp.iter().map(|t| t.set)));
    match d.mode {
        Mode::Treadled => {
            add("TIEUP", numbered(d.tieup.iter().copied()));
            add("TREADLING", numbered(d.weft.iter().map(|t| t.set)));
        }
        Mode::Liftplan => add("LIFTPLAN", numbered(d.weft.iter().map(|t| t.set))),
    }
    for (axis, name) in [(Axis::Warp, "WARP COLORS"), (Axis::Weft, "WEFT COLORS")] {
        add(
            name,
            d.threads(axis)
                .iter()
                .enumerate()
                .map(|(i, t)| pair(&(i + 1).to_string(), (t.color + 1).to_string()))
                .collect(),
        );
    }

    for extra in &d.extras {
        // Per-thread data must not outlive its threads.
        let limit = if extra.name.starts_with("WARP ") {
            d.warp.len()
        } else if extra.name.starts_with("WEFT ") {
            d.weft.len()
        } else {
            usize::MAX
        };
        let entries = extra
            .entries
            .iter()
            .filter(|(k, _)| k.parse::<usize>().map_or(true, |i| i <= limit))
            .cloned();
        match out.iter_mut().find(|s| s.name == extra.name) {
            Some(s) => s.entries.extend(entries),
            None => out.push(ExtraSection {
                name: extra.name.clone(),
                entries: entries.collect(),
            }),
        }
    }

    let mut s = String::from(
        "[WIF]\r\nVersion=1.1\r\nDate=April 20, 1997\r\nDevelopers=wif@mhsoft.com\r\n\
         Source Program=Weftover\r\n",
    );
    let _ = write!(
        s,
        "Source Version={}\r\n\r\n[CONTENTS]\r\n",
        env!("CARGO_PKG_VERSION")
    );
    for section in &out {
        let _ = write!(s, "{}=true\r\n", section.name);
    }
    for section in &out {
        let _ = write!(s, "\r\n[{}]\r\n", section.name);
        for (k, v) in &section.entries {
            let _ = write!(s, "{k}={v}\r\n");
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(d: &Draft) {
        let import = read(write(d).as_bytes()).unwrap();
        assert_eq!(import.draft, *d);
    }

    #[test]
    fn round_trips() {
        let mut d = Draft::sample();
        d.author = "Zoë".into();
        d.notes = "first\n\nthird = with equals; and semicolon".into();
        d.warp[2].set = 0b101;
        d.warp[5].set = 0;
        d.weft[4].color = 6;
        d.rising_shed = false;
        round_trip(&d);
        crate::ops::to_liftplan(&mut d);
        round_trip(&d);
    }

    #[test]
    fn blank_draft_round_trips() {
        round_trip(&Draft::new(4, 6, 10, 10));
    }

    const FOREIGN: &str = "; made elsewhere\n[wif]\nVersion=1.1\n[CONTENTS]\nthreading=yes\n\
        [Weaving]\nRising Shed=1\nTreadles=2\nShafts=2\n[WARP]\nThreads=3\nUnits=centimeters\n\
        Color=2\n[WEFT]\nThreads=2\n[THREADING]\n1=1\n2=2\n3=0\n[TIEUP]\n1=1\n2=2,9\n\
        [TREADLING]\n1=1\n2=2\n9=1\n[COLOR PALETTE]\nRange=0,999\n[COLOR TABLE]\n1=0,0,0\n\
        2=999,0,0 ; red\n[WARP SPACING]\n1=0.5\n3=0.7\n[PRIVATE ACME STUFF]\nkey=value\n";

    #[test]
    fn reads_foreign_file_and_keeps_extras() {
        let i = read(FOREIGN.as_bytes()).unwrap();
        let d = &i.draft;
        assert_eq!(d.warp.iter().map(|t| t.set).collect::<Vec<_>>(), [1, 2, 0]);
        assert_eq!(d.palette[1], Rgb(255, 0, 0));
        assert_eq!((d.warp[0].color, d.weft[0].color), (1, 1));
        assert!(i.warnings.iter().any(|w| w.contains("TIEUP")));
        assert!(i.warnings.iter().any(|w| w.contains("TREADLING")));
        let mut shorter = d.clone();
        crate::ops::resize(&mut shorter, Axis::Warp, 2);
        let text = write(&shorter);
        assert!(text.contains("[PRIVATE ACME STUFF]\r\nkey=value"));
        assert!(text.contains("Units=centimeters"));
        assert!(text.contains("1=0.5") && !text.contains("3=0.7"));
        round_trip(d);
    }

    #[test]
    fn liftplan_only_file_with_zero_treadles() {
        let t = "[WIF]\n[WEAVING]\nShafts=4\nTreadles=0\n[WARP]\nThreads=1\n[WEFT]\nThreads=2\n\
                 [THREADING]\n1=1\n[LIFTPLAN]\n1=1,3\n2=2,4\n";
        let d = read(t.as_bytes()).unwrap().draft;
        assert_eq!(d.mode, Mode::Liftplan);
        assert_eq!(d.weft[0].set, 0b0101);
    }

    #[test]
    fn bad_input_is_an_error_not_a_panic() {
        assert!(read(b"hello").is_err());
        assert!(read(b"\xff\xfe\x00").is_err());
        assert!(read(b"[WIF]\n[WARP]\nThreads=99999999999\n").is_err());
        assert!(
            read(b"[WIF]\n[WEAVING]\nShafts=65\n[WARP]\nThreads=1\n[WEFT]\nThreads=1\n").is_err()
        );
        assert!(read(b"[THREADING]\n1=1\n[TREADLING]\n1=1\n[COLOR TABLE]\n1=5\n").is_ok());
    }
}
