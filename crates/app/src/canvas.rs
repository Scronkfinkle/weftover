//! The four-part draft editor: threading, tie-up, treadling and drawdown.

use crate::theme::{self, ACCENT};
use eframe::egui::{self, Align2, Color32, FontId, PointerButton, Pos2, Rect, Sense, Stroke, Vec2};
use std::ops::Range;
use weftover_core::render::{self, View};
use weftover_core::{Axis, Document, Draft, Mode, Rgb, ops};

const BAR: f32 = 16.0;
const GAP: f32 = 5.0;
const SCROLLBAR: f32 = 12.0;
/// Height of the end numbers and width of the pick and shaft numbers.
const RULER_TOP: f32 = 20.0;
const RULER_SIDE: f32 = 42.0;
const SHAFT_NUMBERS: f32 = 22.0;
const HANDLE: f32 = 6.5;
/// Cells scrolled per second for each point dragged past the edge.
const AUTOSCROLL: f32 = 1.5;
pub const MIN_CELL: f32 = 2.0;
pub const MAX_CELL: f32 = 40.0;

const INK: Color32 = Color32::from_rgb(38, 38, 42);
const PAPER: Color32 = Color32::from_rgb(253, 252, 249);
const LINE: Color32 = Color32::from_rgb(214, 210, 202);
const LINE_HEAVY: Color32 = Color32::from_rgb(160, 154, 144);

pub fn color32(c: Rgb) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}

/// Selected ends, picks, or both, which makes a block of cloth.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Selection {
    pub warp: Option<Range<usize>>,
    pub weft: Option<Range<usize>>,
}

impl Selection {
    pub fn along(axis: Axis, range: Range<usize>) -> Self {
        let mut s = Self::default();
        *s.get_mut(axis) = Some(range);
        s
    }

    pub fn get(&self, axis: Axis) -> &Option<Range<usize>> {
        match axis {
            Axis::Warp => &self.warp,
            Axis::Weft => &self.weft,
        }
    }

    pub fn get_mut(&mut self, axis: Axis) -> &mut Option<Range<usize>> {
        match axis {
            Axis::Warp => &mut self.warp,
            Axis::Weft => &mut self.weft,
        }
    }

    /// The selected axis, unless both or neither are selected.
    pub fn single(&self) -> Option<(Axis, Range<usize>)> {
        match (&self.warp, &self.weft) {
            (Some(r), None) => Some((Axis::Warp, r.clone())),
            (None, Some(r)) => Some((Axis::Weft, r.clone())),
            _ => None,
        }
    }
}

/// What the user is working with, as opposed to the draft itself.
pub struct Editor {
    pub color: usize,
    pub selection: Selection,
    /// Whether repeating a block carries its colors along.
    pub repeat_colors: bool,
    pub view: View,
    pub back: bool,
    pub grid: bool,
    pub cell: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Region {
    Threading,
    Tieup,
    Treadling,
    WarpColors,
    WeftColors,
    Drawdown,
    WarpRuler,
    WeftRuler,
}

impl Region {
    fn axis(self) -> Option<Axis> {
        match self {
            Region::Threading | Region::WarpColors | Region::WarpRuler => Some(Axis::Warp),
            Region::Treadling | Region::WeftColors | Region::WeftRuler => Some(Axis::Weft),
            _ => None,
        }
    }
}

enum Action {
    Paint,
    Select,
    /// Pulling a handle to repeat `source` along an axis.
    Repeat {
        axis: Axis,
        source: Range<usize>,
        /// The draft before the drag, so shrinking it restores what was there.
        base: Box<Draft>,
        /// Whether the whole axis was in view, so there is room to grow it.
        grow: bool,
    },
}

struct Drag {
    region: Region,
    button: PointerButton,
    action: Action,
    /// Whether this stroke marks or erases.
    mark: bool,
    multi: bool,
    start: (usize, usize),
    last: (usize, usize),
    /// Progress to show while dragging.
    note: String,
}

/// Where everything is. Cells are `(end or treadle, pick or shaft)`.
struct Layout {
    threading: Rect,
    tieup: Rect,
    treadling: Rect,
    warp_colors: Rect,
    weft_colors: Rect,
    warp_ruler: Rect,
    weft_ruler: Rect,
    drawdown: Rect,
    cell: f32,
    /// Size of a cell across the threading and treadling strips.
    strip_x: f32,
    strip_y: f32,
    ends: Range<usize>,
    picks: Range<usize>,
    shafts: usize,
    slots: usize,
    scroll_max: (usize, usize),
}

impl Layout {
    fn new(d: &Draft, area: Rect, cell: f32, scroll: Vec2) -> Self {
        let slots = d.slots(Axis::Weft);
        let strip = |n: usize, space: f32| cell.max(12.0).min(space * 0.45 / n as f32).max(1.0);
        let strip_x = strip(slots, area.width());
        let strip_y = strip(d.shafts, area.height());
        let right =
            area.right() - SCROLLBAR - GAP - RULER_SIDE - BAR - GAP - slots as f32 * strip_x;
        let top = area.top() + RULER_TOP + BAR + GAP + d.shafts as f32 * strip_y + GAP;
        let drawdown = Rect::from_min_max(
            Pos2::new(area.left() + SHAFT_NUMBERS, top),
            Pos2::new(
                (right - GAP).max(area.left() + SHAFT_NUMBERS + 1.0),
                (area.bottom() - SCROLLBAR - GAP).max(top + 1.0),
            ),
        );
        let threading = Rect::from_min_max(
            Pos2::new(drawdown.left(), area.top() + RULER_TOP + BAR + GAP),
            Pos2::new(drawdown.right(), top - GAP),
        );
        let treadling = Rect::from_min_max(
            Pos2::new(right, top),
            Pos2::new(right + slots as f32 * strip_x, drawdown.bottom()),
        );
        let fit = |len: usize, space: f32| ((space / cell).floor() as usize).clamp(1, len.max(1));
        let scroll_max = (
            d.warp.len() - fit(d.warp.len(), drawdown.width()),
            d.weft.len() - fit(d.weft.len(), drawdown.height()),
        );
        let first = (
            (scroll.x.max(0.0) as usize).min(scroll_max.0),
            (scroll.y.max(0.0) as usize).min(scroll_max.1),
        );
        let shown = |first: usize, len: usize, space: f32| {
            first..(first + (space / cell).ceil() as usize).min(len)
        };
        Self {
            threading,
            tieup: Rect::from_min_max(
                Pos2::new(treadling.left(), threading.top()),
                Pos2::new(treadling.right(), threading.bottom()),
            ),
            treadling,
            warp_colors: Rect::from_min_max(
                Pos2::new(drawdown.left(), area.top() + RULER_TOP),
                Pos2::new(drawdown.right(), area.top() + RULER_TOP + BAR),
            ),
            warp_ruler: Rect::from_min_max(
                Pos2::new(drawdown.left(), area.top()),
                Pos2::new(drawdown.right(), area.top() + RULER_TOP),
            ),
            weft_ruler: Rect::from_min_max(
                Pos2::new(treadling.right() + GAP + BAR, top),
                Pos2::new(
                    treadling.right() + GAP + BAR + RULER_SIDE,
                    drawdown.bottom(),
                ),
            ),
            weft_colors: Rect::from_min_max(
                Pos2::new(treadling.right() + GAP, top),
                Pos2::new(treadling.right() + GAP + BAR, drawdown.bottom()),
            ),
            drawdown,
            cell,
            strip_x,
            strip_y,
            ends: shown(first.0, d.warp.len(), drawdown.width()),
            picks: shown(first.1, d.weft.len(), drawdown.height()),
            shafts: d.shafts,
            slots,
            scroll_max,
        }
    }

    fn rect(&self, r: Region) -> Rect {
        match r {
            Region::Threading => self.threading,
            Region::Tieup => self.tieup,
            Region::Treadling => self.treadling,
            Region::WarpColors => self.warp_colors,
            Region::WeftColors => self.weft_colors,
            Region::Drawdown => self.drawdown,
            Region::WarpRuler => self.warp_ruler,
            Region::WeftRuler => self.weft_ruler,
        }
    }

    /// Screen rectangle of a cell.
    fn cell_rect(&self, r: Region, (x, y): (usize, usize)) -> Rect {
        let end_x =
            || self.drawdown.right() - (x as f32 - self.ends.start as f32 + 1.0) * self.cell;
        let pick_y = || self.drawdown.top() + (y as f32 - self.picks.start as f32) * self.cell;
        let shaft_y = || self.threading.bottom() - (y + 1) as f32 * self.strip_y;
        let slot_x = || self.treadling.left() + x as f32 * self.strip_x;
        let (c, sx, sy) = (self.cell, self.strip_x, self.strip_y);
        let (left, top, w, h) = match r {
            Region::Threading => (end_x(), shaft_y(), c, sy),
            Region::Tieup => (slot_x(), shaft_y(), sx, sy),
            Region::Treadling => (slot_x(), pick_y(), sx, c),
            Region::WarpColors => (end_x(), self.warp_colors.top(), c, BAR),
            Region::WeftColors => (self.weft_colors.left(), pick_y(), BAR, c),
            Region::Drawdown => (end_x(), pick_y(), c, c),
            Region::WarpRuler => (end_x(), self.warp_ruler.top(), c, RULER_TOP),
            Region::WeftRuler => (self.weft_ruler.left(), pick_y(), RULER_SIDE, c),
        };
        Rect::from_min_size(Pos2::new(left, top), Vec2::new(w, h))
    }

    /// Cell at a position, clamped to what is visible in the region.
    fn cell_at(&self, r: Region, p: Pos2) -> (usize, usize) {
        let within = |v: f32, range: Range<usize>| {
            (range.start as f32 + v.floor()).clamp(range.start as f32, range.end as f32 - 1.0)
                as usize
        };
        let end = within((self.drawdown.right() - p.x) / self.cell, self.ends.clone());
        let pick = within((p.y - self.drawdown.top()) / self.cell, self.picks.clone());
        let shaft = within(
            (self.threading.bottom() - p.y) / self.strip_y,
            0..self.shafts,
        );
        let slot = within((p.x - self.treadling.left()) / self.strip_x, 0..self.slots);
        match r {
            Region::Threading => (end, shaft),
            Region::Tieup => (slot, shaft),
            Region::Treadling => (slot, pick),
            Region::WarpColors | Region::WarpRuler => (end, 0),
            Region::WeftColors | Region::WeftRuler => (0, pick),
            Region::Drawdown => (end, pick),
        }
    }

    /// The part of the drawdown pane that has cloth in it.
    fn cloth(&self) -> Rect {
        self.cell_rect(Region::Drawdown, (self.ends.end - 1, self.picks.start))
            .union(self.cell_rect(Region::Drawdown, (self.ends.start, self.picks.end - 1)))
            .intersect(self.drawdown)
    }

    /// How the selection looks on the cloth: a block, or a band across it.
    fn selected(&self, s: &Selection) -> Option<Rect> {
        if s.warp.is_none() && s.weft.is_none() {
            return None;
        }
        let mut r = self.cloth();
        if let Some(w) = &s.warp {
            r.min.x = self.cell_rect(Region::Drawdown, (w.end - 1, 0)).left();
            r.max.x = self.cell_rect(Region::Drawdown, (w.start, 0)).right();
        }
        if let Some(w) = &s.weft {
            r.min.y = self.cell_rect(Region::Drawdown, (0, w.start)).top();
            r.max.y = self.cell_rect(Region::Drawdown, (0, w.end - 1)).bottom();
        }
        Some(r)
    }

    /// Edges of the selection that can be pulled to repeat it.
    fn handles(&self, d: &Draft, s: &Selection) -> Vec<(Axis, Pos2)> {
        let Some(r) = self.selected(s) else {
            return Vec::new();
        };
        let seen = r.intersect(self.drawdown);
        if !seen.is_positive() {
            return Vec::new();
        }
        let mid = seen.center();
        let mut out = Vec::new();
        if let Some(w) = &s.warp {
            if w.end < d.warp.len() || self.scroll_max.0 == 0 {
                out.push((Axis::Warp, Pos2::new(r.left(), mid.y)));
            }
            if w.start > 0 {
                out.push((Axis::Warp, Pos2::new(r.right(), mid.y)));
            }
        }
        if let Some(w) = &s.weft {
            if w.end < d.weft.len() || self.scroll_max.1 == 0 {
                out.push((Axis::Weft, Pos2::new(mid.x, r.bottom())));
            }
            if w.start > 0 {
                out.push((Axis::Weft, Pos2::new(mid.x, r.top())));
            }
        }
        out.retain(|(_, p)| self.drawdown.expand(1.0).contains(*p));
        out
    }

    fn handle_at(&self, d: &Draft, s: &Selection, p: Pos2) -> Option<Axis> {
        self.handles(d, s)
            .into_iter()
            .map(|(axis, at)| (axis, at.distance(p)))
            .filter(|(_, distance)| *distance <= HANDLE + 3.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(axis, _)| axis)
    }

    /// Like `cell_at` on the drawdown, but allows empty space beyond the last
    /// thread, as far as the pane goes.
    fn beyond(&self, p: Pos2) -> (usize, usize) {
        let fit = |v: f32, space: f32| {
            let last = (space / self.cell).floor().max(1.0) - 1.0;
            (v / self.cell).floor().clamp(0.0, last) as usize
        };
        (
            fit(self.drawdown.right() - p.x, self.drawdown.width()),
            fit(p.y - self.drawdown.top(), self.drawdown.height()),
        )
    }

    fn hit(&self, d: &Draft, p: Pos2) -> Option<(Region, (usize, usize))> {
        [
            Region::Threading,
            Region::Tieup,
            Region::Treadling,
            Region::WarpColors,
            Region::WeftColors,
            Region::Drawdown,
            Region::WarpRuler,
            Region::WeftRuler,
        ]
        .into_iter()
        .filter(|r| *r != Region::Tieup || d.mode == Mode::Treadled)
        .filter(|r| self.rect(*r).contains(p))
        .map(|r| (r, self.cell_at(r, p)))
        // Clamping must not turn empty space into the nearest cell.
        .find(|(r, c)| self.cell_rect(*r, *c).contains(p))
    }
}

type OverviewKey = (u64, View, bool, [usize; 2]);
type TextureKey = (u64, View, bool, Range<usize>, Range<usize>, usize);

#[derive(Default)]
pub struct Canvas {
    scroll: Vec2,
    drag: Option<Drag>,
    texture: Option<(TextureKey, egui::TextureHandle)>,
    /// Space the drawdown had last frame, for "fit".
    space: Vec2,
    /// Empty space left at the right so a small draft sits in the middle.
    margin: f32,
    /// Drawdown and cell size last frame, to hold a point still when zooming.
    before: Option<(Rect, f32)>,
    visible: Option<(Range<usize>, Range<usize>)>,
    overview: Option<(OverviewKey, egui::TextureHandle)>,
    /// Description of what is under the pointer.
    pub status: String,
}

impl Canvas {
    pub fn home(&mut self) {
        self.scroll = Vec2::ZERO;
        self.drag = None;
        self.before = None;
    }

    #[cfg(test)]
    pub fn scroll_to_test(&mut self, end: f32, pick: f32) {
        self.scroll = Vec2::new(end, pick);
    }

    pub fn scroll(&self) -> Vec2 {
        self.scroll
    }

    /// How much of the draft was on screen when last drawn, from 0 to 1.
    pub fn shown_part(&self, d: &Draft) -> f32 {
        self.visible.as_ref().map_or(1.0, |(e, p)| {
            (e.len() * p.len()) as f32 / (d.warp.len() * d.weft.len()).max(1) as f32
        })
    }

    #[cfg(test)]
    pub fn visible_test(&self) -> (Range<usize>, Range<usize>) {
        self.visible.clone().expect("shown")
    }

    /// Fills the view with part of the draft.
    pub fn zoom_to(&mut self, ed: &mut Editor, ends: Range<usize>, picks: Range<usize>) {
        ed.cell = (self.space.x / ends.len().max(1) as f32)
            .min(self.space.y / picks.len().max(1) as f32)
            .floor()
            .clamp(MIN_CELL, MAX_CELL);
        self.home();
        self.scroll = Vec2::new(ends.start as f32, picks.start as f32);
    }

    /// A map of the whole cloth with the visible part outlined. Click or drag
    /// on it to go somewhere.
    pub fn show_overview(&mut self, ui: &mut egui::Ui, doc: &Document, ed: &Editor) {
        let d = doc.draft();
        let (ends, picks) = (d.warp.len() as f32, d.weft.len() as f32);
        let room = Vec2::new(ui.available_width(), 130.0);
        let scale = (room.x / ends).min(room.y / picks);
        // Very long drafts would otherwise be a sliver.
        let size = Vec2::new((ends * scale).max(24.0), (picks * scale).max(24.0)).round();
        let (outer, _) = ui.allocate_exact_size(Vec2::new(room.x, size.y), Sense::hover());
        let rect = Rect::from_center_size(outer.center(), size);
        let r = ui
            .interact(
                rect,
                ui.scope_id().with("overview"),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(egui::CursorIcon::Crosshair);
        let px = [size.x as usize, size.y as usize];
        let key = (doc.revision(), ed.view, ed.back, px);
        if self.overview.as_ref().is_none_or(|(k, _)| *k != key) {
            let img = render::thumbnail(d, ed.view, ed.back, px[0], px[1]);
            let img = egui::ColorImage::from_rgb(px, &img.rgb);
            let texture = ui
                .ctx()
                .load_texture("overview", img, egui::TextureOptions::LINEAR);
            self.overview = Some((key, texture));
        }
        if let Some((_, t)) = &self.overview {
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            ui.painter().image(t.id(), rect, uv, Color32::WHITE);
        }
        let outline = Stroke::new(1.0, LINE_HEAVY);
        ui.painter()
            .rect_stroke(rect, 0.0, outline, egui::StrokeKind::Outside);
        let place = |e: &Range<usize>, p: &Range<usize>| {
            Rect::from_min_max(
                Pos2::new(
                    rect.right() - e.end as f32 / ends * rect.width(),
                    rect.top() + p.start as f32 / picks * rect.height(),
                ),
                Pos2::new(
                    rect.right() - e.start as f32 / ends * rect.width(),
                    rect.top() + p.end as f32 / picks * rect.height(),
                ),
            )
        };
        let s = &ed.selection;
        if s.warp.is_some() || s.weft.is_some() {
            let warp = s.warp.clone().unwrap_or(0..d.warp.len());
            let weft = s.weft.clone().unwrap_or(0..d.weft.len());
            ui.painter()
                .rect_filled(place(&warp, &weft), 0.0, ACCENT.gamma_multiply(0.4));
        }
        let Some((e, p)) = &self.visible else { return };
        let view = place(e, p);
        for (width, color) in [(4.0, Color32::WHITE), (2.0, Color32::from_rgb(200, 50, 40))] {
            ui.painter().rect_stroke(
                view,
                0.0,
                Stroke::new(width, color),
                egui::StrokeKind::Middle,
            );
        }
        if let Some(at) = r.interact_pointer_pos() {
            let end = (rect.right() - at.x) / rect.width() * ends;
            let pick = (at.y - rect.top()) / rect.height() * picks;
            self.scroll =
                Vec2::new(end - e.len() as f32 / 2.0, pick - p.len() as f32 / 2.0).max(Vec2::ZERO);
        }
    }

    pub fn fit_cell(&self, d: &Draft) -> f32 {
        (self.space.x / d.warp.len() as f32)
            .min(self.space.y / d.weft.len() as f32)
            .floor()
            .clamp(MIN_CELL, MAX_CELL)
    }

    pub fn show(&mut self, ui: &mut egui::Ui, doc: &mut Document, ed: &mut Editor) {
        let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        self.status.clear();
        crate::tour::spot(ui.ctx(), "draft", area);
        if area.width() < 120.0 || area.height() < 120.0 {
            return;
        }
        if response.hovered() {
            let (wheel, zoom) = ui.input(|i| (i.smooth_scroll_delta(), i.zoom_delta()));
            self.scroll += Vec2::new(wheel.x, -wheel.y) / ed.cell.round();
            ed.cell = (ed.cell * zoom).clamp(MIN_CELL, MAX_CELL);
        }
        let cell = ed.cell.round();
        if let Some((dd, old)) = self.before
            && old != cell
        {
            // Hold still what is under the pointer, or the middle of the view.
            let p = response
                .hover_pos()
                .filter(|p| dd.contains(*p))
                .unwrap_or(dd.center());
            let from = Vec2::new(dd.right() - p.x, p.y - dd.top());
            self.scroll += from / old - from / cell;
        }
        let full = area;
        if self.drag.is_none() {
            let l = Layout::new(doc.draft(), full, cell, self.scroll);
            let slack = l.drawdown.width() - doc.draft().warp.len() as f32 * cell;
            self.margin = (slack / 2.0).max(0.0).floor();
        }
        let area = full.with_max_x(full.right() - self.margin);
        let mut layout = Layout::new(doc.draft(), area, cell, self.scroll);
        self.scrollbars(ui, &layout);
        self.scroll = self.scroll.clamp(
            Vec2::ZERO,
            Vec2::new(layout.scroll_max.0 as f32, layout.scroll_max.1 as f32),
        );
        layout = Layout::new(doc.draft(), area, cell, self.scroll);
        self.space = Vec2::new(
            layout.drawdown.width() + self.margin,
            layout.drawdown.height(),
        );
        self.before = Some((layout.drawdown, cell));
        self.visible = Some((layout.ends.clone(), layout.picks.clone()));

        for (name, region) in [
            ("threading", Region::Threading),
            ("tieup", Region::Tieup),
            ("treadling", Region::Treadling),
            ("drawdown", Region::Drawdown),
            ("warp-colors", Region::WarpColors),
            ("warp-ruler", Region::WarpRuler),
            ("weft-ruler", Region::WeftRuler),
            ("weft-colors", Region::WeftColors),
        ] {
            // Only as far as there are threads, not the empty space beside
            // a draft smaller than the window.
            let cloth = layout.cloth();
            let r = layout.rect(region);
            let r = match region.axis() {
                Some(Axis::Warp) => Rect::from_x_y_ranges(cloth.x_range(), r.y_range()),
                Some(Axis::Weft) => Rect::from_x_y_ranges(r.x_range(), cloth.y_range()),
                None if region == Region::Drawdown => cloth,
                None => r,
            };
            crate::tour::spot(ui.ctx(), name, r);
        }
        self.pointer(ui, &response, &layout, doc, ed);
        let hover = response
            .hover_pos()
            .and_then(|p| layout.hit(doc.draft(), p));
        self.paint(ui, &layout, doc, ed, hover);
        if let Some((region, cell)) = hover {
            self.status = describe(doc.draft(), region, cell);
        }
        let handle = response
            .hover_pos()
            .and_then(|p| layout.handle_at(doc.draft(), &ed.selection, p));
        let pulling = match &self.drag {
            Some(Drag {
                action: Action::Repeat { axis, .. },
                ..
            }) => Some(*axis),
            Some(_) => None,
            None => handle,
        };
        if let Some(axis) = pulling {
            ui.ctx().set_cursor_icon(match axis {
                Axis::Warp => egui::CursorIcon::ResizeHorizontal,
                Axis::Weft => egui::CursorIcon::ResizeVertical,
            });
            self.status = match (&self.drag, axis) {
                (Some(drag), _) if !drag.note.is_empty() => drag.note.clone(),
                (_, Axis::Warp) => "Drag to repeat across, or double-click to fill".into(),
                (_, Axis::Weft) => "Drag to repeat down, or double-click to fill".into(),
            };
        }
    }

    fn pointer(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        layout: &Layout,
        doc: &mut Document,
        ed: &mut Editor,
    ) {
        if let Some(drag) = &mut self.drag {
            if let Some(p) = response.interact_pointer_pos() {
                let mut to = layout.cell_at(drag.region, p);
                if let Action::Repeat {
                    grow: true, axis, ..
                } = drag.action
                {
                    match axis {
                        Axis::Warp => to.0 = layout.beyond(p).0,
                        Axis::Weft => to.1 = layout.beyond(p).1,
                    }
                }
                if !matches!(drag.action, Action::Paint) {
                    // Keep going when the pointer leaves the cloth.
                    let dd = layout.drawdown;
                    let step = AUTOSCROLL * ui.input(|i| i.stable_dt).min(0.1);
                    let (x, y) = match (&drag.action, drag.region.axis()) {
                        (Action::Repeat { axis, .. }, _) => {
                            (*axis == Axis::Warp, *axis == Axis::Weft)
                        }
                        (_, Some(axis)) => (axis == Axis::Warp, axis == Axis::Weft),
                        _ => (true, true),
                    }; // Faster the farther out, so long drafts do not take long.
                    let past = |low: f32, high: f32| high.max(0.0) - low.max(0.0);
                    let by = Vec2::new(
                        if x {
                            past(p.x - dd.right(), dd.left() - p.x)
                        } else {
                            0.0
                        },
                        if y {
                            past(dd.top() - p.y, p.y - dd.bottom())
                        } else {
                            0.0
                        },
                    );

                    if by != Vec2::ZERO {
                        self.scroll += by * step;
                        ui.ctx().request_repaint();
                    }
                }
                let free = ui.input(|i| i.modifiers.shift);
                let snap_changed =
                    matches!(drag.action, Action::Repeat { .. }) && free != drag.multi;
                if snap_changed {
                    drag.multi = free;
                }
                if to != drag.last || snap_changed && drag.start != drag.last {
                    advance(drag, to, doc, ed);
                }
            }
            if !ui.input(|i| i.pointer.button_down(drag.button)) {
                let clicked_cloth = drag.region == Region::Drawdown
                    && matches!(drag.action, Action::Select)
                    && drag.start == drag.last;
                if response.double_clicked()
                    && drag.start == drag.last
                    && let Action::Repeat { axis, source, .. } = &drag.action
                {
                    let at = match axis {
                        Axis::Warp => drag.start.0,
                        Axis::Weft => drag.start.1,
                    };
                    let len = doc.draft().threads(*axis).len();
                    let target = if at * 2 + 1 >= source.start + source.end {
                        source.start..len
                    } else {
                        0..source.end
                    };
                    let _ = doc.edit(|d| {
                        ops::repeat_into(d, *axis, source.clone(), target, ed.repeat_colors);
                        Ok::<_, ()>(())
                    });
                }
                if clicked_cloth {
                    ed.selection = Selection::default();
                }
                self.drag = None;
                doc.end_stroke();
            }
            return;
        }
        let button = [PointerButton::Primary, PointerButton::Secondary]
            .into_iter()
            .find(|b| {
                response.clicked_by(*b)
                    || response.is_pointer_button_down_on()
                        && ui.input(|i| i.pointer.button_pressed(*b))
            });
        // The press origin, since a fast drag may already have moved on.
        let origin = ui
            .input(|i| i.pointer.press_origin())
            .or(response.interact_pointer_pos());
        let (Some(button), Some(p)) = (button, origin) else {
            return;
        };
        ui.memory_mut(|m| m.stop_text_input());
        if let Some(axis) = layout.handle_at(doc.draft(), &ed.selection, p)
            && let Some(source) = ed.selection.get(axis).clone()
        {
            let room = match axis {
                Axis::Warp => layout.scroll_max.0,
                Axis::Weft => layout.scroll_max.1,
            };
            let start = layout.cell_at(Region::Drawdown, p);
            doc.begin_stroke();
            self.drag = Some(Drag {
                region: Region::Drawdown,
                button,
                action: Action::Repeat {
                    axis,
                    source,
                    base: Box::new(doc.draft().clone()),
                    grow: room == 0,
                },
                mark: false,
                multi: false,
                start,
                last: start,
                note: String::new(),
            });
            return;
        }
        let Some((region, cell)) = layout.hit(doc.draft(), p) else {
            ed.selection = Selection::default();
            return;
        };
        let ruler = matches!(region, Region::WarpRuler | Region::WeftRuler);
        let selecting = ruler
            || region == Region::Drawdown
            || region.axis().is_some() && button == PointerButton::Secondary;
        let shift = ui.input(|i| i.modifiers.shift);
        let mut start = cell;
        if selecting && shift {
            // Extend from whichever edge of the selection is farther away.
            let far = |r: &Option<Range<usize>>, at: usize| match r {
                Some(r) if at >= r.start => r.start,
                Some(r) => r.end - 1,
                None => at,
            };
            start = (
                far(&ed.selection.warp, cell.0),
                far(&ed.selection.weft, cell.1),
            );
        }

        let d = doc.draft();
        let (x, y) = cell;
        let mark = match region {
            Region::Threading => d.warp[x].set >> y & 1 == 0,
            Region::Treadling => d.weft[y].set >> x & 1 == 0,
            Region::Tieup => d.tieup[x] >> y & 1 == 0,
            _ => true,
        };
        let multi = shift || region == Region::Treadling && d.mode == Mode::Liftplan;
        let mut drag = Drag {
            region,
            button,
            action: if selecting {
                Action::Select
            } else {
                Action::Paint
            },
            mark,
            multi,
            start,
            last: cell,
            note: String::new(),
        };
        doc.begin_stroke();
        advance(&mut drag, cell, doc, ed);
        if ui.input(|i| i.pointer.button_down(button)) {
            self.drag = Some(drag);
        } else {
            if region == Region::Drawdown && drag.start == drag.last {
                ed.selection = Selection::default();
            }
            doc.end_stroke();
        }
    }

    fn scrollbars(&mut self, ui: &mut egui::Ui, l: &Layout) {
        let dd = l.drawdown;
        let h = Rect::from_min_size(
            Pos2::new(dd.left(), dd.bottom() + GAP),
            Vec2::new(dd.width(), SCROLLBAR),
        );
        let v = Rect::from_min_size(
            Pos2::new(l.weft_ruler.right() + GAP, dd.top()),
            Vec2::new(SCROLLBAR, dd.height()),
        );
        for (rect, max, shown, vertical) in [
            (h, l.scroll_max.0, l.ends.len(), false),
            (v, l.scroll_max.1, l.picks.len(), true),
        ] {
            if max == 0 {
                continue;
            }
            let id = ui.scope_id().with(("scroll", vertical));
            let r = ui.interact(rect, id, Sense::click_and_drag());
            let length = if vertical {
                rect.height()
            } else {
                rect.width()
            };
            let thumb =
                (length * shown as f32 / (shown + max) as f32).clamp(24.0_f32.min(length), length);
            let travel = (length - thumb).max(1.0);
            let value = if vertical {
                &mut self.scroll.y
            } else {
                &mut self.scroll.x
            };
            if let Some(p) = r.interact_pointer_pos() {
                let along = if vertical {
                    p.y - rect.top()
                } else {
                    rect.right() - p.x
                };
                *value = ((along - thumb / 2.0) / travel * max as f32)
                    .clamp(0.0, max as f32)
                    .round();
            }
            let at = (*value / max as f32).clamp(0.0, 1.0) * travel;
            let t = if vertical {
                Rect::from_min_size(rect.min + Vec2::new(0.0, at), Vec2::new(SCROLLBAR, thumb))
            } else {
                Rect::from_min_size(
                    Pos2::new(rect.right() - at - thumb, rect.top()),
                    Vec2::new(thumb, SCROLLBAR),
                )
            };
            ui.painter()
                .rect_filled(rect, 6.0, theme::palette(ui).control);
            let fill = if r.hovered() || r.dragged() {
                ACCENT
            } else {
                LINE_HEAVY
            };
            ui.painter().rect_filled(t, 6.0, fill);
        }
    }

    fn paint(
        &mut self,
        ui: &egui::Ui,
        l: &Layout,
        doc: &Document,
        ed: &Editor,
        hover: Option<(Region, (usize, usize))>,
    ) {
        let d = doc.draft();
        self.paint_drawdown(ui, l, doc, ed);
        let grid = ed.grid && l.cell >= 5.0;
        if grid && ed.view != View::Cloth {
            paint_grid(ui, l, Region::Drawdown, l.ends.clone(), l.picks.clone());
        }

        for (region, xs, ys) in [
            (Region::Threading, l.ends.clone(), 0..l.shafts),
            (Region::Tieup, 0..l.slots, 0..l.shafts),
            (Region::Treadling, 0..l.slots, l.picks.clone()),
        ] {
            if region == Region::Tieup && d.mode == Mode::Liftplan {
                continue;
            }
            let painter = ui.painter().with_clip_rect(l.rect(region));
            let full = l
                .cell_rect(region, (xs.start, ys.start))
                .union(l.cell_rect(region, (xs.end - 1, ys.end - 1)));
            painter.rect_filled(full, 0.0, PAPER);
            if ed.grid {
                paint_grid(ui, l, region, xs.clone(), ys.clone());
            }
            for x in xs.clone() {
                for y in ys.clone() {
                    let set = match region {
                        Region::Threading => d.warp[x].set >> y,
                        Region::Tieup => d.tieup[x] >> y,
                        _ => d.weft[y].set >> x,
                    };
                    if set & 1 == 0 {
                        continue;
                    }
                    let r = l.cell_rect(region, (x, y));
                    let inset = if r.width().min(r.height()) >= 6.0 {
                        1.0
                    } else {
                        0.0
                    };
                    painter.rect_filled(r.shrink(inset), 1.0, INK);
                    if r.width().min(r.height()) >= 15.0 {
                        let n = if region == Region::Treadling { x } else { y } + 1;
                        let font = FontId::proportional(r.height().min(r.width()) * 0.62);
                        painter.text(r.center(), Align2::CENTER_CENTER, n, font, PAPER);
                    }
                }
            }
        }

        for (region, range) in [
            (Region::WarpColors, l.ends.clone()),
            (Region::WeftColors, l.picks.clone()),
        ] {
            let painter = ui.painter().with_clip_rect(l.rect(region));
            for i in range {
                let (cell, thread) = match region {
                    Region::WarpColors => ((i, 0), d.warp[i]),
                    _ => ((0, i), d.weft[i]),
                };
                let r = l.cell_rect(region, cell);
                painter.rect_filled(r, 0.0, color32(d.color(thread.color)));
                if l.cell >= 5.0 {
                    painter.rect_stroke(
                        r,
                        0.0,
                        Stroke::new(0.5, LINE_HEAVY),
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }

        paint_numbers(ui, l, d, &ed.selection);

        if let Some(block) = l.selected(&ed.selection) {
            let outline = |region: Region, r: Rect| {
                let painter = ui.painter().with_clip_rect(l.rect(region).expand(1.0));
                painter.rect_filled(r, 0.0, ACCENT.gamma_multiply(0.18));
                painter.rect_stroke(r, 0.0, Stroke::new(2.0, ACCENT), egui::StrokeKind::Inside);
            };
            outline(Region::Drawdown, block);
            if ed.selection.warp.is_some() {
                for r in [Region::WarpColors, Region::Threading] {
                    outline(
                        r,
                        Rect::from_x_y_ranges(block.x_range(), l.rect(r).y_range()),
                    );
                }
            }
            if ed.selection.weft.is_some() {
                for r in [Region::WeftColors, Region::Treadling] {
                    outline(
                        r,
                        Rect::from_x_y_ranges(l.rect(r).x_range(), block.y_range()),
                    );
                }
            }
            for (_, at) in l.handles(d, &ed.selection) {
                ui.painter()
                    .circle(at, HANDLE, Color32::WHITE, Stroke::new(2.5, ACCENT));
            }
        }

        if let Some(drag) = &self.drag
            && !drag.note.is_empty()
            && let Some(at) = ui.ctx().pointer_latest_pos()
        {
            // Beside the pointer, where the eyes already are.
            let p = theme::palette(ui);
            let font = FontId::proportional(15.0);
            let text = ui.painter().layout_no_wrap(drag.note.clone(), font, p.ink);
            let mut r = Rect::from_min_size(at + Vec2::splat(18.0), text.size()).expand(8.0);
            let edge = ui.clip_rect().right() - 4.0;
            r = r.translate(Vec2::new((edge - r.right()).min(0.0), 0.0));
            let line = Stroke::new(1.0, p.line);
            let top = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                egui::Id::unique("drag note"),
            ));
            top.rect(r, 8.0, p.panel, line, egui::StrokeKind::Inside);
            top.galley(r.min + Vec2::splat(8.0), text, p.ink);
        }
        if let Some((Region::Drawdown, (x, y))) = hover {
            // Trace the crossing back to its threading and treadling.
            let tint = ACCENT.gamma_multiply(0.14);
            let cell = l.cell_rect(Region::Drawdown, (x, y));
            for r in [l.threading, l.warp_colors, l.warp_ruler] {
                let band = Rect::from_x_y_ranges(cell.x_range(), r.y_range());
                ui.painter().with_clip_rect(r).rect_filled(band, 0.0, tint);
            }
            for r in [l.treadling, l.weft_colors, l.weft_ruler] {
                let band = Rect::from_x_y_ranges(r.x_range(), cell.y_range());
                ui.painter().with_clip_rect(r).rect_filled(band, 0.0, tint);
            }
        }
        if let Some((region, cell)) = hover {
            let r = l.cell_rect(region, cell);
            ui.painter().with_clip_rect(l.rect(region)).rect_stroke(
                r,
                0.0,
                Stroke::new(1.5, ACCENT),
                egui::StrokeKind::Inside,
            );
        }
    }

    fn paint_drawdown(&mut self, ui: &egui::Ui, l: &Layout, doc: &Document, ed: &Editor) {
        let px = (l.cell * ui.ctx().pixels_per_point()).round().max(1.0) as usize;
        let key = (
            doc.revision(),
            ed.view,
            ed.back,
            l.ends.clone(),
            l.picks.clone(),
            px,
        );
        if self.texture.as_ref().is_none_or(|(k, _)| *k != key) {
            let img = render::drawdown(
                doc.draft(),
                ed.view,
                ed.back,
                key.3.clone(),
                key.4.clone(),
                px,
            );
            let img = egui::ColorImage::from_rgb([img.width, img.height], &img.rgb);
            let options = egui::TextureOptions::NEAREST;
            match &mut self.texture {
                Some((k, t)) => {
                    t.set(img, options);
                    *k = key;
                }
                None => self.texture = Some((key, ui.ctx().load_texture("drawdown", img, options))),
            }
        }
        let Some((_, texture)) = &self.texture else {
            return;
        };
        let rect = l
            .cell_rect(Region::Drawdown, (l.ends.end - 1, l.picks.start))
            .union(l.cell_rect(Region::Drawdown, (l.ends.start, l.picks.end - 1)));
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        ui.painter()
            .with_clip_rect(l.drawdown)
            .image(texture.id(), rect, uv, Color32::WHITE);
    }
}

fn paint_grid(ui: &egui::Ui, l: &Layout, region: Region, xs: Range<usize>, ys: Range<usize>) {
    let painter = ui.painter().with_clip_rect(l.rect(region).expand(1.0));
    let full = l
        .cell_rect(region, (xs.start, ys.start))
        .union(l.cell_rect(region, (xs.end - 1, ys.end - 1)));
    let one = l.cell_rect(region, (xs.start, ys.start));
    let line = |i: usize| {
        let heavy = i.is_multiple_of(4);
        Stroke::new(
            if heavy { 1.0 } else { 0.5 },
            match (heavy, region) {
                // Over cloth colors, shade rather than cover.
                (true, Region::Drawdown) => Color32::from_black_alpha(90),
                (false, Region::Drawdown) => Color32::from_black_alpha(36),
                (true, _) => LINE_HEAVY,
                (false, _) => LINE,
            },
        )
    };
    if one.width() >= 4.0 {
        for x in xs.clone() {
            let r = l.cell_rect(region, (x, ys.start));
            // Lines lead each cell, so they count from thread one.
            let from_right = matches!(region, Region::Threading | Region::Drawdown);
            let at = if from_right { r.right() } else { r.left() };
            painter.vline(at, full.y_range(), line(x));
        }
    }
    if one.height() >= 4.0 {
        for y in ys {
            let r = l.cell_rect(region, (xs.start, y));
            let upward = matches!(region, Region::Threading | Region::Tieup);
            let at = if upward { r.bottom() } else { r.top() };
            painter.hline(full.x_range(), at, line(y));
        }
    }
    painter.rect_stroke(
        full,
        0.0,
        Stroke::new(1.0, LINE_HEAVY),
        egui::StrokeKind::Inside,
    );
}

/// Smallest round interval at which labels `need` wide fit on cells `size` wide.
fn label_step(size: f32, need: f32) -> usize {
    [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000]
        .into_iter()
        .find(|n| *n as f32 * size >= need)
        .unwrap_or(10_000)
}

/// Numbers for ends, picks, shafts and treadles.
fn paint_numbers(ui: &egui::Ui, l: &Layout, d: &Draft, selection: &Selection) {
    let font = FontId::proportional(12.0);
    let digits = |n: usize| n.to_string().len() as f32;
    let side_x = l.cloth().left() - 4.0;
    let labelled = |n: usize, step: usize| n.is_multiple_of(step) || n == 1 && step > 2;

    let step = label_step(l.cell, digits(d.warp.len()) * 7.5 + 6.0);
    let painter = ui.painter().with_clip_rect(l.warp_ruler);
    for i in l.ends.clone() {
        let r = l.cell_rect(Region::WarpRuler, (i, 0));
        let on = selection.warp.as_ref().is_some_and(|s| s.contains(&i));
        if on {
            painter.rect_filled(r, 0.0, ACCENT);
        }
        if labelled(i + 1, step) {
            let ink = if on { PAPER } else { ui.visuals().text_color() };
            if step > 1 {
                painter.vline(
                    r.center().x,
                    r.bottom() - 4.0..=r.bottom(),
                    Stroke::new(1.0, ink),
                );
            }
            let at = r.center() - Vec2::new(0.0, 2.0);
            painter.text(at, Align2::CENTER_CENTER, i + 1, font.clone(), ink);
        }
    }

    let step = label_step(l.cell, 14.0);
    let painter = ui.painter().with_clip_rect(l.weft_ruler);
    for i in l.picks.clone() {
        let r = l.cell_rect(Region::WeftRuler, (0, i));
        let on = selection.weft.as_ref().is_some_and(|s| s.contains(&i));
        if on {
            painter.rect_filled(r, 0.0, ACCENT);
        }
        if labelled(i + 1, step) {
            let ink = if on { PAPER } else { ui.visuals().text_color() };
            if step > 1 {
                painter.hline(
                    r.left()..=r.left() + 4.0,
                    r.center().y,
                    Stroke::new(1.0, ink),
                );
            }
            let at = Pos2::new(r.left() + 6.0, r.center().y);
            painter.text(at, Align2::LEFT_CENTER, i + 1, font.clone(), ink);
        }
    }

    let step = label_step(l.strip_y, 12.0);
    for i in (0..l.shafts).filter(|i| labelled(i + 1, step)) {
        let y = l.cell_rect(Region::Threading, (l.ends.start, i)).center().y;
        ui.painter().text(
            Pos2::new(side_x, y),
            Align2::RIGHT_CENTER,
            i + 1,
            font.clone(),
            ui.visuals().text_color(),
        );
    }

    let step = label_step(l.strip_x, digits(l.slots) * 7.5 + 2.0);
    let y = match d.mode {
        Mode::Treadled => l.tieup.top(),
        Mode::Liftplan => l.treadling.top(),
    };
    for i in (0..l.slots).filter(|i| labelled(i + 1, step)) {
        let x = l
            .cell_rect(Region::Treadling, (i, l.picks.start))
            .center()
            .x;
        ui.painter().text(
            Pos2::new(x, y - 3.0),
            Align2::CENTER_BOTTOM,
            i + 1,
            font.clone(),
            ui.visuals().text_color(),
        );
    }
}

/// Extends a stroke to a cell, filling in any the pointer skipped over.
fn advance(drag: &mut Drag, to: (usize, usize), doc: &mut Document, ed: &mut Editor) {
    match &drag.action {
        Action::Select => {
            let span = |a: usize, b: usize| Some(a.min(b)..a.max(b) + 1);
            let axis = drag.region.axis();
            ed.selection = Selection {
                warp: span(drag.start.0, to.0).filter(|_| axis != Some(Axis::Weft)),
                weft: span(drag.start.1, to.1).filter(|_| axis != Some(Axis::Warp)),
            };
            drag.last = to;
            return;
        }
        Action::Repeat {
            axis,
            source,
            base,
            grow,
        } => {
            let at = if *axis == Axis::Warp { to.0 } else { to.1 };
            let n = source.len();
            let len = base.threads(*axis).len();
            let forward = at >= source.end;
            let mut extra = if forward {
                at + 1 - source.end
            } else {
                source.start.saturating_sub(at)
            };
            // Snap to whole repeats, except at the edge of the cloth.
            let edge = !*grow && (at == 0 || at + 1 == len);
            if !drag.multi && !edge {
                extra = (extra + n / 2) / n * n;
            }
            let target = if forward {
                let end = source.end + extra;
                source.start..if *grow { end } else { end.min(len) }
            } else {
                source.start.saturating_sub(extra)..source.end
            };
            let extra = target.len() - n;
            drag.note = match (extra / n, extra % n) {
                (k, 0) => format!("{k} repeats added (hold Shift for part of one)"),
                (k, part) => format!("{k} repeats and {part} threads added"),
            };
            let colors = ed.repeat_colors;
            let _ = doc.edit(|d| {
                d.clone_from(base);
                ops::repeat_into(d, *axis, source.clone(), target, colors);
                Ok::<_, ()>(())
            });

            drag.last = to;
            return;
        }
        Action::Paint => {}
    }
    let (x0, y0) = (drag.last.0 as f32, drag.last.1 as f32);
    let (dx, dy) = (to.0 as f32 - x0, to.1 as f32 - y0);
    let steps = dx.abs().max(dy.abs()).max(1.0);
    let (region, mark, multi, color) = (drag.region, drag.mark, drag.multi, ed.color);
    let _ = doc.edit(|d| {
        for i in 0..=steps as usize {
            let t = i as f32 / steps;
            let (x, y) = (
                (x0 + dx * t).round() as usize,
                (y0 + dy * t).round() as usize,
            );
            let put = |set: &mut u64, bit: usize, multi: bool| match (mark, multi) {
                (true, true) => *set |= 1 << bit,
                (true, false) => *set = 1 << bit,
                (false, _) => *set &= !(1 << bit),
            };
            match region {
                Region::Threading => put(&mut d.warp[x].set, y, multi),
                Region::Treadling => put(&mut d.weft[y].set, x, multi),
                Region::Tieup => put(&mut d.tieup[x], y, true),
                Region::WarpColors => d.warp[x].color = color,
                Region::WeftColors => d.weft[y].color = color,
                Region::Drawdown | Region::WarpRuler | Region::WeftRuler => {}
            }
        }
        Ok::<_, ()>(())
    });
    drag.last = to;
}

fn describe(d: &Draft, region: Region, (x, y): (usize, usize)) -> String {
    let (a, b) = (x + 1, y + 1);
    match region {
        Region::Threading => format!("End {a}, shaft {b}"),
        Region::Tieup => format!("Treadle {a}, shaft {b}"),
        Region::Treadling if d.mode == Mode::Liftplan => format!("Pick {b}, shaft {a}"),
        Region::Treadling => format!("Pick {b}, treadle {a}"),
        Region::WarpColors => format!("End {a}, color {}", d.warp[x].color + 1),
        Region::WeftColors => format!("Pick {b}, color {}", d.weft[y].color + 1),
        Region::WarpRuler => format!("End {a}: drag to select ends"),
        Region::WeftRuler => format!("Pick {b}: drag to select picks"),
        Region::Drawdown => {
            let top = if d.warp_up(x, y) { "warp" } else { "weft" };
            format!("End {a}, pick {b}: {top} on top")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cell_hits_itself_even_when_scrolled() {
        let d = Draft::new(8, 10, 200, 150);
        let area = Rect::from_min_size(Pos2::new(13.0, 7.0), Vec2::new(900.0, 700.0));
        for scroll in [Vec2::ZERO, Vec2::new(40.0, 25.0), Vec2::splat(9999.0)] {
            let l = Layout::new(&d, area, 14.0, scroll);
            for cell in [(l.ends.start, 3), (l.ends.start + 5, 7)] {
                let p = l.cell_rect(Region::Threading, cell).center();
                assert_eq!(l.hit(&d, p), Some((Region::Threading, cell)));
            }
            let cell = (9, l.picks.start + 2);
            let p = l.cell_rect(Region::Treadling, cell).center();
            assert_eq!(l.hit(&d, p), Some((Region::Treadling, cell)));
            let p = l.cell_rect(Region::Tieup, (9, 7)).center();
            assert_eq!(l.hit(&d, p), Some((Region::Tieup, (9, 7))));
        }
        let l = Layout::new(&d, area, 14.0, Vec2::splat(9999.0));
        assert_eq!(l.ends.end, 200);
        assert_eq!(l.picks.end, 150);
    }

    #[test]
    fn empty_space_hits_nothing() {
        let d = Draft::new(4, 4, 3, 3);
        let area = Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 700.0));
        let l = Layout::new(&d, area, 14.0, Vec2::ZERO);
        assert_eq!(
            l.hit(&d, l.drawdown.left_bottom() + Vec2::new(5.0, -5.0)),
            None
        );
        assert_eq!(l.hit(&d, l.threading.left_top() + Vec2::splat(5.0)), None);
    }
}
