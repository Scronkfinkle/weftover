//! The 3D view: the whole cloth or part of it, still, hanging or draped.

use crate::app::{App, Place};
use crate::scene::{Cloth, Frame, Picture, Scene};
use crate::theme::{heading, palette, segmented};
use eframe::egui::{self, Sense, Slider, Vec2};
use eframe::egui_glow;
use std::ops::Range;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;
use weftover_core::drape::{Pose, Sheet};
use weftover_core::render::{self, View};
use weftover_core::yarn::{MAX_CROSSINGS, Settling, Threads, Yarn};
use weftover_core::{Axis, Draft};

/// Longest side of the picture that stands in for too much yarn.
const PICTURE: usize = 2048;
const WASH_SECONDS: f32 = 2.5;
/// Least and most time per frame spent working out how the cloth settles.
const WORK: [f32; 2] = [0.01, 0.1];
/// Threads each way in the pieces that can be shown, and their names.
const PIECES: [(usize, &str); 3] = [
    (48, "Small piece"),
    (96, "Medium piece"),
    (192, "Large piece"),
];
/// Tallest the map of the whole cloth may be.
const MAP_HEIGHT: f32 = 170.0;

pub struct Cloth3d {
    draft: Draft,
    title: String,
    show: Show,
    /// What was selected when the view opened.
    selection: Option<(Range<usize>, Range<usize>)>,
    /// Middle of the piece, in ends and picks.
    middle: [f32; 2],
    /// Threads each way in the last piece chosen.
    piece_size: usize,
    /// The map is being dragged, so the piece waits until it is let go.
    choosing: bool,
    map: Option<egui::TextureHandle>,
    /// A part, then the whole, once shown.
    parts: [Option<Piece>; 2],
    yarn: Yarn,
    pose: Pose,
    moving: bool,
    breeze: f32,
    /// How washed it is now, and how washed it is becoming.
    wash: f32,
    washing: f32,
    yaw: f32,
    pitch: f32,
    distance: f32,
    slide: [f32; 2],
    sheet: Option<Sheet>,
    size: [f32; 2],
    /// What `version` is of.
    shown: Option<(bool, bool)>,
    version: u64,
    scene: Arc<Mutex<Scene>>,
}

/// What the view shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Show {
    Selection,
    /// A square piece this many threads each way, or less where the cloth is smaller.
    Piece(usize),
    Whole,
}

/// Something to draw.
struct Piece {
    ends: Range<usize>,
    picks: Range<usize>,
    size: [f32; 2],
    cloth: Cloth,
    /// Still being worked out; until then it can only be shown on the loom.
    settling: Option<Settling>,
}

impl Piece {
    fn new(d: &Draft, ends: Range<usize>, picks: Range<usize>) -> Self {
        let size = [ends.len() as f32, picks.len() as f32];
        if ends.len() * picks.len() > MAX_CROSSINGS {
            return Self {
                ends: ends.clone(),
                picks: picks.clone(),
                size,
                cloth: Cloth::Picture(Arc::new(picture(d, ends, picks))),
                settling: None,
            };
        }
        let settling = Settling::new(d, ends.clone(), picks.clone());
        Self {
            ends,
            picks,
            size,
            cloth: Cloth::Yarn(Arc::new(settling.threads())),
            settling: Some(settling),
        }
    }

    fn is_yarn(&self) -> bool {
        matches!(self.cloth, Cloth::Yarn(_))
    }

    /// Works on it for a moment.
    fn work(&mut self, time: Duration) {
        let Some(s) = &mut self.settling else { return };
        let start = Instant::now();
        while !s.done() && start.elapsed() < time {
            s.step();
        }
        if s.done() {
            let threads: Threads = s.threads();
            self.cloth = Cloth::Yarn(Arc::new(threads));
            self.settling = None;
        }
    }
}

/// `side` threads around `middle`, kept within `len`.
fn around(middle: f32, side: usize, len: usize) -> Range<usize> {
    let side = side.min(len);
    let start = (middle - side as f32 / 2.0)
        .round()
        .clamp(0.0, (len - side) as f32) as usize;
    start..start + side
}

/// The pieces worth offering for a cloth this size: smaller than the whole.
fn pieces(d: &Draft) -> impl Iterator<Item = (usize, &'static str)> {
    let long = d.warp.len().max(d.weft.len());
    PIECES.into_iter().filter(move |(n, _)| *n < long)
}

impl Cloth3d {
    fn new(draft: Draft, title: String, scene: Arc<Mutex<Scene>>) -> Self {
        let middle = [draft.warp.len() as f32 / 2.0, draft.weft.len() as f32 / 2.0];
        let mut view = Self {
            draft,
            title,
            show: Show::Whole,
            selection: None,
            middle,
            piece_size: PIECES[1].0,
            choosing: false,
            map: None,
            parts: [None, None],
            yarn: Yarn {
                warp: 0.8,
                weft: 0.8,
            },
            pose: Pose::Flat,
            moving: true,
            breeze: 0.6,
            wash: 0.0,
            washing: 1.0,
            yaw: 0.0,
            pitch: 0.0,
            distance: 0.0,
            slide: [0.0; 2],
            sheet: None,
            size: [2.0, 2.0],
            shown: None,
            version: 0,
            scene,
        };
        view.choose(Show::Piece(PIECES[1].0));
        view.face();
        view
    }

    /// Shows this, or the nearest thing to it there is.
    fn choose(&mut self, show: Show) {
        self.show = match show {
            Show::Selection if self.selection.is_none() => Show::Whole,
            Show::Piece(n) => match pieces(&self.draft)
                .map(|(m, _)| m)
                .filter(|m| *m <= n)
                .last()
            {
                Some(m) => Show::Piece(m),
                None => Show::Whole,
            },
            show => show,
        };
        if let Show::Piece(n) = self.show {
            self.piece_size = n;
        }
    }

    /// How washed the cloth is becoming, from 0 on the loom to 1.
    pub fn washing(&self) -> f32 {
        self.washing
    }

    fn whole(&self) -> bool {
        self.show == Show::Whole
    }

    /// The ends and picks shown.
    fn ranges(&self) -> (Range<usize>, Range<usize>) {
        let (ends, picks) = (self.draft.warp.len(), self.draft.weft.len());
        match (self.show, &self.selection) {
            (Show::Selection, Some(s)) => s.clone(),
            (Show::Piece(n), _) => (
                around(self.middle[0], n, ends),
                around(self.middle[1], n, picks),
            ),
            _ => (0..ends, 0..picks),
        }
    }

    /// The view to start from.
    fn face(&mut self) {
        self.slide = [0.0; 2];
        (self.yaw, self.pitch, self.distance) = match self.pose {
            Pose::Flat => (0.22, 0.35, 3.2),
            Pose::Hang => (0.35, 0.1, 3.6),
            Pose::Drape => (0.5, 0.55, 3.9),
        };
    }

    fn pose(&mut self, pose: Pose) {
        self.pose = pose;
        self.sheet = None;
        self.face();
    }

    fn piece(&self) -> Option<&Piece> {
        self.parts[usize::from(self.whole())].as_ref()
    }

    /// `frame` is how long the last frame took, in seconds.
    fn prepare(&mut self, frame: f32) {
        let (ends, picks) = self.ranges();
        let slot = &mut self.parts[usize::from(self.whole())];
        let stale = slot
            .as_ref()
            .is_none_or(|p| p.ends != ends || p.picks != picks);
        // While the map is dragged, the last piece stays until it is let go.
        if stale && (!self.choosing || slot.is_none()) {
            *slot = Some(Piece::new(&self.draft, ends, picks));
            self.shown = None;
        }
        let Some(piece) = slot else { return };
        // Where drawing is slow anyway, a longer pause goes unnoticed.
        let time = (frame / 2.0).clamp(WORK[0], WORK[1]);
        piece.work(Duration::from_secs_f32(time));
        // The longer side is 2 units, whatever the thread count.
        let long = piece.size[0].max(piece.size[1]);
        let size = piece.size.map(|s| s / long * 2.0);
        let shown = Some((self.show == Show::Whole, piece.settling.is_some()));
        if size != self.size {
            self.size = size;
            self.sheet = None;
        }
        if shown != self.shown {
            self.shown = shown;
            self.version += 1;
        }
        if self.sheet.is_none() {
            self.sheet = Some(Sheet::new(self.size, self.pose));
        }
    }

    fn frame(&self, background: egui::Color32, version: u64) -> Option<Frame> {
        let (piece, sheet) = (self.piece()?, self.sheet.as_ref()?);
        let wash = match piece.settling {
            Some(_) => 0.0,
            None => self.wash,
        };
        Some(Frame {
            cloth: match &piece.cloth {
                Cloth::Yarn(t) => Cloth::Yarn(t.clone()),
                Cloth::Picture(p) => Cloth::Picture(p.clone()),
            },
            version,
            sheet: sheet.points.clone(),
            grid: (sheet.nx, sheet.ny),
            size: self.size,
            wash: wash * wash * (3.0 - 2.0 * wash),
            yarn: self.yarn,
            yaw: self.yaw,
            pitch: self.pitch,
            distance: self.distance,
            slide: self.slide,
            background: [background.r(), background.g(), background.b()]
                .map(|c| f32::from(c) / 255.0),
        })
    }
}

/// Both faces of part of the cloth, for when it is too large to draw as yarn.
fn picture(d: &Draft, ends: Range<usize>, picks: Range<usize>) -> Picture {
    let mut d = d.clone();
    d.warp = d.warp[ends].to_vec();
    d.weft = d.weft[picks].to_vec();
    let (ends, picks) = (d.warp.len(), d.weft.len());
    let cell = (PICTURE / ends.max(picks)).min(8);
    let faces = [false, true].map(|back| {
        if cell >= 1 {
            render::drawdown(&d, View::Cloth, back, 0..ends, 0..picks, cell)
        } else {
            let long = ends.max(picks);
            let side = |n: usize| (n * PICTURE / long).max(1);
            render::thumbnail(&d, View::Color, back, side(ends), side(picks))
        }
    });
    let [front, back] = faces;
    Picture {
        width: front.width,
        height: front.height,
        faces: [front.rgb, back.rgb],
    }
}

impl App {
    /// Opens the 3D view of this draft: the selection, or a piece from the
    /// middle of the cloth.
    pub fn open_cloth(&mut self) {
        let d = self.doc.draft().clone();
        let (ends, picks) = (d.warp.len(), d.weft.len());
        let selection = &self.ed.selection;
        let chosen = |axis: Axis, len: usize| {
            let r = selection.get(axis).clone().unwrap_or(0..len);
            r.start.min(len - 1)..r.end.clamp(r.start.min(len - 1) + 1, len)
        };
        let selected = (selection.warp.is_some() || selection.weft.is_some())
            .then(|| (chosen(Axis::Warp, ends), chosen(Axis::Weft, picks)));
        // The middle of the cloth, away from borders, unless chosen otherwise.
        let mut view = Cloth3d::new(d, self.name(), self.scene.clone());
        if let Some(s) = selected {
            view.selection = Some(s);
            view.choose(Show::Selection);
        } else {
            view.choose(Show::Piece(PIECES[1].0));
        }
        self.cloth = Some(view);
        self.visit(Place::Cloth);
    }

    /// Opens the 3D view of something that is not the current draft.
    pub fn open_cloth_of(&mut self, d: Draft, title: &str) {
        let mut view = Cloth3d::new(d, title.to_owned(), self.scene.clone());
        view.choose(Show::Piece(PIECES[0].0));
        self.cloth = Some(view);
        self.visit(Place::Cloth);
    }

    pub fn show_cloth(&mut self, ui: &mut egui::Ui) {
        let Some(mut c) = self.cloth.take() else {
            self.back();
            return;
        };
        let p = palette(ui);
        let title = format!("{} in 3D", c.title);
        self.place_bar(ui, &title, |_, ui| {
            let turn = ui
                .button("Turn over")
                .on_hover_text("Look at the other side");
            crate::tour::spot(ui.ctx(), "3d-turn", turn.rect);
            if turn.clicked() {
                c.yaw += std::f32::consts::PI;
            }
            if ui.button("Reset view").clicked() {
                c.face();
            }
        });
        let side = egui::Panel::right("cloth-side")
            .frame(egui::Frame::new().fill(p.panel).inner_margin(14))
            .exact_size(280.0)
            .resizable(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| cloth_controls(ui, &mut c));
            });
        crate::tour::spot(ui.ctx(), "3d-panel", side.response.rect);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.background))
            .show(ui, |ui| cloth_canvas(ui, &mut c, &mut self.cloth_version));
        self.cloth = Some(c);
    }
}

fn cloth_controls(ui: &mut egui::Ui, c: &mut Cloth3d) {
    heading(ui, "What to show");
    let top = ui.cursor().top();
    map(ui, c);
    let mut show = c.show;
    let mut options: Vec<(Show, String)> = Vec::new();
    if let Some((e, p)) = &c.selection {
        options.push((
            Show::Selection,
            format!("Your selection, {} × {}", e.len(), p.len()),
        ));
    }
    for (n, name) in pieces(&c.draft) {
        options.push((Show::Piece(n), name.to_owned()));
    }
    let (ends, picks) = (c.draft.warp.len(), c.draft.weft.len());
    options.push((Show::Whole, format!("Whole cloth, {ends} × {picks}")));
    for (option, text) in options {
        ui.radio_value(&mut show, option, text);
    }
    if show != c.show {
        c.choose(show);
        c.face();
    }
    let (ends, picks) = c.ranges();
    ui.weak(format!(
        "Ends {}–{}, picks {}–{}",
        ends.start + 1,
        ends.end,
        picks.start + 1,
        picks.end
    ));
    let width = ui.max_rect().x_range();
    let choices = egui::Rect::from_x_y_ranges(width, top..=ui.cursor().top());
    crate::tour::spot(ui.ctx(), "3d-map", choices);
    if c.whole() && pieces(&c.draft).next().is_some() {
        ui.label("To look closely, click the part you want on the map. A piece settles and washes much faster than the whole cloth.");
    }

    heading(ui, "Movement");
    let mut pose = c.pose;
    let poses = [
        (Pose::Flat, "Flat"),
        (Pose::Hang, "Hang"),
        (Pose::Drape, "Drape"),
    ];
    if segmented(ui, &mut pose, &poses, true) {
        c.pose(pose);
    }
    if c.pose != Pose::Flat {
        ui.horizontal(|ui| {
            if ui.button(if c.moving { "Pause" } else { "Play" }).clicked() {
                c.moving = !c.moving;
            }
            if ui.button("Start again").clicked() {
                c.sheet = None;
                c.moving = true;
            }
        });
    }
    if c.pose == Pose::Hang {
        ui.label("Breeze");
        ui.add(Slider::new(&mut c.breeze, 0.0..=1.5).show_value(false));
    }

    if c.piece().is_some_and(|p| !p.is_yarn()) {
        ui.add_space(8.0);
        ui.weak("This is too much cloth to draw as yarn, so it is a picture. Select a smaller part to see it washed.");
        return;
    }
    let top = ui.cursor().top();
    heading(ui, "Finishing");
    ui.horizontal(|ui| {
        ui.label("On loom");
        ui.spacing_mut().slider_width = 110.0;
        if ui
            .add(Slider::new(&mut c.wash, 0.0..=1.0).show_value(false))
            .changed()
        {
            c.washing = c.wash;
        }
        ui.label("Washed");
    });
    ui.horizontal(|ui| {
        let on_loom = c.washing < 0.5;
        let r = ui.button(if on_loom {
            "Wash it"
        } else {
            "Back on the loom"
        });
        if r.clicked() {
            c.washing = if on_loom { 1.0 } else { 0.0 };
        }
    });
    let finishing = egui::Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=ui.cursor().top());
    crate::tour::spot(ui.ctx(), "3d-wash", finishing);
    if c.piece().is_some_and(|p| p.settling.is_some()) {
        ui.weak("Working out how it settles…");
    }
    ui.weak("An estimate: floats draw in and threads spread where they cross. Real yarn will differ, so weave a sample.");

    heading(ui, "Yarn thickness");
    ui.label("Warp");
    ui.add(Slider::new(&mut c.yarn.warp, 0.3..=1.2).step_by(0.05));
    ui.label("Weft");
    ui.add(Slider::new(&mut c.yarn.weft, 0.3..=1.2).step_by(0.05));
}

/// The whole cloth, with the part shown outlined. Clicking or dragging on it
/// moves the piece there.
fn map(ui: &mut egui::Ui, c: &mut Cloth3d) {
    let (ends, picks) = (c.draft.warp.len() as f32, c.draft.weft.len() as f32);
    let room = Vec2::new(ui.available_width(), MAP_HEIGHT);
    let scale = (room.x / ends).min(room.y / picks);
    let size = Vec2::new((ends * scale).max(24.0), (picks * scale).max(24.0)).round();
    let (outer, _) = ui.allocate_exact_size(Vec2::new(room.x, size.y), Sense::hover());
    let rect = egui::Rect::from_center_size(outer.center(), size);
    let r = ui
        .interact(rect, ui.scope_id().with("map"), Sense::click_and_drag())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Click the part of the cloth you want to see");
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "Map of the cloth"));
    let texture = c.map.get_or_insert_with(|| {
        let px = [size.x as usize, size.y as usize];
        let img = render::thumbnail(&c.draft, View::Color, false, px[0], px[1]);
        let img = egui::ColorImage::from_rgb(px, &img.rgb);
        ui.ctx()
            .load_texture("cloth-map", img, egui::TextureOptions::LINEAR)
    });
    let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
    ui.painter()
        .image(texture.id(), rect, uv, egui::Color32::WHITE);
    let p = palette(ui);
    ui.painter().rect_stroke(
        rect,
        0.0,
        egui::Stroke::new(1.0, p.line),
        egui::StrokeKind::Outside,
    );
    // End 1 is on the right, as in the draft.
    let (e, k) = c.ranges();
    let part = egui::Rect::from_min_max(
        egui::pos2(
            rect.right() - e.end as f32 / ends * rect.width(),
            rect.top() + k.start as f32 / picks * rect.height(),
        ),
        egui::pos2(
            rect.right() - e.start as f32 / ends * rect.width(),
            rect.top() + k.end as f32 / picks * rect.height(),
        ),
    );
    if !c.whole() {
        // Dim what is not shown.
        let shade = egui::Color32::from_black_alpha(110);
        for (a, b) in [
            (rect.left_top(), egui::pos2(rect.right(), part.top())),
            (egui::pos2(rect.left(), part.bottom()), rect.right_bottom()),
            (egui::pos2(rect.left(), part.top()), part.left_bottom()),
            (part.right_top(), egui::pos2(rect.right(), part.bottom())),
        ] {
            ui.painter()
                .rect_filled(egui::Rect::from_min_max(a, b), 0.0, shade);
        }
        for (width, color) in [
            (4.0, egui::Color32::WHITE),
            (2.0, egui::Color32::from_rgb(200, 50, 40)),
        ] {
            ui.painter().rect_stroke(
                part,
                0.0,
                egui::Stroke::new(width, color),
                egui::StrokeKind::Middle,
            );
        }
    }
    if let Some(at) = r.interact_pointer_pos() {
        if c.show != Show::Piece(c.piece_size) {
            c.choose(Show::Piece(c.piece_size));
            c.face();
        }
        c.middle = [
            ((rect.right() - at.x) / rect.width() * ends).clamp(0.0, ends),
            ((at.y - rect.top()) / rect.height() * picks).clamp(0.0, picks),
        ];
    }
    c.choosing = r.dragged();
}

fn cloth_canvas(ui: &mut egui::Ui, c: &mut Cloth3d, counter: &mut u64) {
    let (rect, r) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "Cloth in 3D"));
    crate::tour::spot(ui.ctx(), "3d-view", rect);
    // Where the cloth itself usually is.
    crate::tour::spot(ui.ctx(), "3d-middle", rect.shrink2(rect.size() * 0.2));
    let slide = r.dragged_by(egui::PointerButton::Secondary)
        || r.dragged_by(egui::PointerButton::Middle)
        || r.dragged() && ui.input(|i| i.modifiers.shift);
    if slide {
        // Keep the cloth under the pointer.
        let scale = 2.0 * 0.36f32.tan() * c.distance / rect.height().min(rect.width());
        let d = r.drag_delta() * scale;
        c.slide[0] = (c.slide[0] - d.x).clamp(-1.5, 1.5);
        c.slide[1] = (c.slide[1] + d.y).clamp(-1.5, 1.5);
    } else if r.dragged() {
        let d = r.drag_delta();
        c.yaw -= d.x * 0.008;
        c.pitch = (c.pitch + d.y * 0.008).clamp(-1.5, 1.5);
    }
    if r.hovered() {
        let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta()));
        c.distance = (c.distance * (-scroll * 0.002).exp() / pinch).clamp(0.35, 7.0);
    }
    if r.double_clicked() {
        c.face();
    }

    let old = c.version;
    c.prepare(ui.input(|i| i.unstable_dt));
    // Versions are counted across views, which share one scene.
    if c.version != old {
        *counter += 1;
    }
    let dt = ui.input(|i| i.stable_dt).min(0.05);
    let mut again = false;
    let waiting = c.piece().is_some_and(|p| p.settling.is_some());
    again |= waiting;
    if c.wash != c.washing && !waiting {
        let step = dt / WASH_SECONDS;
        c.wash += (c.washing - c.wash).clamp(-step, step);
        again = true;
    }
    if c.moving && c.pose != Pose::Flat {
        let breeze = c.breeze;
        if let Some(s) = &mut c.sheet {
            s.advance(dt, breeze);
        }
        again = true;
    }
    if again {
        ui.ctx().request_repaint();
    }

    let p = palette(ui);
    if let Some(e) = c.scene.lock().ok().and_then(|s| s.error.clone()) {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("The 3D view could not start.\n{e}"),
            egui::FontId::proportional(16.0),
            p.error,
        );
        return;
    }
    if let Some(frame) = c.frame(p.background, *counter) {
        let scene = c.scene.clone();
        let callback = egui_glow::CallbackFn::new(move |info, painter| {
            if let Ok(mut s) = scene.lock() {
                s.paint(&frame, &info, painter);
            }
        });
        ui.painter().add(egui::PaintCallback {
            rect,
            callback: Arc::new(callback),
        });
    }
    let hint = ui.painter().layout_no_wrap(
        "Drag to turn it, right-drag to slide it, scroll to come closer, double-click to reset"
            .to_owned(),
        egui::FontId::proportional(14.0),
        p.weak,
    );
    let place = egui::Rect::from_min_size(
        rect.left_bottom() + Vec2::new(14.0, -10.0 - hint.size().y),
        hint.size(),
    );
    let back = place.expand2(Vec2::new(8.0, 4.0));
    ui.painter().rect_filled(back, 6, p.background);
    ui.painter().galley(place.min, hint, p.weak);
}
