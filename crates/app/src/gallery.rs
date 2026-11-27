//! The weave library.

use crate::app::{App, Leave, Place};
use crate::theme::{self, palette, primary, strong};
use eframe::egui::{self, Frame, Pos2, Rect, ScrollArea, Sense, Stroke, TextureHandle, Vec2};
use std::collections::HashMap;
use weftover_core::render::{self, View};
use weftover_core::structures::{self, Family, Structure};
use weftover_core::{Draft, compose};

const CARD: Vec2 = Vec2::new(172.0, 182.0);
const THUMB: f32 = 108.0;
const DETAIL: f32 = 340.0;
const SIDE: f32 = 206.0;

pub struct Gallery {
    query: String,
    family: Option<Family>,
    /// What the weaver's loom can do; `None` is any.
    pub limits: Limits,
    selected: &'static str,
    colors: bool,
    view: View,
    textures: HashMap<(&'static str, bool, bool), TextureHandle>,
    pub banner: Option<TextureHandle>,
    /// Shafts needed for one weave in one selection, or why not.
    pub fits: Option<(FitKey, Result<usize, String>)>,
}

type FitKey = (&'static str, u64, crate::canvas::Selection);

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Limits {
    pub min_shafts: Option<usize>,
    pub max_shafts: Option<usize>,
    pub max_treadles: Option<usize>,
    pub max_float: Option<usize>,
}

impl Limits {
    pub fn allow(&self, s: &Structure) -> bool {
        self.min_shafts.is_none_or(|n| s.shafts >= n)
            && self.max_shafts.is_none_or(|n| s.shafts <= n)
            && self.max_treadles.is_none_or(|n| s.treadles() <= n)
            && self.max_float.is_none_or(|n| s.max_float <= n)
    }
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            query: String::new(),
            family: None,
            limits: Limits::default(),
            selected: structures::all().first().map_or("", |s| s.id),
            colors: true,
            view: View::Cloth,
            textures: HashMap::new(),
            banner: None,
            fits: None,
        }
    }
}

/// Whole repeats, big enough to see the pattern.
pub fn new_size(s: &Structure) -> (usize, usize) {
    let (ends, picks) = s.unit();
    let round = |unit: usize| unit * 72usize.div_ceil(unit).max(2);
    (round(ends), round(picks))
}

impl Gallery {
    /// Small pictures are for cards, large ones for the detail pane.
    fn picture(
        &mut self,
        ctx: &egui::Context,
        s: &'static Structure,
        large: bool,
    ) -> &TextureHandle {
        let structure = self.view == View::Structure;
        let view = self.view;
        self.textures
            .entry((s.id, large, structure))
            .or_insert_with(|| {
                let (ends, picks, px) = if large {
                    // Show at least one full repeat if it fits legibly.
                    let (e, p) = s.unit();
                    let across = e.max(p).clamp(28, 200);
                    (across, across, 600 / across)
                } else {
                    let (e, p) = s.unit();
                    let across = e.max(p).clamp(38, 114);
                    (across, across * 27 / 43, 344 / across)
                };
                let d: Draft = s.draft(ends, picks);
                let img = render::drawdown(&d, view, false, 0..ends, 0..picks, px);
                let img = egui::ColorImage::from_rgb([img.width, img.height], &img.rgb);
                ctx.load_texture(s.id, img, egui::TextureOptions::LINEAR)
            })
    }

    fn matches(&self) -> Vec<&'static Structure> {
        structures::search(&self.query)
            .into_iter()
            .filter(|s| self.family.is_none_or(|f| s.family == f))
            .filter(|s| self.limits.allow(s))
            .collect()
    }
}

impl App {
    pub fn show_gallery(&mut self, ui: &mut egui::Ui) {
        self.place_bar(ui, "Weave structures", |app, ui| app.gallery_header(ui));
        let p = palette(ui);
        let frame = Frame::new().fill(p.background).inner_margin(14);
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let height = ui.available_height();
            ui.horizontal_top(|ui| {
                let r = ui.allocate_ui(Vec2::new(SIDE, height), |ui| {
                    ui.set_min_size(Vec2::new(SIDE, height));
                    ui.vertical(|ui| self.gallery_families(ui));
                });
                crate::tour::spot(ui.ctx(), "library-families", r.response.rect);
                let width = ui.available_width() - DETAIL - 14.0;
                ui.allocate_ui(Vec2::new(width, height), |ui| {
                    ui.set_min_size(Vec2::new(width, height));
                    ui.vertical(|ui| self.gallery_cards(ui));
                });
                let r = ui.allocate_ui(Vec2::new(DETAIL, height), |ui| {
                    ui.set_min_size(Vec2::new(DETAIL, height));
                    ui.vertical(|ui| self.gallery_detail(ui));
                });
                crate::tour::spot(ui.ctx(), "library-detail", r.response.rect);
            });
        });
    }

    fn gallery_header(&mut self, ui: &mut egui::Ui) {
        let search = egui::TextEdit::singleline(&mut self.gallery.query)
            .hint_text("Search: lace, scarf, double…")
            .desired_width(210.0)
            .margin(Vec2::new(10.0, 7.0));
        let r = ui.add(search);
        r.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::SearchInput, true, "Search weave structures")
        });
        let options = [(View::Cloth, "Cloth"), (View::Structure, "Structure")];
        ui.allocate_ui_with_layout(
            Vec2::new(170.0, 34.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| theme::segmented(ui, &mut self.gallery.view, &options, false),
        );
    }

    fn gallery_families(&mut self, ui: &mut egui::Ui) {
        self.gallery_limits(ui);
        ui.add_space(8.0);
        let limits = self.gallery.limits;
        let all: Vec<_> = structures::all()
            .iter()
            .filter(|s| limits.allow(s))
            .collect();
        ScrollArea::vertical()
            .id_salt("families")
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let mut row = |ui: &mut egui::Ui,
                               family: Option<Family>,
                               name: &str,
                               count: usize| {
                    let on = self.gallery.family == family;
                    let p = palette(ui);
                    let (rect, r) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 32.0), Sense::click());
                    if on || r.hovered() || r.has_focus() {
                        let fill = if on { p.accent_soft } else { p.hover };
                        ui.painter().rect_filled(rect, 7.0, fill);
                    }
                    let ink = if on { p.accent } else { p.ink };
                    let font = egui::FontId::proportional(15.5);
                    let left = rect.left_center() + Vec2::new(10.0, 0.0);
                    ui.painter()
                        .text(left, egui::Align2::LEFT_CENTER, name, font, ink);
                    let right = rect.right_center() - Vec2::new(10.0, 0.0);
                    let small = egui::FontId::proportional(13.0);
                    ui.painter()
                        .text(right, egui::Align2::RIGHT_CENTER, count, small, p.weak);
                    r.widget_info(|| {
                        egui::WidgetInfo::selected(egui::Role::Button, true, on, name)
                    });
                    if r.clicked() {
                        self.gallery.family = family;
                    }
                };
                row(ui, None, "All structures", all.len());
                for f in Family::ALL {
                    let count = all.iter().filter(|s| s.family == *f).count();
                    row(ui, Some(*f), f.name(), count);
                }
            });
    }

    /// What the loom can do: four choices, each "Any" until set.
    fn gallery_limits(&mut self, ui: &mut egui::Ui) {
        let l = &mut self.gallery.limits;
        let shafts = [2, 3, 4, 5, 6, 8, 10, 12, 16, 20, 24, 32];
        let treadles = [2, 4, 6, 8, 10, 12, 14, 16, 20, 24, 32];
        let floats = [1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 16];
        egui::Grid::new("limits")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                for (label, value, choices) in [
                    ("Shafts, at least", &mut l.min_shafts, &shafts[..]),
                    ("Shafts, at most", &mut l.max_shafts, &shafts[..]),
                    ("Treadles, at most", &mut l.max_treadles, &treadles[..]),
                    ("Longest float, at most", &mut l.max_float, &floats[..]),
                ] {
                    ui.label(label);
                    let shown = value.map_or("Any".to_owned(), |n| n.to_string());
                    let combo = egui::ComboBox::from_id_salt(label)
                        .selected_text(shown)
                        .width(56.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(value, None, "Any");
                            for n in choices {
                                ui.selectable_value(value, Some(*n), n.to_string());
                            }
                        });
                    combo.response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::ComboBox, true, label)
                    });
                    ui.end_row();
                }
            });
        if *l != Limits::default() && ui.small_button("Any loom").clicked() {
            *l = Limits::default();
        }
    }

    fn gallery_cards(&mut self, ui: &mut egui::Ui) {
        let list = self.gallery.matches();
        if let Some(f) = self.gallery.family {
            ui.horizontal(|ui| {
                ui.weak(f.about());
                if crate::app::HUCK_DESIGNER
                    && f == Family::Huck
                    && ui.button("Draw your own huck lace").clicked()
                {
                    self.visit(Place::Huck);
                }
            });
        }
        if list.is_empty() {
            ui.add_space(60.0);
            ui.vertical_centered(|ui| {
                ui.label(strong("No structures match."));
                if ui.button("Clear search and filters").clicked() {
                    self.gallery.query.clear();
                    self.gallery.family = None;
                    self.gallery.limits = Limits::default();
                }
            });
            return;
        }
        if !list.iter().any(|s| s.id == self.gallery.selected) {
            self.gallery.selected = list[0].id;
        }
        ScrollArea::vertical()
            .id_salt("cards")
            .auto_shrink(false)
            .show(ui, |ui| {
                let columns = ((ui.available_width() + 8.0) / (CARD.x + 10.0))
                    .floor()
                    .max(1.0) as usize;
                ui.spacing_mut().item_spacing = Vec2::splat(10.0);
                let gaps = (columns - 1) as f32 * 10.0;
                // Room for the scroll bar, then share out what is left.
                let width = (ui.available_width() - 6.0 - gaps) / columns as f32;
                for row in list.chunks(columns) {
                    ui.horizontal(|ui| {
                        for s in row {
                            self.gallery_card(ui, s, width);
                        }
                    });
                }
            });
    }

    fn gallery_card(&mut self, ui: &mut egui::Ui, s: &'static Structure, width: f32) {
        let (rect, r) = ui.allocate_exact_size(Vec2::new(width, CARD.y), Sense::click());
        if !ui.is_rect_visible(rect) {
            return;
        }
        let p = palette(ui);
        let on = self.gallery.selected == s.id;
        let (border, line) = match (on, r.hovered() || r.has_focus()) {
            (true, _) => (2.0, p.accent),
            (_, true) => (1.0, p.weak),
            _ => (1.0, p.line),
        };
        ui.painter().rect_filled(rect, 9.0, p.panel);
        let image = Rect::from_min_size(rect.min, Vec2::new(width, THUMB));
        let texture = self.gallery.picture(ui.ctx(), s, false);
        egui::Image::new((texture.id(), image.size()))
            .corner_radius(egui::CornerRadius {
                nw: 9,
                ne: 9,
                sw: 0,
                se: 0,
            })
            .paint_at(ui, image);
        ui.painter().rect_stroke(
            rect,
            9.0,
            Stroke::new(border, line),
            egui::StrokeKind::Inside,
        );
        let mut text = egui::text::LayoutJob::simple(
            s.name.to_owned(),
            egui::FontId::new(15.5, theme::semibold()),
            p.ink,
            width - 20.0,
        );
        text.wrap.max_rows = 2;
        let name = ui.painter().layout_job(text);
        ui.painter()
            .galley(image.left_bottom() + Vec2::new(10.0, 5.0), name, p.ink);
        let note = format!("{} shafts", s.shafts);
        let at = rect.left_bottom() + Vec2::new(10.0, -6.0);
        ui.painter().text(
            at,
            egui::Align2::LEFT_BOTTOM,
            note,
            egui::FontId::proportional(13.0),
            p.weak,
        );
        r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, s.name));
        if r.clicked() {
            self.gallery.selected = s.id;
        }
        if r.double_clicked() {
            self.start_weave(ui.ctx(), s);
        }
        r.on_hover_text(format!("{}\n{}", s.name, s.about));
    }

    fn start_weave(&mut self, ctx: &egui::Context, s: &'static Structure) {
        self.leave(ctx, Leave::Weave(s.id));
    }

    fn gallery_detail(&mut self, ui: &mut egui::Ui) {
        let Some(s) = structures::find(self.gallery.selected) else {
            return;
        };
        let ctx = ui.ctx().clone();
        // Actions stay put at the bottom while the text above scrolls.
        let selected = !self.home && self.ed.selection != Default::default();
        let actions = match (self.home, selected) {
            (true, _) => 52.0,
            (_, false) => 164.0,
            _ => 206.0,
        };
        let text_height = ui.available_height() - actions;
        ScrollArea::vertical()
            .id_salt("detail")
            .auto_shrink(false)
            .max_height(text_height)
            .show(ui, |ui| {
                let side = ui.available_width().min(text_height * 0.5);
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), side), Sense::hover());
                let texture = self.gallery.picture(&ctx, s, true);
                let wide = rect.width() / rect.height();
                let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, (1.0 / wide).min(1.0)));
                egui::Image::new((texture.id(), rect.size()))
                    .uv(uv)
                    .corner_radius(10)
                    .paint_at(ui, rect);
                ui.add_space(4.0);
                ui.label(strong(s.name).size(20.0));
                ui.weak(s.family.name());
                ui.label(s.about);
                ui.add_space(2.0);
                let (ends, picks) = s.unit();
                let layers = match s.layers {
                    1 => String::new(),
                    n => format!(" · {n} layers"),
                };
                ui.label(strong(format!(
                    "{} shafts · {} treadles{layers}",
                    s.shafts,
                    s.treadles()
                )));
                ui.label(format!("Repeats every {ends} ends × {picks} picks"));
                ui.label(format!("Longest float {}", s.max_float));
                if !s.source.is_empty() {
                    ui.weak(format!("From: {}", s.source));
                }
                if !s.tip.is_empty() {
                    ui.add_space(4.0);
                    let p = palette(ui);
                    Frame::new()
                        .fill(p.control)
                        .corner_radius(8)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(s.tip);
                        });
                }
            });
        ui.add_space(8.0);
        if self.home {
            ui.horizontal(|ui| {
                if primary(ui, "Start a draft").clicked() {
                    self.start_weave(&ctx, s);
                }
                self.see_button(ui, s);
            });
            return;
        }
        let d = self.doc.draft();
        let mut note = format!("Keeps your {} × {} size", d.warp.len(), d.weft.len());
        if s.shafts > d.shafts {
            note += &format!(", grows to {} shafts", s.shafts);
        }
        ui.checkbox(&mut self.gallery.colors, "Use its colors too");
        if selected {
            let fits = self.fits(s);
            let on = fits.is_ok();
            let use_it = ui
                .add_enabled_ui(on, |ui| primary(ui, "Use in the selection"))
                .inner;
            if use_it.clicked() {
                let (ends, picks) = s.unit();
                let colors = self.gallery.colors;
                if self.weave_selection(&s.draft(ends, picks), s.name, colors) {
                    self.places.clear();
                }
            }
            match fits {
                Ok(n) => ui
                    .weak(format!("The whole draft will need {n} shafts"))
                    .on_hover_text(
                        "For a border, weave everything plain first, then put this in the middle. \
                         That usually takes the fewest shafts.",
                    ),
                Err(e) => ui.colored_label(palette(ui).error, e),
            };
        }
        ui.horizontal_wrapped(|ui| {
            let whole = match selected {
                true => ui.button("Use everywhere"),
                false => primary(ui, "Use in this draft"),
            };
            if whole.on_hover_text(note.as_str()).clicked() {
                let colors = self.gallery.colors;
                self.apply_weave(s, colors);
            }
            if ui.button("Start a new draft").clicked() {
                self.start_weave(&ctx, s);
            }
            self.see_button(ui, s);
        });
        if !selected {
            ui.weak(note);
        }
    }

    fn see_button(&mut self, ui: &mut egui::Ui, s: &'static Structure) {
        if ui
            .button("See in 3D")
            .on_hover_text("See the yarn, and the cloth after washing")
            .clicked()
        {
            let (ends, picks) = new_size(s);
            self.open_cloth_of(s.draft(ends, picks), s.name);
        }
    }

    /// Shafts the draft would need with this weave in the selection.
    fn fits(&mut self, s: &'static Structure) -> Result<usize, String> {
        let selection = self.ed.selection.clone();
        let key = (s.id, self.doc.revision(), selection.clone());
        if self.gallery.fits.as_ref().is_none_or(|f| f.0 != key) {
            let d = self.doc.draft();
            let ends = selection.warp.unwrap_or(0..d.warp.len());
            let picks = selection.weft.unwrap_or(0..d.weft.len());
            let (e, p) = s.unit();
            let result = compose::weave_region(d, ends, picks, &s.draft(e, p), false);
            self.gallery.fits = Some((key, result.map(|d| d.shafts)));
        }
        self.gallery
            .fits
            .as_ref()
            .map_or(Ok(0), |(_, result)| result.clone())
    }
}
