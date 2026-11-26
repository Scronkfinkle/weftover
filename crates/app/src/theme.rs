//! Colors, type and the small set of widgets the interface is built from.

use crate::icons::{self, Icon};
use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Margin, Sense, Stroke, TextStyle, Ui, Vec2,
};
use std::sync::Arc;

pub const ACCENT: Color32 = Color32::from_rgb(64, 92, 168);

pub struct Palette {
    pub background: Color32,
    pub panel: Color32,
    pub control: Color32,
    pub hover: Color32,
    pub line: Color32,
    pub ink: Color32,
    pub weak: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub error: Color32,
}

const LIGHT: Palette = Palette {
    background: Color32::from_rgb(240, 237, 230),
    panel: Color32::from_rgb(252, 251, 248),
    control: Color32::from_rgb(241, 238, 231),
    hover: Color32::from_rgb(231, 227, 218),
    line: Color32::from_rgb(223, 218, 208),
    ink: Color32::from_rgb(40, 39, 37),
    weak: Color32::from_rgb(104, 99, 91),
    accent: ACCENT,
    accent_soft: Color32::from_rgb(223, 229, 245),
    error: Color32::from_rgb(168, 48, 40),
};

const DARK: Palette = Palette {
    background: Color32::from_rgb(27, 28, 31),
    panel: Color32::from_rgb(36, 38, 42),
    control: Color32::from_rgb(50, 53, 59),
    hover: Color32::from_rgb(64, 68, 76),
    line: Color32::from_rgb(58, 61, 68),
    ink: Color32::from_rgb(234, 232, 227),
    weak: Color32::from_rgb(168, 166, 160),
    accent: Color32::from_rgb(150, 174, 242),
    accent_soft: Color32::from_rgb(52, 64, 98),
    error: Color32::from_rgb(240, 138, 126),
};

pub fn palette(ui: &Ui) -> &'static Palette {
    if ui.visuals().dark_mode {
        &DARK
    } else {
        &LIGHT
    }
}

pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [
        (
            "sans",
            &include_bytes!("../assets/SourceSans3-Regular.ttf")[..],
        ),
        (
            "sans-semibold",
            &include_bytes!("../assets/SourceSans3-Semibold.ttf")[..],
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), Arc::new(egui::FontData::from_static(bytes)));
    }
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    let with = |first: &str| [vec![first.to_owned()], fallback.clone()].concat();
    fonts
        .families
        .insert(FontFamily::Proportional, with("sans"));
    fonts.families.insert(semibold(), with("sans-semibold"));
    ctx.set_fonts(fonts);

    for (theme, p) in [(egui::Theme::Light, &LIGHT), (egui::Theme::Dark, &DARK)] {
        ctx.style_mut_of(theme, |s| style(s, p));
    }
}

fn style(s: &mut egui::Style, p: &Palette) {
    s.text_styles = [
        (TextStyle::Small, FontId::proportional(13.0)),
        (TextStyle::Body, FontId::proportional(15.5)),
        (TextStyle::Button, FontId::proportional(15.5)),
        (TextStyle::Heading, FontId::new(17.0, semibold())),
        (TextStyle::Monospace, FontId::monospace(14.0)),
    ]
    .into();
    s.spacing.item_spacing = Vec2::new(8.0, 7.0);
    s.spacing.button_padding = Vec2::new(10.0, 5.0);
    s.spacing.interact_size.y = 30.0;
    s.spacing.menu_margin = Margin::same(8);
    s.spacing.window_margin = Margin::same(18);
    let v = &mut s.visuals;
    v.panel_fill = p.panel;
    v.window_fill = p.panel;
    v.extreme_bg_color = if v.dark_mode {
        p.background
    } else {
        Color32::WHITE
    };
    v.faint_bg_color = p.control;
    v.override_text_color = Some(p.ink);
    v.weak_text_color = Some(p.weak);
    v.hyperlink_color = p.accent;
    v.error_fg_color = p.error;
    v.selection.bg_fill = p.accent_soft;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.window_corner_radius = CornerRadius::same(14);
    v.menu_corner_radius = CornerRadius::same(10);
    v.window_stroke = Stroke::new(1.0, p.line);
    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
    w.noninteractive.bg_fill = p.panel;
    for (state, fill, line) in [
        (&mut w.inactive, p.control, p.line),
        (&mut w.hovered, p.hover, p.weak),
        (&mut w.active, p.accent_soft, p.accent),
        (&mut w.open, p.hover, p.line),
    ] {
        state.weak_bg_fill = fill;
        state.bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0, line);
        state.corner_radius = CornerRadius::same(7);
        state.expansion = 0.0;
        state.fg_stroke = Stroke::new(1.2, p.ink);
    }
    // Checkboxes and sliders are small, so they need more contrast.
    w.inactive.bg_fill = p.line;
    w.noninteractive.corner_radius = CornerRadius::same(7);
}

pub fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.heading(text);
}

pub fn strong(text: impl Into<String>) -> egui::RichText {
    egui::RichText::new(text).family(semibold())
}

/// The one action a screen is for.
pub fn primary(ui: &mut Ui, text: &str) -> egui::Response {
    let p = palette(ui);
    let ink = if ui.visuals().dark_mode {
        p.background
    } else {
        Color32::WHITE
    };
    let button = egui::Button::new(strong(text).color(ink))
        .fill(p.accent)
        .stroke(Stroke::NONE);
    ui.add(button)
}

/// An icon with its name beside it.
pub fn tool_button(
    ui: &mut Ui,
    icon: Icon,
    text: &str,
    hint: &str,
    on: bool,
    enabled: bool,
) -> egui::Response {
    let p = palette(ui);
    let ink = match (enabled, on) {
        (false, _) => p.weak.gamma_multiply(0.5),
        (_, true) => p.accent,
        _ => p.ink,
    };
    let font = FontId::proportional(15.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, ink);
    let size = Vec2::new(galley.size().x + 42.0, 36.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, r) = ui.allocate_exact_size(size, sense);
    let fill = match (on, enabled && r.hovered()) {
        (true, _) => p.accent_soft,
        (_, true) => p.hover,
        _ => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(rect, 7.0, fill);
    if r.has_focus() {
        let line = Stroke::new(1.5, p.accent);
        ui.painter()
            .rect_stroke(rect, 7.0, line, egui::StrokeKind::Inside);
    }
    let at = rect.left_center() + Vec2::new(18.0, 0.0);
    let square = egui::Rect::from_center_size(at, Vec2::splat(17.0));
    icons::paint(ui.painter(), square, icon, Stroke::new(1.6, ink));
    let left = rect.left_center() + Vec2::new(33.0, -galley.size().y / 2.0);
    ui.painter().galley(left, galley, ink);
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, on, text));
    if hint.is_empty() {
        r
    } else {
        r.on_hover_text(hint)
    }
}

/// The way out, always at the top left.
pub fn back_button(ui: &mut Ui, text: &str) -> egui::Response {
    let p = palette(ui);
    egui::Frame::new()
        .fill(p.accent_soft)
        .corner_radius(8)
        .show(ui, |ui| tool_button(ui, Icon::Back, text, "", false, true))
        .inner
}

pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    on: bool,
    enabled: bool,
) -> egui::Response {
    let p = palette(ui);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(32.0), sense);
    let fill = match (on, enabled && r.hovered()) {
        (true, _) => p.accent_soft,
        (_, true) => p.hover,
        _ => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(rect, 7.0, fill);
    if r.has_focus() {
        ui.painter().rect_stroke(
            rect,
            7.0,
            Stroke::new(1.5, p.accent),
            egui::StrokeKind::Inside,
        );
    }
    let ink = match (enabled, on) {
        (false, _) => p.weak.gamma_multiply(0.45),
        (_, true) => p.accent,
        _ => p.ink,
    };
    icons::paint(ui.painter(), rect.shrink(7.0), icon, Stroke::new(1.7, ink));
    let name = label.split(" (").next().unwrap_or(label).to_owned();
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name.clone()));
    r.on_hover_text(label)
}

/// Side-by-side choices where exactly one is active.
pub fn segmented<T: PartialEq + Copy>(
    ui: &mut Ui,
    value: &mut T,
    options: &[(T, &str)],
    fill_width: bool,
) -> bool {
    let p = palette(ui);
    let mut changed = false;
    let each = ui.available_width() / options.len() as f32 - 4.0 / options.len() as f32;
    egui::Frame::new()
        .fill(p.control)
        .corner_radius(8)
        .inner_margin(2)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.horizontal(|ui| {
                for (option, text) in options {
                    let on = value == option;
                    let text = if on {
                        strong(*text).color(p.accent)
                    } else {
                        egui::RichText::new(*text)
                    };
                    let mut button = egui::Button::new(text)
                        .stroke(Stroke::NONE)
                        .corner_radius(6);
                    button = button.fill(if on { p.panel } else { Color32::TRANSPARENT });
                    if fill_width {
                        button = button.min_size(Vec2::new(each, 0.0));
                    }
                    if ui.add(button).clicked() && !on {
                        *value = *option;
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// Tabs over a page: the open one is filled and underlined, so it reads as
/// the page below it.
pub fn tabs<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> bool {
    let p = palette(ui);
    let mut changed = false;
    let width = ui.available_width();
    let each = width / options.len() as f32;
    let font = egui::TextStyle::Button.resolve(ui.style());
    let height = font.size * 2.4;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, p.line),
    );
    for (i, (option, text)) in options.iter().enumerate() {
        let r = egui::Rect::from_min_size(
            rect.min + Vec2::new(i as f32 * each, 0.0),
            Vec2::new(each, height),
        )
        .shrink2(Vec2::new(1.0, 0.0));
        let response = ui
            .interact(r, ui.scope_id().with(("tab", i)), egui::Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let on = value == option;
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, *text));
        let top = egui::CornerRadius {
            nw: 8,
            ne: 8,
            sw: 0,
            se: 0,
        };
        let (fill, ink, family) = match (on, response.hovered()) {
            (true, _) => (p.accent_soft, p.accent, semibold()),
            (false, true) => (p.line, p.ink, FontFamily::Proportional),
            (false, false) => (p.control, p.ink, FontFamily::Proportional),
        };
        // A closed tab is a little shorter, as if behind the open one.
        let shape = if on { r } else { r.with_min_y(r.top() + 4.0) };
        ui.painter().rect_filled(shape, top, fill);
        if on {
            let line = egui::Rect::from_min_max(egui::pos2(r.left(), r.bottom() - 3.0), r.max);
            ui.painter().rect_filled(line, 0.0, p.accent);
        }
        ui.painter().text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            *text,
            egui::FontId::new(font.size, family),
            ink,
        );
        if response.clicked() && !on {
            *value = *option;
            changed = true;
        }
    }
    changed
}
