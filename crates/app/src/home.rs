//! The start screen.

use crate::app::{App, Cmd, Leave};
use crate::dialogs::Dialog;
use crate::theme::{self, palette, strong};
use eframe::egui::{self, Color32, Frame, Sense, Stroke, Vec2};
use weftover_core::render::{self, View};
use weftover_core::structures;

pub const FEEDBACK: &str = "hello@weftover.com";
pub const SOURCE: &str = "https://github.com/Scronkfinkle/weftover";

pub fn send_feedback(ctx: &egui::Context) {
    // A mail link opens the mail program; the page stays where it is.
    ctx.open_url(egui::OpenUrl::same_tab(format!(
        "mailto:{FEEDBACK}?subject=Weftover%20feedback"
    )));
}

pub fn open_source(ctx: &egui::Context) {
    ctx.open_url(egui::OpenUrl::new_tab(SOURCE));
}

enum Choice {
    Run(Cmd),
    Open(std::path::PathBuf),
    Recover(usize),
    Discard(usize),
    Forget(usize),
    NoTour,
}

impl App {
    pub fn show_home(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let mut choice = None;
        let p = palette(ui);
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.background))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        let width = 760.0_f32.min(ui.available_width() - 40.0);
                        let side = (ui.available_width() - width) / 2.0;
                        ui.horizontal_top(|ui| {
                            ui.add_space(side);
                            ui.vertical(|ui| {
                                ui.set_width(width);
                                let gap = (ui.ctx().content_rect().height() * 0.14).max(24.0);
                                ui.add_space(gap - 32.0);
                                links(ui, &mut choice);
                                ui.add_space(8.0);
                                self.banner(ui);
                                ui.add_space(14.0);
                                ui.label(strong("Weftover").size(34.0));
                                ui.label(
                                    egui::RichText::new("Design your weaving.")
                                        .size(18.0)
                                        .color(p.weak),
                                );
                                ui.add_space(18.0);
                                self.home_choices(ui, &mut choice);
                                ui.add_space(28.0);
                                feedback_note(ui);
                                ui.add_space(40.0);
                            });
                        });
                    });
            });
        match choice {
            Some(Choice::Run(c)) => self.run(&ctx, c),
            Some(Choice::Open(path)) => self.leave(&ctx, Leave::OpenPath(path)),
            Some(Choice::Recover(i)) => {
                let found = self.found[i].clone();
                self.leave(&ctx, Leave::Recover(found));
            }
            Some(Choice::Discard(i)) => {
                self.dialog = Some(Dialog::Discard(self.found[i].clone()));
            }
            Some(Choice::NoTour) => {
                self.settings.toured = true;
                self.save_settings();
                self.say(
                    "You can take the tour any time from the Help menu.",
                    false,
                    false,
                );
            }
            Some(Choice::Forget(i)) => {
                self.settings.recent.remove(i);
                self.save_settings();
            }
            None => {}
        }
    }

    /// A strip of cloth, so the first thing you see is weaving.
    fn banner(&mut self, ui: &mut egui::Ui) {
        let size = Vec2::new(ui.available_width(), 120.0);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let texture = self.gallery.banner.get_or_insert_with(|| {
            let (ends, picks) = (160, 40);
            let d = structures::find("ddw-8-checker")
                .or_else(|| structures::search("deflected").first().copied())
                .map_or_else(weftover_core::Draft::sample, |s| s.draft(ends, picks));
            let img = render::drawdown(&d, View::Cloth, false, 0..d.warp.len(), 0..d.weft.len(), 6);
            let img = egui::ColorImage::from_rgb([img.width, img.height], &img.rgb);
            ui.ctx()
                .load_texture("banner", img, egui::TextureOptions::LINEAR)
        });
        let have = texture.size_vec2();
        // Crop rather than stretch.
        let show = Vec2::new(
            (rect.width() * 1.5).min(have.x),
            (rect.height() * 1.5).min(have.y),
        );
        let uv = egui::Rect::from_min_size(egui::Pos2::ZERO, show / have);
        egui::Image::new((texture.id(), size))
            .uv(uv)
            .corner_radius(12)
            .paint_at(ui, rect);
    }

    fn home_choices(&mut self, ui: &mut egui::Ui, choice: &mut Option<Choice>) {
        for (i, f) in self.found.iter().enumerate() {
            let p = palette(ui);
            Frame::new()
                .fill(p.accent_soft)
                .corner_radius(10)
                .inner_margin(14)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(strong(format!("Unsaved work was found: {}", f.name)));
                    let ago = f
                        .saved
                        .and_then(|t| t.elapsed().ok())
                        .map(|d| ago(d.as_secs()));
                    ui.label(match ago {
                        Some(ago) => {
                            format!("Weftover closed unexpectedly. This copy is from {ago}.")
                        }
                        None => "It may also be open in another window or tab.".into(),
                    });
                    ui.horizontal(|ui| {
                        if theme::primary(ui, "Recover it").clicked() {
                            *choice = Some(Choice::Recover(i));
                        }
                        if ui.button("Discard").clicked() {
                            *choice = Some(Choice::Discard(i));
                        }
                    });
                });
            ui.add_space(8.0);
        }
        if self.started {
            let dirty = if self.doc.is_dirty() {
                ", not saved yet"
            } else {
                ""
            };
            let text = format!("Back to my draft ({}{dirty})", self.name());
            if theme::back_button(ui, &text).clicked() {
                self.back();
            }
            ui.add_space(10.0);
        }
        if !self.settings.toured && self.tour.is_none() {
            let p = palette(ui);
            Frame::new()
                .fill(p.accent_soft)
                .corner_radius(10)
                .inner_margin(16)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(strong("New to Weftover?").size(19.0));
                    ui.label("A short tour shows you around, one thing at a time. It takes a few minutes, and you can stop whenever you like.");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if theme::primary(ui, "Take the tour").clicked() {
                            *choice = Some(Choice::Run(Cmd::Tour));
                        }
                        if ui.button("Not now").clicked() {
                            *choice = Some(Choice::NoTour);
                        }
                    });
                });
            ui.add_space(12.0);
        }
        let top = ui.cursor().top();
        let cards: Vec<_> = [
            (
                "Start from a weave",
                "Choose a weave structure",
                Cmd::Weaves,
            ),
            ("Draw huck lace", "Make your own design", Cmd::Huck),
            ("Blank draft", "Choose your own size", Cmd::New),
            ("Open a file", "Any WIF draft", Cmd::Open),
        ]
        .into_iter()
        .filter(|c| crate::app::HUCK_DESIGNER || c.2 != Cmd::Huck)
        .collect();
        ui.columns(cards.len(), |c| {
            for (ui, (title, about, cmd)) in c.iter_mut().zip(cards) {
                if card(ui, title, about).clicked() {
                    *choice = Some(Choice::Run(cmd));
                }
            }
        });
        let cards = ui.min_rect().with_min_y(top);
        crate::tour::spot(ui.ctx(), "home-cards", cards);
        if self.settings.toured {
            ui.add_space(12.0);
            let p = palette(ui);
            Frame::new()
                .fill(p.accent_soft)
                .stroke(Stroke::new(1.5, p.accent))
                .corner_radius(10)
                .inner_margin(16)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let ink = match ui.visuals().dark_mode {
                            true => p.background,
                            false => Color32::WHITE,
                        };
                        let button =
                            egui::Button::new(strong("Take the tour").size(19.0).color(ink))
                                .fill(p.accent)
                                .min_size(Vec2::new(170.0, 46.0));
                        if ui.add(button).clicked() {
                            *choice = Some(Choice::Run(Cmd::Tour));
                        }
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.label(strong("New here, or need a reminder?").size(17.0));
                            ui.label("A short walk around Weftover, one thing at a time.");
                        });
                    });
                });
        }
        if self.settings.recent.is_empty() {
            return;
        }
        ui.add_space(18.0);
        ui.heading("Recent drafts");
        for (i, path) in self.settings.recent.iter().enumerate() {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let folder = path
                .parent()
                .map(|f| f.display().to_string())
                .unwrap_or_default();
            let exists = crate::disk::exists(path);
            ui.horizontal(|ui| {
                let text = if exists {
                    strong(name)
                } else {
                    strong(name).weak()
                };
                if ui.add_enabled(exists, egui::Link::new(text)).clicked() {
                    *choice = Some(Choice::Open(path.clone()));
                }
                let note = if exists {
                    folder
                } else {
                    format!("{folder} (missing)")
                };
                ui.add(egui::Label::new(egui::RichText::new(note).small().weak()).truncate());
                if !exists && ui.small_button("Forget").clicked() {
                    *choice = Some(Choice::Forget(i));
                }
            });
        }
    }
}

/// Where the program lives, and how to reach us, above the banner.
fn links(ui: &mut egui::Ui, choice: &mut Option<Choice>) {
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), 24.0),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 18.0;
            let source = ui
                .add(egui::Link::new("GitHub"))
                .on_hover_text("Weftover's source code, and a place to report problems");
            if source.clicked() {
                open_source(ui.ctx());
            }
            if ui.add(egui::Link::new("Send feedback")).clicked() {
                *choice = Some(Choice::Run(Cmd::Feedback));
            }
        },
    );
}

/// The address written out, for anyone whose computer has no mail program set up.
fn feedback_note(ui: &mut egui::Ui) {
    let p = palette(ui);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let say = |t: &str| egui::RichText::new(t).color(p.weak);
        ui.label(say("Ideas, questions, or something not working? Write to "));
        if ui.add(egui::Link::new(FEEDBACK)).clicked() {
            send_feedback(ui.ctx());
        }
        ui.label(say("."));
    });
}

fn card(ui: &mut egui::Ui, title: &str, about: &str) -> egui::Response {
    let p = palette(ui);
    let (rect, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 84.0), Sense::click());
    let hot = r.hovered() || r.has_focus();
    let (fill, line) = if hot {
        (p.accent_soft, p.accent)
    } else {
        (p.panel, p.line)
    };
    ui.painter().rect(
        rect,
        10.0,
        fill,
        Stroke::new(1.0, line),
        egui::StrokeKind::Inside,
    );
    let text = |y: f32, text: &str, font: egui::FontId, color: Color32| {
        let at = rect.left_top() + Vec2::new(16.0, y);
        ui.painter()
            .text(at, egui::Align2::LEFT_TOP, text, font, color);
    };
    text(
        18.0,
        title,
        egui::FontId::new(17.0, theme::semibold()),
        p.ink,
    );
    text(44.0, about, egui::FontId::proportional(14.5), p.weak);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title));
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn ago(seconds: u64) -> String {
    let unit = |n: u64, name: &str| format!("{n} {name}{} ago", if n == 1 { "" } else { "s" });
    match seconds {
        0..60 => "moments ago".into(),
        60..3600 => unit(seconds / 60, "minute"),
        3600..86_400 => unit(seconds / 3600, "hour"),
        _ => unit(seconds / 86_400, "day"),
    }
}
