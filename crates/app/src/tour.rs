//! A guided walk around the program: one thing at a time, each pointed at on
//! the screen, with the way on and the way out always in the same places.

use crate::app::{App, Place, Tab};
use crate::canvas::{MAX_CELL, Selection};
use crate::theme::{palette, primary, strong};
use eframe::egui::{self, Color32, Id, Pos2, Rect, Stroke, Vec2};

const CARD_WIDTH: f32 = 400.0;
const GAP: f32 = 14.0;
/// Space left between the card and what it points at, for the arrow.
const ARROW_ROOM: f32 = 70.0;

/// Which screen a step is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Start,
    Draft,
    Weaves,
    Cloth,
    /// Not part of the tour.
    Huck,
    Warp,
}

impl Screen {
    fn name(self) -> &'static str {
        match self {
            Screen::Start => "the start screen",
            Screen::Draft => "your draft",
            Screen::Weaves => "the weave structures",
            Screen::Cloth => "the 3D view",
            Screen::Huck => "the huck lace designer",
            Screen::Warp => "the warp length",
        }
    }
}

/// How to tell that what a step asked to try was done.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Check {
    /// Nothing to tell by.
    Nothing,
    /// The draft changed.
    Drew,
    Selected,
    /// There is something to redo.
    Undid,
    Zoomed,
    Scrolled,
    /// The way of looking at the draft changed.
    Looked,
    /// The cloth was put back on the loom.
    Unwashed,
}

/// What a step sets up before it is shown.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Setup {
    Nothing,
    Tab(Tab),
    Deselect,
    /// Makes the draft larger than the screen, so the map has a part to show.
    Overflow,
}

/// A name on part of the screen: where, the name, and where in that part it
/// goes, as fractions across and down. Unnamed ones are only kept clear of
/// the card.
type Tag = (&'static str, &'static str, [f32; 2]);

pub struct Step {
    pub screen: Screen,
    /// What to point at, as marked by [`spot`].
    pub spot: Option<&'static str>,
    pub title: &'static str,
    pub text: &'static str,
    pub tags: &'static [Tag],
    pub try_it: Option<(&'static str, Check)>,
    pub setup: Setup,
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
        tags: &[],
        try_it: None,
        setup: Setup::Nothing,
    }
}

impl Step {
    const fn tags(mut self, tags: &'static [Tag]) -> Self {
        self.tags = tags;
        self
    }

    const fn try_it(mut self, text: &'static str, check: Check) -> Self {
        self.try_it = Some((text, check));
        self
    }

    const fn setup(mut self, setup: Setup) -> Self {
        self.setup = setup;
        self
    }

    fn spots(&self) -> impl Iterator<Item = &'static str> {
        self.spot.into_iter().chain(self.tags.iter().map(|t| t.0))
    }
}

const KEEP: [f32; 2] = [0.5, 0.5];
/// Under a button, so the label does not hide its name.
const BELOW: [f32; 2] = [0.5, 1.9];
/// What the tour points with: red, so it stands out from the program's blue.
const POINT: Color32 = Color32::from_rgb(214, 36, 36);

pub const STEPS: &[Step] = &[
    step(
        Screen::Start,
        None,
        "Welcome to Weftover",
        "This tour shows you around, one thing at a time. Each step points to part of the screen, and some ask you to try it.\n\nPress Next to go on, or Back to see a step again. You can stop whenever you like, and take the tour again from the Help menu.",
    ),
    step(
        Screen::Start,
        Some("home-cards"),
        "Ways to begin",
        "Start from a weave structure, make a blank draft, or open a WIF file from another weaving program.\n\nPress Next to see the draft screen.",
    ),
    step(
        Screen::Draft,
        Some("draft"),
        "Your draft",
        "This is the draft view, click Next",
    ),
    step(
        Screen::Draft,
        Some("threading"),
        "Editing the threading",
        "Click a square in the threading, and click it again to empty it. Drag to do several at once.",
    )
    .tags(&[("drawdown", "", KEEP)])
    .try_it(
        "Click a few squares in the threading and watch the drawdown change.",
        Check::Drew,
    ),
    step(
        Screen::Draft,
        Some("treadling"),
        "Editing the treadling",
        "The treadling works the same way, down the side: click a square to fill it, and click it again to empty it.",
    )
    .tags(&[("drawdown", "", KEEP)])
    .try_it(
        "Click a few squares in the treadling and watch the drawdown change.",
        Check::Drew,
    ),
    step(
        Screen::Draft,
        Some("drawdown"),
        "Choosing threads",
        "Drag across the drawdown to choose a block of cloth, or drag along the numbers at the top or the side to choose ends or picks. Buttons then appear at the bottom to repeat them, save them as a block, or put a different weave on just that part. The 3D view shows just your selection.",
    )
    .tags(&[
        ("warp-ruler", "Drag here for ends", KEEP),
        ("weft-ruler", "Drag here for picks", [0.5, 0.15]),
        ("bottom-bar", "", KEEP),
    ])
    .try_it(
        "Drag across part of the drawdown, then look at the bottom of the window.",
        Check::Selected,
    ),
    step(
        Screen::Draft,
        Some("undo"),
        "Undo and Redo",
        "Undo takes back the last change, as many times as you like. Redo puts it back. So it is safe to try things.",
    )
    .tags(&[("threading", "", KEEP)])
    .try_it("Press Undo to take back the squares you filled.", Check::Undid),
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
    )
    .tags(&[("drawdown", "", KEEP)])
    .try_it(
        "Click Structure, then Cloth, and watch the drawdown. Click Color to go back.",
        Check::Looked,
    ),
    step(
        Screen::Draft,
        Some("zoom"),
        "Larger and smaller",
        "Larger and Smaller change the size of the squares. Show all fits the whole draft on the screen.\n\nWatch the map at the top left too: its red frame shows the part of the cloth on screen.",
    )
    .tags(&[("draft", "", KEEP), ("overview", "", KEEP)])
    .try_it("Press Larger two or three times.", Check::Zoomed),
    step(
        Screen::Draft,
        Some("overview"),
        "The map",
        "Now the draft is larger than the screen. This map shows the whole cloth, and the red frame shows the part you can see. Click anywhere on the map to go there.",
    )
    .tags(&[("draft", "", KEEP)])
    .try_it("Click a corner of the map.", Check::Scrolled)
    .setup(Setup::Overflow),
    step(
        Screen::Draft,
        Some("tabs"),
        "Tabs",
        "These four tabs each open a page of tools below them. Click a tab's name to open its page. The tour opens each one in turn.",
    )
    .tags(&[("tab-page", "", KEEP)])
    .setup(Setup::Tab(Tab::Threads)),
    step(
        Screen::Draft,
        Some("tab-page"),
        "The Threads tab",
        "The Threads tab fills in the threading or the treadling, chosen at the top of the page. Type a sequence such as 1-4, 3, 2 and press Fill, or use Quick fill for straight and point. Arrange reverses, mirrors and shifts what is there. The tie-up is further down.",
    )
    .tags(&[("tabs", "", KEEP)])
    .setup(Setup::Tab(Tab::Threads)),
    step(
        Screen::Draft,
        Some("tab-page"),
        "The Color tab",
        "The Color tab holds your yarn colors. Pick a color, then paint the color bars above the threading and beside the treadling. Color order repeats a pattern of colors across all the threads.",
    )
    .tags(&[
        ("tabs", "", KEEP),
        ("warp-colors", "Warp colors", [0.5, 0.5]),
        ("weft-colors", "Weft colors", KEEP),
    ])
    .try_it(
        "Click a color, then click a few squares in the warp colors bar.",
        Check::Drew,
    )
    .setup(Setup::Tab(Tab::Color)),
    step(
        Screen::Draft,
        Some("tab-page"),
        "The Blocks tab",
        "The Blocks tab keeps pieces of pattern you have saved: a block of cloth, a threading or a treadling. Select some threads, save them here with a name, and use them again in this draft or any other.",
    )
    .tags(&[("tabs", "", KEEP)])
    .setup(Setup::Tab(Tab::Blocks)),
    step(
        Screen::Draft,
        Some("tab-page"),
        "The Details tab",
        "The Details tab has the draft's title and notes, its size, and what to check before you weave: the longest floats, whether the cloth holds together, the heddles on each shaft, and how much of each yarn.",
    )
    .tags(&[("tabs", "", KEEP)])
    .setup(Setup::Tab(Tab::Cloth)),
    step(
        Screen::Draft,
        Some("warp-length"),
        "Working out the warp",
        "This works out how long to wind the warp, a line at a time: the finished length, hems, take-up, fringes, shrinkage and loom waste, with a drawing of each. It also says how much warp yarn you need.",
    )
    .setup(Setup::Tab(Tab::Cloth)),
    step(
        Screen::Draft,
        Some("see-3d"),
        "See it in 3D",
        "This shows your draft as yarn, and how the cloth might look after washing.",
    )
    .try_it("Press See in 3D.", Check::Nothing)
    .setup(Setup::Deselect),
    step(
        Screen::Cloth,
        Some("3d-map"),
        "Choose what to see",
        "The map shows the whole cloth, and the red frame is the part shown in 3D. Click or drag on the map to move it, and choose a size underneath.\n\nA piece settles and washes quickly. The whole cloth takes much longer, so it is best for seeing the overall look.",
    )
    .tags(&[
        ("3d-panel", "", KEEP),
        ("3d-view", "", KEEP),
        ("3d-middle", "", KEEP),
    ])
    .try_it("Click another part of the map.", Check::Nothing),
    step(
        Screen::Cloth,
        Some("3d-wash"),
        "Washing",
        "The cloth washes when the 3D view opens: floats draw in and threads shift when wet finishing. The button switches between under tension and after wet finish, and the slider shows anything in between.\n\nIt is an estimate. Real yarn will differ, so weave a sample.",
    )
    .tags(&[
        ("3d-panel", "", KEEP),
        ("3d-view", "", KEEP),
        ("3d-middle", "", KEEP),
    ])
    .try_it(
        "Press Back on the loom and watch, then press Wash it.",
        Check::Unwashed,
    ),
    step(
        Screen::Cloth,
        Some("3d-view"),
        "Look around",
        "Drag on the cloth to change the view, and scroll to come closer. Hang and Drape, at the right, show the cloth moving.",
    )
    .tags(&[("3d-turn", "Shows the back", BELOW)])
    .try_it("Drag the cloth to change view, then press Turn over.", Check::Nothing),
    step(
        Screen::Cloth,
        Some("back"),
        "Going back",
        "Every screen has this button at the top left. It always takes you back to where you were, and it says where that is.",
    )
    .try_it("Press it to go back to your draft.", Check::Nothing),
    step(
        Screen::Draft,
        Some("weaves"),
        "The weave library",
        "This opens a library of weave structures: twills, huck and other lace, overshot, double weave and many more.\n\nPress Next to look inside, or press the button yourself.",
    )
    .setup(Setup::Tab(Tab::Threads)),
    step(
        Screen::Weaves,
        Some("library-families"),
        "Finding a weave structure",
        "Tell Weftover what your loom can do with the choices at the top left: shafts, treadles and the longest float you want. Then choose a kind of weave structure below them, such as twill or lace, or type in the search box at the top. Click any weave to see it larger.",
    ),
    step(
        Screen::Weaves,
        Some("library-detail"),
        "Using a weave",
        "The weave you clicked is shown here, with what it needs. Use it in your draft (or just in the threads you selected), start a new draft from it, or see it in 3D.\n\nPress Next to go back to your draft.",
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
    /// How things were when the step began, to tell when it has been tried.
    before: Before,
    /// The cloth has been on the loom during this step.
    unwashed: bool,
    /// Frames since the step began. What it set up takes a frame or two to
    /// settle, and that is not the weaver trying anything.
    frames: u8,
}

#[derive(Clone, Copy, PartialEq)]
struct Before {
    revision: u64,
    cell: f32,
    scroll: Vec2,
    view: weftover_core::render::View,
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
        .filter(|r| r.is_positive())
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
            Some(Place::Warp) => Screen::Warp,
            None if self.home => Screen::Start,
            None => Screen::Draft,
        }
    }

    pub fn start_tour(&mut self) {
        self.dialog = None;
        if !self.settings.toured {
            self.settings.toured = true;
            self.save_settings();
        }
        self.enter_step(0);
    }

    /// Whether what the step asked to try has been done.
    fn tried(&self, t: &Tour, check: Check) -> bool {
        match check {
            Check::Nothing => false,
            Check::Drew => self.doc.revision() != t.before.revision,
            Check::Selected => self.ed.selection != Selection::default(),
            Check::Undid => self.doc.can_redo(),
            Check::Zoomed => self.ed.cell != t.before.cell,
            Check::Scrolled => self.canvas.scroll() != t.before.scroll,
            Check::Looked => self.ed.view != t.before.view,
            Check::Unwashed => t.unwashed,
        }
    }

    /// Goes to step `n`, setting up what it shows.
    pub fn enter_step(&mut self, n: usize) {
        let step = &STEPS[n];
        self.show_screen(step.screen);
        match step.setup {
            Setup::Nothing => {}
            Setup::Tab(t) => self.tab = t,
            Setup::Deselect => self.ed.selection = Selection::default(),
            Setup::Overflow => {
                // Enough that the red frame plainly holds only part.
                if self.canvas.shown_part(self.doc.draft()) > 0.5 {
                    let fit = self.canvas.fit_cell(self.doc.draft());
                    self.ed.cell = (fit * 2.5).max(self.ed.cell * 1.6).min(MAX_CELL);
                }
            }
        }
        self.tour = Some(Tour {
            step: n,
            before: Before {
                revision: self.doc.revision(),
                cell: self.ed.cell,
                scroll: self.canvas.scroll(),
                view: self.ed.view,
            },
            unwashed: false,
            frames: 0,
        });
    }

    /// Goes to `screen`, the plainest way.
    fn show_screen(&mut self, screen: Screen) {
        if self.screen() == screen {
            return;
        }
        match screen {
            Screen::Start => self.go_home(),
            Screen::Huck => self.visit(Place::Huck),
            Screen::Warp => self.open_warp_plan(),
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
        let Some(t) = &self.tour else { return };
        let n = t.step;
        // Going where the next step is about counts as doing what it asked.
        if let (Some(now), Some(next)) = (STEPS.get(n), STEPS.get(n + 1))
            && now.screen != here
            && next.screen == here
        {
            self.enter_step(n + 1);
        }
        let on_loom = self.cloth.as_ref().is_some_and(|c| c.washing() < 0.5);
        let now = Before {
            revision: self.doc.revision(),
            cell: self.ed.cell,
            scroll: self.canvas.scroll(),
            view: self.ed.view,
        };
        let Some(t) = &mut self.tour else { return };
        t.unwashed |= on_loom;
        if t.frames < 3 {
            t.frames += 1;
            t.before = now;
        }
        if let Some(step) = STEPS.get(t.step) {
            ctx.data_mut(|d| {
                for name in step.spots() {
                    d.remove::<Rect>(spot_id(name));
                }
            });
        }
    }

    pub fn show_tour(&mut self, ctx: &egui::Context) {
        let Some(t) = &self.tour else { return };
        let Some(step) = STEPS.get(t.step) else {
            self.tour = None;
            return;
        };
        let number = t.step;
        let done = t.frames >= 3 && step.try_it.is_some_and(|(_, check)| self.tried(t, check));
        let away = self.screen() != step.screen;
        let target = match away {
            true => None,
            false => step.spot.and_then(|name| find(ctx, name)),
        };
        let tags: Vec<(Rect, &str, [f32; 2])> = match away {
            true => Vec::new(),
            false => step
                .tags
                .iter()
                .filter_map(|(name, text, at)| Some((find(ctx, name)?, *text, *at)))
                .collect(),
        };
        let screen = ctx.content_rect();
        let id = Id::unique("tour-card");
        let size = ctx
            .memory(|m| m.area_rect(id))
            .map_or(Vec2::new(CARD_WIDTH + 36.0, 260.0), |r| r.size());
        let clear: Vec<Rect> = tags.iter().map(|t| t.0).collect();
        let at = place_card(screen, target, &clear, size);
        let mut choice = None;
        egui::Area::new(id)
            .order(egui::Order::Foreground)
            .fixed_pos(at)
            .show(ctx, |ui| {
                let p = palette(ui);
                // The rest of the screen is dimmed, but still works.
                let dim = ui.painter().with_clip_rect(screen);
                let shade =
                    Color32::from_black_alpha(if ui.visuals().dark_mode { 140 } else { 110 });
                // Slow pulse, from 0 to 1 and back about once a second.
                let pulse = (ui.input(|i| i.time) as f32 * 5.0).sin() * 0.5 + 0.5;
                match target {
                    Some(r) => {
                        let lit: Vec<Rect> = std::iter::once(r)
                            .chain(tags.iter().map(|t| t.0))
                            .map(|r| r.expand(6.0))
                            .collect();
                        for part in outside(screen, &lit) {
                            dim.rect_filled(part, 0.0, shade);
                        }
                        ring(&dim, r.expand(6.0 + 6.0 * pulse), 5.0);
                        let card = Rect::from_min_size(at, size);
                        arrow(&dim, screen, card, r.expand(8.0), pulse);
                    }
                    None => {
                        dim.rect_filled(screen, 0.0, shade);
                    }
                }
                for (r, text, at) in &tags {
                    if text.is_empty() {
                        continue;
                    }
                    // Only what the step is about moves; names hold still.
                    ring(&dim, r.expand(3.0), 3.0);
                    label(&dim, screen, *r, text, *at, POINT);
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
                            if let Some((text, _)) = step.try_it {
                                ui.add_space(10.0);
                                try_box(ui, text, done);
                            }
                        }
                        ui.add_space(14.0);
                        // The same buttons whatever is shown above them.
                        ui.push_id("tour-buttons", |ui| buttons(ui, number, away, &mut choice));
                    });
            });
        // Keeps the pointer moving; tests would never see the screen settle.
        if target.is_some() && !cfg!(test) {
            ctx.request_repaint();
        }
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
            Some(n) => self.enter_step(n),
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

/// "Try it now", and whether it has been done.
fn try_box(ui: &mut egui::Ui, text: &str, done: bool) {
    let p = palette(ui);
    egui::Frame::new()
        .fill(p.accent_soft)
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(strong("Try it now").size(16.5).color(p.accent));
            ui.label(egui::RichText::new(text).size(16.5));
            if done {
                ui.add_space(4.0);
                ui.label(strong("✔ Well done. Press Next when you are ready.").size(16.5));
            }
        });
}

fn buttons(ui: &mut egui::Ui, number: usize, away: bool, choice: &mut Option<Choice>) {
    let p = palette(ui);
    ui.horizontal(|ui| {
        let last = number + 1 == STEPS.len();
        let big = |text: &str| egui::RichText::new(text).size(17.0);
        let tall = |w: f32| Vec2::new(w, 38.0);
        let stop = egui::Button::new(big("Stop the tour")).min_size(tall(0.0));
        if !last && ui.add(stop).clicked() {
            *choice = Some(Choice::Stop);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let next = if last { "Finish" } else { "Next" };
            let ink = match ui.visuals().dark_mode {
                true => p.background,
                false => Color32::WHITE,
            };
            let button = egui::Button::new(strong(next).size(17.0).color(ink))
                .fill(p.accent)
                .min_size(tall(96.0));
            if !away && ui.add(button).clicked() {
                *choice = Some(Choice::Next);
            }
            let back = egui::Button::new(big("Back")).min_size(tall(80.0));
            if number > 0 && ui.add(back).clicked() {
                *choice = Some(Choice::Back);
            }
        });
    });
}

/// A red outline, with white either side so it shows on any color.
fn ring(painter: &egui::Painter, r: Rect, width: f32) {
    let edge = egui::StrokeKind::Middle;
    painter.rect_stroke(r, 10.0, Stroke::new(width + 4.0, Color32::WHITE), edge);
    painter.rect_stroke(r, 10.0, Stroke::new(width, POINT), edge);
}

/// A big red arrow from the card to what it is about, nudging towards it.
fn arrow(painter: &egui::Painter, screen: Rect, card: Rect, target: Rect, pulse: f32) {
    // Where the line between the middles leaves each rectangle.
    let leave = |r: Rect, from: Pos2, towards: Pos2| {
        let d = towards - from;
        let t = [
            (d.x > 0.0).then(|| (r.right() - from.x) / d.x),
            (d.x < 0.0).then(|| (r.left() - from.x) / d.x),
            (d.y > 0.0).then(|| (r.bottom() - from.y) / d.y),
            (d.y < 0.0).then(|| (r.top() - from.y) / d.y),
        ]
        .into_iter()
        .flatten()
        .fold(f32::INFINITY, f32::min);
        from + d * t.min(1.0)
    };
    let to = leave(target, target.center(), card.center());
    let from = leave(card.expand(6.0), card.center(), target.center());
    let along = to - from;
    let length = along.length();
    if card.intersects(target) {
        return;
    }
    // With the card right beside it, come in from the open side instead.
    let (to, length, dir) = if length < 60.0 {
        let left = target.center().x > screen.center().x;
        let dir = if left { Vec2::X } else { -Vec2::X };
        let x = if left { target.left() } else { target.right() };
        (Pos2::new(x, target.center().y), 120.0, dir)
    } else {
        (to, length, along / length)
    };
    let tip = to - dir * (4.0 + 10.0 * pulse);
    let tail = tip - dir * length.min(170.0);
    let side = dir.rot90();
    let head = 30.0;
    let neck = tip - dir * head;
    let points = [tip, neck + side * head * 0.6, neck - side * head * 0.6];
    for (width, color, grow) in [(16.0, Color32::WHITE, 3.0), (10.0, POINT, 0.0)] {
        painter.line_segment([tail, neck], Stroke::new(width, color));
        let shape: Vec<Pos2> = points
            .iter()
            .map(|p| *p + (*p - neck.lerp(tip, 0.4)).normalized() * grow)
            .collect();
        painter.add(egui::Shape::convex_polygon(shape, color, Stroke::NONE));
    }
}

/// A name on part of the screen.
fn label(painter: &egui::Painter, screen: Rect, r: Rect, text: &str, at: [f32; 2], fill: Color32) {
    let galley = painter.layout_no_wrap(
        text.to_owned(),
        egui::FontId::new(15.0, crate::theme::semibold()),
        Color32::WHITE,
    );
    let middle = r.min + r.size() * Vec2::from(at);
    let size = galley.size() + Vec2::new(16.0, 8.0);
    let place = Rect::from_center_size(middle, size);
    let place = place.translate(Vec2::new(
        (screen.left() - place.left()).max(0.0) + (screen.right() - place.right()).min(0.0),
        (screen.top() - place.top()).max(0.0) + (screen.bottom() - place.bottom()).min(0.0),
    ));
    painter.rect_filled(place, 12.0, fill);
    painter.galley(place.min + Vec2::new(8.0, 4.0), galley, Color32::WHITE);
}

/// Pieces of `screen` that together cover all of it but the holes.
fn outside(screen: Rect, holes: &[Rect]) -> Vec<Rect> {
    let holes: Vec<Rect> = holes.iter().map(|h| h.intersect(screen)).collect();
    let cuts = |a: f32, b: f32, edges: &dyn Fn(&Rect) -> [f32; 2]| {
        let mut v = vec![a, b];
        v.extend(holes.iter().flat_map(edges).filter(|x| *x > a && *x < b));
        v.sort_by(f32::total_cmp);
        v.dedup();
        v
    };
    let xs = cuts(screen.left(), screen.right(), &|h| [h.left(), h.right()]);
    let ys = cuts(screen.top(), screen.bottom(), &|h| [h.top(), h.bottom()]);
    let mut parts = Vec::new();
    for y in ys.windows(2) {
        for x in xs.windows(2) {
            let cell = Rect::from_min_max(Pos2::new(x[0], y[0]), Pos2::new(x[1], y[1]));
            if !holes.iter().any(|h| h.contains(cell.center())) {
                parts.push(cell);
            }
        }
    }
    parts
}

/// Where the card goes: beside what it points at, covering as little as it
/// can of that and of everything in `clear`, or in the middle when it points
/// at nothing.
fn place_card(screen: Rect, target: Option<Rect>, clear: &[Rect], size: Vec2) -> Pos2 {
    let inner = screen.shrink(GAP);
    let middle = (screen.center() - size / 2.0).max(inner.min);
    let Some(t) = target else { return middle };
    let t = t.expand(6.0);
    let x_at = |x: f32| x.clamp(inner.left(), (inner.right() - size.x).max(inner.left()));
    let y_at = |y: f32| y.clamp(inner.top(), (inner.bottom() - size.y).max(inner.top()));
    let at = |x: f32, y: f32| Pos2::new(x_at(x), y_at(y));
    // Room for the arrow between the card and what it points at.
    let room = ARROW_ROOM;
    let options = [
        // Below, above, right, left, then the corners of the screen.
        at(t.center().x - size.x / 2.0, t.bottom() + room),
        at(t.center().x - size.x / 2.0, t.top() - room - size.y),
        at(t.right() + room, t.center().y - size.y / 2.0),
        at(t.left() - room - size.x, t.center().y - size.y / 2.0),
        at(inner.left(), inner.bottom()),
        at(inner.right(), inner.bottom()),
        at(inner.left(), inner.top()),
        at(inner.right(), inner.top()),
        // Inside something as big as the drawdown, at its bottom left.
        at(t.left() + 2.0 * GAP, t.bottom() - size.y - 2.0 * GAP),
    ];
    let covered = |p: &Pos2| {
        let card = Rect::from_min_size(*p, size);
        let hidden = |r: &Rect| {
            let o = card.intersect(*r);
            if o.is_positive() { o.area() } else { 0.0 }
        };
        // Far from what it points at, the arrow cannot reach the card, so
        // each step away counts as covering a strip a quarter of its height.
        let dx = (t.left() - card.right())
            .max(card.left() - t.right())
            .max(0.0);
        let dy = (t.top() - card.bottom())
            .max(card.top() - t.bottom())
            .max(0.0);
        let away = dx.hypot(dy) * size.y / 4.0;
        // Hiding all of something small is as bad as hiding a card's worth.
        let named = |r: &Rect| hidden(r) + hidden(r) / r.area().max(1.0) * size.x * size.y;
        // Hiding what it points at is far worse than anything else.
        hidden(&t) * 100.0 + clear.iter().map(named).sum::<f32>() + away
    };
    // The first of the least covering, so the usual places come first.
    let mut best = options[0];
    for p in options {
        if covered(&p) + 1.0 < covered(&best) {
            best = p;
        }
    }
    best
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
            let card = Rect::from_min_size(place_card(screen, Some(t), &[], size), size);
            assert!(screen.contains_rect(card), "{card:?} is off screen");
            assert!(!card.intersects(t), "{card:?} covers {t:?}");
        }
    }

    #[test]
    fn the_card_keeps_clear_of_what_the_step_talks_about() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1360.0, 900.0));
        let size = Vec2::new(436.0, 300.0);
        // A button in a side panel at the right, and the panel around it.
        let button = Rect::from_min_size(Pos2::new(1095.0, 530.0), Vec2::new(150.0, 40.0));
        let panel = Rect::from_min_max(Pos2::new(1080.0, 52.0), Pos2::new(1360.0, 900.0));
        let card = Rect::from_min_size(place_card(screen, Some(button), &[panel], size), size);
        assert!(!card.intersects(panel), "{card:?}");
    }

    #[test]
    fn the_card_stays_near_enough_for_the_arrow() {
        // The 3D screen on a large monitor: the map at the top of the panel
        // at the right, with the panel and the whole view kept clear too.
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(2560.0, 1440.0));
        let size = Vec2::new(440.0, 390.0);
        let map = Rect::from_min_max(Pos2::new(2295.0, 101.0), Pos2::new(2546.0, 380.0));
        let panel = Rect::from_min_max(Pos2::new(2280.0, 53.0), Pos2::new(2560.0, 1440.0));
        let view = Rect::from_min_max(Pos2::new(0.0, 53.0), Pos2::new(2280.0, 1440.0));
        let clear = [panel, view, view.shrink2(view.size() * 0.2)];
        let card = Rect::from_min_size(place_card(screen, Some(map), &clear, size), size);
        assert!(!card.intersects(map), "{card:?}");
        let gap = (map.left() - card.right())
            .max(card.left() - map.right())
            .max(0.0)
            + (map.top() - card.bottom())
                .max(card.top() - map.bottom())
                .max(0.0);
        assert!(gap < 2.0 * ARROW_ROOM, "{card:?} is {gap} from the map");
    }

    #[test]
    fn every_step_says_something() {
        for s in STEPS {
            assert!(!s.title.is_empty() && !s.text.is_empty(), "{}", s.title);
        }
    }
}

#[cfg(test)]
mod dim_tests {
    use super::*;

    #[test]
    fn the_dimmed_pieces_cover_all_but_the_holes() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 100.0));
        let holes = [
            Rect::from_min_max(Pos2::new(10.0, 10.0), Pos2::new(30.0, 20.0)),
            Rect::from_min_max(Pos2::new(50.0, 40.0), Pos2::new(90.0, 95.0)),
        ];
        let parts = outside(screen, &holes);
        let area: f32 = parts.iter().map(|r| r.area()).sum();
        assert!((area - (10_000.0 - 200.0 - 2200.0)).abs() < 0.01, "{area}");
        for p in &parts {
            assert!(holes.iter().all(|h| !h.intersect(*p).is_positive()));
        }
    }
}
