//! Custom-painted widgets and the colour theme.

use egui_baseview::egui::{
    self, epaint::PathShape, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Response, Sense,
    Shape, Stroke, StrokeKind, Ui, Vec2,
};
use filmsynth_engine::params::{PDef, Scale, Unit, DIV_NAMES};
use std::f32::consts::PI;

pub mod col {
    use super::Color32;
    pub const BG0: Color32 = Color32::from_rgb(7, 9, 13);
    pub const BG1: Color32 = Color32::from_rgb(13, 16, 23);
    pub const PANEL: Color32 = Color32::from_rgb(18, 22, 31);
    pub const PANEL_HI: Color32 = Color32::from_rgb(25, 30, 42);
    pub const LINE: Color32 = Color32::from_rgb(37, 44, 59);
    pub const TEXT: Color32 = Color32::from_rgb(226, 230, 238);
    pub const DIM: Color32 = Color32::from_rgb(128, 138, 158);
    pub const FAINT: Color32 = Color32::from_rgb(78, 87, 106);
    pub const GOLD: Color32 = Color32::from_rgb(236, 180, 84);
    pub const AMBER: Color32 = Color32::from_rgb(242, 140, 66);
    pub const TEAL: Color32 = Color32::from_rgb(84, 214, 196);
    pub const BLUE: Color32 = Color32::from_rgb(104, 156, 255);
    pub const VIOLET: Color32 = Color32::from_rgb(170, 128, 255);
    pub const ROSE: Color32 = Color32::from_rgb(255, 110, 138);
}

pub fn alpha(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Accent colours of the eight macros.
pub const MACRO_COLORS: [Color32; 8] = [
    col::ROSE,
    col::AMBER,
    col::VIOLET,
    col::BLUE,
    col::TEAL,
    col::GOLD,
    Color32::from_rgb(255, 92, 72),
    Color32::from_rgb(140, 230, 120),
];

pub fn font(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("bold".into()))
}

/// A vertical-gradient filled rectangle (top colour -> bottom colour).
pub fn gradient_rect(p: &egui::Painter, r: Rect, top: Color32, bottom: Color32) {
    let mut m = egui::Mesh::default();
    m.colored_vertex(r.left_top(), top);
    m.colored_vertex(r.right_top(), top);
    m.colored_vertex(r.right_bottom(), bottom);
    m.colored_vertex(r.left_bottom(), bottom);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(Shape::mesh(m));
}

/// A rounded card with a soft shadow and hairline border.
pub fn card(p: &egui::Painter, r: Rect) {
    for i in 1..=4 {
        let e = i as f32 * 2.0;
        p.rect_filled(
            r.expand(e).translate(Vec2::new(0.0, 3.0)),
            CornerRadius::same((10.0 + e) as u8),
            Color32::from_black_alpha(14),
        );
    }
    p.rect_filled(r, CornerRadius::same(10), col::PANEL);
    // faint top highlight
    gradient_rect(
        p,
        Rect::from_min_max(
            r.min + Vec2::new(10.0, 0.0),
            Pos2::new(r.max.x - 10.0, r.min.y + 1.0),
        ),
        alpha(Color32::WHITE, 0.06),
        alpha(Color32::WHITE, 0.06),
    );
    p.rect_stroke(
        r,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, col::LINE),
        StrokeKind::Inside,
    );
}

/// Section caption: small spaced capitals with an accent tick.
pub fn caption(p: &egui::Painter, pos: Pos2, text: &str, accent: Color32) {
    p.rect_filled(
        Rect::from_min_size(pos + Vec2::new(0.0, 2.0), Vec2::new(3.0, 11.0)),
        CornerRadius::same(1),
        accent,
    );
    p.text(
        pos + Vec2::new(10.0, 0.0),
        Align2::LEFT_TOP,
        spaced(text),
        bold(11.5),
        col::DIM,
    );
}

/// "REVERB" -> "R E V E R B"-like letter spacing with thin spaces.
pub fn spaced(s: &str) -> String {
    let mut o = String::with_capacity(s.len() * 4);
    for (i, c) in s.chars().enumerate() {
        if i > 0 {
            o.push('\u{2009}');
        }
        o.extend(c.to_uppercase());
    }
    o
}

fn arc_points(c: Pos2, r: f32, a0: f32, a1: f32) -> Vec<Pos2> {
    let n = (((a1 - a0).abs() * r / 3.0).ceil() as usize).clamp(2, 128);
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            c + Vec2::new(a.cos(), a.sin()) * r
        })
        .collect()
}

fn arc(p: &egui::Painter, c: Pos2, r: f32, a0: f32, a1: f32, stroke: Stroke) {
    if (a1 - a0).abs() < 1e-3 {
        return;
    }
    p.add(Shape::Path(PathShape::line(
        arc_points(c, r, a0, a1),
        stroke,
    )));
}

pub struct KnobOut {
    /// New normalised value while dragging / scrolling / resetting.
    pub value: Option<f32>,
    pub started: bool,
    pub stopped: bool,
}

const A_START: f32 = 0.75 * PI; // 135 degrees (screen coordinates, y down)
const A_SWEEP: f32 = 1.5 * PI; // 270 degrees

/// A rotary knob with a glowing value arc. Drag vertically (Shift for fine), scroll, or
/// double-click to reset.
#[allow(clippy::too_many_arguments)]
pub fn knob(
    ui: &mut Ui,
    diameter: f32,
    norm: f32,
    default_norm: f32,
    label: &str,
    value_text: &str,
    accent: Color32,
    bipolar: bool,
) -> KnobOut {
    let label_h = if diameter > 60.0 { 34.0 } else { 30.0 };
    let w = (diameter + 18.0).max(62.0);
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(w, diameter + label_h), Sense::click_and_drag());
    let mut out = KnobOut {
        value: None,
        started: false,
        stopped: false,
    };
    let fine = ui.input(|i| i.modifiers.shift);
    let mut v = norm;
    if resp.drag_started() {
        out.started = true;
    }
    if resp.dragged() {
        let d = -resp.drag_delta().y / if fine { 900.0 } else { 220.0 };
        if d != 0.0 {
            v = (norm + d).clamp(0.0, 1.0);
            out.value = Some(v);
        }
    }
    if resp.drag_stopped() {
        out.stopped = true;
    }
    if resp.double_clicked() {
        out.started = true;
        out.value = Some(default_norm);
        out.stopped = true;
        v = default_norm;
    }
    if resp.hovered() && !resp.dragged() {
        let s = ui.input(|i| i.raw_scroll_delta.y);
        if s != 0.0 {
            // the knob owns this scroll: don't also scroll the page underneath
            ui.ctx().input_mut(|i| {
                i.raw_scroll_delta = Vec2::ZERO;
                i.smooth_scroll_delta = Vec2::ZERO;
            });
            let step = if fine { 0.002 } else { 0.02 };
            v = (norm + s.signum() * step).clamp(0.0, 1.0);
            out.started = true;
            out.value = Some(v);
            out.stopped = true;
        }
    }

    let p = ui
        .painter()
        .with_clip_rect(rect.expand(8.0).intersect(ui.clip_rect()));
    let c = Pos2::new(rect.center().x, rect.min.y + diameter * 0.5 + 2.0);
    let r = diameter * 0.5;
    let active = resp.hovered() || resp.dragged();

    // body
    p.circle_filled(
        c + Vec2::new(0.0, 2.5),
        r * 0.80,
        Color32::from_black_alpha(90),
    );
    p.circle_filled(c, r * 0.78, mix(col::PANEL_HI, col::BG0, 0.15));
    p.circle_filled(
        c - Vec2::new(0.0, r * 0.05),
        r * 0.70,
        Color32::from_rgb(33, 39, 53),
    );
    p.circle_stroke(
        c,
        r * 0.78,
        Stroke::new(1.0_f32, alpha(Color32::WHITE, 0.05)),
    );

    // track + value arc
    let tw = (diameter * 0.075).clamp(3.0, 6.0);
    let ar = r - tw * 0.5;
    arc(
        &p,
        c,
        ar,
        A_START,
        A_START + A_SWEEP,
        Stroke::new(tw, col::BG0),
    );
    let (a0, a1) = if bipolar {
        let mid = A_START + A_SWEEP * 0.5;
        let a = A_START + A_SWEEP * v;
        (mid.min(a), mid.max(a))
    } else {
        (A_START, A_START + A_SWEEP * v)
    };
    let glow = if active { 1.0 } else { 0.7 };
    arc(
        &p,
        c,
        ar,
        a0,
        a1,
        Stroke::new(tw * 3.2, alpha(accent, 0.08 * glow)),
    );
    arc(
        &p,
        c,
        ar,
        a0,
        a1,
        Stroke::new(tw * 2.0, alpha(accent, 0.16 * glow)),
    );
    arc(&p, c, ar, a0, a1, Stroke::new(tw, accent));

    // pointer
    let a = A_START + A_SWEEP * v;
    let dir = Vec2::new(a.cos(), a.sin());
    p.line_segment(
        [c + dir * r * 0.22, c + dir * r * 0.62],
        Stroke::new(
            (diameter * 0.045).max(2.0),
            if active { Color32::WHITE } else { col::TEXT },
        ),
    );
    p.circle_filled(c + dir * ar, tw * 0.55, Color32::WHITE);

    // label / value
    let ly = rect.min.y + diameter + 6.0;
    if resp.dragged() || resp.hovered() {
        p.text(
            Pos2::new(c.x, ly),
            Align2::CENTER_TOP,
            value_text,
            bold(12.5),
            accent,
        );
    } else {
        p.text(
            Pos2::new(c.x, ly),
            Align2::CENTER_TOP,
            label,
            bold(12.0),
            col::TEXT,
        );
    }
    p.text(
        Pos2::new(c.x, ly + 15.0),
        Align2::CENTER_TOP,
        if resp.dragged() || resp.hovered() {
            label
        } else {
            value_text
        },
        font(11.0),
        col::DIM,
    );
    if active {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    out
}

/// Rounded pill button; returns true when clicked.
pub fn pill(ui: &mut Ui, text: &str, selected: bool, accent: Color32, width: f32) -> Response {
    let h = 26.0;
    let w = if width > 0.0 {
        width
    } else {
        ui.fonts(|f| {
            f.layout_no_wrap(text.to_string(), bold(12.0), col::TEXT)
                .size()
                .x
        }) + 22.0
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let p = ui.painter();
    let hov = resp.hovered();
    if selected {
        p.rect_filled(
            rect.expand(3.0),
            CornerRadius::same(16),
            alpha(accent, 0.05),
        );
        p.rect_filled(rect, CornerRadius::same(13), mix(col::BG1, accent, 0.16));
        p.rect_stroke(
            rect,
            CornerRadius::same(13),
            Stroke::new(1.0_f32, alpha(accent, 0.85)),
            StrokeKind::Inside,
        );
    } else {
        p.rect_filled(
            rect,
            CornerRadius::same(13),
            if hov { col::PANEL_HI } else { col::BG1 },
        );
        p.rect_stroke(
            rect,
            CornerRadius::same(13),
            Stroke::new(1.0_f32, col::LINE),
            StrokeKind::Inside,
        );
    }
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        bold(12.0),
        if selected {
            mix(accent, Color32::WHITE, 0.55)
        } else if hov {
            col::TEXT
        } else {
            col::DIM
        },
    );
    if hov {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// Small square icon button with a painted glyph.
pub fn icon_button(
    ui: &mut Ui,
    size: f32,
    paint: impl FnOnce(&egui::Painter, Rect, Color32),
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let p = ui.painter();
    let hov = resp.hovered();
    p.rect_filled(
        rect,
        CornerRadius::same(8),
        if hov { col::PANEL_HI } else { col::BG1 },
    );
    p.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, col::LINE),
        StrokeKind::Inside,
    );
    paint(
        p,
        rect.shrink(size * 0.3),
        if hov { Color32::WHITE } else { col::DIM },
    );
    if hov {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn chevron(p: &egui::Painter, r: Rect, c: Color32, left: bool) {
    let (x0, x1) = if left {
        (r.max.x - r.width() * 0.25, r.min.x + r.width() * 0.25)
    } else {
        (r.min.x + r.width() * 0.25, r.max.x - r.width() * 0.25)
    };
    p.add(Shape::line(
        vec![
            Pos2::new(x0, r.min.y),
            Pos2::new(x1, r.center().y),
            Pos2::new(x0, r.max.y),
        ],
        Stroke::new(2.0_f32, c),
    ));
}

/// Human-friendly value text for an engine parameter.
pub fn fmt_value(d: &PDef, v: f32) -> String {
    if d.scale == Scale::Choice {
        // "ladder_lp24" -> "Ladder LP24", "svf_bp" -> "SVF BP"
        return d
            .display(v)
            .split(['_', ' '])
            .map(|w| {
                let abbrev = w.len() <= 4
                    && ["lp", "hp", "bp", "svf", "fm", "eq", "am"]
                        .iter()
                        .any(|a| w.starts_with(a));
                if abbrev {
                    w.to_uppercase()
                } else {
                    crate::ui::title_case(w)
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
    }
    if is_division(d) {
        let i = (v.round().max(0.0) as usize).min(DIV_NAMES.len() - 1);
        return if i == 0 {
            "Free".into()
        } else {
            DIV_NAMES[i].into()
        };
    }
    match d.unit {
        Unit::Semi if d.scale == Scale::Int => format!("{:+} st", v.round() as i64),
        Unit::Hz if d.min <= 0.0 && v < 1.0 => "Off".to_string(),
        Unit::Hz => {
            if v >= 1000.0 {
                format!("{:.1} kHz", v / 1000.0)
            } else if v >= 100.0 {
                format!("{v:.0} Hz")
            } else {
                format!("{v:.1} Hz")
            }
        }
        Unit::Sec => {
            if v < 1.0 {
                format!("{:.0} ms", v * 1000.0)
            } else {
                format!("{v:.2} s")
            }
        }
        Unit::Ms => format!("{v:.0} ms"),
        Unit::Cents => format!("{v:+.1} ct"),
        Unit::Semi => format!("{v:+.1} st"),
        Unit::Ratio if d.id.starts_with("fm") => format!("\u{00D7}{v:.2}"),
        Unit::Ratio => format!("{v:.1}:1"),
        Unit::Db => format!("{v:.1} dB"),
        Unit::None if d.scale == Scale::Int => format!("{}", v.round() as i64),
        Unit::None if d.min >= 0.0 && d.max <= 2.0 => format!("{:.0}%", v * 100.0),
        Unit::None if d.min < 0.0 && d.max <= 1.0 && d.min >= -1.0 => {
            if v.abs() < 0.005 {
                "C".to_string()
            } else if d.id.contains("pan") {
                format!("{}{:.0}", if v < 0.0 { "L" } else { "R" }, v.abs() * 100.0)
            } else {
                format!("{:+.0}%", v * 100.0)
            }
        }
        Unit::None if d.min < 0.0 => format!("{v:+.2}"),
        _ => d.display(v),
    }
}

/// Integer parameters that select a tempo division (index into `DIV_NAMES`).
pub fn is_division(d: &PDef) -> bool {
    d.scale == Scale::Int
        && d.max as usize == DIV_NAMES.len() - 1
        && (d.id.ends_with(".sync") || d.id == "arp.rate")
}
