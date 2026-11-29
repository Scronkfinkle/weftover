//! Application state and commands. Drawing lives in the sibling modules.

use crate::canvas::{Canvas, Editor, Selection};
use crate::dialogs::{Dialog, Size};
use crate::gallery::Gallery;
use crate::store::{Found, Recovery, Settings};
use crate::{clipboard, files};
use eframe::egui::{self, Key, KeyboardShortcut, Modifiers};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::Duration;
use web_time::Instant;
use weftover_core::render::{self, View};
use weftover_core::structures::Structure;
use weftover_core::{Axis, Document, Draft, Thread, ops, wif};

/// The huck lace designer is set aside for now; its code stays.
pub const HUCK_DESIGNER: bool = false;
const PNG_CELL: usize = 8;
const MAX_PNG_SIDE: usize = 16_000;
const TOAST: Duration = Duration::from_secs(5);

/// Something that would discard the current draft.
#[derive(Clone)]
pub enum Leave {
    New,
    Open,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    OpenPath(PathBuf),
    Weave(&'static str),
    Draft(Box<Draft>),
    Recover(Found),
    #[cfg(target_arch = "wasm32")]
    Bytes(String, Vec<u8>),
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cmd {
    New,
    Open,
    Save,
    SaveAs,
    ExportPng,
    Home,
    Quit,
    Undo,
    Redo,
    Resize,
    Fit,
    ZoomIn,
    ZoomOut,
    Weaves,
    Shortcuts,
    Theme,
    Cloth3d,
    Huck,
    Tour,
    WarpPlan,
    Feedback,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Threads,
    Color,
    Blocks,
    Cloth,
}

/// A full screen over the draft or the start screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Library,
    Huck,
    Cloth,
    Warp,
}

pub struct Toast {
    pub text: String,
    pub error: bool,
    /// Offer to undo, as long as nothing has changed since.
    pub undo: Option<u64>,
    pub until: Instant,
}

pub struct App {
    pub doc: Document,
    pub ed: Editor,
    pub canvas: Canvas,
    pub path: Option<PathBuf>,
    /// Name to offer when saving a draft that has no file of its own.
    pub suggested: Option<String>,
    pub dialog: Option<Dialog>,
    pub gallery: Gallery,
    pub huck: crate::huck::Huck,
    pub toast: Option<Toast>,
    /// Screens open on top of each other. Going back closes the last.
    pub places: Vec<Place>,
    /// There is a draft to go back to from the start screen.
    pub started: bool,
    /// The start screen is showing.
    pub home: bool,
    pub tab: Tab,
    /// Which side the pattern buttons act on when nothing is selected.
    pub axis: Axis,
    pub twill: String,
    pub color_order: String,
    pub sequence: String,
    /// How many copies the "Add" buttons insert.
    pub copies: usize,
    pub blocks: crate::blocks::Blocks,
    pub warp_plan: crate::warp_plan::WarpPlan,
    /// The guided tour, while it is being taken.
    pub tour: Option<crate::tour::Tour>,
    /// The 3D view, when it is showing.
    pub cloth: Option<crate::cloth3d::Cloth3d>,
    pub cloth_version: u64,
    pub scene: std::sync::Arc<std::sync::Mutex<crate::scene::Scene>>,
    pub settings: Settings,
    pub found: Vec<Found>,
    /// Facts are costly on big drafts, so they are kept until the next edit.
    pub facts: Option<(u64, crate::panels::Facts)>,
    data: Option<PathBuf>,
    recovery: Option<Recovery>,
    closing: bool,
    #[cfg(target_arch = "wasm32")]
    inbox: crate::web::Inbox,
    title: String,
}

impl App {
    /// `data` is where settings and recovery copies go; `None` keeps nothing.
    pub fn new(path: Option<PathBuf>, data: Option<PathBuf>) -> Self {
        let (settings, found, recovery) = match &data {
            Some(dir) => (
                Settings::load(dir),
                Recovery::find(dir),
                Recovery::start(dir),
            ),
            None => Default::default(),
        };
        let mut app = Self {
            doc: Document::new(Draft::sample()),
            ed: Editor {
                color: 0,
                selection: Selection::default(),
                repeat_colors: true,
                view: View::Color,
                back: false,
                grid: true,
                cell: 13.0,
            },
            canvas: Canvas::default(),
            path: None,
            suggested: None,
            dialog: None,
            gallery: Gallery::default(),
            huck: Default::default(),
            toast: None,
            places: Vec::new(),
            started: false,
            home: true,
            tab: Tab::Threads,
            axis: Axis::Warp,
            twill: "2/2".into(),
            color_order: "4x(1), 4x(2)".into(),
            copies: 1,
            sequence: "3x(1-4, 3, 2)".into(),
            blocks: crate::blocks::Blocks::load(data.as_deref()),
            tour: None,
            warp_plan: Default::default(),
            cloth: None,
            cloth_version: 0,
            scene: Default::default(),
            settings,
            found,
            facts: None,
            data,
            recovery,
            closing: false,
            #[cfg(target_arch = "wasm32")]
            inbox: Default::default(),
            title: String::new(),
        };
        if let Some(path) = path {
            app.open(&path);
        }
        app
    }

    pub fn error(&mut self, text: impl Into<String>) {
        self.dialog = Some(Dialog::Message(text.into(), Vec::new()));
    }

    pub fn say(&mut self, text: impl Into<String>, error: bool, undo: bool) {
        self.toast = Some(Toast {
            text: text.into(),
            error,
            undo: undo.then(|| self.doc.revision()),
            until: Instant::now() + TOAST,
        });
    }

    pub fn load(&mut self, draft: Draft, path: Option<PathBuf>) {
        self.doc = Document::new(draft);
        self.path = path;
        self.suggested = None;
        self.ed.selection = Selection::default();
        self.ed.color = 0;
        // A new document restarts revision numbers, so drop everything cached.
        self.canvas = Canvas::default();
        self.facts = None;
        self.toast = None;
        self.cloth = None;
        self.places.clear();
        self.started = true;
        self.gallery.fits = None;
        self.home = false;
        if let Some(r) = &mut self.recovery {
            r.clear();
        }
        if let Some(p) = self.path.clone() {
            self.remember(&p);
        }
    }

    fn remember(&mut self, path: &Path) {
        self.settings.opened(path);
        self.save_settings();
    }

    pub fn save_settings(&self) {
        if let Some(dir) = &self.data {
            self.settings.save(dir);
        }
    }

    pub fn open(&mut self, path: &Path) {
        match crate::disk::read(path) {
            Err(e) => self.error(format!("Could not open {}: {e}", path.display())),
            Ok(bytes) => {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                self.open_bytes(&name, &bytes, Some(path));
            }
        }
    }

    /// `path` is where it can be saved again, if anywhere.
    fn open_bytes(&mut self, name: &str, bytes: &[u8], path: Option<&Path>) {
        match wif::read(bytes) {
            Err(e) => self.error(format!("Could not open {name}: {e}")),
            Ok(i) if i.warnings.is_empty() => {
                self.load(i.draft, path.map(Path::to_owned));
                if path.is_none() {
                    self.suggested = Some(name.to_owned());
                }
            }
            Ok(i) => {
                // Something was not understood, so never silently overwrite the original.
                self.load(i.draft, None);
                if let Some(p) = path {
                    self.remember(p);
                }
                self.suggested = Some(name.to_owned());
                let mut notes = i.warnings;
                notes
                    .push("Saving will ask for a file name, so the original is left alone.".into());
                self.dialog = Some(Dialog::Message(
                    "The file opened, with notes:".into(),
                    notes,
                ));
            }
        }
    }

    pub fn recover(&mut self, found: &Found) {
        let import = found
            .read()
            .map_err(|e| e.to_string())
            .and_then(|b| wif::read(&b));
        match import {
            Err(e) => self.error(format!("That copy could not be read: {e}")),
            Ok(i) => {
                self.load(i.draft, None);
                self.doc.mark_unsaved();
                self.suggested = Some(found.name.clone());
                // Only drop the old copy once this session holds its own.
                if self.autosave() {
                    found.discard();
                    self.found = self.data.as_deref().map(Recovery::find).unwrap_or_default();
                }
                self.say("Recovered. Save it to keep it.", false, false);
            }
        }
    }

    fn autosave(&mut self) -> bool {
        let name = self.name();
        let Some(r) = &mut self.recovery else {
            return false;
        };
        r.store(self.doc.revision(), &name, &wif::write(self.doc.draft()))
            .is_ok()
    }

    /// Returns whether the draft was handed to the browser.
    #[cfg(target_arch = "wasm32")]
    pub fn save(&mut self, _ask: bool) -> bool {
        let name = self.name();
        match crate::web::download(&name, wif::write(self.doc.draft()).as_bytes()) {
            Ok(()) => {
                self.doc.mark_saved();
                self.say(format!("Downloaded {name}"), false, false);
                true
            }
            Err(e) => {
                self.error(e);
                false
            }
        }
    }

    /// Says so if that was because the dialog never opened.
    #[cfg(not(target_arch = "wasm32"))]
    fn no_file_chosen(&mut self) {
        if files::dialog_failed() {
            self.error(
                "The window for choosing files could not open on this computer. \
                 You can drop a file onto Weftover to open it.",
            );
        }
    }

    /// Returns whether the draft was saved.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(&mut self, ask: bool) -> bool {
        let path = match &self.path {
            Some(p) if !ask => p.clone(),
            current => {
                let mut dialog = rfd::FileDialog::new()
                    .add_filter("Weaving draft (WIF)", &["wif"])
                    .set_file_name(self.name());
                if let Some(dir) = current.as_ref().and_then(|p| p.parent()) {
                    dialog = dialog.set_directory(dir);
                }
                // Adding an extension here would bypass the dialog's
                // overwrite question, so the chosen name is used as it is.
                let Some(path) = dialog.save_file() else {
                    self.no_file_chosen();
                    return false;
                };
                path
            }
        };
        match files::save_atomic(&path, wif::write(self.doc.draft()).as_bytes()) {
            Ok(()) => {
                self.doc.mark_saved();
                self.remember(&path);
                self.path = Some(path);
                self.say(format!("Saved {}", self.name()), false, false);
                true
            }
            Err(e) => {
                self.error(e);
                false
            }
        }
    }

    /// File name, real or proposed.
    pub fn name(&self) -> String {
        match (&self.path, &self.suggested) {
            (Some(p), _) => p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            (None, Some(s)) => s.clone(),
            _ => self.file_stem() + ".wif",
        }
    }

    fn file_stem(&self) -> String {
        let keep = |c: char| c.is_alphanumeric() || c == ' ' || c == '-';
        let t: String = self
            .doc
            .draft()
            .title
            .chars()
            .filter(|c| keep(*c))
            .collect();
        if t.trim().is_empty() {
            "Untitled".into()
        } else {
            t.trim().to_owned()
        }
    }

    fn export_png(&mut self) {
        let name = self.file_stem() + ".png";
        let d = self.doc.draft();
        let (ends, picks) = (d.warp.len(), d.weft.len());
        let cell = (MAX_PNG_SIDE / ends.max(picks)).clamp(1, PNG_CELL);
        let draw = || {
            let img = render::drawdown(d, self.ed.view, self.ed.back, 0..ends, 0..picks, cell);
            files::encode_png(&img)
        };
        #[cfg(target_arch = "wasm32")]
        let result = draw().and_then(|b| crate::web::download(&name, &b));
        #[cfg(not(target_arch = "wasm32"))]
        let result = {
            let dialog = rfd::FileDialog::new()
                .add_filter("PNG image", &["png"])
                .set_file_name(name);
            let Some(path) = dialog.save_file() else {
                self.no_file_chosen();
                return;
            };
            draw().and_then(|b| files::save_atomic(&path, &b))
        };
        match result {
            Ok(()) => self.say("Image exported", false, false),
            Err(e) => self.error(e),
        }
    }

    pub fn leave(&mut self, ctx: &egui::Context, to: Leave) {
        if self.doc.is_dirty() {
            self.dialog = Some(Dialog::Unsaved(to));
        } else {
            self.go(ctx, to);
        }
    }

    pub fn go(&mut self, ctx: &egui::Context, to: Leave) {
        match to {
            Leave::New => self.dialog = Some(Dialog::New(Size::default())),
            #[cfg(target_arch = "wasm32")]
            Leave::Open => crate::web::pick(self.inbox.clone(), ctx.clone()),
            #[cfg(not(target_arch = "wasm32"))]
            Leave::Open => {
                let mut dialog = rfd::FileDialog::new()
                    .add_filter("Weaving draft (WIF)", &["wif", "WIF"])
                    .add_filter("All files", &["*"]);
                if let Some(dir) = self.path.as_ref().and_then(|p| p.parent()) {
                    dialog = dialog.set_directory(dir);
                }
                match dialog.pick_file() {
                    Some(p) => self.open(&p),
                    None => self.no_file_chosen(),
                }
            }
            Leave::OpenPath(p) => self.open(&p),
            Leave::Recover(found) => self.recover(&found),
            #[cfg(target_arch = "wasm32")]
            Leave::Bytes(name, bytes) => self.open_bytes(&name, &bytes, None),
            Leave::Weave(id) => {
                if let Some(s) = weftover_core::structures::find(id) {
                    let (ends, picks) = crate::gallery::new_size(s);
                    self.load(s.draft(ends, picks), None);
                    self.say(format!("New draft: {}", s.name), false, false);
                }
            }
            Leave::Draft(d) => {
                self.load(*d, None);
                // It was drawn, not opened, so it exists nowhere else.
                self.doc.mark_unsaved();
                self.say("New draft", false, false);
            }
            Leave::Quit => {
                self.closing = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    pub fn run(&mut self, ctx: &egui::Context, cmd: Cmd) {
        match cmd {
            Cmd::New => self.leave(ctx, Leave::New),
            // A browser asks after the file is chosen instead.
            Cmd::Open if cfg!(target_arch = "wasm32") => self.go(ctx, Leave::Open),
            Cmd::Open => self.leave(ctx, Leave::Open),
            Cmd::Save => drop(self.save(false)),
            Cmd::SaveAs => drop(self.save(true)),
            Cmd::ExportPng => self.export_png(),
            Cmd::Home => self.go_home(),
            Cmd::Tour => self.start_tour(),
            Cmd::WarpPlan => self.open_warp_plan(),
            Cmd::Quit => self.leave(ctx, Leave::Quit),
            Cmd::Undo => self.doc.undo(),
            Cmd::Redo => self.doc.redo(),
            Cmd::Resize => self.dialog = Some(Dialog::Resize(Size::of(self.doc.draft()))),
            Cmd::Fit => {
                self.ed.cell = self.canvas.fit_cell(self.doc.draft());
                self.canvas.home();
            }
            Cmd::ZoomIn => self.zoom(1.25),
            Cmd::ZoomOut => self.zoom(0.8),
            Cmd::Weaves => self.visit(Place::Library),
            Cmd::Huck if HUCK_DESIGNER => self.visit(Place::Huck),
            Cmd::Huck => {}
            Cmd::Cloth3d => self.open_cloth(),
            Cmd::Shortcuts => self.dialog = Some(Dialog::Shortcuts),
            Cmd::Feedback => self.dialog = Some(Dialog::Feedback),
            Cmd::Theme => {
                self.settings.dark = !self.settings.dark;
                self.apply_theme(ctx);
                self.save_settings();
            }
        }
        self.clamp();
    }

    pub fn go_home(&mut self) {
        self.home = true;
        self.places.clear();
        let own = self.recovery.as_ref();
        let found = self.data.as_deref().map(Recovery::find).unwrap_or_default();
        self.found = found
            .into_iter()
            .filter(|f| !own.is_some_and(|r| r.owns(f)))
            .collect();
    }

    /// Opens a screen, remembering the way back.
    pub fn visit(&mut self, place: Place) {
        match self.places.iter().position(|p| *p == place) {
            Some(i) => self.places.truncate(i + 1),
            None => self.places.push(place),
        }
    }

    /// Returns whether there was anywhere to go back to.
    pub fn back(&mut self) -> bool {
        if self.places.pop().is_some() {
            return true;
        }
        let can = self.home && self.started;
        self.home &= !can;
        can
    }

    /// Where going back leads.
    pub fn back_to(&self) -> String {
        match self.places.iter().rev().nth(1) {
            Some(Place::Library) => "weave structures".into(),
            Some(Place::Huck) => "huck lace designer".into(),
            Some(Place::Cloth) => "3D".into(),
            Some(Place::Warp) => "warp length".into(),
            None if self.home => "start screen".into(),
            None => "my draft".into(),
        }
    }

    /// The same bar on every screen: the way back, then where you are.
    pub fn place_bar(
        &mut self,
        ui: &mut egui::Ui,
        title: &str,
        rest: impl FnOnce(&mut Self, &mut egui::Ui),
    ) {
        let p = crate::theme::palette(ui);
        let frame = egui::Frame::new()
            .fill(p.panel)
            .inner_margin(egui::Margin::symmetric(12, 8));
        egui::Panel::top("place").frame(frame).show(ui, |ui| {
            ui.horizontal(|ui| {
                let text = format!("Back to {}", self.back_to());
                let r = crate::theme::back_button(ui, &text);
                crate::tour::spot(ui.ctx(), "back", r.rect);
                if r.clicked() {
                    self.back();
                }
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);
                ui.label(crate::theme::strong(title).size(21.0));
                ui.add_space(12.0);
                rest(self, ui);
            });
        });
    }

    pub fn apply_theme(&self, ctx: &egui::Context) {
        ctx.set_theme(if self.settings.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        ctx.set_zoom_factor(1.0 + 0.12 * f32::from(self.settings.larger));
    }

    /// Always moves by at least one step, since cells are whole points.
    fn zoom(&mut self, by: f32) {
        let old = self.ed.cell.round();
        let new = if by > 1.0 {
            (old * by).max(old + 1.0)
        } else {
            (old * by).min(old - 1.0)
        };
        self.ed.cell = new.clamp(crate::canvas::MIN_CELL, crate::canvas::MAX_CELL);
    }

    /// Keeps selection and color valid after the draft changes.
    pub fn clamp(&mut self) {
        let d = self.doc.draft();
        self.ed.color = self.ed.color.min(d.palette.len().saturating_sub(1));
        for axis in [Axis::Warp, Axis::Weft] {
            let len = d.threads(axis).len();
            let range = self.ed.selection.get_mut(axis);
            if let Some(r) = range {
                r.end = r.end.min(len);
                if r.start >= r.end {
                    *range = None;
                }
            }
        }
    }

    pub fn edit(&mut self, f: impl FnOnce(&mut Draft)) {
        self.try_edit(|d| {
            f(d);
            Ok(())
        });
    }

    /// Returns whether the edit succeeded. Failures are explained in a toast.
    pub fn try_edit(&mut self, f: impl FnOnce(&mut Draft) -> Result<(), String>) -> bool {
        let result = self.doc.edit(f);
        self.clamp();
        match result {
            Ok(()) => true,
            Err(e) => {
                self.say(e, true, false);
                false
            }
        }
    }

    /// Axis and range that pattern commands act on.
    pub fn target(&self) -> (Axis, Option<Range<usize>>) {
        let axis = match self.ed.selection.single() {
            Some((axis, _)) => axis,
            None => self.axis,
        };
        (axis, self.ed.selection.get(axis).clone())
    }

    pub fn apply_weave(&mut self, s: &'static Structure, colors: bool) {
        self.edit(|d| {
            let named = weftover_core::structures::all()
                .iter()
                .any(|s| s.name == d.title);
            s.apply(d, colors);
            // A name taken from another structure would now mislead.
            if named {
                d.title = s.name.into();
            }
        });
        self.places.clear();
        self.ed.selection = Selection::default();
        self.say(format!("Wove it as {}", s.name.to_lowercase()), false, true);
    }

    /// Whether a block is selected, in which case copying or deleting whole
    /// threads would be ambiguous. Says so if it is.
    fn refuse_block(&mut self) -> bool {
        let block = self.ed.selection.warp.is_some() && self.ed.selection.weft.is_some();
        if block {
            self.say(
                "To copy or delete threads, select them along the numbers at the top or side.",
                true,
                false,
            );
        }
        block
    }

    /// Returns whether anything was copied.
    pub fn copy(&mut self, ctx: &egui::Context) -> bool {
        if self.refuse_block() {
            return false;
        }
        let Some((axis, range)) = self.ed.selection.single() else {
            return false;
        };
        let n = range.len();
        ctx.copy_text(clipboard::to_text(
            axis,
            &self.doc.draft().threads(axis)[range],
        ));
        self.say(format!("Copied {n} threads"), false, false);
        true
    }

    pub fn delete_selection(&mut self) {
        if self.refuse_block() {
            return;
        }
        if let Some((axis, range)) = self.ed.selection.single() {
            let n = range.len();
            self.ed.selection = Selection::default();
            self.edit(|d| ops::delete(d, axis, range));
            self.say(format!("Deleted {n} threads"), false, true);
        }
    }

    /// Replaces the selection, or adds to the end when nothing is selected.
    pub fn paste(&mut self, text: &str) {
        let Some((from, threads)) = clipboard::from_text(text) else {
            return;
        };
        if self.refuse_block() {
            return;
        }
        let (axis, range) = match self.ed.selection.single() {
            Some(s) => s,
            None => {
                let end = self.doc.draft().threads(from).len();
                (from, end..end)
            }
        };
        let pasted = range.start..range.start + threads.len();
        let replacing = range.len();
        let ok = self.try_edit(|d| {
            // Insert first: deleting every thread would leave a placeholder.
            ops::insert(d, axis, range.end, &threads)?;
            if replacing > 0 {
                ops::delete(d, axis, range);
            }
            Ok(())
        });
        if ok {
            self.ed.selection = Selection::along(axis, pasted);
        }
    }

    pub fn insert_blank(&mut self, axis: Axis, range: Option<Range<usize>>) {
        let at = range.map_or(usize::MAX, |r| r.start);
        let color = self.ed.color;
        self.try_edit(|d| ops::insert(d, axis, at, &[Thread { set: 0, color }]));
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() {
            return;
        }
        let key = |m: Modifiers, k: Key| {
            ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(m, k)))
        };
        let (cmd, cmd_shift) = (Modifiers::COMMAND, Modifiers::COMMAND | Modifiers::SHIFT);
        if !self.places.is_empty() || self.home {
            // An open list or a field being typed in takes Escape first.
            let busy = egui::Popup::is_any_open(ctx) || ctx.egui_wants_keyboard_input();
            if !busy && !self.places.is_empty() && key(Modifiers::NONE, Key::Escape) {
                self.back();
            }
            // A browser has its own Back, which arrives another way.
            if !cfg!(target_arch = "wasm32") && key(Modifiers::ALT, Key::ArrowLeft) {
                self.back();
            }
        }
        if !self.places.is_empty() {
            return;
        }
        for (m, k, c) in [
            (cmd, Key::N, Cmd::New),
            (cmd, Key::O, Cmd::Open),
            (cmd, Key::Q, Cmd::Quit),
            (cmd, Key::L, Cmd::Weaves),
        ] {
            if key(m, k) {
                return self.run(ctx, c);
            }
        }
        if self.home {
            return;
        }
        // Shifted forms first: plain matching ignores an extra shift.
        for (m, k, c) in [(cmd_shift, Key::S, Cmd::SaveAs), (cmd, Key::S, Cmd::Save)] {
            if key(m, k) {
                return self.run(ctx, c);
            }
        }
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        for (m, k, c) in [
            (cmd_shift, Key::Z, Cmd::Redo),
            (cmd, Key::Z, Cmd::Undo),
            (cmd, Key::Y, Cmd::Redo),
            (Modifiers::NONE, Key::F, Cmd::Fit),
            (Modifiers::NONE, Key::Num4, Cmd::Cloth3d),
            (Modifiers::NONE, Key::F1, Cmd::Shortcuts),
        ] {
            if key(m, k) {
                return self.run(ctx, c);
            }
        }
        for (k, view) in [
            (Key::Num1, View::Color),
            (Key::Num2, View::Structure),
            (Key::Num3, View::Cloth),
        ] {
            if key(Modifiers::NONE, k) {
                self.ed.view = view;
            }
        }
        if key(Modifiers::NONE, Key::Escape) {
            self.ed.selection = Selection::default();
        }
        if key(Modifiers::NONE, Key::Delete) || key(Modifiers::NONE, Key::Backspace) {
            self.delete_selection();
        }
        for event in ctx.input(|i| i.events.clone()) {
            match event {
                egui::Event::Copy => drop(self.copy(ctx)),
                egui::Event::Cut => {
                    if self.copy(ctx) {
                        self.delete_selection();
                    }
                }
                egui::Event::Paste(text) => self.paste(&text),
                _ => {}
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn take_dropped(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.first().map(|f| f.path().to_owned()));
        if let (Some(p), None) = (dropped, &self.dialog) {
            self.leave(ctx, Leave::OpenPath(p));
        }
    }

    pub fn frame(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if ctx.input(|i| i.viewport().close_requested()) && !self.closing && self.doc.is_dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.dialog = Some(Dialog::Unsaved(Leave::Quit));
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(f) = ctx.input(|i| i.raw.dropped_files.first()?.web_file().cloned()) {
            crate::web::receive(f, self.inbox.clone(), ctx.clone());
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.take_dropped(&ctx);
        #[cfg(target_arch = "wasm32")]
        {
            let arrived = self.inbox.borrow_mut().pop();
            if let Some((name, bytes)) = arrived {
                self.leave(&ctx, Leave::Bytes(name, bytes));
            }
            if crate::web::went_back() {
                if self.dialog.is_some() {
                    self.dialog = None;
                } else if !self.back() && !self.home {
                    self.run(&ctx, Cmd::Home);
                } else if self.places.is_empty() && self.home && !self.started {
                    crate::web::leave_page();
                }
            }
            let dirty = self.doc.is_dirty();
            crate::web::DIRTY.store(dirty, std::sync::atomic::Ordering::Relaxed);
        }
        self.shortcuts(&ctx);
        self.tour_frame_start(&ctx);
        match self.places.last() {
            Some(Place::Library) => self.show_gallery(ui),
            Some(Place::Huck) => self.show_huck(ui),
            Some(Place::Cloth) => self.show_cloth(ui),
            Some(Place::Warp) => self.show_warp_plan(ui),
            None if self.home => self.show_home(ui),
            None => self.show_editor(ui),
        }
        self.show_dialog(&ctx);
        self.show_tour(&ctx);
        self.show_toast(&ctx);

        if !ctx.input(|i| i.pointer.any_down()) {
            self.doc.end_stroke();
        }
        self.keep_recovery(&ctx);
        let mark = if self.doc.is_dirty() { " •" } else { "" };
        let title = match self.home {
            true => "Weftover".to_owned(),
            false => format!("{}{mark} – Weftover", self.name()),
        };
        if title != self.title {
            #[cfg(target_arch = "wasm32")]
            crate::web::set_title(&title);
            #[cfg(not(target_arch = "wasm32"))]
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    fn keep_recovery(&mut self, ctx: &egui::Context) {
        let dirty = self.doc.is_dirty();
        let revision = self.doc.revision();
        let Some(r) = &mut self.recovery else { return };
        if !dirty {
            r.clear();
        } else if r.due(revision) {
            self.autosave();
        } else if r.pending(revision) {
            // Nothing else may wake the window after the last edit.
            ctx.request_repaint_after(Duration::from_secs(3));
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frame(ui);
    }
}
