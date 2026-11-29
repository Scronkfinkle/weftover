//! The editor around the canvas: top bar, side panel and bottom bar.

use crate::app::{App, Cmd, Place, Tab};
use crate::canvas::{Selection, color32};
use crate::icons::Icon;
use crate::theme::{heading, icon_button, palette, primary, segmented, strong, tool_button};
use eframe::egui::{
    self, Button, DragValue, Frame, Margin, ScrollArea, Sense, Stroke, TextEdit, Vec2,
};
use std::ops::Range;
use weftover_core::draft::MAX_COLORS;
use weftover_core::render::View;
use weftover_core::{Axis, Mode, Rgb, Thread, analysis, ops, sequence};

pub struct Facts {
    floats: (usize, usize),
    layers: usize,
    heddles: Vec<usize>,
    colors: Vec<(usize, usize, usize)>,
}

/// The width of `ui`, from `top` down to what was drawn last.
fn between(ui: &egui::Ui, top: f32) -> egui::Rect {
    let r = ui.max_rect();
    egui::Rect::from_x_y_ranges(
        r.x_range(),
        top..=ui.cursor().top() - ui.spacing().item_spacing.y,
    )
}

pub fn span_name(axis: Axis, r: &Range<usize>) -> String {
    let name = if axis == Axis::Warp { "Ends" } else { "Picks" };
    format!("{name} {}–{}", r.start + 1, r.end)
}

impl App {
    pub fn show_editor(&mut self, ui: &mut egui::Ui) {
        let p = palette(ui);
        let bar = Frame::new()
            .fill(p.panel)
            .inner_margin(Margin::symmetric(12, 6));
        egui::Panel::top("top")
            .frame(bar)
            .show(ui, |ui| self.top_bar(ui));
        let bottom = egui::Panel::bottom("bottom")
            .frame(bar)
            .exact_size(96.0)
            .show(ui, |ui| self.bottom_bar(ui));
        crate::tour::spot(ui.ctx(), "bottom-bar", bottom.response.rect);
        egui::Panel::left("side")
            .frame(Frame::new().fill(p.panel).inner_margin(12))
            .default_size(296.0)
            .size_range(264.0..=440.0)
            .show(ui, |ui| self.side_panel(ui));
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.background).inner_margin(Margin {
                left: 10,
                right: 8,
                top: 8,
                bottom: 6,
            }))
            .show(ui, |ui| self.canvas.show(ui, &mut self.doc, &mut self.ed));
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let mut chosen = None;
        ui.horizontal(|ui| {
            let r = tool_button(
                ui,
                Icon::Home,
                "Start screen",
                "Your draft stays open",
                false,
                true,
            );
            crate::tour::spot(ui.ctx(), "home", r.rect);
            if r.clicked() {
                chosen = Some(Cmd::Home);
            }
            ui.separator();
            let r = ui.scope(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                // A menu bar takes all the width it is offered.
                ui.set_max_width(262.0);
                self.menus(ui, &mut chosen);
            });
            crate::tour::spot(ui.ctx(), "menus", r.response.rect);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let hint = format!(
                    "Something not working, or an idea? Write to {}",
                    crate::home::FEEDBACK
                );
                if tool_button(ui, Icon::Mail, "Feedback", &hint, false, true).clicked() {
                    chosen = Some(Cmd::Feedback);
                }
                ui.separator();
                let r = tool_button(
                    ui,
                    Icon::Cube,
                    "See in 3D",
                    "The yarn, and the cloth after washing (4)",
                    false,
                    true,
                );
                crate::tour::spot(ui.ctx(), "see-3d", r.rect);
                if r.clicked() {
                    chosen = Some(Cmd::Cloth3d);
                }
                let r = primary(ui, "Choose a weave structure")
                    .on_hover_text("Browse twills, lace, overshot and the rest (Ctrl+L)");
                crate::tour::spot(ui.ctx(), "weaves", r.rect);
                if r.clicked() {
                    chosen = Some(Cmd::Weaves);
                }
                let mark = if self.doc.is_dirty() {
                    " (not saved)"
                } else {
                    ""
                };
                let name = format!("{}{mark}", self.name());
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add_space(8.0);
                    ui.add(egui::Label::new(strong(name)).truncate());
                });
            });
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let save = tool_button(ui, Icon::Save, "Save", "Ctrl+S", false, true);
            crate::tour::spot(ui.ctx(), "save", save.rect);
            if save.clicked() {
                chosen = Some(Cmd::Save);
            }
            let undo = tool_button(ui, Icon::Undo, "Undo", "Ctrl+Z", false, self.doc.can_undo());
            if undo.clicked() {
                chosen = Some(Cmd::Undo);
            }
            let redo = tool_button(ui, Icon::Redo, "Redo", "Ctrl+Y", false, self.doc.can_redo());
            crate::tour::spot(ui.ctx(), "undo", undo.rect.union(redo.rect));
            if redo.clicked() {
                chosen = Some(Cmd::Redo);
            }
            ui.separator();
            let views = ui.allocate_ui_with_layout(
                Vec2::new(212.0, 36.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    let views = [
                        (View::Color, "Color"),
                        (View::Structure, "Structure"),
                        (View::Cloth, "Cloth"),
                    ];
                    segmented(ui, &mut self.ed.view, &views, false);
                },
            );
            let hint = "Show the back of the cloth";
            let flip = tool_button(ui, Icon::Flip, "Underside", hint, self.ed.back, true);
            crate::tour::spot(ui.ctx(), "views", views.response.rect.union(flip.rect));
            if flip.clicked() {
                self.ed.back = !self.ed.back;
            }
            ui.separator();
            let mut zoom = egui::Rect::NOTHING;
            for (icon, text, c) in [
                (Icon::Minus, "Smaller", Cmd::ZoomOut),
                (Icon::Plus, "Larger", Cmd::ZoomIn),
                (Icon::Fit, "Show all", Cmd::Fit),
            ] {
                let r = tool_button(ui, icon, text, "", false, true);
                zoom = zoom.union(r.rect);
                if r.clicked() {
                    chosen = Some(c);
                }
            }
            crate::tour::spot(ui.ctx(), "zoom", zoom);
        });
        if let Some(c) = chosen {
            self.run(&ui.ctx().clone(), c);
        }
    }

    fn menus(&mut self, ui: &mut egui::Ui, chosen: &mut Option<Cmd>) {
        let cmd = if cfg!(target_os = "macos") {
            "⌘"
        } else {
            "Ctrl+"
        };
        let item = |ui: &mut egui::Ui, on: bool, text: &str, keys: &str| {
            let keys = if keys.is_empty() {
                String::new()
            } else {
                format!("{cmd}{keys}")
            };
            ui.add_enabled(on, Button::new(text).shortcut_text(keys))
                .clicked()
        };
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("File", |ui| {
                ui.set_min_width(200.0);
                for (text, keys, c) in [
                    ("New…", "N", Cmd::New),
                    ("Open…", "O", Cmd::Open),
                    ("Save", "S", Cmd::Save),
                    ("Save as…", "Shift+S", Cmd::SaveAs),
                    ("Export cloth image…", "", Cmd::ExportPng),
                    ("Start screen", "", Cmd::Home),
                    ("Quit", "Q", Cmd::Quit),
                ] {
                    if matches!(c, Cmd::ExportPng | Cmd::Home) {
                        ui.separator();
                    }
                    // A page cannot close itself, and has one kind of save.
                    if cfg!(target_arch = "wasm32") && matches!(c, Cmd::Quit | Cmd::SaveAs) {
                        continue;
                    }
                    if item(ui, true, text, keys) {
                        *chosen = Some(c);
                    }
                }
            });
            ui.menu_button("Edit", |ui| {
                ui.set_min_width(200.0);
                if item(ui, self.doc.can_undo(), "Undo", "Z") {
                    *chosen = Some(Cmd::Undo);
                }
                if item(ui, self.doc.can_redo(), "Redo", "Y") {
                    *chosen = Some(Cmd::Redo);
                }
                ui.separator();
                let selected = self.ed.selection.single().is_some();
                if item(ui, selected, "Copy threads", "C") {
                    self.copy(ui.ctx());
                }
                if item(ui, selected, "Delete threads", "") {
                    self.delete_selection();
                }
                ui.separator();
                if item(ui, true, "Draft size…", "") {
                    *chosen = Some(Cmd::Resize);
                }
            });
            ui.menu_button("Loom", |ui| {
                ui.set_min_width(230.0);
                let liftplan = self.doc.draft().mode == Mode::Liftplan;
                if item(ui, !liftplan, "Change treadling to liftplan", "") {
                    self.edit(ops::to_liftplan);
                    self.ed.selection = Selection::default();
                }
                if item(ui, liftplan, "Change liftplan to treadling", "") {
                    self.try_edit(ops::to_treadled);
                    self.ed.selection = Selection::default();
                }
                ui.separator();
                if crate::app::HUCK_DESIGNER && item(ui, true, "Huck lace designer…", "") {
                    self.visit(Place::Huck);
                }
                if item(ui, true, "Warp length…", "") {
                    *chosen = Some(Cmd::WarpPlan);
                }
                ui.separator();
                let mut rising = self.doc.draft().rising_shed;
                if ui
                    .checkbox(&mut rising, "Rising shed (jack loom)")
                    .changed()
                {
                    self.edit(|d| d.rising_shed = rising);
                }
            });
            ui.menu_button("View", |ui| {
                ui.set_min_width(180.0);
                ui.checkbox(&mut self.ed.grid, "Grid lines");
                let mut dark = self.settings.dark;
                if ui.checkbox(&mut dark, "Dark colors").changed() {
                    *chosen = Some(Cmd::Theme);
                }
                ui.separator();
                ui.label("Text size");
                for (n, text) in ["Normal", "Large", "Larger", "Largest"].iter().enumerate() {
                    let n = n as u8;
                    if ui.radio(self.settings.larger == n, *text).clicked() {
                        self.settings.larger = n;
                        self.apply_theme(&ui.ctx().clone());
                        self.save_settings();
                    }
                }
            });
            ui.menu_button("Help", |ui| {
                ui.set_min_width(180.0);
                if item(ui, true, "Take the tour", "") {
                    *chosen = Some(Cmd::Tour);
                }
                if item(ui, true, "Mouse and keys", "") {
                    *chosen = Some(Cmd::Shortcuts);
                }
                ui.separator();
                if item(ui, true, "Send feedback…", "") {
                    *chosen = Some(Cmd::Feedback);
                }
                if item(ui, true, "Weftover on GitHub", "") {
                    crate::home::open_source(ui.ctx());
                }
            });
        });
    }

    fn side_panel(&mut self, ui: &mut egui::Ui) {
        let top = ui.cursor().top();
        self.canvas.show_overview(ui, &self.doc, &self.ed);
        crate::tour::spot(ui.ctx(), "overview", between(ui, top));
        ui.add_space(4.0);
        let tabs = [
            (Tab::Threads, "Threads"),
            (Tab::Color, "Color"),
            (Tab::Blocks, "Blocks"),
            (Tab::Cloth, "Details"),
        ];
        let top = ui.cursor().top();
        crate::theme::tabs(ui, &mut self.tab, &tabs);
        crate::tour::spot(ui.ctx(), "tabs", between(ui, top));
        let page = ui.max_rect().with_min_y(ui.cursor().top());
        crate::tour::spot(ui.ctx(), "tab-page", page);
        ui.add_space(2.0);
        let tab = self.tab;
        ScrollArea::vertical()
            .id_salt(match tab {
                Tab::Threads => "threads",
                Tab::Color => "color",
                Tab::Blocks => "blocks",
                Tab::Cloth => "cloth",
            })
            .auto_shrink(false)
            .show(ui, |ui| match tab {
                Tab::Threads => self.threads_tab(ui),
                Tab::Color => self.color_tab(ui),
                Tab::Blocks => self.blocks_tab(ui),
                Tab::Cloth => self.cloth_tab(ui),
            });
    }

    /// What the buttons below will act on.
    fn scope(&mut self, ui: &mut egui::Ui, names: [&str; 2]) -> (Axis, Option<Range<usize>>) {
        // With one side selected there is nothing to choose.
        let mut axis = self.target().0;
        if segmented(
            ui,
            &mut axis,
            &[(Axis::Warp, names[0]), (Axis::Weft, names[1])],
            true,
        ) {
            self.axis = axis;
            if self.ed.selection.single().is_some() {
                self.ed.selection = Selection::default();
            }
        }
        let (axis, range) = self.target();
        let p = palette(ui);
        match &range {
            Some(r) => ui.label(strong(format!("{} only", span_name(axis, r))).color(p.accent)),
            None => ui.weak(if axis == Axis::Warp {
                "All ends"
            } else {
                "All picks"
            }),
        };
        (axis, range)
    }

    fn threads_tab(&mut self, ui: &mut egui::Ui) {
        let weft = if self.doc.draft().mode == Mode::Liftplan {
            "Liftplan"
        } else {
            "Treadling"
        };
        let (axis, range) = self.scope(ui, ["Threading", weft]);

        heading(ui, "Type a sequence");
        self.sequence_box(ui, axis, range.clone());

        heading(ui, "Quick fill");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Straight").clicked() {
                self.edit(|d| ops::fill_straight(d, axis, range.clone(), false));
            }
            if ui.button("Straight back").clicked() {
                self.edit(|d| ops::fill_straight(d, axis, range.clone(), true));
            }
            if ui.button("Point").clicked() {
                self.edit(|d| ops::fill_point(d, axis, range.clone()));
            }
            if axis == Axis::Weft
                && ui
                    .button("As drawn in")
                    .on_hover_text("Treadle in the order of the threading")
                    .clicked()
            {
                self.edit(ops::treadle_as_drawn_in);
            }
            if ui.button("Clear").clicked() {
                self.edit(|d| ops::clear(d, axis, range.clone()));
            }
        });

        heading(ui, "Arrange");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Reverse").clicked() {
                self.edit(|d| ops::reverse(d, axis, range.clone()));
            }
            if ui
                .button("Mirror")
                .on_hover_text("Adds a mirror image after these threads")
                .clicked()
            {
                self.try_edit(|d| ops::mirror(d, axis, range.clone()));
            }
            if ui
                .button("Shift up")
                .on_hover_text("Moves every mark up one, wrapping around")
                .clicked()
            {
                self.edit(|d| ops::shift(d, axis, range.clone(), 1));
            }
            if ui.button("Shift down").clicked() {
                self.edit(|d| ops::shift(d, axis, range.clone(), -1));
            }
            if ui
                .button("Insert thread")
                .on_hover_text("Adds a blank thread before these")
                .clicked()
            {
                self.insert_blank(axis, range.clone());
            }
        });

        if self.doc.draft().mode == Mode::Treadled {
            heading(ui, "Tie-up");
            self.tieup(ui);
        }
    }

    fn sequence_box(&mut self, ui: &mut egui::Ui, axis: Axis, range: Option<Range<usize>>) {
        let slots = self.doc.draft().slots(axis);
        let p = palette(ui);
        let r = ui.add(
            TextEdit::multiline(&mut self.sequence)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .margin(Vec2::new(8.0, 6.0)),
        );
        r.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, "Sequence")
        });
        let parsed = sequence::parse_sets(&self.sequence, slots);
        match &parsed {
            Ok(sets) => ui.weak(format!("{} threads", sets.len())),
            Err(e) => ui.colored_label(p.error, e),
        }
        .on_hover_text(
            "1-4 is a run, 3x(1-4) repeats, brackets can nest, 1+3 is both at once, 0 is blank",
        );
        ui.horizontal_wrapped(|ui| {
            let sets = parsed.unwrap_or_default();
            let ok = !sets.is_empty();
            if ui
                .add_enabled(ok, Button::new("Fill"))
                .on_hover_text("Repeats it along the selection, or the whole length")
                .clicked()
            {
                self.edit(|d| ops::fill_sequence(d, axis, range.clone(), &sets));
            }
            if ui
                .add_enabled(ok, Button::new("Insert"))
                .on_hover_text("Adds new threads after the selection, or at the end")
                .clicked()
            {
                let at = range.as_ref().map_or(usize::MAX, |r| r.end);
                let color = self.ed.color;
                let new: Vec<_> = sets.iter().map(|set| Thread { set: *set, color }).collect();
                self.try_edit(|d| ops::insert(d, axis, at, &new));
            }
            if ui
                .button("Show mine")
                .on_hover_text("Writes the threads you have here as a sequence")
                .clicked()
            {
                let threads = self.doc.draft().threads(axis);
                let r = range.clone().unwrap_or(0..threads.len());
                let sets: Vec<_> = threads[r].iter().map(|t| t.set).collect();
                self.sequence = sequence::format(&sets);
            }
        });
        let repeat = sequence::period(self.doc.draft().threads(axis));
        if let Some(p) = repeat.filter(|p| *p > 1) {
            let name = if axis == Axis::Warp { "ends" } else { "picks" };
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("Repeats every {p} {name}."));
                if ui.link("Select one repeat").clicked() {
                    *self.ed.selection.get_mut(axis) = Some(0..p);
                }
            });
        }
    }

    fn tieup(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Plain").clicked() {
                self.edit(ops::tieup_plain);
            }
            if ui.button("Invert").clicked() {
                self.edit(ops::tieup_invert);
            }
            if ui.button("Clear tie-up").clicked() {
                self.edit(ops::tieup_clear);
            }
        });
        ui.horizontal(|ui| {
            let label = ui.label("Twill");
            ui.add(TextEdit::singleline(&mut self.twill).desired_width(70.0))
                .labelled_by(label.id);
            if ui.button("Apply").clicked() {
                let ratio = ops::parse_twill(&self.twill);
                self.try_edit(|d| ops::tieup_twill(d, &ratio?));
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.weak("For every other structure, see");
            if ui.link("weave structures").clicked() {
                self.visit(Place::Library);
            }
        });
    }

    fn color_tab(&mut self, ui: &mut egui::Ui) {
        ui.weak("Pick a color, then paint the color bars at the top and right of the draft.");
        let colors = self.doc.draft().palette.clone();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(5.0);
            for (i, c) in colors.iter().enumerate() {
                self.swatch(ui, i, *c);
            }
            if colors.len() < MAX_COLORS {
                let add = icon_button(ui, Icon::Plus, "Add a color", false, true);
                if add.clicked() {
                    let current = self.ed.color;
                    self.edit(|d| d.palette.push(d.color(current)));
                    self.ed.color = colors.len();
                }
            }
        });
        let current = self.ed.color;
        if let Some(c) = colors.get(current) {
            ui.horizontal(|ui| {
                ui.label(strong(format!("Color {}", current + 1)));
                let mut rgb = [c.0, c.1, c.2];
                ui.spacing_mut().interact_size.x = 64.0;
                if ui
                    .color_edit_button_srgb(&mut rgb)
                    .on_hover_text("Change this color")
                    .changed()
                {
                    // The picker reports every movement; releasing the pointer
                    // closes the undo step.
                    self.doc.begin_stroke();
                    self.edit(|d| d.palette[current] = Rgb(rgb[0], rgb[1], rgb[2]));
                }
            });
            ui.horizontal_wrapped(|ui| {
                for (text, axis) in [
                    ("Color all warp", Axis::Warp),
                    ("Color all weft", Axis::Weft),
                ] {
                    if ui.button(text).clicked() {
                        self.edit(|d| ops::color_sequence(d, axis, None, &[current]));
                    }
                }
            });
        }

        heading(ui, "Color order");
        let (axis, range) = self.scope(ui, ["Warp", "Weft"]);
        let r = ui.add(
            TextEdit::singleline(&mut self.color_order)
                .desired_width(f32::INFINITY)
                .margin(Vec2::new(8.0, 6.0)),
        );
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Color order"));
        let parsed = sequence::parse(&self.color_order, colors.len()).and_then(|c| {
            c.iter()
                .map(|t| match t[..] {
                    [one] => Ok(one - 1),
                    _ => Err("Each thread needs exactly one color.".to_owned()),
                })
                .collect::<Result<Vec<_>, _>>()
        });
        let p = palette(ui);
        match &parsed {
            Ok(list) => {
                // A preview says more than the numbers do.
                let size = Vec2::new(ui.available_width(), 18.0);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                let n = list.len().min(400);
                for (i, c) in list[..n].iter().enumerate() {
                    let w = rect.width() / n as f32;
                    let left = rect.left() + i as f32 * w;
                    let stripe = egui::Rect::from_x_y_ranges(left..=left + w, rect.y_range());
                    ui.painter().rect_filled(stripe, 0.0, color32(colors[*c]));
                }
                ui.painter().rect_stroke(
                    rect,
                    0.0,
                    Stroke::new(1.0, p.line),
                    egui::StrokeKind::Outside,
                );
            }
            Err(e) => drop(ui.colored_label(p.error, e)),
        }
        ui.horizontal_wrapped(|ui| {
            let list = parsed.unwrap_or_default();
            let ok = !list.is_empty();
            if ui.add_enabled(ok, Button::new("Apply")).clicked() {
                self.edit(|d| ops::color_sequence(d, axis, range.clone(), &list));
            }
            if ui
                .add_enabled(ok, Button::new("Apply to both"))
                .on_hover_text("The same order in warp and weft")
                .clicked()
            {
                self.edit(|d| {
                    ops::color_sequence(d, Axis::Warp, None, &list);
                    ops::color_sequence(d, Axis::Weft, None, &list);
                });
            }
        });
    }

    fn swatch(&mut self, ui: &mut egui::Ui, i: usize, c: Rgb) {
        let p = palette(ui);
        let on = i == self.ed.color;
        let (rect, r) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
        let inner = if on {
            rect.shrink(4.0)
        } else {
            rect.shrink(1.0)
        };
        ui.painter().rect_filled(inner, 6.0, color32(c));
        let (shape, line) = match (on, r.hovered() || r.has_focus()) {
            (true, _) => (rect.shrink(1.0), Stroke::new(2.0, p.accent)),
            (_, true) => (inner, Stroke::new(1.5, p.ink)),
            _ => (inner, Stroke::new(1.0, p.line)),
        };
        ui.painter()
            .rect_stroke(shape, 7.0, line, egui::StrokeKind::Inside);
        let light = 0.3 * c.0 as f32 + 0.59 * c.1 as f32 + 0.11 * c.2 as f32 > 140.0;
        let ink = if light {
            egui::Color32::BLACK
        } else {
            egui::Color32::WHITE
        };
        let font = egui::FontId::proportional(12.5);
        ui.painter().text(
            inner.center(),
            egui::Align2::CENTER_CENTER,
            i + 1,
            font,
            ink,
        );
        let name = format!("Color {}", i + 1);
        r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &name));
        if r.clicked() {
            self.ed.color = i;
        }
    }

    fn cloth_tab(&mut self, ui: &mut egui::Ui) {
        let d = self.doc.draft();
        let (mut title, mut author, mut notes) =
            (d.title.clone(), d.author.clone(), d.notes.clone());
        let mut changed = false;
        for (name, text, rows) in [
            ("Title", &mut title, 1),
            ("Designer", &mut author, 1),
            ("Notes", &mut notes, 4),
        ] {
            let label = ui.label(strong(name));
            let field = if rows > 1 {
                TextEdit::multiline(text).desired_rows(rows)
            } else {
                TextEdit::singleline(text)
            };
            changed |= ui
                .add(
                    field
                        .desired_width(f32::INFINITY)
                        .margin(Vec2::new(8.0, 6.0)),
                )
                .labelled_by(label.id)
                .changed();
        }
        if changed {
            self.edit(|d| {
                d.title = title;
                d.author = author;
                d.notes = notes;
            });
        }
        let d = self.doc.draft();
        let size = format!("{} ends × {} picks", d.warp.len(), d.weft.len());
        let loom = match d.mode {
            Mode::Treadled => format!("{} shafts, {} treadles", d.shafts, d.treadles),
            Mode::Liftplan => format!("{} shafts, liftplan", d.shafts),
        };
        heading(ui, "Size");
        ui.label(size);
        ui.label(loom);
        if ui.button("Draft size…").clicked() {
            self.run(&ui.ctx().clone(), Cmd::Resize);
        }
        heading(ui, "Warp length");
        let e = self.warp_plan.plan.totals().e;
        let shown = if self.settings.inches {
            format!("{:.0} in", weftover_core::warp::round_up(e / 2.54, 1.0))
        } else {
            format!("{:.0} cm", weftover_core::warp::round_up(e, 1.0))
        };
        ui.label(format!("Wind each end {shown}"));
        let r = primary(ui, "Work out the warp length");
        crate::tour::spot(ui.ctx(), "warp-length", r.rect);
        if r.clicked() {
            self.open_warp_plan();
        }

        let revision = self.doc.revision();
        if self.facts.as_ref().is_none_or(|(r, _)| *r != revision) {
            let d = self.doc.draft();
            let facts = Facts {
                floats: analysis::longest_floats(d),
                layers: analysis::layers(d),
                heddles: analysis::heddles(d),
                colors: analysis::color_counts(d),
            };
            self.facts = Some((revision, facts));
        }
        let Some((_, f)) = &self.facts else { return };
        heading(ui, "Before you weave");
        ui.label(format!("Longest warp float: {} picks", f.floats.0));
        ui.label(format!("Longest weft float: {} ends", f.floats.1));
        ui.label(match f.layers {
            1 => "Holds together as one cloth.".into(),
            n => format!("Separates into {n} parts, unless they join at the edge."),
        })
        .on_hover_text("Found by tracing which threads can lift away from the rest. Loose threads count as parts.");
        heading(ui, "Heddles");
        egui::Grid::new("heddles")
            .num_columns(4)
            .spacing([18.0, 4.0])
            .show(ui, |ui| {
                for (i, n) in f.heddles.iter().enumerate() {
                    ui.weak(format!("Shaft {}", i + 1));
                    ui.label(n.to_string());
                    if i % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
        heading(ui, "Yarn");
        egui::Grid::new("yarn")
            .num_columns(3)
            .spacing([14.0, 4.0])
            .show(ui, |ui| {
                for (c, ends, picks) in &f.colors {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                    let rgb = self.doc.draft().color(*c);
                    ui.painter().rect_filled(rect, 4.0, color32(rgb));
                    ui.label(format!("{ends} ends"));
                    ui.label(format!("{picks} picks"));
                    ui.end_row();
                }
            });
    }

    /// A fixed strip, so nothing moves when a block is selected.
    fn bottom_bar(&mut self, ui: &mut egui::Ui) {
        ScrollArea::vertical()
            .id_salt("bottom")
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let s = self.ed.selection.clone();
                    if s != Selection::default() {
                        self.block_bar(ui, &s);
                        return;
                    }
                    let select = ui
                        .add(Button::new("Select by number"))
                        .on_hover_text("Choose ends and picks by typing");
                    if select.clicked() {
                        let d = self.doc.draft();
                        self.ed.selection = Selection {
                            warp: Some(0..d.warp.len().min(16)),
                            weft: Some(0..d.weft.len().min(16)),
                        };
                    }
                    ui.weak("Drag across the cloth to select a block and repeat it.");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(&self.canvas.status);
                    });
                });
            });
    }

    fn block_bar(&mut self, ui: &mut egui::Ui, s: &Selection) {
        self.range_fields(ui, Axis::Warp);
        self.range_fields(ui, Axis::Weft);
        if ui
            .button("Change weave")
            .on_hover_text("Choose a weave for just this block")
            .clicked()
        {
            self.visit(Place::Library);
        }
        if ui
            .button("Save block")
            .on_hover_text("Save it as a named block")
            .clicked()
        {
            self.tab = Tab::Blocks;
            self.blocks.ask_name = true;
        }
        ui.separator();
        ui.label("Repeat");
        let colors = self.ed.repeat_colors;
        let mut fill = |ui: &mut egui::Ui, icon: Icon, label: &str, axes: &[Axis]| {
            let ranges: Vec<_> = axes
                .iter()
                .filter_map(|a| s.get(*a).clone().map(|r| (*a, r)))
                .collect();
            let on = ranges.len() == axes.len();
            let word = label.rsplit(' ').next().unwrap_or(label);
            if tool_button(ui, icon, word, label, false, on).clicked() {
                self.edit(|d| {
                    for (axis, r) in ranges {
                        let all = 0..d.threads(axis).len();
                        ops::repeat_into(d, axis, r, all, colors);
                    }
                });
                self.say(format!("{label} the cloth"), false, true);
            }
        };
        fill(ui, Icon::Across, "Repeat across", &[Axis::Warp]);
        fill(ui, Icon::Down, "Repeat down", &[Axis::Weft]);
        fill(ui, Icon::Both, "Repeat both", &[Axis::Warp, Axis::Weft]);
        ui.checkbox(&mut self.ed.repeat_colors, "Colors too");
        ui.separator();
        ui.label("Add");
        let r = ui.add(
            DragValue::new(&mut self.copies)
                .range(1..=999)
                .speed(0.1)
                .suffix("×"),
        );
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, "Copies to add"));
        r.on_hover_text("How many copies to add");
        for (text, axis) in [("Add across", Axis::Warp), ("Add down", Axis::Weft)] {
            let range = s.get(axis).clone();
            let button = ui
                .add_enabled(range.is_some(), Button::new(text))
                .on_hover_text("Inserts copies after the block, making the cloth bigger");
            if let Some(r) = range.filter(|_| button.clicked()) {
                let copies = self.copies;
                if self.try_edit(|d| ops::add_copies(d, axis, r, copies)) {
                    let what = if copies == 1 { "copy" } else { "copies" };
                    self.say(format!("Added {copies} {what}"), false, true);
                }
            }
        }
        ui.separator();
        if tool_button(ui, Icon::Target, "Zoom to it", "", false, true).clicked() {
            let d = self.doc.draft();
            let ends = s.warp.clone().unwrap_or(0..d.warp.len());
            let picks = s.weft.clone().unwrap_or(0..d.weft.len());
            self.canvas.zoom_to(&mut self.ed, ends, picks);
        }
        if tool_button(ui, Icon::Close, "Deselect", "Esc", false, true).clicked() {
            self.ed.selection = Selection::default();
        }
    }

    /// Selecting by number, for spans too long to drag.
    fn range_fields(&mut self, ui: &mut egui::Ui, axis: Axis) {
        let len = self.doc.draft().threads(axis).len();
        let current = self.ed.selection.get(axis).clone();
        let mut on = current.is_some();
        let name = if axis == Axis::Warp { "Ends" } else { "Picks" };
        if ui.checkbox(&mut on, name).changed() {
            *self.ed.selection.get_mut(axis) = on.then(|| 0..len.min(16));
        }
        let Some(r) = current.filter(|_| on) else {
            return;
        };
        let (mut from, mut to) = (r.start + 1, r.end);
        let mut field = |value: &mut usize, label: &str| {
            let f = DragValue::new(value)
                .range(1..=len)
                .update_while_editing(false);
            let r = ui.add(f);
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, label));
            r.changed()
        };
        let first = field(&mut from, &format!("{name} from"));
        let last = field(&mut to, &format!("{name} to"));
        if first || last {
            if first {
                to = to.max(from);
            } else {
                from = from.min(to);
            }
            *self.ed.selection.get_mut(axis) = Some(from - 1..to);
        }
        ui.weak(format!("({})", to + 1 - from));
    }
}
