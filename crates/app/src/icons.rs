//! Line icons, drawn on a unit square.

use eframe::egui::{Painter, Pos2, Rect, Shape, Stroke, pos2};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Pencil,
    Select,
    Undo,
    Redo,
    Minus,
    Plus,
    Fit,
    Flip,
    Across,
    Down,
    Both,
    Close,
    Target,
    Back,
    Home,
    Cube,
    Save,
}

pub fn paint(painter: &Painter, rect: Rect, icon: Icon, stroke: Stroke) {
    let at = |x: f32, y: f32| {
        pos2(
            rect.left() + x * rect.width(),
            rect.top() + y * rect.height(),
        )
    };
    let line = |points: &[(f32, f32)]| {
        let points: Vec<Pos2> = points.iter().map(|p| at(p.0, p.1)).collect();
        painter.add(Shape::line(points, stroke));
    };
    let arc = |flip: bool| {
        let x = |v: f32| if flip { 1.0 - v } else { v };
        let curve: Vec<_> = (0..=16)
            .map(|i| {
                let a = std::f32::consts::PI * (i as f32 / 16.0);
                (x(0.58 + 0.34 * a.sin()), 0.56 - 0.28 * a.cos())
            })
            .collect();
        line(&[(x(0.05), 0.28), (x(0.58), 0.28)]);
        line(&curve);
        line(&[(x(0.58), 0.84), (x(0.25), 0.84)]);
        line(&[(x(0.29), 0.03), (x(0.05), 0.28), (x(0.29), 0.53)]);
    };
    let across = || {
        line(&[(0.0, 0.5), (1.0, 0.5)]);
        line(&[(0.22, 0.26), (0.0, 0.5), (0.22, 0.74)]);
        line(&[(0.78, 0.26), (1.0, 0.5), (0.78, 0.74)]);
    };
    let down = || {
        line(&[(0.5, 0.0), (0.5, 1.0)]);
        line(&[(0.26, 0.22), (0.5, 0.0), (0.74, 0.22)]);
        line(&[(0.26, 0.78), (0.5, 1.0), (0.74, 0.78)]);
    };
    match icon {
        Icon::Pencil => {
            line(&[
                (0.05, 0.95),
                (0.12, 0.65),
                (0.74, 0.04),
                (0.96, 0.26),
                (0.34, 0.88),
                (0.05, 0.95),
            ]);
            line(&[(0.6, 0.18), (0.82, 0.4)]);
        }
        Icon::Select => {
            let square = [
                at(0.05, 0.05),
                at(0.95, 0.05),
                at(0.95, 0.95),
                at(0.05, 0.95),
                at(0.05, 0.05),
            ];
            painter.extend(Shape::dashed_line(
                &square,
                stroke,
                rect.width() * 0.2,
                rect.width() * 0.15,
            ));
        }
        Icon::Undo => arc(false),
        Icon::Redo => arc(true),
        Icon::Minus => line(&[(0.1, 0.5), (0.9, 0.5)]),
        Icon::Plus => {
            line(&[(0.1, 0.5), (0.9, 0.5)]);
            line(&[(0.5, 0.1), (0.5, 0.9)]);
        }
        Icon::Fit => {
            for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                let (dx, dy) = (0.3 - 0.6 * x, 0.3 - 0.6 * y);
                line(&[(x + dx, y), (x, y), (x, y + dy)]);
            }
        }
        Icon::Flip => {
            line(&[(0.1, 0.4), (0.5, 0.05), (0.9, 0.4), (0.1, 0.4)]);
            line(&[(0.1, 0.62), (0.5, 0.97), (0.9, 0.62), (0.1, 0.62)]);
        }
        Icon::Across => across(),
        Icon::Down => down(),
        Icon::Both => {
            across();
            down();
        }
        Icon::Close => {
            line(&[(0.15, 0.15), (0.85, 0.85)]);
            line(&[(0.85, 0.15), (0.15, 0.85)]);
        }
        Icon::Back => {
            line(&[(0.95, 0.5), (0.05, 0.5)]);
            line(&[(0.42, 0.13), (0.05, 0.5), (0.42, 0.87)]);
        }
        Icon::Home => {
            line(&[(0.02, 0.5), (0.5, 0.06), (0.98, 0.5)]);
            line(&[(0.16, 0.4), (0.16, 0.95), (0.84, 0.95), (0.84, 0.4)]);
        }
        Icon::Save => {
            line(&[(0.5, 0.02), (0.5, 0.66)]);
            line(&[(0.22, 0.4), (0.5, 0.68), (0.78, 0.4)]);
            line(&[(0.05, 0.7), (0.05, 0.96), (0.95, 0.96), (0.95, 0.7)]);
        }
        Icon::Cube => {
            line(&[
                (0.5, 0.02),
                (0.94, 0.26),
                (0.94, 0.76),
                (0.5, 0.98),
                (0.06, 0.76),
                (0.06, 0.26),
                (0.5, 0.02),
            ]);
            line(&[(0.06, 0.26), (0.5, 0.5), (0.94, 0.26)]);
            line(&[(0.5, 0.5), (0.5, 0.98)]);
        }
        Icon::Target => {
            painter.circle_stroke(at(0.5, 0.5), rect.width() * 0.33, stroke);
            for (a, b) in [
                ((0.5, 0.0), (0.5, 0.3)),
                ((0.5, 0.7), (0.5, 1.0)),
                ((0.0, 0.5), (0.3, 0.5)),
                ((0.7, 0.5), (1.0, 0.5)),
            ] {
                line(&[a, b]);
            }
        }
    }
}
