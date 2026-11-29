//! Modal dialogs and toasts.

use crate::app::{App, Leave};
use crate::theme::{self, palette, primary, strong};
use eframe::egui::{self, Align2, DragValue, Frame, Key, Margin, Stroke};
use web_time::Instant;
use weftover_core::draft::{LOOM_SHAFTS, MAX_SHAFTS, MAX_THREADS};
use weftover_core::{Axis, Draft, ops};

#[derive(Clone, Copy)]
pub struct Size {
    pub shafts: usize,
    pub treadles: usize,
    pub ends: usize,
    pub picks: usize,
}

impl Default for Size {
    fn default() -> Self {
        Self {
            shafts: 8,
            treadles: 10,
            ends: 200,
            picks: 200,
        }
    }
}

impl Size {
    pub fn of(d: &Draft) -> Self {
        Self {
            shafts: d.shafts,
            treadles: d.treadles,
            ends: d.warp.len(),
            picks: d.weft.len(),
        }
    }
}

pub enum Dialog {
    New(Size),
    Resize(Size),
    Unsaved(Leave),
    Discard(crate::store::Found),
    Shortcuts,
    Feedback,
    Message(String, Vec<String>),
}

type Action = Box<dyn FnOnce(&mut App, &egui::Context)>;

impl App {
    pub fn show_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        let mut close = false;
        let mut then: Option<Action> = None;
        let enter = ctx.input(|i| i.key_pressed(Key::Enter));
        let current = Size::of(self.doc.draft());
        let modal = egui::Modal::new(egui::Id::unique("dialog"))
            .frame(
                Frame::popup(&ctx.global_style())
                    .inner_margin(22)
                    .corner_radius(14),
            )
            .show(ctx, |ui| {
                ui.set_width(if matches!(dialog, Dialog::Shortcuts) {
                    460.0
                } else {
                    360.0
                });
                match &mut dialog {
                    Dialog::New(size) => {
                        ui.heading("New draft");
                        ui.weak("You can change any of this later.");
                        ui.add_space(6.0);
                        size_fields(ui, size);
                        buttons(ui, |ui| {
                            if primary(ui, "Create").clicked() || enter {
                                let s = *size;
                                then = Some(Box::new(move |app, _| {
                                    app.load(
                                        Draft::new(s.shafts, s.treadles, s.ends, s.picks),
                                        None,
                                    );
                                }));
                            }
                            close |= ui.button("Cancel").clicked();
                        });
                    }
                    Dialog::Resize(size) => {
                        ui.heading("Draft size");
                        ui.add_space(6.0);
                        size_fields(ui, size);
                        let smaller = size.shafts < current.shafts
                            || size.treadles < current.treadles
                            || size.ends < current.ends
                            || size.picks < current.picks;
                        if smaller {
                            ui.weak(
                                "Making it smaller removes what no longer fits. You can undo it.",
                            );
                        }
                        buttons(ui, |ui| {
                            if primary(ui, "Apply").clicked() || enter {
                                let s = *size;
                                then = Some(Box::new(move |app, _| {
                                    app.edit(|d| {
                                        ops::set_shafts(d, s.shafts);
                                        ops::set_treadles(d, s.treadles);
                                        ops::resize(d, Axis::Warp, s.ends);
                                        ops::resize(d, Axis::Weft, s.picks);
                                    });
                                }));
                            }
                            close |= ui.button("Cancel").clicked();
                        });
                    }
                    Dialog::Unsaved(to) => {
                        ui.heading("Save your changes?");
                        ui.label("This draft has changes that have not been saved.");
                        buttons(ui, |ui| {
                            let (a, b) = (to.clone(), to.clone());
                            // Enter on a chosen button means that button.
                            let enter = enter && ui.memory(|m| m.focused().is_none());
                            if primary(ui, "Save").clicked() || enter {
                                then = Some(Box::new(move |app, ctx| {
                                    if app.save(false) {
                                        app.go(ctx, a);
                                    }
                                }));
                            }
                            if ui.button("Don't save").clicked() {
                                then = Some(Box::new(move |app, ctx| app.go(ctx, b)));
                            }
                            close |= ui.button("Cancel").clicked();
                        });
                    }
                    Dialog::Discard(found) => {
                        ui.heading("Discard this work?");
                        ui.label(format!("{} cannot be brought back afterwards.", found.name));
                        buttons(ui, |ui| {
                            close |= primary(ui, "Keep it").clicked();
                            if ui.button("Discard for good").clicked() {
                                let found = found.clone();
                                then = Some(Box::new(move |app, ctx| {
                                    found.discard();
                                    app.run(ctx, crate::app::Cmd::Home);
                                }));
                            }
                        });
                    }
                    Dialog::Shortcuts => {
                        ui.heading("Mouse and keys");
                        ui.add_space(6.0);
                        shortcuts(ui);
                        buttons(ui, |ui| close |= primary(ui, "Close").clicked() || enter);
                    }
                    Dialog::Feedback => {
                        ui.heading("Feedback");
                        ui.add_space(6.0);
                        ui.label("Something not working, or an idea?");
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.label("Write to ");
                            let mail = ui
                                .add(egui::Link::new(crate::home::FEEDBACK))
                                .on_hover_text("Opens your mail program");
                            if mail.clicked() {
                                crate::home::send_feedback(ui.ctx());
                            }
                        });
                        buttons(ui, |ui| close |= primary(ui, "Close").clicked() || enter);
                    }
                    Dialog::Message(text, notes) => {
                        ui.label(strong(text.as_str()));
                        egui::ScrollArea::vertical()
                            .max_height(260.0)
                            .show(ui, |ui| {
                                for n in notes {
                                    ui.label(format!("• {n}"));
                                }
                            });
                        buttons(ui, |ui| close |= primary(ui, "OK").clicked() || enter);
                    }
                }
            });
        if let Some(f) = then {
            f(self, ctx);
        } else if !close && !modal.should_close() {
            self.dialog = Some(dialog);
        }
    }

    pub fn show_toast(&mut self, ctx: &egui::Context) {
        let Some(toast) = &self.toast else { return };
        // Undo must not change the draft behind another screen.
        if !self.places.is_empty() && toast.undo.is_some() {
            return;
        }
        let left = toast.until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(left);
        let (mut undo, mut dismiss) = (false, false);
        egui::Area::new(egui::Id::unique("toast"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, [0.0, -84.0])
            .show(ctx, |ui| {
                let p = palette(ui);
                let line = if toast.error { p.error } else { p.line };
                Frame::popup(ui.style())
                    .stroke(Stroke::new(1.0, line))
                    .corner_radius(10)
                    .inner_margin(Margin::symmetric(16, 9))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(egui::Label::new(&toast.text).extend());
                            if toast.undo == Some(self.doc.revision()) {
                                undo = ui.link(strong("Undo")).clicked();
                            }
                            let close = theme::icon_button(
                                ui,
                                crate::icons::Icon::Close,
                                "Dismiss",
                                false,
                                true,
                            );
                            dismiss = close.clicked();
                        });
                    });
            });
        if undo {
            self.doc.undo();
            self.clamp();
        }
        if undo || dismiss {
            self.toast = None;
        }
    }
}

fn buttons(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(12.0);
    ui.horizontal(add);
}

fn size_fields(ui: &mut egui::Ui, s: &mut Size) {
    // A file from elsewhere may already have more.
    let most = LOOM_SHAFTS.max(s.shafts);
    egui::Grid::new("size")
        .num_columns(2)
        .spacing([24.0, 8.0])
        .show(ui, |ui| {
            for (name, value, max) in [
                ("Shafts", &mut s.shafts, most),
                ("Treadles", &mut s.treadles, MAX_SHAFTS),
                ("Ends (warp)", &mut s.ends, MAX_THREADS),
                ("Picks (weft)", &mut s.picks, MAX_THREADS),
            ] {
                let label = ui.label(name);
                ui.add(DragValue::new(value).range(1..=max).speed(0.2))
                    .labelled_by(label.id);
                ui.end_row();
            }
        });
}

fn shortcuts(ui: &mut egui::Ui) {
    let cmd = if cfg!(target_os = "macos") {
        "⌘"
    } else {
        "Ctrl"
    };
    egui::Grid::new("shortcuts")
        .num_columns(2)
        .spacing([24.0, 7.0])
        .show(ui, |ui| {
            for (keys, what) in [
                ("Drag on the cloth".into(), "Select a block to repeat"),
                (
                    "Drag a round handle".into(),
                    "Repeat the block (Shift for part of one)",
                ),
                ("Double-click a handle".into(), "Repeat to the edge"),
                ("4".into(), "See the cloth in 3D"),
                ("Drag the numbers".into(), "Select ends or picks"),
                ("Right-drag".into(), "Select while drawing"),
                ("Shift-click".into(), "Extend the selection"),
                (format!("{cmd} + wheel"), "Zoom at the pointer"),
                ("1, 2, 3".into(), "Color, structure, cloth view"),
                ("F".into(), "Fit the whole draft"),
                (format!("{cmd} + L"), "Weave library"),
                (format!("{cmd} + Z, {cmd} + Y"), "Undo, redo"),
                (format!("{cmd} + C, X, V"), "Copy, cut, paste threads"),
                (format!("{cmd} + plus, minus"), "Larger or smaller text"),
            ] {
                ui.label(strong(keys));
                ui.label(what);
                ui.end_row();
            }
        });
}
