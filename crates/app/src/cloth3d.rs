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
/// Threads each way when there is nothing better to show.
const DETAIL: usize = 48;

pub struct Cloth3d {
    draft: Draft,
    title: String,
    part: Part,
    whole: bool,
    /// The part, then the whole, once shown.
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

/// The part of the cloth that can be shown by itself.
struct Part {
    name: &'static str,
    ends: Range<usize>,
    picks: Range<usize>,
}

/// Something to draw.
struct Piece {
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
                size,
                cloth: Cloth::Picture(Arc::new(picture(d, ends, picks))),
                settling: None,
            };
        }
        let settling = Settling::new(d, ends, picks);
        Self {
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

/// `side` threads around the middle of `len`.
fn middle(side: usize, len: usize) -> Range<usize> {
    let side = side.min(len);
    let start = (len - side) / 2;
    start..start + side
}

impl Cloth3d {
    fn new(draft: Draft, title: String, part: Part, scene: Arc<Mutex<Scene>>) -> Self {
        let mut view = Self {
            draft,
            title,
            part,
            whole: false,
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
        view.face();
        view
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
        self.parts[usize::from(self.whole)].as_ref()
    }

    /// `frame` is how long the last frame took, in seconds.
    fn prepare(&mut self, frame: f32) {
        let d = &self.draft;
        let piece = self.parts[usize::from(self.whole)].get_or_insert_with(|| match self.whole {
            true => Piece::new(d, 0..d.warp.len(), 0..d.weft.len()),
            false => Piece::new(d, self.part.ends.clone(), self.part.picks.clone()),
        });
        // Where drawing is slow anyway, a longer pause goes unnoticed.
        let time = (frame / 2.0).clamp(WORK[0], WORK[1]);
        piece.work(Duration::from_secs_f32(time));
        // The longer side is 2 units, whatever the thread count.
        let long = piece.size[0].max(piece.size[1]);
        let size = piece.size.map(|s| s / long * 2.0);
        let shown = Some((self.whole, piece.settling.is_some()));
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
    /// Opens the 3D view of this draft: the selection, or what is on screen.
    pub fn open_cloth(&mut self) {
        let d = self.doc.draft().clone();
        let selection = &self.ed.selection;
        let chosen = |axis: Axis, len: usize| {
            let r = selection.get(axis).clone().unwrap_or(0..len);
            r.start.min(len - 1)..r.end.clamp(r.start.min(len - 1) + 1, len)
        };
        let part = if selection.warp.is_some() || selection.weft.is_some() {
            Part {
                name: "Selection",
                ends: chosen(Axis::Warp, d.warp.len()),
                picks: chosen(Axis::Weft, d.weft.len()),
            }
        } else {
            let (ends, picks) = self.canvas.in_view(&d);
            let (ends, picks) = match ends.is_empty() || picks.is_empty() {
                true => (0..d.warp.len(), 0..d.weft.len()),
                false => (ends, picks),
            };
            Part {
                name: "On screen",
                ends: ends.start..ends.end.min(d.warp.len()),
                picks: picks.start..picks.end.min(d.weft.len()),
            }
        };
        self.cloth = Some(Cloth3d::new(d, self.name(), part, self.scene.clone()));
        self.visit(Place::Cloth);
    }

    /// Opens the 3D view of something that is not the current draft.
    pub fn open_cloth_of(&mut self, d: Draft, title: &str) {
        let part = Part {
            name: "Detail",
            ends: middle(DETAIL, d.warp.len()),
            picks: middle(DETAIL, d.weft.len()),
        };
        let view = Cloth3d::new(d, title.to_owned(), part, self.scene.clone());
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
            if ui
                .button("Turn over")
                .on_hover_text("Look at the other side")
                .clicked()
            {
                c.yaw += std::f32::consts::PI;
            }
            if ui.button("Reset view").clicked() {
                c.face();
            }
        });
        egui::Panel::right("cloth-side")
            .frame(egui::Frame::new().fill(p.panel).inner_margin(14))
            .exact_size(280.0)
            .resizable(false)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| cloth_controls(ui, &mut c));
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.background))
            .show(ui, |ui| cloth_canvas(ui, &mut c, &mut self.cloth_version));
        self.cloth = Some(c);
    }
}

fn cloth_controls(ui: &mut egui::Ui, c: &mut Cloth3d) {
    heading(ui, "Show");
    let shows = [(false, c.part.name), (true, "Whole cloth")];
    if segmented(ui, &mut c.whole, &shows, true) {
        c.face();
    }
    let (ends, picks) = match c.whole {
        true => (0..c.draft.warp.len(), 0..c.draft.weft.len()),
        false => (c.part.ends.clone(), c.part.picks.clone()),
    };
    ui.weak(format!(
        "Ends {}–{}, picks {}–{}",
        ends.start + 1,
        ends.end,
        picks.start + 1,
        picks.end
    ));
    if !c.whole && c.part.name == "On screen" {
        ui.weak("Select part of the cloth before opening 3D to see just that.");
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
        if ui
            .button(if on_loom {
                "Wash it"
            } else {
                "Back on the loom"
            })
            .clicked()
        {
            c.washing = if on_loom { 1.0 } else { 0.0 };
        }
    });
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

fn cloth_canvas(ui: &mut egui::Ui, c: &mut Cloth3d, counter: &mut u64) {
    let (rect, r) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "Cloth in 3D"));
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
