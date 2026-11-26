//! A guided walk around the program: one thing at a time, each pointed at on
//! the screen, with the way on and the way out always in the same places.

use crate::app::{App, Place};
use crate::theme::{palette, primary, strong};
use eframe::egui::{self, Color32, Id, Pos2, Rect, Stroke, Vec2};

const CARD_WIDTH: f32 = 400.0;
const GAP: f32 = 14.0;

/// Which screen a step is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Start,
    Draft,
    Weaves,
    Cloth,
    /// Not part of the tour.
    Huck,
}

impl Screen {
    fn name(self) -> &'static str {
        match self {
            Screen::Start => "the start screen",
            Screen::Draft => "your draft",
            Screen::Weaves => "the weave structures",
            Screen::Cloth => "the 3D view",
            Screen::Huck => "the huck lace designer",
        }
    }
}

pub struct Step {
    pub screen: Screen,
    /// What to point at, as marked by [`spot`].
    pub spot: Option<&'static str>,
    pub title: &'static str,
    pub text: &'static str,
}

const fn step(
    screen: Screen,
    spot: Option<&'static str>,
    title: &'static str,
    text: &'static str,
) -> Step {
    Step {
        screen,
        spot,
        title,
        text,
    }
}

pub const STEPS: &[Step] = &[
    step(
        Screen::Start,
        None,
        "Welcome to Weftover",
        "This tour shows you around, one thing at a time. Each step points to part of the screen.\n\nPress Next to go on, or Back to see a step again. You can stop whenever you like, and take the tour again from the Help menu.",
    ),
    step(
        Screen::Start,
        Some("home-cards"),
        "Ways to begin",
        "Start from a weave structure, draw your own huck lace, make a blank draft, or open a WIF file from another weaving program.\n\nPress Next to see the draft screen.",
    ),
    step(
        Screen::Draft,
        Some("draft"),
        "Your draft",
        "The draft is laid out the usual way: threading along the top, tie-up at the top right, treadling down the right, and the drawdown in the middle. Warp colors run above the threading, weft colors beside the treadling.\n\nEnd 1 is on the right. Point at any square and the bottom of the window says what it is.",
    ),
    step(
        Screen::Draft,
        Some("Draw"),
        "Drawing",
        "With Draw chosen, click a square in the threading, tie-up or treadling to fill it, and click again to empty it. Drag to do several at once. The drawdown changes as you go.",
    ),
    step(
        Screen::Draft,
        Some("Select"),
        "Choosing threads",
        "With Select chosen, drag across the draft to choose some threads. Buttons appear at the bottom to repeat them, save them as a block, or put a different weave on just that part.\n\nThe 3D view also shows just your selection.",
    ),
    step(
        Screen::Draft,
        Some("undo"),
        "Undo and Redo",
        "Undo takes back the last change, as many times as you like. Redo puts it back. So it is safe to try things.",
    ),
    step(
        Screen::Draft,
        Some("save"),
        "Saving",
        "Save keeps your draft as a WIF file, which other weaving programs can open too.\n\nWhile you work, Weftover also keeps a spare copy. If the computer stops suddenly, the start screen offers to bring it back.",
    ),
    step(
        Screen::Draft,
        Some("views"),
        "Ways of looking",
        "Color shows the cloth in its colors, Structure shows which thread is on top, and Cloth shades it like woven yarn. Underside shows the back of the cloth.",
    ),
    step(
        Screen::Draft,
        Some("overview"),
        "The map",
        "This small map shows the whole cloth. The red frame is the part on screen. Click the map to go to another part of a big draft.",
    ),
    step(
        Screen::Draft,
        Some("tabs"),
        "Tools for the draft",
        "Threads has patterns for threading and treadling, Color has the yarn colors, Blocks keeps pieces of pattern you have saved, and Details tells you about the cloth: the longest floats, heddles on each shaft and how much of each color.",
    ),
    step(
        Screen::Draft,
        Some("weaves"),
        "The weave library",
        "This opens a library of weave structures: twills, huck and other lace, overshot, double weave and many more.\n\nPress Next to look inside, or press the button yourself.",
    ),
    step(
        Screen::Weaves,
        Some("library-families"),
        "Families of weaves",
        "Choose a family on the left, or type in the search box at the top. Click any weave to see it larger.",
    ),
    step(
        Screen::Weaves,
        Some("library-detail"),
        "Using a weave",
        "The weave you clicked is shown here, with what it needs. Use it in your draft (or just in the threads you selected), start a new draft from it, or see it in 3D.",
    ),
    step(
        Screen::Weaves,
        Some("back"),
        "Going back",
        "Every screen has this button at the top left. It always takes you back to where you were, and it says where that is.",
    ),
    step(
        Screen::Draft,
        Some("see-3d"),
        "See it in 3D",
        "This shows your draft as yarn, and how the cloth might look after washing.\n\nPress the button, or press Next.",
    ),
    step(
        Screen::Cloth,
        Some("3d-map"),
        "Choose what to see",
        "The map shows the whole cloth, and the red frame is the part shown in 3D. Click or drag on the map to move it, and choose a size underneath.\n\nA piece settles and washes quickly. The whole cloth takes much longer, so it is best for seeing the overall look.",
    ),
    step(
        Screen::Cloth,
        Some("3d-wash"),
        "Washing",
        "The cloth washes when the 3D view opens: floats draw in and the threads shift, as in wet finishing. This button switches between the cloth on the loom and washed, and the slider shows anything in between.\n\nIt is an estimate. Real yarn will differ, so weave a sample.",
    ),
    step(
        Screen::Cloth,
        Some("3d-view"),
        "Look around",
        "Drag on the cloth to turn it, and scroll to come closer. Turn over, at the top, shows the back. Hang and Drape show the cloth moving.",
    ),
    step(
        Screen::Draft,
        Some("menus"),
        "Menus",
        "File has New, Open and Save. In the View menu, Text size makes all the writing larger. Help has the mouse and keys, and this tour.",
    ),
    step(
        Screen::Draft,
        Some("home"),
        "The start screen",
        "This takes you back to the start screen. Your draft stays open, ready to come back to.",
    ),
    step(
        Screen::Draft,
        None,
        "That is the tour",
        "You can take it again any time from the Help menu.\n\nHappy weaving!",
    ),
];

/// Where the tour has got to.
pub struct Tour {
    pub step: usize,
}

fn spot_id(name: &str) -> Id {
    Id::unique(("tour-spot", name))
}

/// Marks where something is, so the tour can point at it.
pub fn spot(ctx: &egui::Context, name: &'static str, rect: Rect) {
    ctx.data_mut(|d| d.insert_temp(spot_id(name), rect));
}

fn find(ctx: &egui::Context, name: &str) -> Option<Rect> {
    ctx.data(|d| d.get_temp::<Rect>(spot_id(name)))
}

enum Choice {
    Next,
    Back,
    Stop,
    Return,
}

impl App {
    /// The screen showing now.
    pub fn screen(&self) -> Screen {
        match self.places.last() {
            Some(Place::Library) => Screen::Weaves,
            Some(Place::Cloth) => Screen::Cloth,
            Some(Place::Huck) => Screen::Huck,
            None if self.home => Screen::Start,
            None => Screen::Draft,
        }
    }

    pub fn start_tour(&mut self) {
        self.tour = Some(Tour { step: 0 });
        self.dialog = None;
        if !self.settings.toured {
            self.settings.toured = true;
            self.save_settings();
        }
        self.show_screen(STEPS[0].screen);
    }

    /// Goes to `screen`, the plainest way.
    fn show_screen(&mut self, screen: Screen) {
        if self.screen() == screen {
            return;
        }
        match screen {
            Screen::Start => self.go_home(),
            Screen::Huck => self.visit(Place::Huck),
            Screen::Draft => {
                self.places.clear();
                self.home = false;
                self.started = true;
            }
            Screen::Weaves => {
                if self.screen() != Screen::Draft {
                    self.show_screen(Screen::Draft);
                }
                self.visit(Place::Library);
            }
            Screen::Cloth => {
                self.show_screen(Screen::Draft);
                self.open_cloth();
            }
        }
    }

    /// Forgets where things were, before this frame marks them again.
    pub fn tour_frame_start(&mut self, ctx: &egui::Context) {
        let here = self.screen();
        let Some(t) = &mut self.tour else { return };
        // Going where the next step is about counts as doing what it asked.
        if let (Some(now), Some(next)) = (STEPS.get(t.step), STEPS.get(t.step + 1))
            && now.screen != here
            && next.screen == here
        {
            t.step += 1;
        }
        if let Some(name) = STEPS.get(t.step).and_then(|s| s.spot) {
            ctx.data_mut(|d| d.remove::<Rect>(spot_id(name)));
        }
    }

    pub fn show_tour(&mut self, ctx: &egui::Context) {
        let Some(t) = &self.tour else { return };
        let Some(step) = STEPS.get(t.step) else {
            self.tour = None;
            return;
        };
        let number = t.step;
        let away = self.screen() != step.screen;
        let target = match away {
            true => None,
            false => step.spot.and_then(|name| find(ctx, name)),
        };
        let screen = ctx.content_rect();
        let id = Id::unique("tour-card");
        let size = ctx
            .memory(|m| m.area_rect(id))
            .map_or(Vec2::new(CARD_WIDTH + 36.0, 260.0), |r| r.size());
        let at = place_card(screen, target, size);
        let mut choice = None;
        egui::Area::new(id)
            .order(egui::Order::Foreground)
            .fixed_pos(at)
            .show(ctx, |ui| {
                let p = palette(ui);
                // The rest of the screen is dimmed, but still works.
                let dim = ui.painter().with_clip_rect(screen);
                let shade =
                    Color32::from_black_alpha(if ui.visuals().dark_mode { 120 } else { 80 });
                match target {
                    Some(r) => {
                        let hole = r.expand(6.0);
                        for part in around(screen, hole) {
                            dim.rect_filled(part, 0.0, shade);
                        }
                        dim.rect_stroke(
                            hole,
                            8.0,
                            Stroke::new(3.0, p.accent),
                            egui::StrokeKind::Outside,
                        );
                    }
                    None => {
                        dim.rect_filled(screen, 0.0, shade);
                    }
                }
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(2.0, p.accent))
                    .corner_radius(12)
                    .inner_margin(18)
                    .shadow(egui::Shadow {
                        offset: [0, 4],
                        blur: 18,
                        spread: 0,
                        color: Color32::from_black_alpha(60),
                    })
                    .show(ui, |ui| {
                        ui.set_width(CARD_WIDTH);
                        ui.weak(format!("Tour: step {} of {}", number + 1, STEPS.len()));
                        ui.add_space(2.0);
                        ui.label(strong(step.title).size(21.0));
                        ui.add_space(6.0);
                        if away {
                            ui.label(format!(
                                "This step is about {}. You have moved on from it, which is fine.",
                                step.screen.name()
                            ));
                            ui.add_space(6.0);
                            if primary(ui, &format!("Go to {}", step.screen.name())).clicked() {
                                choice = Some(Choice::Return);
                            }
                        } else {
                            ui.label(egui::RichText::new(step.text).size(16.5));
                        }
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            let last = number + 1 == STEPS.len();
                            let big = |text: &str| egui::RichText::new(text).size(17.0);
                            let tall = |w: f32| Vec2::new(w, 38.0);
                            let stop = egui::Button::new(big("Stop the tour")).min_size(tall(0.0));
                            if !last && ui.add(stop).clicked() {
                                choice = Some(Choice::Stop);
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let next = if last { "Finish" } else { "Next" };
                                    let ink = match ui.visuals().dark_mode {
                                        true => p.background,
                                        false => Color32::WHITE,
                                    };
                                    let button =
                                        egui::Button::new(strong(next).size(17.0).color(ink))
                                            .fill(p.accent)
                                            .min_size(tall(96.0));
                                    if !away && ui.add(button).clicked() {
                                        choice = Some(Choice::Next);
                                    }
                                    let back = egui::Button::new(big("Back")).min_size(tall(80.0));
                                    if number > 0 && ui.add(back).clicked() {
                                        choice = Some(Choice::Back);
                                    }
                                },
                            );
                        });
                    });
            });
        // Above everything else, and not hidden behind the screen it explains.
        ctx.move_to_top(egui::LayerId::new(egui::Order::Foreground, id));
        let Some(c) = choice else {
            return;
        };
        let to = match c {
            Choice::Stop => None,
            Choice::Return => Some(number),
            Choice::Next => Some(number + 1).filter(|n| *n < STEPS.len()),
            Choice::Back => Some(number.saturating_sub(1)),
        };
        match to {
            Some(n) => {
                self.tour = Some(Tour { step: n });
                self.show_screen(STEPS[n].screen);
            }
            None => {
                self.tour = None;
                self.say(
                    "Tour stopped. Take it again from the Help menu.",
                    false,
                    false,
                );
            }
        }
        ctx.request_repaint();
    }
}

/// The four pieces of `screen` around `hole`.
fn around(screen: Rect, hole: Rect) -> [Rect; 4] {
    let hole = hole.intersect(screen);
    [
        Rect::from_min_max(screen.left_top(), Pos2::new(screen.right(), hole.top())),
        Rect::from_min_max(
            Pos2::new(screen.left(), hole.bottom()),
            screen.right_bottom(),
        ),
        Rect::from_min_max(Pos2::new(screen.left(), hole.top()), hole.left_bottom()),
        Rect::from_min_max(hole.right_top(), Pos2::new(screen.right(), hole.bottom())),
    ]
}

/// Where the card goes: beside what it points at, without covering it, or
/// in the middle when it points at nothing.
fn place_card(screen: Rect, target: Option<Rect>, size: Vec2) -> Pos2 {
    let inner = screen.shrink(GAP);
    let middle = (screen.center() - size / 2.0).max(inner.min);
    let Some(t) = target else { return middle };
    let t = t.expand(6.0);
    let x_at = |x: f32| x.clamp(inner.left(), (inner.right() - size.x).max(inner.left()));
    let y_at = |y: f32| y.clamp(inner.top(), (inner.bottom() - size.y).max(inner.top()));
    let options = [
        // Below, above, right, left.
        Pos2::new(x_at(t.center().x - size.x / 2.0), t.bottom() + GAP),
        Pos2::new(x_at(t.center().x - size.x / 2.0), t.top() - GAP - size.y),
        Pos2::new(t.right() + GAP, y_at(t.center().y - size.y / 2.0)),
        Pos2::new(t.left() - GAP - size.x, y_at(t.center().y - size.y / 2.0)),
    ];
    let fits = |p: &Pos2| inner.contains_rect(Rect::from_min_size(*p, size));
    match options.into_iter().find(fits) {
        Some(p) => p,
        // Something as big as the drawdown: sit inside it, near the bottom
        // left, away from the threading and treadling.
        None => Pos2::new(
            x_at(t.left() + 2.0 * GAP),
            y_at(t.bottom() - size.y - 2.0 * GAP),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_never_covers_what_it_points_at() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0));
        let size = Vec2::new(436.0, 260.0);
        for t in [
            Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(80.0, 30.0)),
            Rect::from_min_size(Pos2::new(1180.0, 10.0), Vec2::new(90.0, 30.0)),
            Rect::from_min_size(Pos2::new(600.0, 740.0), Vec2::new(90.0, 40.0)),
            Rect::from_min_size(Pos2::new(1000.0, 60.0), Vec2::new(270.0, 700.0)),
        ] {
            let card = Rect::from_min_size(place_card(screen, Some(t), size), size);
            assert!(screen.contains_rect(card), "{card:?} is off screen");
            assert!(!card.intersects(t), "{card:?} covers {t:?}");
        }
    }

    #[test]
    fn every_step_says_something() {
        for s in STEPS {
            assert!(!s.title.is_empty() && s.text.len() > 40, "{}", s.title);
        }
    }
}
