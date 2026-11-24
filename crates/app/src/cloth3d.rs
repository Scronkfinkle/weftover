//! The 3D view: yarn close up or the whole cloth, still, hanging or draped.

use crate::app::App;
use crate::scene::{Cloth, Frame, Picture, Scene};
use crate::theme::{self, heading, palette, primary, segmented, strong};
use eframe::egui::{self, Margin, Sense, Slider, Vec2};
use eframe::egui_glow;
use std::ops::Range;
use std::sync::{Arc, Mutex};
use weftover_core::drape::{Pose, Sheet};
use weftover_core::render::{self, View};
use weftover_core::yarn::{self, MAX_SIDE, Yarn};
use weftover_core::{Axis, Draft};

/// Longest side of a picture laid over the whole cloth.
const PICTURE: usize = 2048;
const WASH_SECONDS: f32 = 2.5;

pub struct Cloth3d {
    draft: Draft,
    title: String,
    /// Middle of the close-up, as end and pick.
    center: (usize, usize),
    close: bool,
    side: usize,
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
    sheet: Option<Sheet>,
    size: [f32; 2],
    made: Option<(Made, Arc<yarn::Mesh>, Arc<Picture>)>,
    version: u64,
    scene: Arc<Mutex<Scene>>,
}

/// What the current mesh or picture was made from.
#[derive(Clone, Copy, PartialEq)]
struct Made {
    close: bool,
    side: usize,
    yarn: Yarn,
}

fn around(center: usize, side: usize, len: usize) -> Range<usize> {
    let side = side.min(len);
    let start = center.saturating_sub(side / 2).min(len - side);
    start..start + side
}

impl Cloth3d {
    pub fn new(
        draft: Draft,
        title: String,
        center: (usize, usize),
        scene: Arc<Mutex<Scene>>,
    ) -> Self {
        let mut view = Self {
            draft,
            title,
            center,
            close: true,
            side: 48,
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
            sheet: None,
            size: [2.0, 2.0],
            made: None,
            version: 0,
            scene,
        };
        view.face();
        view
    }

    /// The view to start from.
    fn face(&mut self) {
        (self.yaw, self.pitch, self.distance) = match self.pose {
            Pose::Flat => (0.22, 0.35, 3.2),
            Pose::Hang => (0.35, 0.1, 3.6),
            Pose::Drape => (0.5, 0.55, 3.9),
        };
    }

    fn ranges(&self) -> (Range<usize>, Range<usize>) {
        let d = &self.draft;
        (
            around(self.center.0, self.side, d.warp.len()),
            around(self.center.1, self.side, d.weft.len()),
        )
    }

    fn pose(&mut self, pose: Pose) {
        self.pose = pose;
        self.sheet = None;
        self.face();
    }

    fn prepare(&mut self) {
        let made = Made {
            close: self.close,
            side: self.side,
            yarn: self.yarn,
        };
        if self.made.as_ref().is_none_or(|(m, _, _)| *m != made) {
            let (mut mesh, mut picture) = (None, None);
            let size = if self.close {
                let (ends, picks) = self.ranges();
                let m = yarn::mesh(&self.draft, ends, picks, self.yarn);
                let size = m.size;
                mesh = Some(m);
                size
            } else {
                picture = Some(whole(&self.draft));
                [self.draft.warp.len() as f32, self.draft.weft.len() as f32]
            };
            let empty = || yarn::Mesh {
                vertices: Vec::new(),
                indices: Vec::new(),
                size,
            };
            let blank = || Picture {
                width: 0,
                height: 0,
                faces: Default::default(),
            };
            // The longer side is 2 units, whatever the thread count.
            let long = size[0].max(size[1]);
            let size = [size[0] / long * 2.0, size[1] / long * 2.0];
            if size != self.size {
                self.size = size;
                self.sheet = None;
            }
            self.version += 1;
            self.made = Some((
                made,
                Arc::new(mesh.unwrap_or_else(empty)),
                Arc::new(picture.unwrap_or_else(blank)),
            ));
        }
        if self.sheet.is_none() {
            self.sheet = Some(Sheet::new(self.size, self.pose));
        }
    }

    fn frame(&self, background: egui::Color32, version: u64) -> Option<Frame> {
        let ((made, mesh, picture), sheet) = (self.made.as_ref()?, self.sheet.as_ref()?);
        Some(Frame {
            cloth: match made.close {
                true => Cloth::Yarn(mesh.clone()),
                false => Cloth::Picture(picture.clone()),
            },
            version,
            sheet: sheet.points.clone(),
            grid: (sheet.nx, sheet.ny),
            size: self.size,
            wash: self.wash * self.wash * (3.0 - 2.0 * self.wash),
            yaw: self.yaw,
            pitch: self.pitch,
            distance: self.distance,
            background: [background.r(), background.g(), background.b()]
                .map(|c| f32::from(c) / 255.0),
        })
    }
}

/// Both faces of the whole cloth.
fn whole(d: &Draft) -> Picture {
    let (ends, picks) = (d.warp.len(), d.weft.len());
    let cell = (PICTURE / ends.max(picks)).min(8);
    let faces = [false, true].map(|back| {
        if cell >= 1 {
            render::drawdown(d, View::Cloth, back, 0..ends, 0..picks, cell)
        } else {
            let long = ends.max(picks);
            let side = |n: usize| (n * PICTURE / long).max(1);
            render::thumbnail(d, View::Color, back, side(ends), side(picks))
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
    /// Opens the 3D view of this draft, centered on the selection.
    pub fn open_cloth(&mut self) {
        let d = self.doc.draft().clone();
        let (ends, picks) = self.canvas.in_view(&d);
        let middle = |axis: Axis, shown: Range<usize>| {
            let r = self.ed.selection.get(axis).clone().unwrap_or(shown);
            (r.start + r.end) / 2
        };
        let center = (middle(Axis::Warp, ends), middle(Axis::Weft, picks));
        self.cloth = Some(Cloth3d::new(d, self.name(), center, self.scene.clone()));
    }

    /// Opens the 3D view of something that is not the current draft.
    pub fn open_cloth_of(&mut self, d: Draft, title: &str) {
        let center = (d.warp.len() / 2, d.weft.len() / 2);
        let view = Cloth3d::new(d, title.to_owned(), center, self.scene.clone());
        self.cloth = Some(view);
    }

    pub fn show_cloth(&mut self, ui: &mut egui::Ui) {
        let Some(mut c) = self.cloth.take() else {
            return;
        };
        let p = palette(ui);
        let mut close = false;
        egui::Panel::top("cloth-top")
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(Margin::symmetric(12, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(strong(format!("{} in 3D", c.title)).size(19.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        close |= primary(ui, "Done")
                            .on_hover_text("Back to the draft (Esc)")
                            .clicked();
                        if ui.button("Reset view").clicked() {
                            c.face();
                        }
                        if ui
                            .button("Turn over")
                            .on_hover_text("Look at the other side")
                            .clicked()
                        {
                            c.yaw += std::f32::consts::PI;
                        }
                    });
                });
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
        close |= ui.input(|i| i.key_pressed(egui::Key::Escape));
        if !close {
            self.cloth = Some(c);
        }
    }
}

fn cloth_controls(ui: &mut egui::Ui, c: &mut Cloth3d) {
    heading(ui, "Show");
    segmented(
        ui,
        &mut c.close,
        &[(true, "Close up"), (false, "Whole cloth")],
        true,
    );
    let (ends, picks) = c.ranges();
    if c.close {
        ui.weak(format!(
            "Ends {}–{}, picks {}–{}",
            ends.start + 1,
            ends.end,
            picks.start + 1,
            picks.end
        ));
        ui.label("Threads each way");
        ui.add(Slider::new(&mut c.side, 12..=MAX_SIDE).step_by(4.0));
    } else {
        ui.weak("Drawn as a picture on the cloth, without washing or yarn thickness.");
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

    if !c.close {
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
    if r.dragged() {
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
    c.prepare();
    // Versions are counted across views, which share one scene.
    if c.version != old {
        *counter += 1;
    }
    let dt = ui.input(|i| i.stable_dt).min(0.05);
    let mut again = false;
    if c.wash != c.washing {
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
    ui.painter().text(
        rect.left_bottom() + Vec2::new(14.0, -10.0),
        egui::Align2::LEFT_BOTTOM,
        "Drag to turn it, scroll to come closer, double-click to reset",
        egui::FontId::proportional(14.0),
        theme::palette(ui).weak,
    );
}
