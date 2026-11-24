//! Draw a block design and get huck lace.

use crate::app::{App, Leave};
use crate::theme::{heading, palette, primary, segmented, strong};
use eframe::egui::{self, DragValue, Frame, Pos2, Rect, Sense, Stroke, TextureHandle, Vec2};
use weftover_core::huck::{Design, MAX_SIDE};
use weftover_core::render::{self, View};
use weftover_core::{Draft, draft::LOOM_SHAFTS};

const GRID: f32 = 400.0;

pub struct Huck {
    pub open: bool,
    pub design: Design,
    mirror: bool,
    /// What the current drag is painting.
    brush: Option<bool>,
    made: Option<(Design, Result<Draft, usize>, Option<TextureHandle>)>,
}

impl Default for Huck {
    fn default() -> Self {
        Self {
            open: false,
            design: diamond(),
            mirror: true,
            brush: None,
            made: None,
        }
    }
}

fn diamond() -> Design {
    Design::new(10, 10, 5).fill(|c, r| {
        let far = |v: usize| v.min(10 - v);
        (4..6).contains(&(far(c) + far(r)))
    })
}

fn checker() -> Design {
    Design::new(8, 8, 5).fill(|c, r| (c / 4 + r / 4) % 2 == 0)
}

fn heart() -> Design {
    const ROWS: [&str; 10] = [
        "............",
        "..##....##..",
        ".####..####.",
        ".##########.",
        ".##########.",
        "..########..",
        "...######...",
        "....####....",
        ".....##.....",
        "............",
    ];
    Design::new(12, 10, 5).fill(|c, r| ROWS[r].as_bytes()[c] == b'#')
}

impl Huck {
    fn make(&mut self, ctx: &egui::Context) {
        if self.made.as_ref().is_some_and(|m| m.0 == self.design) {
            return;
        }
        let draft = self.design.draft();
        let texture = draft.as_ref().ok().map(|d| {
            let (ends, picks) = (d.warp.len(), d.weft.len());
            let cell = (720 / ends.max(picks)).clamp(2, 8);
            let img = render::drawdown(d, View::Cloth, false, 0..ends, 0..picks, cell);
            let img = egui::ColorImage::from_rgb([img.width, img.height], &img.rgb);
            ctx.load_texture("huck", img, egui::TextureOptions::LINEAR)
        });
        self.made = Some((self.design.clone(), draft, texture));
    }

    fn grid(&mut self, ui: &mut egui::Ui) {
        let (cols, rows) = (self.design.cols(), self.design.rows());
        let cell = (GRID / cols.max(rows) as f32).floor();
        let size = Vec2::new(cols as f32, rows as f32) * cell;
        let (space, r) = ui.allocate_exact_size(Vec2::splat(GRID), Sense::click_and_drag());
        let rect = Rect::from_center_size(space.center(), size);
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "Huck design"));
        let p = palette(ui);
        ui.painter().rect_filled(rect, 0.0, p.panel);
        for row in 0..rows {
            for col in 0..cols {
                // Column 1 is at the right, like end 1.
                let min = rect.min + Vec2::new((cols - 1 - col) as f32, row as f32) * cell;
                let at = Rect::from_min_size(min, Vec2::splat(cell));
                if self.design.get(col, row) {
                    ui.painter().rect_filled(at.shrink(1.0), 2.0, p.accent);
                }
                ui.painter().rect_stroke(
                    at,
                    0.0,
                    Stroke::new(0.5, p.line),
                    egui::StrokeKind::Middle,
                );
            }
        }
        // Where the pointer first landed decides whether it draws or clears.
        let cell_at = |at: Pos2| {
            let v = (at - rect.min) / cell;
            rect.contains(at).then(|| {
                let col = cols - 1 - (v.x as usize).min(cols - 1);
                (col, (v.y as usize).min(rows - 1))
            })
        };
        let pointer = r.interact_pointer_pos();
        if !(r.is_pointer_button_down_on() || r.clicked() || r.dragged()) {
            self.brush = None;
        } else if let Some((col, row)) = pointer.and_then(cell_at) {
            let on = *self.brush.get_or_insert(!self.design.get(col, row));
            self.design.set(col, row, on, self.mirror);
        }
    }
}

impl App {
    pub fn show_huck(&mut self, ctx: &egui::Context) {
        if !self.huck.open {
            return;
        }
        let modal = egui::Modal::new(egui::Id::unique("huck"))
            .frame(
                Frame::popup(&ctx.global_style())
                    .inner_margin(20)
                    .corner_radius(14),
            )
            .show(ctx, |ui| {
                ui.set_width(890.0);
                ui.label(strong("Huck lace designer").size(24.0));
                ui.weak("Draw where the lace goes. Everything else weaves plain.");
                ui.add_space(6.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    self.huck.grid(ui);
                    ui.vertical(|ui| self.huck_side(ui));
                });
            });
        if modal.backdrop_response.clicked() && self.dialog.is_none() {
            self.huck.open = false;
        }
    }

    fn huck_side(&mut self, ui: &mut egui::Ui) {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.x = 8.0;
        let h = &mut self.huck;
        h.make(ui.ctx());
        let side = Vec2::new(ui.available_width(), 172.0);
        let (rect, _) = ui.allocate_exact_size(side, Sense::hover());
        if let Some((_, _, Some(t))) = &h.made {
            // Whole repeats, as many as fill the strip.
            let size = t.size_vec2() * (rect.height() / t.size_vec2().y);
            let mut x = rect.left();
            while x < rect.right() {
                let at = Rect::from_min_size(Pos2::new(x, rect.top()), size);
                ui.painter().with_clip_rect(rect).image(
                    t.id(),
                    at,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
                x += size.x;
            }
        }
        let draft = match &h.made {
            Some((_, Ok(d), _)) => {
                ui.label(strong(format!(
                    "{} shafts · repeats every {} ends × {} picks",
                    d.shafts,
                    d.warp.len(),
                    d.weft.len()
                )));
                Some(d.clone())
            }
            Some((_, Err(n), _)) => {
                let text = format!(
                    "That needs {n} shafts, and {LOOM_SHAFTS} is the most there are. \
                     Make some columns alike."
                );
                ui.colored_label(palette(ui).error, text);
                None
            }
            None => None,
        };
        heading(ui, "Design");
        ui.horizontal(|ui| {
            let (mut cols, mut rows) = (h.design.cols(), h.design.rows());
            for (name, n) in [("Across", &mut cols), ("Down", &mut rows)] {
                let label = ui.label(name);
                ui.add(DragValue::new(n).range(2..=MAX_SIDE).speed(0.1))
                    .labelled_by(label.id);
            }
            if (cols, rows) != (h.design.cols(), h.design.rows()) {
                h.design.resize(cols, rows);
            }
            ui.checkbox(&mut h.mirror, "Mirror")
                .on_hover_text("Draws on both sides at once, which also saves shafts");
        });
        ui.horizontal(|ui| {
            ui.label("Start from");
            for (name, make) in [
                ("Diamond", diamond as fn() -> Design),
                ("Heart", heart),
                ("Checks", checker),
            ] {
                if ui.button(name).clicked() {
                    h.design = make();
                }
            }
            if ui.button("Clear design").clicked() {
                let d = &h.design;
                h.design = Design::new(d.cols(), d.rows(), d.unit);
            }
        });
        ui.horizontal(|ui| {
            ui.label("Threads in a block");
            segmented(
                ui,
                &mut h.design.unit,
                &[(3, "3"), (5, "5"), (7, "7")],
                false,
            );
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_enabled_ui(draft.is_some(), |ui| {
                let selected = self.ed.selection != Default::default();
                let name = match (self.home, selected) {
                    (true, _) => "Start a draft",
                    (_, true) => "Use in the selection",
                    _ => "Use in this draft",
                };
                let mut start = false;
                let mut see = false;
                if primary(ui, name).clicked() {
                    if self.home {
                        start = true;
                    } else if let Some(d) = &draft
                        && self.weave_selection(d, "huck lace", false)
                    {
                        self.huck.open = false;
                    }
                }
                if !self.home {
                    start |= ui.button("Start a new draft").clicked();
                }
                see |= ui
                    .button("3D")
                    .on_hover_text("See the yarn, and the lace after washing")
                    .clicked();
                let Some(d) = draft else { return };
                if start {
                    self.leave(&ui.ctx().clone(), Leave::Draft(Box::new(d)));
                } else if see {
                    self.open_cloth_of(d, "Huck lace");
                }
            });
            if ui.button("Close").clicked() {
                self.huck.open = false;
            }
        });
    }
}
