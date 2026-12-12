//! Footer: mod wheel / expression strips and a playable keyboard (mouse and computer keys),
//! with the layers' key ranges and the keyswitch zone marked.

use super::*;
use egui::Shape;

const LO: u8 = 21; // A0
const HI: u8 = 108; // C8

/// Computer keys to semitones above the base C (a piano layout on the home row).
const QWERTY: [(egui::Key, u8); 17] = [
    (egui::Key::A, 0),
    (egui::Key::W, 1),
    (egui::Key::S, 2),
    (egui::Key::E, 3),
    (egui::Key::D, 4),
    (egui::Key::F, 5),
    (egui::Key::T, 6),
    (egui::Key::G, 7),
    (egui::Key::Y, 8),
    (egui::Key::H, 9),
    (egui::Key::U, 10),
    (egui::Key::J, 11),
    (egui::Key::K, 12),
    (egui::Key::O, 13),
    (egui::Key::L, 14),
    (egui::Key::P, 15),
    (egui::Key::Semicolon, 16),
];

fn is_black(n: u8) -> bool {
    matches!(n % 12, 1 | 3 | 6 | 8 | 10)
}

impl State {
    /// Play notes from the computer keyboard; Z / X shift the octave.
    pub(super) fn qwerty_keys(&mut self, ctx: &Context) {
        let (events, focused) = ctx.input(|i| (i.events.clone(), i.focused));
        if !focused || ctx.wants_keyboard_input() {
            for (_, n) in self.qwerty.drain(..) {
                self.shared.send(GuiMsg::Note { note: n, vel: 0 });
            }
            return;
        }
        for e in events {
            let egui::Event::Key {
                key,
                pressed,
                repeat,
                modifiers,
                ..
            } = e
            else {
                continue;
            };
            // not Alt: baseview's X11 backend reports a held mouse button as Alt
            if modifiers.command || modifiers.ctrl {
                continue;
            }
            if pressed && !repeat {
                match key {
                    egui::Key::Z => self.octave = (self.octave - 1).max(0),
                    egui::Key::X => self.octave = (self.octave + 1).min(8),
                    _ => {}
                }
            }
            let Some(&(_, semi)) = QWERTY.iter().find(|(k, _)| *k == key) else {
                continue;
            };
            if pressed && !repeat && !self.qwerty.iter().any(|(k, _)| *k == key) {
                let n = ((self.octave + 1) * 12 + semi as i32).clamp(0, 127) as u8;
                self.shared.send(GuiMsg::Note { note: n, vel: 100 });
                self.qwerty.push((key, n));
            } else if !pressed {
                if let Some(i) = self.qwerty.iter().position(|(k, _)| *k == key) {
                    let (_, n) = self.qwerty.remove(i);
                    self.shared.send(GuiMsg::Note { note: n, vel: 0 });
                }
            }
        }
    }

    pub(super) fn footer(&mut self, ui: &mut Ui, r: Rect) {
        let inner = r.shrink2(Vec2::new(PAD, 12.0));
        let mut x = inner.min.x;
        for (i, (name, cc)) in [("MOD", 1u8), ("EXP", 11u8)].into_iter().enumerate() {
            let sr =
                Rect::from_min_size(Pos2::new(x, inner.min.y), Vec2::new(26.0, inner.height()));
            let resp = ui.interact(sr, ui.id().with(("strip", i)), Sense::click_and_drag());
            let val = if i == 0 {
                &mut self.modwheel
            } else {
                &mut self.expression
            };
            if resp.dragged() || resp.clicked() {
                if let Some(pp) = resp.interact_pointer_pos() {
                    let track = sr.shrink2(Vec2::new(0.0, 4.0));
                    let t = ((track.max.y - 14.0 - pp.y) / (track.height() - 14.0)).clamp(0.0, 1.0);
                    if (t - *val).abs() > 1.0 / 254.0 {
                        *val = t;
                        self.shared.send(GuiMsg::Cc {
                            cc,
                            val: (t * 127.0).round() as u8,
                        });
                    }
                }
            }
            let v = *val;
            let p = ui.painter();
            let track = Rect::from_min_max(sr.min, Pos2::new(sr.max.x, sr.max.y - 14.0));
            p.rect_filled(track, CornerRadius::same(6), col::BG1);
            p.rect_stroke(
                track,
                CornerRadius::same(6),
                Stroke::new(1.0_f32, col::LINE),
                StrokeKind::Inside,
            );
            let fill = Rect::from_min_max(
                Pos2::new(track.min.x, track.max.y - track.height() * v),
                track.max,
            );
            let c = if i == 0 { col::GOLD } else { col::TEAL };
            p.rect_filled(fill.shrink(2.0), CornerRadius::same(4), alpha(c, 0.55));
            p.line_segment(
                [
                    Pos2::new(fill.min.x + 4.0, fill.min.y + 2.0),
                    Pos2::new(fill.max.x - 4.0, fill.min.y + 2.0),
                ],
                Stroke::new(2.0_f32, c),
            );
            p.text(
                Pos2::new(sr.center().x, sr.max.y),
                Align2::CENTER_BOTTOM,
                name,
                bold(9.5),
                col::DIM,
            );
            resp.on_hover_text(if i == 0 {
                "Mod wheel (CC 1)"
            } else {
                "Expression (CC 11)"
            });
            x += 34.0;
        }
        let kb = Rect::from_min_max(Pos2::new(x + 6.0, inner.min.y), inner.max);
        self.keyboard(ui, kb);
    }

    fn keyboard(&mut self, ui: &mut Ui, area: Rect) {
        // a band above the keys shows each layer's key range
        let band_h = 10.0;
        let r = Rect::from_min_max(Pos2::new(area.min.x, area.min.y + band_h + 2.0), area.max);
        let whites: Vec<u8> = (LO..=HI).filter(|n| !is_black(*n)).collect();
        let ww = r.width() / whites.len() as f32;
        let bh = r.height() * 0.62;
        let white_rect = |n: u8| -> Rect {
            let i = whites.iter().position(|w| *w == n).unwrap_or(0);
            Rect::from_min_size(
                Pos2::new(r.min.x + i as f32 * ww, r.min.y),
                Vec2::new(ww, r.height()),
            )
        };
        let black_rect = |n: u8| -> Rect {
            let left = white_rect(n - 1);
            Rect::from_center_size(
                Pos2::new(left.max.x, r.min.y + bh * 0.5),
                Vec2::new(ww * 0.62, bh),
            )
        };
        let key_x = |n: u8| -> (f32, f32) {
            let n = n.clamp(LO, HI);
            let k = if is_black(n) {
                black_rect(n)
            } else {
                white_rect(n)
            };
            (k.min.x, k.max.x)
        };
        let resp = ui.interact(r, ui.id().with("keyboard"), Sense::click_and_drag());
        let hit = |pos: Pos2| -> Option<(u8, f32)> {
            if !r.contains(pos) {
                return None;
            }
            for n in LO..=HI {
                if is_black(n) && black_rect(n).contains(pos) {
                    let b = black_rect(n);
                    return Some((n, (pos.y - b.min.y) / b.height()));
                }
            }
            for &n in &whites {
                if white_rect(n).contains(pos) {
                    return Some((n, (pos.y - r.min.y) / r.height()));
                }
            }
            None
        };
        let down = resp.is_pointer_button_down_on();
        let target = if down {
            resp.interact_pointer_pos().and_then(hit)
        } else {
            None
        };
        if target.map(|t| t.0) != self.mouse_note {
            if let Some(old) = self.mouse_note.take() {
                self.shared.send(GuiMsg::Note { note: old, vel: 0 });
            }
            if let Some((n, y)) = target {
                let vel = (30.0 + y.clamp(0.0, 1.0) * 97.0) as u8;
                self.shared.send(GuiMsg::Note { note: n, vel });
                self.mouse_note = Some(n);
            }
        }
        let p = ui.painter_at(area.expand(2.0));
        // layer key ranges
        let n_l = self.cur.layers.len().max(1);
        let lane = band_h / n_l as f32;
        for (li, l) in self.cur.layers.iter().enumerate() {
            let (lo, hi) = (l.p[L::KeyLo as usize] as u8, l.p[L::KeyHi as usize] as u8);
            if lo > hi {
                continue;
            }
            let (x0, _) = key_x(lo.max(LO));
            let (_, x1) = key_x(hi.min(HI));
            let y = area.min.y + li as f32 * lane;
            let silent = self.mute[li] || self.solo.is_some_and(|s| s != li);
            p.rect_filled(
                Rect::from_min_max(Pos2::new(x0, y), Pos2::new(x1, y + (lane - 1.0).max(1.0))),
                CornerRadius::same(1),
                alpha(widgets::layer_color(li), if silent { 0.2 } else { 0.75 }),
            );
        }
        let ks_on = self.cur.global[G::KsOn as usize] > 0.5;
        let ks = self.cur.global[G::KsBase as usize] as u8;
        let held = |n: u8| self.shared.notes[n as usize].load(Relaxed);
        for &n in &whites {
            let k = white_rect(n).shrink2(Vec2::new(0.6, 0.0));
            let v = held(n);
            let is_ks = ks_on && n >= ks && n < ks + 6;
            let base = if is_ks {
                mix(Color32::from_rgb(232, 226, 214), col::GOLD, 0.45)
            } else {
                Color32::from_rgb(222, 226, 234)
            };
            let top = if v > 0 {
                mix(col::TEAL, Color32::WHITE, 0.25)
            } else {
                base
            };
            let bot = if v > 0 {
                col::TEAL
            } else {
                mix(base, Color32::from_rgb(160, 168, 184), 0.5)
            };
            let mut m = egui::Mesh::default();
            m.colored_vertex(k.left_top(), top);
            m.colored_vertex(k.right_top(), top);
            m.colored_vertex(k.right_bottom(), bot);
            m.colored_vertex(k.left_bottom(), bot);
            m.add_triangle(0, 1, 2);
            m.add_triangle(0, 2, 3);
            p.add(Shape::mesh(m));
            p.rect_stroke(
                k,
                CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: 3,
                    se: 3,
                },
                Stroke::new(1.0_f32, Color32::from_rgb(40, 44, 54)),
                StrokeKind::Inside,
            );
            if n % 12 == 0 {
                p.text(
                    Pos2::new(k.center().x, k.max.y - 4.0),
                    Align2::CENTER_BOTTOM,
                    note_name(n),
                    font(9.5),
                    if v > 0 {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(110, 116, 130)
                    },
                );
            }
        }
        for n in (LO..=HI).filter(|n| is_black(*n)) {
            let k = black_rect(n);
            let v = held(n);
            let is_ks = ks_on && n >= ks && n < ks + 6;
            let top = if v > 0 {
                col::TEAL
            } else if is_ks {
                mix(Color32::from_rgb(30, 32, 38), col::GOLD, 0.35)
            } else {
                Color32::from_rgb(34, 38, 48)
            };
            let bot = if v > 0 {
                mix(col::TEAL, Color32::BLACK, 0.4)
            } else {
                Color32::from_rgb(8, 9, 12)
            };
            let cr = CornerRadius {
                nw: 0,
                ne: 0,
                sw: 3,
                se: 3,
            };
            p.rect_filled(
                k.translate(Vec2::new(1.5, 2.0)),
                cr,
                Color32::from_black_alpha(110),
            );
            let mut m = egui::Mesh::default();
            m.colored_vertex(k.left_top(), bot);
            m.colored_vertex(k.right_top(), bot);
            m.colored_vertex(k.right_bottom(), top);
            m.colored_vertex(k.left_bottom(), top);
            m.add_triangle(0, 1, 2);
            m.add_triangle(0, 2, 3);
            p.add(Shape::mesh(m));
            p.rect_stroke(
                k,
                cr,
                Stroke::new(1.0_f32, Color32::from_rgb(4, 4, 6)),
                StrokeKind::Inside,
            );
        }
        // computer-keyboard range
        let q0 = ((self.octave + 1) * 12).clamp(LO as i32, HI as i32) as u8;
        let q1 = ((self.octave + 1) * 12 + 16).clamp(LO as i32, HI as i32) as u8;
        let (qx0, _) = key_x(q0);
        let (_, qx1) = key_x(q1);
        p.line_segment(
            [Pos2::new(qx0, r.max.y + 2.0), Pos2::new(qx1, r.max.y + 2.0)],
            Stroke::new(2.0_f32, alpha(col::GOLD, 0.7)),
        );
        // top shadow
        gradient_rect(
            &p,
            Rect::from_min_size(r.min, Vec2::new(r.width(), 6.0)),
            Color32::from_black_alpha(140),
            Color32::TRANSPARENT,
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.on_hover_text(format!(
            "Click to play (higher on the key = louder). Computer keys A W S E D F T G Y H U J K \
             play from C{} (gold line); Z / X change octave. Bars above: layer key ranges.",
            self.octave
        ));
    }
}
