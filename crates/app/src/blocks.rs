//! Named blocks: pieces of threading, treadling or whole cloth kept for use in
//! any draft. Each is an ordinary WIF file, so other programs can read it too.

use crate::app::App;
use crate::disk;
use crate::theme::{heading, palette, primary, strong};
use eframe::egui::{self, Button, Frame, TextEdit, TextureHandle, Vec2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use weftover_core::draft::{bits, low_bits};
use weftover_core::render::{self, View};
use weftover_core::{Axis, Draft, Mode, compose, ops, wif};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Cloth,
    Threading,
    Treadling,
}

impl Kind {
    const ALL: [Self; 3] = [Self::Cloth, Self::Threading, Self::Treadling];

    /// Part of the file name, so the kind survives without private WIF keys.
    fn tag(self) -> &'static str {
        match self {
            Self::Cloth => "cloth",
            Self::Threading => "threading",
            Self::Treadling => "treadling",
        }
    }
}

#[derive(Clone)]
pub struct Block {
    pub kind: Kind,
    pub draft: Draft,
    path: PathBuf,
}

impl Block {
    fn about(&self) -> String {
        let (ends, picks) = (self.draft.warp.len(), self.draft.weft.len());
        match self.kind {
            Kind::Cloth => format!("Cloth, {ends} × {picks}"),
            Kind::Threading => format!("Threading, {ends} ends"),
            Kind::Treadling => format!("Treadling, {picks} picks"),
        }
    }

    fn write(&self) -> Result<(), String> {
        disk::write(&self.path, wif::write(&self.draft).as_bytes())
    }
}

#[derive(Default)]
pub struct Blocks {
    dir: Option<PathBuf>,
    pub list: Vec<Block>,
    pub name: String,
    pub colors: bool,
    /// The name is about to be typed.
    pub ask_name: bool,
    /// The last one deleted, in case that was a slip.
    deleted: Option<Block>,
    pictures: HashMap<PathBuf, TextureHandle>,
}

impl Blocks {
    pub fn load(dir: Option<&Path>) -> Self {
        let dir = dir.map(|d| d.join("blocks"));
        let mut list: Vec<Block> = dir
            .iter()
            .flat_map(|d| disk::list(d))
            .filter_map(|path| {
                let name = path.file_name()?.to_str()?.to_owned();
                let kind = Kind::ALL
                    .into_iter()
                    .find(|k| name.ends_with(&format!(".{}.wif", k.tag())))?;
                let draft = wif::read(&disk::read(&path).ok()?).ok()?.draft;
                Some(Block { kind, draft, path })
            })
            .collect();
        list.sort_by_key(|b| b.draft.title.to_lowercase());
        Self {
            dir,
            list,
            colors: true,
            ..Default::default()
        }
    }

    pub fn add(&mut self, name: &str, kind: Kind, mut draft: Draft) -> Result<(), String> {
        let dir = self
            .dir
            .as_ref()
            .ok_or("There is nowhere to keep blocks.")?;
        draft.title = name.to_owned();
        draft.notes.clear();
        draft.extras.clear();
        let path = (1..)
            .map(|n| dir.join(format!("block-{n}.{}.wif", kind.tag())))
            .find(|p| !disk::exists(p))
            .expect("there is always another number");
        let block = Block { kind, draft, path };
        block.write()?;
        self.list.push(block);
        self.list.sort_by_key(|b| b.draft.title.to_lowercase());
        Ok(())
    }

    fn delete(&mut self, at: usize) -> Result<(), String> {
        disk::remove(&self.list[at].path)
            .map_err(|e| format!("Could not delete the block: {e}"))?;
        self.pictures.remove(&self.list[at].path);
        self.deleted = Some(self.list.remove(at));
        Ok(())
    }

    fn restore(&mut self) -> Result<(), String> {
        let Some(b) = self.deleted.take() else {
            return Ok(());
        };
        self.add(&b.draft.title.clone(), b.kind, b.draft)
    }

    fn picture(&mut self, ctx: &egui::Context, at: usize) -> egui::TextureId {
        let b = &self.list[at];
        self.pictures
            .entry(b.path.clone())
            .or_insert_with(|| {
                let d = &b.draft;
                let (ends, picks) = (d.warp.len().min(36), d.weft.len().min(36));
                let cell = (144 / ends.max(picks)).clamp(4, 24);
                let img = render::drawdown(d, View::Cloth, false, 0..ends, 0..picks, cell);
                let img = egui::ColorImage::from_rgb([img.width, img.height], &img.rgb);
                ctx.load_texture("block", img, egui::TextureOptions::LINEAR)
            })
            .id()
    }
}

/// Puts a threading or treadling block over the range, repeating it.
pub fn place_threads(
    d: &mut Draft,
    b: &Block,
    range: std::ops::Range<usize>,
    colors: bool,
) -> Result<(), String> {
    let axis = match b.kind {
        Kind::Treadling => Axis::Weft,
        _ => Axis::Warp,
    };
    if axis == Axis::Weft && d.mode != b.draft.mode {
        return Err(match b.draft.mode {
            Mode::Treadled => "That block is a treadling, and this draft is a liftplan.".into(),
            Mode::Liftplan => "That block is a liftplan, and this draft has treadles.".into(),
        });
    }
    let from = b.draft.threads(axis);
    let used = from.iter().fold(0, |acc, t| acc | t.set);
    let need = bits(used).last().map_or(0, |s| s + 1);
    if need > d.slots(axis) {
        match (axis, d.mode) {
            (Axis::Weft, Mode::Treadled) => ops::set_treadles(d, need),
            _ => ops::set_shafts(d, need),
        }
    }
    debug_assert_eq!(used & !low_bits(d.slots(axis)), 0);
    for (i, at) in range.enumerate() {
        let t = from[i % from.len()];
        d.threads_mut(axis)[at].set = t.set;
        if colors {
            let c = weftover_core::structures::place(d, b.draft.color(t.color));
            d.threads_mut(axis)[at].color = c;
        }
    }
    Ok(())
}

impl App {
    pub fn blocks_tab(&mut self, ui: &mut egui::Ui) {
        let s = self.ed.selection.clone();
        heading(ui, "Save the selection");
        let kind = match (&s.warp, &s.weft) {
            (Some(_), Some(_)) => Some((Kind::Cloth, "Saves this block of cloth")),
            (Some(_), None) => Some((Kind::Threading, "Saves this threading")),
            (None, Some(_)) => Some((Kind::Treadling, "Saves this treadling")),
            _ => None,
        };
        ui.horizontal(|ui| {
            let width = ui.available_width() - 78.0;
            let r = ui.add_enabled(
                kind.is_some(),
                TextEdit::singleline(&mut self.blocks.name)
                    .hint_text("Name, like Star or Border A")
                    .desired_width(width)
                    .margin(Vec2::new(8.0, 6.0)),
            );
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Block name"));
            if std::mem::take(&mut self.blocks.ask_name) {
                r.request_focus();
            }
            let name = self.blocks.name.trim().to_owned();
            let ok = kind.is_some() && !name.is_empty();
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let save = ui.add_enabled(ok, Button::new("Save it")).clicked();
            if let (true, Some((kind, _))) = (ok && (save || enter), kind) {
                let d = self.doc.draft();
                let ends = s.warp.clone().unwrap_or(0..d.warp.len());
                let picks = s.weft.clone().unwrap_or(0..d.weft.len());
                match self.blocks.add(&name, kind, compose::crop(d, ends, picks)) {
                    Ok(()) => {
                        self.blocks.name.clear();
                        self.say(
                            format!("Saved “{name}”. Select somewhere else to use it."),
                            false,
                            false,
                        );
                    }
                    Err(e) => self.say(e, true, false),
                }
            }
        });
        ui.weak(kind.map_or(
            "Select a block of cloth, or some ends or picks by their numbers, to keep it here.",
            |k| k.1,
        ));

        heading(ui, "Your blocks");
        if self.blocks.list.is_empty() {
            ui.weak("None yet. Saved blocks can be used in any draft.");
        } else {
            ui.checkbox(&mut self.blocks.colors, "Use their colors too");
        }
        if let Some(b) = &self.blocks.deleted {
            let text = format!("Bring back “{}”", b.draft.title);
            if ui.link(text).clicked()
                && let Err(e) = self.blocks.restore()
            {
                self.say(e, true, false);
            }
        }
        let mut delete = None;
        for at in 0..self.blocks.list.len() {
            let picture = self.blocks.picture(ui.ctx(), at);
            let b = self.blocks.list[at].clone();
            let p = palette(ui);
            Frame::new()
                .fill(p.control)
                .corner_radius(9)
                .inner_margin(9)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.add(egui::Image::new((picture, Vec2::splat(58.0))).corner_radius(6));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.add(egui::Label::new(strong(&b.draft.title)).truncate());
                            ui.weak(b.about());
                            let mut colors: Vec<_> = b.draft.warp.iter().map(|t| t.set).collect();
                            colors.sort_unstable();
                            colors.dedup();
                            ui.weak(format!("{} shafts", colors.len()));
                        });
                    });
                    ui.horizontal(|ui| {
                        self.place_buttons(ui, &b);
                        if ui.button("Delete").clicked() {
                            delete = Some(at);
                        }
                    });
                });
        }
        if let Some(at) = delete
            && let Err(e) = self.blocks.delete(at)
        {
            self.say(e, true, false);
        }
    }

    fn place_buttons(&mut self, ui: &mut egui::Ui, b: &Block) {
        let s = self.ed.selection.clone();
        let (axis, word) = match b.kind {
            Kind::Cloth => {
                let on = s.warp.is_some() || s.weft.is_some();
                let r = ui
                    .add_enabled_ui(on, |ui| primary(ui, "Fill selection"))
                    .inner
                    .on_hover_text("Repeats it over the selection, adding shafts if it must")
                    .on_disabled_hover_text("Select where it should go first");
                if r.clicked() {
                    let colors = self.blocks.colors;
                    self.weave_selection(&b.draft, &b.draft.title, colors);
                }
                return;
            }
            Kind::Threading => (Axis::Warp, "ends"),
            Kind::Treadling => (Axis::Weft, "picks"),
        };
        let range = s.get(axis).clone();
        let colors = self.blocks.colors;
        let fill = ui
            .add_enabled_ui(range.is_some(), |ui| primary(ui, "Fill selection"))
            .inner
            .on_disabled_hover_text(format!("Select some {word} first"));
        if let Some(r) = range.filter(|_| fill.clicked())
            && self.try_edit(|d| place_threads(d, b, r, colors))
        {
            self.say(format!("Placed “{}”", b.draft.title), false, true);
        }
        let add = ui
            .button("Add at end")
            .on_hover_text(format!("Adds new {word} after the last one"));
        if add.clicked()
            && self.try_edit(|d| {
                let new = b.draft.threads(axis).len();
                let end = d.threads(axis).len();
                let blank = weftover_core::Thread {
                    set: 0,
                    color: d.threads(axis)[end - 1].color,
                };
                ops::insert(d, axis, end, &vec![blank; new])?;
                place_threads(d, b, end..end + new, colors)
            })
        {
            self.say(format!("Added “{}”", b.draft.title), false, true);
        }
    }

    /// Weaves a pattern over the selected block only.
    pub fn weave_selection(&mut self, pattern: &Draft, name: &str, colors: bool) -> bool {
        let s = self.ed.selection.clone();
        let whole = s == Default::default();
        let before = self.doc.draft().shafts;
        let ok = self.try_edit(|d| {
            let ends = s.warp.unwrap_or(0..d.warp.len());
            let picks = s.weft.unwrap_or(0..d.weft.len());
            *d = compose::weave_region(d, ends, picks, pattern, colors)?;
            Ok(())
        });
        if ok {
            let d = self.doc.draft();
            let place = match whole {
                true => "everywhere",
                false => "in the selection",
            };
            let mut text = format!("Wove “{name}” {place}");
            if d.shafts != before {
                text += &format!(", now {} shafts", d.shafts);
            }
            self.say(text, false, true);
        }
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use weftover_core::structures;

    fn draft(id: &str) -> Draft {
        structures::find(id).unwrap().draft(16, 12)
    }

    #[test]
    fn blocks_are_kept_deleted_and_brought_back() {
        let dir = std::env::temp_dir().join(format!("weftover-blocks-{}", std::process::id()));
        let mut b = Blocks::load(Some(&dir));
        b.add("Zig / zag: \"β\"", Kind::Cloth, draft("echo"))
            .unwrap();
        b.add("Border", Kind::Threading, draft("plain")).unwrap();
        let again = Blocks::load(Some(&dir));
        assert_eq!(again.list.len(), 2);
        assert_eq!(again.list[0].draft.title, "Border");
        assert_eq!(again.list[0].kind, Kind::Threading);
        assert_eq!(again.list[1].draft.title, "Zig / zag: \"β\"");
        assert_eq!(again.list[1].draft.warp, draft("echo").warp);
        b.delete(0).unwrap();
        assert_eq!(Blocks::load(Some(&dir)).list.len(), 1);
        b.restore().unwrap();
        assert_eq!(Blocks::load(Some(&dir)).list.len(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_threading_block_brings_the_shafts_it_needs() {
        let mut d = draft("plain");
        let b = Block {
            kind: Kind::Threading,
            draft: draft("echo"),
            path: PathBuf::new(),
        };
        place_threads(&mut d, &b, 4..10, true).unwrap();
        assert_eq!(d.warp[4].set, b.draft.warp[0].set);
        assert_eq!(
            d.color(d.warp[5].color),
            b.draft.color(b.draft.warp[1].color)
        );
        assert!(d.warp.iter().all(|t| t.set & !low_bits(d.shafts) == 0));
    }

    #[test]
    fn a_liftplan_block_is_refused_by_a_treadled_draft() {
        let mut lift = draft("echo");
        ops::to_liftplan(&mut lift);
        let b = Block {
            kind: Kind::Treadling,
            draft: lift,
            path: PathBuf::new(),
        };
        assert!(place_threads(&mut draft("plain"), &b, 0..4, false).is_err());
    }
}
