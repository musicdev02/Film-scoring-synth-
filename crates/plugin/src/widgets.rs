//! Custom-painted widgets and the colour theme.

use filmsynth_engine::params::{PDef, Scale, Unit};
use nih_plug_egui::egui::{
    self, epaint::PathShape, Align2, Color32, CornerRadius, FontId, Id, Pos2, Rect, Response,
    Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
};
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
    pub const GREEN: Color32 = Color32::from_rgb(140, 230, 120);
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
    col::GREEN,
];

/// Accent colour of layer `i`.
pub fn layer_color(i: usize) -> Color32 {
    MACRO_COLORS[(i * 3 + 4) % 8]
}

pub fn font(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("bold".into()))
}

pub fn text_width(ui: &Ui, text: &str, f: FontId) -> f32 {
    ui.fonts(|fo| fo.layout_no_wrap(text.to_string(), f, col::TEXT).size().x)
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

/// An inset well (darker recessed area) for graphs and lists.
pub fn well(p: &egui::Painter, r: Rect) {
    p.rect_filled(r, CornerRadius::same(7), col::BG1);
    p.rect_stroke(
        r,
        CornerRadius::same(7),
        Stroke::new(1.0_f32, alpha(col::LINE, 0.7)),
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

/// Small group heading with a hairline underneath, used inside cards.
pub fn subhead(p: &egui::Painter, r: Rect, text: &str, accent: Color32) {
    p.text(
        r.left_top(),
        Align2::LEFT_TOP,
        spaced(text),
        bold(10.0),
        alpha(accent, 0.9),
    );
    p.line_segment(
        [
            Pos2::new(r.min.x, r.min.y + 15.0),
            Pos2::new(r.max.x, r.min.y + 15.0),
        ],
        Stroke::new(1.0_f32, alpha(col::LINE, 0.8)),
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
    pub resp: Response,
}

const A_START: f32 = 0.75 * PI; // 135 degrees (screen coordinates, y down)
const A_SWEEP: f32 = 1.5 * PI; // 270 degrees

/// What a knob shows. `mods` are modulation ranges drawn as thin outer arcs: (offset in
/// normalised units from the value, colour), e.g. a macro assignment.
pub struct Knob<'a> {
    pub diameter: f32,
    pub norm: f32,
    pub default_norm: f32,
    pub label: &'a str,
    pub value_text: &'a str,
    pub accent: Color32,
    pub bipolar: bool,
    pub mods: &'a [(f32, Color32)],
}

/// A rotary knob with a glowing value arc. Drag vertically (Shift for fine), scroll,
/// double-click or Ctrl / Cmd-click to reset.
pub fn knob(ui: &mut Ui, k: Knob) -> KnobOut {
    let diameter = k.diameter;
    let norm = k.norm;
    let small = diameter < 40.0;
    let label_h = if diameter > 60.0 {
        34.0
    } else if small {
        26.0
    } else {
        30.0
    };
    let w = (diameter + 18.0).max(if small { 54.0 } else { 62.0 });
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(w, diameter + label_h), Sense::click_and_drag());
    let mut out = KnobOut {
        value: None,
        started: false,
        stopped: false,
        resp: resp.clone(),
    };
    // not Alt: baseview's X11 backend reports a held mouse button as Alt,
    // so every plain click would reset the knob
    let (fine, reset_mod) =
        ui.input(|i| (i.modifiers.shift, i.modifiers.command || i.modifiers.ctrl));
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
    if resp.double_clicked() || (resp.clicked() && reset_mod) {
        out.started = true;
        out.value = Some(k.default_norm);
        out.stopped = true;
        v = k.default_norm;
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
    let tw = (diameter * 0.075).clamp(2.5, 6.0);
    let ar = r - tw * 0.5;
    arc(
        &p,
        c,
        ar,
        A_START,
        A_START + A_SWEEP,
        Stroke::new(tw, col::BG0),
    );
    let (a0, a1) = if k.bipolar {
        let mid = A_START + A_SWEEP * 0.5;
        let a = A_START + A_SWEEP * v;
        (mid.min(a), mid.max(a))
    } else {
        (A_START, A_START + A_SWEEP * v)
    };
    let glow = if active { 1.0 } else { 0.7 };
    let accent = k.accent;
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
    // modulation ranges just outside the track
    for (i, (amt, mc)) in k.mods.iter().take(3).enumerate() {
        let to = (v + amt).clamp(0.0, 1.0);
        let (b0, b1) = (A_START + A_SWEEP * v.min(to), A_START + A_SWEEP * v.max(to));
        arc(
            &p,
            c,
            r + 2.5 + i as f32 * 3.0,
            b0,
            b1,
            Stroke::new(1.8_f32, alpha(*mc, 0.9)),
        );
    }

    // pointer
    let a = A_START + A_SWEEP * v;
    let dir = Vec2::new(a.cos(), a.sin());
    p.line_segment(
        [c + dir * r * 0.22, c + dir * r * 0.62],
        Stroke::new(
            (diameter * 0.045).max(1.8),
            if active { Color32::WHITE } else { col::TEXT },
        ),
    );
    p.circle_filled(c + dir * ar, tw * 0.55, Color32::WHITE);

    // label / value
    let ly = rect.min.y + diameter + if small { 4.0 } else { 6.0 };
    let (fs_l, fs_v) = if small { (11.0, 10.0) } else { (12.0, 11.0) };
    let show_value = resp.dragged() || resp.hovered();
    p.text(
        Pos2::new(c.x, ly),
        Align2::CENTER_TOP,
        if show_value { k.value_text } else { k.label },
        bold(if show_value { fs_l + 0.5 } else { fs_l }),
        if show_value { accent } else { col::TEXT },
    );
    p.text(
        Pos2::new(c.x, ly + fs_l + 2.5),
        Align2::CENTER_TOP,
        if show_value { k.label } else { k.value_text },
        font(fs_v),
        col::DIM,
    );
    if active {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    out
}

/// Rounded pill button; returns true when clicked.
pub fn pill(ui: &mut Ui, text: &str, selected: bool, accent: Color32, width: f32) -> Response {
    pill_h(ui, text, selected, accent, width, 26.0)
}

pub fn pill_h(
    ui: &mut Ui,
    text: &str,
    selected: bool,
    accent: Color32,
    width: f32,
    h: f32,
) -> Response {
    let fs = if h < 24.0 { 11.0 } else { 12.0 };
    let w = if width > 0.0 {
        width
    } else {
        text_width(ui, text, bold(fs)) + 22.0
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let p = ui.painter();
    let hov = resp.hovered();
    let cr = CornerRadius::same((h * 0.5) as u8);
    if selected {
        p.rect_filled(rect.expand(3.0), cr, alpha(accent, 0.05));
        p.rect_filled(rect, cr, mix(col::BG1, accent, 0.16));
        p.rect_stroke(
            rect,
            cr,
            Stroke::new(1.0_f32, alpha(accent, 0.85)),
            StrokeKind::Inside,
        );
    } else {
        p.rect_filled(rect, cr, if hov { col::PANEL_HI } else { col::BG1 });
        p.rect_stroke(
            rect,
            cr,
            Stroke::new(1.0_f32, col::LINE),
            StrokeKind::Inside,
        );
    }
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        bold(fs),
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

/// A row of mutually exclusive options; returns the clicked index.
pub fn segmented(
    ui: &mut Ui,
    items: &[&str],
    sel: usize,
    accent: Color32,
    width: f32,
    h: f32,
) -> Option<usize> {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, h), Sense::hover());
    let p = ui.painter().clone();
    let cr = CornerRadius::same((h * 0.5) as u8);
    p.rect_filled(rect, cr, col::BG1);
    p.rect_stroke(
        rect,
        cr,
        Stroke::new(1.0_f32, col::LINE),
        StrokeKind::Inside,
    );
    let w = width / items.len().max(1) as f32;
    let mut out = None;
    for (i, t) in items.iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(rect.min.x + i as f32 * w, rect.min.y),
            Vec2::new(w, h),
        );
        let resp = ui.interact(r, ui.id().with(("seg", t, i)), Sense::click());
        if i == sel {
            p.rect_filled(r.shrink(2.0), cr, mix(col::BG1, accent, 0.22));
            p.rect_stroke(
                r.shrink(2.0),
                cr,
                Stroke::new(1.0_f32, alpha(accent, 0.7)),
                StrokeKind::Inside,
            );
        } else if resp.hovered() {
            p.rect_filled(r.shrink(2.0), cr, col::PANEL_HI);
        }
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            *t,
            bold(if h < 24.0 { 10.5 } else { 11.5 }),
            if i == sel {
                mix(accent, Color32::WHITE, 0.6)
            } else if resp.hovered() {
                col::TEXT
            } else {
                col::DIM
            },
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            out = Some(i);
        }
    }
    out
}

/// A small labelled on / off switch; returns true when toggled.
pub fn toggle(ui: &mut Ui, label: &str, on: bool, accent: Color32) -> bool {
    let tw = text_width(ui, label, bold(11.0));
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(tw + 38.0, 22.0), Sense::click());
    let p = ui.painter();
    let track = Rect::from_min_size(
        Pos2::new(rect.min.x, rect.center().y - 8.0),
        Vec2::new(28.0, 16.0),
    );
    p.rect_filled(
        track,
        CornerRadius::same(8),
        if on { alpha(accent, 0.45) } else { col::BG1 },
    );
    p.rect_stroke(
        track,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, if on { accent } else { col::LINE }),
        StrokeKind::Inside,
    );
    let kx = if on {
        track.max.x - 8.0
    } else {
        track.min.x + 8.0
    };
    p.circle_filled(
        Pos2::new(kx, track.center().y),
        5.5,
        if on { Color32::WHITE } else { col::DIM },
    );
    p.text(
        Pos2::new(track.max.x + 7.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        bold(11.0),
        if on || resp.hovered() {
            col::TEXT
        } else {
            col::DIM
        },
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

/// A compact dropdown showing `text`; the popup lists `groups` of (value, label) items under
/// optional headings and returns the picked value.
pub fn dropdown(
    ui: &mut Ui,
    id: Id,
    width: f32,
    text: &str,
    accent: Color32,
    groups: &[(&str, Vec<(usize, String)>)],
    selected: Option<usize>,
) -> Option<usize> {
    let h = 22.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click());
    let p = ui.painter();
    let hov = resp.hovered();
    let open = ui.memory(|m| m.is_popup_open(id));
    p.rect_filled(
        rect,
        CornerRadius::same(6),
        if hov || open { col::PANEL_HI } else { col::BG1 },
    );
    p.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, if open { alpha(accent, 0.8) } else { col::LINE }),
        StrokeKind::Inside,
    );
    let clip = p.with_clip_rect(rect.shrink2(Vec2::new(6.0, 0.0)));
    clip.text(
        Pos2::new(rect.min.x + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        bold(11.5),
        if hov { Color32::WHITE } else { col::TEXT },
    );
    // caret
    let cx = rect.max.x - 10.0;
    let cy = rect.center().y;
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(cx - 3.5, cy - 1.5),
            Pos2::new(cx + 3.5, cy - 1.5),
            Pos2::new(cx, cy + 2.5),
        ],
        alpha(accent, 0.9),
        Stroke::NONE,
    ));
    if hov {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    let mut picked = None;
    let total: usize = groups.iter().map(|g| g.1.len()).sum();
    // open towards the side of the canvas with room (egui's own screen constraint does not
    // know about the UI scaling transform)
    let want =
        total as f32 * 22.0 + groups.iter().filter(|g| !g.0.is_empty()).count() as f32 * 22.0;
    let want = want.min(if total > 14 { 340.0 } else { 600.0 });
    let below = crate::ui::HEIGHT as f32 - rect.max.y - 24.0;
    let above = rect.min.y - 24.0;
    let (dir, room) = if want <= below || below >= above {
        (egui::AboveOrBelow::Below, below)
    } else {
        (egui::AboveOrBelow::Above, above)
    };
    egui::popup_above_or_below_widget(
        ui,
        id,
        &resp,
        dir,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(width.max(150.0));
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 1.0);
            egui::ScrollArea::vertical()
                .max_height(want.min(room).max(60.0))
                .show(ui, |ui| {
                    for (head, items) in groups {
                        if !head.is_empty() {
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(spaced(head))
                                    .font(bold(9.5))
                                    .color(alpha(accent, 0.9)),
                            );
                        }
                        for (v, label) in items {
                            let sel = selected == Some(*v);
                            let w = ui.available_width().max(140.0);
                            let (r, rr) =
                                ui.allocate_exact_size(Vec2::new(w, 21.0), Sense::click());
                            if sel {
                                ui.painter().rect_filled(
                                    r,
                                    CornerRadius::same(4),
                                    alpha(accent, 0.22),
                                );
                            } else if rr.hovered() {
                                ui.painter()
                                    .rect_filled(r, CornerRadius::same(4), col::PANEL_HI);
                            }
                            ui.painter().text(
                                Pos2::new(r.min.x + 8.0, r.center().y),
                                Align2::LEFT_CENTER,
                                label,
                                font(12.5),
                                if sel || rr.hovered() {
                                    Color32::WHITE
                                } else {
                                    col::TEXT
                                },
                            );
                            if rr.clicked() {
                                picked = Some(*v);
                                ui.memory_mut(|m| m.close_popup());
                            }
                        }
                    }
                });
        },
    );
    picked
}

/// Horizontal value bar (bipolar around the centre when `bipolar`); drag to change,
/// double-click to reset to `default_norm`.
pub fn hslider(
    ui: &mut Ui,
    width: f32,
    norm: f32,
    default_norm: f32,
    bipolar: bool,
    accent: Color32,
    text: &str,
) -> KnobOut {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 20.0), Sense::click_and_drag());
    let mut out = KnobOut {
        value: None,
        started: resp.drag_started(),
        stopped: resp.drag_stopped(),
        resp: resp.clone(),
    };
    let fine = ui.input(|i| i.modifiers.shift);
    if resp.dragged() {
        let d = resp.drag_delta().x / if fine { width * 6.0 } else { width };
        if d != 0.0 {
            out.value = Some((norm + d).clamp(0.0, 1.0));
        }
    }
    if resp.double_clicked() {
        out.started = true;
        out.value = Some(default_norm);
        out.stopped = true;
    }
    let v = out.value.unwrap_or(norm);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(5), col::BG1);
    let x = |t: f32| rect.min.x + rect.width() * t;
    let (a, b) = if bipolar {
        (x(0.5).min(x(v)), x(0.5).max(x(v)))
    } else {
        (rect.min.x, x(v))
    };
    p.rect_filled(
        Rect::from_min_max(
            Pos2::new(a, rect.min.y + 3.0),
            Pos2::new(b, rect.max.y - 3.0),
        ),
        CornerRadius::same(3),
        alpha(
            accent,
            if resp.hovered() || resp.dragged() {
                0.75
            } else {
                0.55
            },
        ),
    );
    if bipolar {
        p.line_segment(
            [
                Pos2::new(x(0.5), rect.min.y + 2.0),
                Pos2::new(x(0.5), rect.max.y - 2.0),
            ],
            Stroke::new(1.0_f32, col::FAINT),
        );
    }
    p.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(1.0_f32, col::LINE),
        StrokeKind::Inside,
    );
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        bold(11.0),
        col::TEXT,
    );
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    out
}

/// Small square icon button with a painted glyph.
pub fn icon_button(
    ui: &mut Ui,
    size: f32,
    paint: impl FnOnce(&egui::Painter, Rect, Color32),
) -> Response {
    icon_button_on(ui, size, false, col::GOLD, paint)
}

pub fn icon_button_on(
    ui: &mut Ui,
    size: f32,
    on: bool,
    accent: Color32,
    paint: impl FnOnce(&egui::Painter, Rect, Color32),
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let p = ui.painter();
    let hov = resp.hovered();
    p.rect_filled(
        rect,
        CornerRadius::same(8),
        if on {
            mix(col::BG1, accent, 0.2)
        } else if hov {
            col::PANEL_HI
        } else {
            col::BG1
        },
    );
    p.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, if on { alpha(accent, 0.8) } else { col::LINE }),
        StrokeKind::Inside,
    );
    paint(
        p,
        rect.shrink(size * 0.3),
        if on {
            mix(accent, Color32::WHITE, 0.4)
        } else if hov {
            Color32::WHITE
        } else {
            col::DIM
        },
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

/// Curved arrow (undo when `left`, redo otherwise).
pub fn undo_glyph(p: &egui::Painter, r: Rect, c: Color32, left: bool) {
    let cx = r.center();
    let rad = r.width() * 0.42;
    let (a0, a1) = if left {
        (1.1 * PI, 2.2 * PI)
    } else {
        (-0.2 * PI, 0.9 * PI)
    };
    let pts = arc_points(cx + Vec2::new(0.0, rad * 0.25), rad, a0, a1);
    let tip = if left { pts[0] } else { *pts.last().unwrap() };
    p.add(Shape::line(pts, Stroke::new(1.8_f32, c)));
    let s = rad * 0.55;
    let d = if left { 1.0 } else { -1.0 };
    p.add(Shape::line(
        vec![
            tip + Vec2::new(d * s * 0.9, -s * 0.2),
            tip,
            tip + Vec2::new(d * s * 0.3, -s * 0.95),
        ],
        Stroke::new(1.8_f32, c),
    ));
}

/// Five-pointed star, filled or outlined.
pub fn star(p: &egui::Painter, c: Pos2, r: f32, color: Color32, filled: bool) {
    let pts: Vec<Pos2> = (0..10)
        .map(|i| {
            let a = -PI / 2.0 + i as f32 * PI / 5.0;
            let rr = if i % 2 == 0 { r } else { r * 0.45 };
            c + Vec2::new(a.cos(), a.sin()) * rr
        })
        .collect();
    if filled {
        // fan from the centre so the concave outline fills correctly
        let mut m = egui::Mesh::default();
        m.colored_vertex(c, color);
        for q in &pts {
            m.colored_vertex(*q, color);
        }
        for i in 0..10u32 {
            m.add_triangle(0, 1 + i, 1 + (i + 1) % 10);
        }
        p.add(Shape::mesh(m));
    } else {
        let mut closed = pts.clone();
        closed.push(pts[0]);
        p.add(Shape::line(closed, Stroke::new(1.2_f32, color)));
    }
}

/// Gear glyph for the settings button.
pub fn gear(p: &egui::Painter, r: Rect, c: Color32) {
    let ctr = r.center();
    let rad = r.width() * 0.5;
    for i in 0..8 {
        let a = i as f32 * PI / 4.0;
        let d = Vec2::new(a.cos(), a.sin());
        p.line_segment(
            [ctr + d * rad * 0.62, ctr + d * rad * 1.0],
            Stroke::new(2.4_f32, c),
        );
    }
    p.circle_stroke(ctr, rad * 0.62, Stroke::new(1.8_f32, c));
    p.circle_stroke(ctr, rad * 0.22, Stroke::new(1.5_f32, c));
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
    match d.unit {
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
        Unit::Semi if d.scale == Scale::Int => format!("{:+} st", v.round() as i64),
        Unit::Semi => format!("{v:+.1} st"),
        Unit::Ratio if d.id.starts_with("fm") || d.id == "rev.bass" => format!("\u{00D7}{v:.2}"),
        Unit::Ratio => format!("{v:.1}:1"),
        Unit::Db => format!("{v:.1} dB"),
        Unit::Beats => format!("{v:.2} beats"),
        Unit::None if d.scale == Scale::Int => format!("{}", v.round() as i64),
        Unit::None if d.min >= 0.0 && d.max <= 2.0 => format!("{:.0}%", v * 100.0),
        Unit::None if d.min < 0.0 && d.max <= 1.0 && d.min >= -1.0 => {
            if v.abs() < 0.005 {
                if d.id.contains("pan") { "C" } else { "0%" }.to_string()
            } else if d.id.contains("pan") {
                format!("{}{:.0}", if v < 0.0 { "L" } else { "R" }, v.abs() * 100.0)
            } else {
                format!("{:+.0}%", v * 100.0)
            }
        }
        Unit::None if d.min < 0.0 => format!("{v:+.2}"),
        Unit::None if d.id == "master.bpm" => format!("{v:.1} BPM").replace(".0 BPM", " BPM"),
        Unit::None => format!("{v:.2}"),
        _ => d.display(v),
    }
}

/// Parse text typed for a parameter, in the units `fmt_value` shows ("1.2k", "250 ms", "40%",
/// "L30", a choice name...). Returns a clamped value.
pub fn parse_value(d: &PDef, text: &str) -> Option<f32> {
    let t = text.trim().to_lowercase();
    if t.is_empty() {
        return None;
    }
    if d.scale == Scale::Choice {
        let norm = |s: &str| s.replace(['_', ' '], "").to_lowercase();
        let want = norm(&t);
        return d
            .choices
            .iter()
            .position(|c| norm(c) == want)
            .map(|i| i as f32)
            .or_else(|| t.parse::<f32>().ok().map(|v| d.clamp(v)));
    }
    let num: String = t
        .chars()
        .skip_while(|c| !(c.is_ascii_digit() || *c == '-' || *c == '.' || *c == '+'))
        .take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '.' || *c == '+')
        .collect();
    if t == "c" && d.min < 0.0 {
        return Some(d.clamp(0.0));
    }
    if t == "off" && d.unit == Unit::Hz && d.min <= 0.0 {
        return Some(d.clamp(0.0));
    }
    let n: f32 = num.parse().ok()?;
    let v = match d.unit {
        Unit::Hz if t.contains('k') => n * 1000.0,
        Unit::Sec if t.contains("ms") => n / 1000.0,
        Unit::Ms if t.ends_with('s') && !t.contains("ms") => n * 1000.0,
        Unit::None if d.scale == Scale::Int => n,
        Unit::None if d.min >= 0.0 && d.max <= 2.0 => n / 100.0,
        Unit::None if d.min < 0.0 && d.max <= 1.0 && d.min >= -1.0 => {
            let s = if t.starts_with('l') { -1.0 } else { 1.0 };
            s * n / 100.0
        }
        _ => n,
    };
    Some(d.clamp(v))
}
