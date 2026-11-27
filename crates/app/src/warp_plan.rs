//! The warp length worksheet: what to wind, worked out a line at a time,
//! with the loom and the warp drawn beside it.

use crate::app::{App, Place};
use crate::canvas::color32;
use crate::theme::{heading, palette, segmented, strong};
use eframe::egui::{self, Color32, DragValue, Frame, Pos2, Rect, Sense, Stroke, Vec2};
use weftover_core::analysis;
use weftover_core::warp::{self, Plan, Totals};

const CM_PER_INCH: f32 = 2.54;
/// Widths of the worksheet, its two number columns, and the gap beside the drawings.
const SHEET: f32 = 660.0;
const INPUT: f32 = 128.0;
const AMOUNT: f32 = 132.0;
const GAP: f32 = 36.0;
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
                .custom_formatter(|n, _| tenth(n))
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
        let mut pointed = None;
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.background).inner_margin(18))
            .show(ui, |ui| {
                w.focus = None;
                let area = ui.available_rect_before_wrap();
                let both = SHEET + GAP + LOOM_SIZE.x;
                if area.width() >= both {
                    // Side by side and centred; the drawings stay put while
                    // the worksheet scrolls.
                    let left = (area.center().x - both / 2.0).round();
                    let sheet_rect = Rect::from_x_y_ranges(left..=left + SHEET, area.y_range());
                    let draw_left = left + SHEET + GAP;
                    let draw_rect =
                        Rect::from_x_y_ranges(draw_left..=draw_left + LOOM_SIZE.x, area.y_range());
                    ui.scope_builder(egui::UiBuilder::new().max_rect(sheet_rect), |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("sheet")
                            .auto_shrink(false)
                            .show(ui, |ui| {
                                // Clear of the scroll bar.
                                Frame::new()
                                    .inner_margin(egui::Margin {
                                        right: 16,
                                        ..Default::default()
                                    })
                                    .show(ui, |ui| sheet(ui, w, &t, units, draft_ends, &colors));
                            });
                    });
                    ui.scope_builder(egui::UiBuilder::new().max_rect(draw_rect), |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("drawings")
                            .auto_shrink(false)
                            .show(ui, |ui| pointed = drawings(ui, &w.plan, &t, units, before));
                    });
                } else {
                    // One column: the drawings under the worksheet.
                    let width = SHEET.min(area.width());
                    let left = (area.center().x - width / 2.0).round();
                    let column = Rect::from_x_y_ranges(left..=left + width, area.y_range());
                    ui.scope_builder(egui::UiBuilder::new().max_rect(column), |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("sheet")
                            .auto_shrink(false)
                            .show(ui, |ui| {
                                Frame::new()
                                    .inner_margin(egui::Margin {
                                        right: 16,
                                        ..Default::default()
                                    })
                                    .show(ui, |ui| {
                                        sheet(ui, w, &t, units, draft_ends, &colors);
                                        ui.add_space(18.0);
                                        pointed = drawings(ui, &w.plan, &t, units, before);
                                    });
                            });
                    });
                }
            });
        w.focus = w.focus.or(pointed);
        if w.focus != before {
            ui.ctx().request_repaint();
        }
    }
}

fn drawings(
    ui: &mut egui::Ui,
    plan: &Plan,
    t: &Totals,
    units: Units,
    focus: Option<Part>,
) -> Option<Part> {
    heading(ui, "At the end of weaving");
    ui.weak("The warp left when the last piece is woven. It is tied to the apron rod and has to pass the shafts, so it cannot be woven.");
    ui.add_space(6.0);
    loom(ui, focus);
    ui.add_space(20.0);
    heading(ui, "Your warp, end to end");
    ui.weak("Each part to scale. Take-up and shrinkage are really spread along the whole warp.");
    ui.add_space(6.0);
    strip(ui, plan, t, units, focus)
}

/// A number to a tenth, without ".0" when it is whole.
fn tenth(n: f64) -> String {
    if (n - n.round()).abs() < 0.05 {
        format!("{n:.0}")
    } else {
        format!("{n:.1}")
    }
}

/// A length as it goes in the right-hand column: plain, to a tenth.
fn amount(units: Units, cm: f32) -> String {
    let (v, unit) = if units.inches {
        (cm / CM_PER_INCH, "in")
    } else {
        (cm, "cm")
    };
    if (v - v.round()).abs() < 0.05 {
        format!("{v:.0} {unit}")
    } else {
        format!("{v:.1} {unit}")
    }
}

/// One line of the worksheet: what it is and why, the weaver's number,
/// and what the line adds. Shaded while the pointer is on it.
fn line(
    ui: &mut egui::Ui,
    focus: &mut Option<Part>,
    part: Option<Part>,
    name: &str,
    why: &str,
    input: impl FnOnce(&mut egui::Ui),
    adds: Option<String>,
) {
    let p = palette(ui);
    let shade = ui.painter().add(egui::Shape::Noop);
    let top = ui.cursor().top();
    ui.horizontal_top(|ui| {
        let words = ui.available_width() - INPUT - AMOUNT - 2.0 * ui.spacing().item_spacing.x;
        ui.allocate_ui_with_layout(
            Vec2::new(words, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(words);
                if !name.is_empty() {
                    ui.label(strong(name));
                }
                if !why.is_empty() {
                    ui.weak(why);
                }
            },
        );
        ui.allocate_ui_with_layout(
            Vec2::new(INPUT, 30.0),
            egui::Layout::right_to_left(egui::Align::Min),
            input,
        );
        ui.allocate_ui_with_layout(
            Vec2::new(AMOUNT, 30.0),
            egui::Layout::right_to_left(egui::Align::Min),
            |ui| {
                ui.add_space(8.0);
                if let Some(text) = adds {
                    ui.label(egui::RichText::new(text).size(16.0));
                }
            },
        );
    });
    let row = Rect::from_x_y_ranges(ui.max_rect().x_range(), top - 4.0..=ui.cursor().top());
    if part.is_some() && ui.rect_contains_pointer(row) {
        *focus = part;
    }
    if part.is_some() && *focus == part {
        ui.painter().set(
            shade,
            egui::Shape::rect_filled(row.expand2(Vec2::new(6.0, 0.0)), 6.0, p.hover),
        );
    }
    ui.add_space(8.0);
}

/// The running total from the section before, at the head of a section.
fn carried(ui: &mut egui::Ui, letter: &str, name: &str, cm: f32, units: Units) {
    line(
        ui,
        &mut None,
        None,
        "",
        &format!("{name} ({letter})"),
        |_| {},
        Some(amount(units, cm)),
    );
}

/// A ruled, lettered total at the foot of a section.
fn total(ui: &mut egui::Ui, letter: &str, text: &str, cm: f32, units: Units) {
    let p = palette(ui);
    let rule = ui.cursor().top();
    let right = ui.max_rect().right();
    ui.painter().hline(
        right - AMOUNT - INPUT * 0.4..=right,
        rule,
        Stroke::new(1.5, p.ink),
    );
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        badge(ui, letter);
        ui.label(strong(text).size(17.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(8.0);
            ui.label(strong(amount(units, cm)).size(18.0));
        });
    });
}

/// A worksheet letter in a circle.
fn badge(ui: &mut egui::Ui, letter: &str) {
    let p = palette(ui);
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 14.0, p.accent);
    let ink = if ui.visuals().dark_mode {
        p.background
    } else {
        Color32::WHITE
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        letter,
        egui::FontId::new(16.0, crate::theme::semibold()),
        ink,
    );
}

/// A lettered part of the worksheet.
fn section(ui: &mut egui::Ui, letter: &str, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    let p = palette(ui);
    Frame::new()
        .fill(p.panel)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(10)
        .inner_margin(egui::Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(strong(format!("Step {letter}")).color(p.accent).size(14.0));
                ui.label(strong(title).size(19.0));
            });
            ui.add_space(8.0);
            add(ui);
        });
    ui.add_space(12.0);
}

fn percent(ui: &mut egui::Ui, value: &mut f32, max: f32, label: &str) {
    let r = ui.add(
        DragValue::new(value)
            .range(0.0..=max)
            .speed(0.2)
            .max_decimals(1)
            .custom_formatter(|n, _| tenth(n))
            .suffix(" %"),
    );
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, label));
}

fn sheet(
    ui: &mut egui::Ui,
    w: &mut WarpPlan,
    t: &Totals,
    units: Units,
    draft_ends: usize,
    colors: &[(Color32, usize)],
) {
    let p = palette(ui);
    let focus = &mut w.focus;
    let plan = &mut w.plan;
    // What the lines add, as the numbers stand at the start of this frame.
    let was = *plan;
    ui.label("Start from the cloth you want and add what weaving, fringes, washing and the loom take. Type or drag any number; the totals follow.");
    ui.add_space(10.0);
    // Column heads, as on a paper worksheet.
    ui.horizontal(|ui| {
        let words = ui.available_width() - INPUT - AMOUNT - 2.0 * ui.spacing().item_spacing.x;
        ui.add_space(words + 18.0);
        for (text, width) in [("Your numbers", INPUT), ("Adds", AMOUNT)] {
            ui.allocate_ui_with_layout(
                Vec2::new(width, 20.0),
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    ui.add_space(if text == "Adds" { 24.0 } else { 0.0 });
                    ui.label(egui::RichText::new(text).small().color(p.weak));
                },
            );
        }
    });
    let pieces = plan.pieces as f32;
    section(ui, "A", "The cloth", |ui| {
        line(
            ui,
            focus,
            Some(Part::Cloth),
            "Finished length of each piece",
            "After washing, not counting fringes.",
            |ui| {
                units.field(ui, &mut plan.finished, 5000.0, "Finished length");
            },
            Some(amount(units, was.finished * pieces)),
        );
        line(
            ui,
            focus,
            Some(Part::Cloth),
            "Number of pieces",
            "",
            |ui| {
                let word = if plan.pieces == 1 {
                    " piece"
                } else {
                    " pieces"
                };
                let r = ui.add(DragValue::new(&mut plan.pieces).range(1..=50).suffix(word));
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, "Pieces"));
            },
            None,
        );
        line(
            ui,
            focus,
            Some(Part::Hems),
            "Headings and hems, each piece",
            "Both ends together.",
            |ui| {
                units.field(ui, &mut plan.hems, 200.0, "Headings and hems");
            },
            Some(format!("+ {}", amount(units, was.hems * pieces))),
        );
        line(
            ui,
            focus,
            Some(Part::Test),
            "Test piece",
            "Woven first, to check the threading and the beat.",
            |ui| {
                units.field(ui, &mut plan.test_piece, 200.0, "Test piece");
            },
            Some(format!("+ {}", amount(units, was.test_piece))),
        );
        total(ui, "A", "Cloth to weave", t.a, units);
    });
    section(ui, "B", "Take-up while weaving", |ui| {
        carried(ui, "A", "Cloth to weave", t.a, units);
        line(
            ui,
            focus,
            Some(Part::TakeUp),
            "Take-up",
            "The warp bends over and under the weft. Usually 10 to 12 percent; almost none for weft-faced weaves.",
            |ui| percent(ui, &mut plan.take_up, 30.0, "Take-up"),
            Some(format!("+ {}", amount(units, t.take_up))),
        );
        total(ui, "B", "With take-up", t.b, units);
    });
    section(ui, "C", "Fringes", |ui| {
        carried(ui, "B", "With take-up", t.b, units);
        let why = match t.fringes {
            0 => "Leave at 0 for hemmed ends.".to_owned(),
            1 => "1 fringe needs warp of its own.".to_owned(),
            n => format!("{n} fringes need warp of their own."),
        };
        line(
            ui,
            focus,
            Some(Part::Fringe),
            "Length of each fringe",
            &why,
            |ui| {
                units.field(ui, &mut plan.fringe, 200.0, "Fringe length");
            },
            Some(format!("+ {}", amount(units, t.fringe_total))),
        );
        if plan.fringe > 0.0 {
            line(
                ui,
                focus,
                Some(Part::Fringe),
                "",
                "",
                |ui| {
                    ui.vertical(|ui| {
                        ui.checkbox(&mut plan.twisted, "Twisted or braided");
                        ui.checkbox(&mut plan.waste_fringes, "Ends from loom waste");
                    });
                },
                None,
            );
            ui.weak("Twisted or braided fringes take half again. The fringes at the very start and end can come from the loom waste.");
            ui.add_space(6.0);
        }
        total(ui, "C", "With fringes", t.c, units);
    });
    section(ui, "D", "Washing", |ui| {
        carried(ui, "C", "With fringes", t.c, units);
        line(
            ui,
            focus,
            Some(Part::Shrinkage),
            "Shrinkage",
            "Weave and wash a sample to know your yarn.",
            |ui| percent(ui, &mut plan.shrinkage, 40.0, "Shrinkage"),
            Some(format!("+ {}", amount(units, t.shrinkage))),
        );
        total(ui, "D", "With shrinkage", t.d, units);
    });
    section(ui, "E", "On the loom", |ui| {
        carried(ui, "D", "With shrinkage", t.d, units);
        line(
            ui,
            focus,
            Some(Part::Experiments),
            "Experiments",
            "Optional: extra for trying other weft colors and patterns afterwards.",
            |ui| {
                let mut on = plan.experiments > 0.0;
                if on {
                    units.field(ui, &mut plan.experiments, 1000.0, "Experiments");
                }
                if ui.checkbox(&mut on, "Leave extra").changed() {
                    plan.experiments = if on { warp::EXPERIMENTS } else { 0.0 };
                }
            },
            Some(format!("+ {}", amount(units, was.experiments))),
        );
        line(
            ui,
            focus,
            Some(Part::LoomWaste),
            "Loom waste",
            "Warp tied on and behind the shafts, which cannot be woven.",
            |ui| {
                units.field(ui, &mut plan.loom_waste, 300.0, "Loom waste");
            },
            Some(format!("+ {}", amount(units, was.loom_waste))),
        );
        ui.horizontal(|ui| {
            ui.weak("My loom is a");
            if ui.button("Table loom").clicked() {
                plan.loom_waste = warp::TABLE_LOOM_WASTE;
            }
            if ui.button("Floor loom").clicked() {
                plan.loom_waste = warp::FLOOR_LOOM_WASTE;
            }
        });
        ui.add_space(8.0);
        total(ui, "E", "Warp length to wind", t.e, units);
    });

    Frame::new()
        .fill(p.accent_soft)
        .stroke(Stroke::new(1.5, p.accent))
        .corner_radius(10)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(strong(format!("Wind each end {}", units.show(t.e))).size(22.0));
            ui.weak("Rounded up. Always round up rather than down.");
            ui.add_space(10.0);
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
                strong(format!("Warp yarn: about {}", units.long(length * ends as f32))).size(18.0),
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
    ui.add_space(18.0);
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
