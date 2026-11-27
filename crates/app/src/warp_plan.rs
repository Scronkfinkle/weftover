//! The warp length worksheet: what to wind, worked out a line at a time,
//! with the loom and the warp drawn beside it.

use crate::app::{App, Place};
use crate::canvas::color32;
use crate::theme::{heading, palette, segmented, strong};
use eframe::egui::{self, Color32, DragValue, Frame, Pos2, Rect, Sense, Stroke, Vec2};
use weftover_core::analysis;
use weftover_core::warp::{self, Plan, Totals};

const CM_PER_INCH: f32 = 2.54;
const SHEET: f32 = 560.0;
const LOOM_SIZE: Vec2 = Vec2::new(470.0, 250.0);

/// The part of the warp a line of the worksheet is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Test,
    Cloth,
    Hems,
    TakeUp,
    Fringe,
    Shrinkage,
    Experiments,
    LoomWaste,
}

impl Part {
    fn name(self) -> &'static str {
        match self {
            Part::Test => "Test piece",
            Part::Cloth => "Finished cloth",
            Part::Hems => "Headings and hems",
            Part::TakeUp => "Take-up",
            Part::Fringe => "Fringes",
            Part::Shrinkage => "Shrinkage",
            Part::Experiments => "Experiments",
            Part::LoomWaste => "Loom waste",
        }
    }

    fn color(self) -> Color32 {
        match self {
            Part::Test => Color32::from_rgb(150, 160, 170),
            Part::Cloth => Color32::from_rgb(70, 100, 170),
            Part::Hems => Color32::from_rgb(120, 150, 210),
            Part::TakeUp => Color32::from_rgb(110, 165, 120),
            Part::Fringe => Color32::from_rgb(215, 160, 70),
            Part::Shrinkage => Color32::from_rgb(160, 120, 180),
            Part::Experiments => Color32::from_rgb(120, 180, 180),
            Part::LoomWaste => Color32::from_rgb(205, 60, 50),
        }
    }

    /// Whether this ends up as cloth on the front beam.
    fn woven(self) -> bool {
        !matches!(self, Part::LoomWaste | Part::Fringe)
    }
}

/// The worksheet's state, kept while the program runs.
#[derive(Default)]
pub struct WarpPlan {
    pub plan: Plan,
    /// Ends to wind, when not the draft's own count.
    pub ends: Option<usize>,
    /// The part under the pointer, to light up in the drawings.
    focus: Option<Part>,
}

/// Lengths shown in the weaver's units; kept in centimetres.
#[derive(Clone, Copy)]
struct Units {
    inches: bool,
}

impl Units {
    fn show(self, cm: f32) -> String {
        if self.inches {
            let inches = warp::round_up(cm / CM_PER_INCH, 1.0);
            format!("{inches:.0} in ({:.1} yd)", inches / 36.0)
        } else {
            let cm = warp::round_up(cm, 1.0);
            format!("{cm:.0} cm ({:.2} m)", cm / 100.0)
        }
    }

    fn long(self, cm: f32) -> String {
        if self.inches {
            format!("{:.0} yards", warp::round_up(cm / CM_PER_INCH / 36.0, 1.0))
        } else {
            format!("{:.0} metres", warp::round_up(cm / 100.0, 1.0))
        }
    }

    /// A field for a length; returns whether it changed.
    fn field(self, ui: &mut egui::Ui, cm: &mut f32, max_cm: f32, label: &str) -> bool {
        let scale = if self.inches { CM_PER_INCH } else { 1.0 };
        let mut v = *cm / scale;
        let r = ui.add(
            DragValue::new(&mut v)
                .range(0.0..=max_cm / scale)
                .speed(0.5)
                .max_decimals(1)
                .suffix(if self.inches { " in" } else { " cm" }),
        );
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, label));
        if r.changed() {
            *cm = v * scale;
        }
        r.changed()
    }
}

impl App {
    pub fn open_warp_plan(&mut self) {
        self.visit(Place::Warp);
    }

    pub fn show_warp_plan(&mut self, ui: &mut egui::Ui) {
        let title = format!("Warp length for {}", self.name());
        let mut inches = self.settings.inches;
        self.place_bar(ui, &title, |_, ui| {
            let units = [(false, "Centimetres"), (true, "Inches")];
            ui.allocate_ui_with_layout(
                Vec2::new(220.0, 34.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| segmented(ui, &mut inches, &units, false),
            );
        });
        if inches != self.settings.inches {
            self.settings.inches = inches;
            self.save_settings();
        }
        let units = Units { inches };
        let p = palette(ui);
        let draft_ends = self.doc.draft().warp.len();
        let counts = analysis::color_counts(self.doc.draft());
        let colors: Vec<(Color32, usize)> = counts
            .iter()
            .filter(|(_, ends, _)| *ends > 0)
            .map(|(c, ends, _)| (color32(self.doc.draft().color(*c)), *ends))
            .collect();
        let w = &mut self.warp_plan;
        let before = w.focus;
        let t = w.plan.totals();
        // The drawings stay put while the worksheet scrolls.
        let mut pointed = None;
        egui::Panel::right("warp-drawings")
            .frame(Frame::new().fill(p.background).inner_margin(18))
            .exact_size(LOOM_SIZE.x + 36.0)
            .resizable(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("drawings")
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        heading(ui, "At the end of weaving");
                        ui.weak("The warp that is left when the last piece is woven. It is tied to the apron rod and has to pass the shafts, so it cannot be woven.");
                        ui.add_space(6.0);
                        loom(ui, before);
                        ui.add_space(18.0);
                        heading(ui, "Your warp, end to end");
                        ui.weak("Each part to scale. Take-up and shrinkage are really spread along the whole warp.");
                        ui.add_space(6.0);
                        pointed = strip(ui, &w.plan, &t, units, before);
                    });
            });
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.background).inner_margin(18))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        w.focus = None;
                        ui.vertical(|ui| {
                            ui.set_max_width(SHEET);
                            sheet(ui, w, &t, units, draft_ends, &colors);
                        });
                    });
            });
        w.focus = w.focus.or(pointed);
        if w.focus != before {
            ui.ctx().request_repaint();
        }
    }
}

/// One line of the worksheet: what it is, why, and the weaver's number.
fn line(
    ui: &mut egui::Ui,
    focus: &mut Option<Part>,
    part: Option<Part>,
    name: &str,
    why: &str,
    input: impl FnOnce(&mut egui::Ui),
) {
    let top = ui.cursor().top();
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_width(SHEET - 190.0);
            ui.label(strong(name));
            if !why.is_empty() {
                ui.weak(why);
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), input);
    });
    let row = Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=ui.cursor().top());
    if part.is_some() && ui.rect_contains_pointer(row) {
        *focus = part;
    }
    ui.add_space(6.0);
}

/// A lettered total at the foot of a section.
fn total(ui: &mut egui::Ui, letter: &str, text: &str, cm: f32, units: Units) {
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(strong(format!("{letter}  {text}")));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(strong(units.show(cm)).size(17.0));
        });
    });
}

fn section(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let p = palette(ui);
    Frame::new()
        .fill(p.panel)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(10)
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    ui.add_space(10.0);
}

fn sheet(
    ui: &mut egui::Ui,
    w: &mut WarpPlan,
    t: &Totals,
    units: Units,
    draft_ends: usize,
    colors: &[(Color32, usize)],
) {
    let focus = &mut w.focus;
    let plan = &mut w.plan;
    ui.label("Start from the length of cloth you want, and add what weaving, fringes, washing and the loom will take. Change any number; the totals follow.");
    ui.add_space(10.0);
    section(ui, |ui| {
        line(
            ui,
            focus,
            Some(Part::Cloth),
            "Finished length of each piece",
            "After washing, not counting fringes.",
            |ui| {
                units.field(ui, &mut plan.finished, 5000.0, "Finished length");
            },
        );
        line(ui, focus, Some(Part::Cloth), "How many pieces", "", |ui| {
            let word = if plan.pieces == 1 {
                " piece"
            } else {
                " pieces"
            };
            let r = ui.add(DragValue::new(&mut plan.pieces).range(1..=50).suffix(word));
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, "Pieces"));
        });
        line(
            ui,
            focus,
            Some(Part::Hems),
            "Headings and hems, each piece",
            "Both ends together.",
            |ui| {
                units.field(ui, &mut plan.hems, 200.0, "Headings and hems");
            },
        );
        line(
            ui,
            focus,
            Some(Part::Test),
            "Test piece",
            "Woven first, to check the threading and get the beat right.",
            |ui| {
                units.field(ui, &mut plan.test_piece, 200.0, "Test piece");
            },
        );
        total(ui, "A", "Cloth to weave", t.a, units);
    });
    section(ui, |ui| {
        line(
            ui,
            focus,
            Some(Part::TakeUp),
            "Take-up while weaving",
            "The warp bends over and under the weft. Usually 10 to 12 percent; almost none for weft-faced weaves.",
            |ui| {
                let r = ui.add(
                    DragValue::new(&mut plan.take_up)
                        .range(0.0..=30.0)
                        .speed(0.2)
                        .max_decimals(1)
                        .suffix(" %"),
                );
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::SpinButton, true, "Take-up")
                });
            },
        );
        total(ui, "B", "A with take-up", t.b, units);
    });
    section(ui, |ui| {
        line(
            ui,
            focus,
            Some(Part::Fringe),
            "Length of each fringe",
            "Leave at 0 for hemmed ends.",
            |ui| {
                units.field(ui, &mut plan.fringe, 200.0, "Fringe length");
            },
        );
        if plan.fringe > 0.0 {
            line(ui, focus, Some(Part::Fringe), "", "", |ui| {
                ui.vertical(|ui| {
                    ui.checkbox(&mut plan.twisted, "Twisted or braided (half again)");
                    ui.checkbox(
                        &mut plan.waste_fringes,
                        "Loom waste makes the first and last fringe",
                    );
                });
            });
            ui.weak(format!(
                "{} fringes need warp of their own: {}.",
                t.fringes,
                units.show(t.fringe_total)
            ));
        }
        total(ui, "C", "B with fringes", t.c, units);
    });
    section(ui, |ui| {
        line(
            ui,
            focus,
            Some(Part::Shrinkage),
            "Shrinkage in washing",
            "Weave and wash a sample to know your yarn.",
            |ui| {
                let r = ui.add(
                    DragValue::new(&mut plan.shrinkage)
                        .range(0.0..=40.0)
                        .speed(0.2)
                        .max_decimals(1)
                        .suffix(" %"),
                );
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::SpinButton, true, "Shrinkage")
                });
            },
        );
        total(ui, "D", "C with shrinkage", t.d, units);
    });
    section(ui, |ui| {
        line(
            ui,
            focus,
            Some(Part::Experiments),
            "Experiments",
            "Extra for trying other weft colors and patterns afterwards. Optional.",
            |ui| {
                let mut on = plan.experiments > 0.0;
                if ui.checkbox(&mut on, "Leave extra").changed() {
                    plan.experiments = if on { warp::EXPERIMENTS } else { 0.0 };
                }
                if on {
                    units.field(ui, &mut plan.experiments, 1000.0, "Experiments");
                }
            },
        );
        line(
            ui,
            focus,
            Some(Part::LoomWaste),
            "Loom waste",
            "Warp tied on and behind the shafts, which cannot be woven.",
            |ui| {
                units.field(ui, &mut plan.loom_waste, 300.0, "Loom waste");
                if ui.small_button("Floor loom").clicked() {
                    plan.loom_waste = warp::FLOOR_LOOM_WASTE;
                }
                if ui.small_button("Table loom").clicked() {
                    plan.loom_waste = warp::TABLE_LOOM_WASTE;
                }
            },
        );
        total(ui, "E", "Warp length to wind", t.e, units);
    });

    let p = palette(ui);
    Frame::new()
        .fill(p.accent_soft)
        .stroke(Stroke::new(1.5, p.accent))
        .corner_radius(10)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(strong(format!("Wind each end {}", units.show(t.e))).size(21.0));
            ui.weak("Rounded up. Always round up rather than down.");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Ends in the warp");
                let mut ends = w.ends.unwrap_or(draft_ends);
                let r = ui.add(DragValue::new(&mut ends).range(1..=20000));
                r.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::SpinButton, true, "Ends in the warp")
                });
                if r.changed() {
                    w.ends = (ends != draft_ends).then_some(ends);
                }
                if w.ends.is_some() && ui.small_button("Same as the draft").clicked() {
                    w.ends = None;
                }
            });
            let ends = w.ends.unwrap_or(draft_ends);
            let length = warp::round_up(t.e, if units.inches { CM_PER_INCH } else { 1.0 });
            ui.label(
                strong(format!(
                    "Warp yarn: about {}",
                    units.long(length * ends as f32)
                ))
                .size(18.0),
            );
            if w.ends.is_none() && colors.len() > 1 {
                ui.add_space(4.0);
                for (color, n) in colors {
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                        ui.painter().rect_filled(rect, 3.0, *color);
                        ui.label(format!("{n} ends: about {}", units.long(length * *n as f32)));
                    });
                }
            }
            if w.ends.is_none() {
                ui.weak("Counted from the draft. If your warp is wider than the draft, type your own number of ends.");
            }
        });
}

/// The loom from the side at the end of weaving, lighting up `focus`.
fn loom(ui: &mut egui::Ui, focus: Option<Part>) {
    let p = palette(ui);
    let (rect, _) = ui.allocate_exact_size(LOOM_SIZE, Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 10.0, p.panel);
    let at = |x: f32, y: f32| rect.min + Vec2::new(x, y);
    let frame = Color32::from_gray(185);
    let dim = Color32::from_gray(150);
    let lit = |part: Part| focus == Some(part);
    let woven_lit = focus.is_some_and(Part::woven);
    let waste_lit = lit(Part::LoomWaste);
    let cloth = if woven_lit {
        Part::Cloth.color()
    } else {
        Color32::from_rgb(170, 150, 120)
    };

    // Frame: uprights and a base.
    for x in [70.0, 400.0] {
        painter.line_segment([at(x, 60.0), at(x, 225.0)], Stroke::new(8.0, frame));
    }
    painter.line_segment([at(40.0, 225.0), at(440.0, 225.0)], Stroke::new(8.0, frame));
    // Breast beam and back beam bars across the top.
    painter.rect_filled(
        Rect::from_center_size(at(70.0, 72.0), Vec2::new(26.0, 18.0)),
        3.0,
        frame,
    );
    // Front beam with the woven cloth rolled on it.
    let front = at(110.0, 165.0);
    painter.circle_filled(front, 34.0, cloth);
    for r in [10.0, 18.0, 26.0] {
        painter.circle_stroke(front, r, Stroke::new(1.5, Color32::from_black_alpha(70)));
    }
    painter.line_segment([at(144.0, 165.0), at(80.0, 70.0)], Stroke::new(6.0, cloth));
    // Woven cloth from the breast beam to the final edge.
    let edge = at(165.0, 70.0);
    painter.line_segment([at(80.0, 70.0), edge], Stroke::new(6.0, cloth));
    // Shafts with heddles.
    for x in [230.0, 260.0] {
        painter.line_segment([at(x, 35.0), at(x, 105.0)], Stroke::new(3.0, dim));
        painter.circle_stroke(at(x, 70.0), 5.0, Stroke::new(2.0, dim));
    }
    // The last of the warp: from the final edge to the apron rod.
    let rod = at(340.0, 70.0);
    let waste = if waste_lit {
        Part::LoomWaste.color()
    } else {
        Color32::from_gray(110)
    };
    let width = if waste_lit { 5.0 } else { 2.0 };
    painter.extend(egui::Shape::dashed_line(
        &[edge, rod],
        Stroke::new(width, waste),
        9.0,
        5.0,
    ));
    painter.circle_filled(edge, 5.0, p.ink);
    painter.circle_filled(rod, 6.0, p.ink);
    // Lashing from the apron rod to the back beam, which is empty now.
    let back = at(400.0, 150.0);
    painter.line_segment([rod, back + Vec2::new(-20.0, -18.0)], Stroke::new(1.5, dim));
    painter.circle_filled(back, 26.0, frame);
    painter.circle_stroke(back, 26.0, Stroke::new(2.0, dim));

    let font = egui::FontId::proportional(13.5);
    let text = |pos: Pos2, align: egui::Align2, s: &str, color: Color32| {
        painter.text(pos, align, s, font.clone(), color);
    };
    let ink = |on: bool| if on { p.ink } else { p.weak };
    text(
        at(165.0, 52.0),
        egui::Align2::CENTER_BOTTOM,
        "Final edge",
        p.weak,
    );
    text(at(245.0, 115.0), egui::Align2::CENTER_TOP, "Shafts", p.weak);
    text(
        at(340.0, 52.0),
        egui::Align2::CENTER_BOTTOM,
        "Apron rod",
        p.weak,
    );
    text(
        at(252.0, 30.0),
        egui::Align2::CENTER_BOTTOM,
        "Loom waste",
        if waste_lit {
            Part::LoomWaste.color()
        } else {
            p.weak
        },
    );
    text(
        at(110.0, 205.0),
        egui::Align2::CENTER_TOP,
        "Woven cloth on the front beam",
        ink(woven_lit),
    );
    text(
        at(400.0, 182.0),
        egui::Align2::CENTER_TOP,
        "Back beam",
        p.weak,
    );
}

/// The warp laid out end to end, each part to scale. Returns the part under
/// the pointer.
fn strip(
    ui: &mut egui::Ui,
    plan: &Plan,
    t: &Totals,
    units: Units,
    focus: Option<Part>,
) -> Option<Part> {
    let width = LOOM_SIZE.x;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 46.0), Sense::hover());
    let mut parts: Vec<(Part, f32)> = vec![(Part::Test, plan.test_piece)];
    for i in 0..plan.pieces {
        if i > 0 && t.fringes > 0 {
            let each = t.fringe_total / t.fringes as f32;
            // One fringe ends this piece, another starts the next.
            parts.push((Part::Fringe, each * 2.0));
        }
        parts.push((Part::Hems, plan.hems / 2.0));
        parts.push((Part::Cloth, plan.finished));
        parts.push((Part::Hems, plan.hems / 2.0));
    }
    if !plan.waste_fringes && t.fringes > 0 {
        let each = t.fringe_total / t.fringes as f32;
        parts.insert(0, (Part::Fringe, each));
        parts.push((Part::Fringe, each));
    }
    parts.push((Part::TakeUp, t.take_up));
    parts.push((Part::Shrinkage, t.shrinkage));
    parts.push((Part::Experiments, plan.experiments));
    parts.push((Part::LoomWaste, plan.loom_waste));
    let all: f32 = parts.iter().map(|p| p.1).sum::<f32>().max(1.0);
    let mut x = rect.left();
    let mut hovered = None;
    let pointer = response.hover_pos();
    for (part, len) in &parts {
        if *len <= 0.0 {
            continue;
        }
        let w = len / all * width;
        let r = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(w, rect.height()));
        let faded = focus.is_some_and(|f| f != *part);
        let color = if faded {
            part.color().gamma_multiply(0.35)
        } else {
            part.color()
        };
        ui.painter()
            .rect_filled(r.shrink2(Vec2::new(0.5, 0.0)), 2.0, color);
        if pointer.is_some_and(|q| r.contains(q)) {
            hovered = Some(*part);
        }
        x += w;
    }
    ui.add_space(8.0);
    // A key, which also names each part's length.
    let mut seen: Vec<Part> = Vec::new();
    for (part, _) in &parts {
        if !seen.contains(part) {
            seen.push(*part);
        }
    }
    egui::Grid::new("strip-key")
        .num_columns(3)
        .spacing([10.0, 4.0])
        .show(ui, |ui| {
            for part in seen {
                let len: f32 = parts.iter().filter(|q| q.0 == part).map(|q| q.1).sum();
                if len <= 0.0 {
                    continue;
                }
                let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                ui.painter().rect_filled(r, 3.0, part.color());
                let on = focus == Some(part);
                let name = if on {
                    strong(part.name())
                } else {
                    egui::RichText::new(part.name())
                };
                let key = ui.label(name);
                let value = ui.label(units.show(len));
                if key.hovered() || value.hovered() {
                    hovered = Some(part);
                }
                ui.end_row();
            }
        });
    hovered
}
