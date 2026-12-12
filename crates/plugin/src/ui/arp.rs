//! ARP page: arpeggiator / pulse sequencer settings and the 16-step grid.

use super::*;

const LABEL_W: f32 = 74.0;

impl State {
    pub(super) fn arp(&mut self, ui: &mut Ui, r: Rect) {
        let accent = col::TEAL;
        let top = Rect::from_min_size(r.min, Vec2::new(r.width(), 128.0));
        widgets::card(ui.painter(), top);
        let inner = top.shrink(14.0);
        widgets::caption(ui.painter(), inner.min, "Sequencer", accent);
        let mode = self.cur.global[G::ArpOn as usize] as usize;
        let sr = Rect::from_min_size(inner.min + Vec2::new(0.0, 28.0), Vec2::new(250.0, 28.0));
        let mut c = ui.new_child(UiBuilder::new().max_rect(sr));
        if let Some(i) = widgets::segmented(
            &mut c,
            &["Off", "Arpeggio", "Pulse"],
            mode,
            accent,
            250.0,
            28.0,
        ) {
            self.set_global(G::ArpOn as usize, i as f32);
        }
        let help = match mode {
            1 => "Held notes play one at a time in the pattern order, on the step grid below.",
            2 => "Held chords repeat on every active step: rhythmic ostinato pulses.",
            _ => {
                "Off: notes play as you hold them. Choose Arpeggio or Pulse to drive the step grid."
            }
        };
        let g = ui.fonts(|f| f.layout(help.to_string(), font(11.5), col::DIM, 250.0));
        ui.painter()
            .galley(sr.left_bottom() + Vec2::new(0.0, 8.0), g, col::DIM);
        let kr = Rect::from_min_max(Pos2::new(sr.max.x + 24.0, inner.min.y + 4.0), inner.max);
        let t = |x: G| Target::Global(x as usize);
        self.controls_row(
            ui,
            kr,
            &[
                t(G::ArpMode),
                t(G::ArpRate),
                t(G::ArpOct),
                t(G::ArpGate),
                t(G::ArpSwing),
                t(G::ArpSteps),
                t(G::ArpLatch),
                t(G::ArpHuman),
                t(G::ArpVel),
                t(G::Bpm),
            ],
            44.0,
            accent,
        );
        let grid = Rect::from_min_max(Pos2::new(r.min.x, top.max.y + 12.0), r.max);
        self.step_grid(ui, grid, accent);
    }

    fn step_grid(&mut self, ui: &mut Ui, r: Rect, accent: Color32) {
        widgets::card(ui.painter(), r);
        let inner = r.shrink(14.0);
        widgets::caption(ui.painter(), inner.min, "Steps", accent);
        ui.painter().text(
            Pos2::new(inner.max.x, inner.min.y + 1.0),
            Align2::RIGHT_TOP,
            "drag the bars  \u{00B7}  double-click to reset  \u{00B7}  drag the transpose up / down",
            font(10.5),
            col::FAINT,
        );
        let steps = self.cur.global[G::ArpSteps as usize] as usize;
        let running = self.cur.global[G::ArpOn as usize] > 0.5;
        let play = self.shared.arp_step.load(Relaxed);
        let gap = 6.0;
        let x0 = inner.min.x + LABEL_W;
        let w = (inner.max.x - x0 - gap * 15.0) / 16.0;
        let y0 = inner.min.y + 28.0;
        // rows: (label, height)
        let rows = [
            ("", 18.0),
            ("Play", 24.0),
            ("Velocity", 96.0),
            ("Gate", 56.0),
            ("Chance", 48.0),
            ("Transpose", 26.0),
            ("Tie", 22.0),
        ];
        let mut ys = vec![y0];
        for (_, h) in rows {
            let last = *ys.last().unwrap();
            ys.push(last + h + 8.0);
        }
        for (k, (name, h)) in rows.iter().enumerate() {
            ui.painter().text(
                Pos2::new(inner.min.x, ys[k] + h * 0.5),
                Align2::LEFT_CENTER,
                *name,
                bold(11.5),
                col::DIM,
            );
        }
        for i in 0..16 {
            let s = self.cur.arp_steps[i];
            let x = x0 + i as f32 * (w + gap);
            let col_r = Rect::from_min_max(
                Pos2::new(x - 2.0, ys[0] - 4.0),
                Pos2::new(x + w + 2.0, ys[7] - 4.0),
            );
            let in_range = i < steps;
            let now = running && play == i as i32;
            let p = ui.painter().clone();
            if now {
                p.rect_filled(col_r, CornerRadius::same(6), alpha(accent, 0.12));
                p.rect_stroke(
                    col_r,
                    CornerRadius::same(6),
                    Stroke::new(1.0_f32, alpha(accent, 0.6)),
                    StrokeKind::Inside,
                );
            } else if i % 4 == 0 {
                p.rect_filled(col_r, CornerRadius::same(6), alpha(col::BG1, 0.5));
            }
            let fade = if in_range { 1.0 } else { 0.35 };
            p.text(
                Pos2::new(x + w * 0.5, ys[0] + 9.0),
                Align2::CENTER_CENTER,
                format!("{}", i + 1),
                bold(11.0),
                alpha(if now { accent } else { col::DIM }, fade),
            );
            let mut next = s;
            // play toggle
            let pr = Rect::from_min_size(Pos2::new(x, ys[1]), Vec2::new(w, rows[1].1));
            let presp = ui.interact(pr, ui.id().with(("st-on", i)), Sense::click());
            p.rect_filled(
                pr,
                CornerRadius::same(5),
                if s.on {
                    alpha(accent, 0.55 * fade)
                } else if presp.hovered() {
                    col::PANEL_HI
                } else {
                    col::BG1
                },
            );
            p.rect_stroke(
                pr,
                CornerRadius::same(5),
                Stroke::new(1.0_f32, if s.on { alpha(accent, fade) } else { col::LINE }),
                StrokeKind::Inside,
            );
            if presp.clicked() {
                next.on = !s.on;
            }
            // bars
            let bar = |ui: &mut Ui,
                       k: usize,
                       v: f32,
                       lo: f32,
                       hi: f32,
                       def: f32,
                       c: Color32,
                       txt: String|
             -> Option<f32> {
                let br = Rect::from_min_size(Pos2::new(x, ys[k]), Vec2::new(w, rows[k].1));
                let resp = ui.interact(br, ui.id().with(("st-bar", i, k)), Sense::click_and_drag());
                let t = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
                let p = ui.painter();
                p.rect_filled(br, CornerRadius::same(4), col::BG1);
                let fill =
                    Rect::from_min_max(Pos2::new(br.min.x, br.max.y - br.height() * t), br.max);
                let a = if s.on { 0.75 } else { 0.25 } * fade;
                p.rect_filled(
                    fill,
                    CornerRadius::same(4),
                    alpha(
                        c,
                        a * if resp.hovered() || resp.dragged() {
                            1.0
                        } else {
                            0.8
                        },
                    ),
                );
                if resp.hovered() || resp.dragged() {
                    p.text(
                        br.center_top() + Vec2::new(0.0, 3.0),
                        Align2::CENTER_TOP,
                        txt,
                        bold(10.5),
                        Color32::WHITE,
                    );
                }
                if resp.double_clicked() {
                    return Some(def);
                }
                if resp.dragged() || resp.clicked() {
                    if let Some(pp) = resp.interact_pointer_pos() {
                        let t = ((br.max.y - pp.y) / br.height()).clamp(0.0, 1.0);
                        return Some(lo + t * (hi - lo));
                    }
                }
                None
            };
            if let Some(v) = bar(
                ui,
                2,
                s.vel,
                0.0,
                1.5,
                1.0,
                accent,
                format!("{:.0}%", s.vel * 100.0),
            ) {
                next.vel = v;
            }
            if let Some(v) = bar(
                ui,
                3,
                s.gate,
                0.05,
                2.0,
                1.0,
                col::GOLD,
                format!("{:.0}%", s.gate * 100.0),
            ) {
                next.gate = v;
            }
            if let Some(v) = bar(
                ui,
                4,
                s.prob,
                0.0,
                1.0,
                1.0,
                col::VIOLET,
                format!("{:.0}%", s.prob * 100.0),
            ) {
                next.prob = v;
            }
            // transpose: drag vertically
            let tr = Rect::from_min_size(Pos2::new(x, ys[5]), Vec2::new(w, rows[5].1));
            let tresp = ui.interact(tr, ui.id().with(("st-tr", i)), Sense::click_and_drag());
            p.rect_filled(
                tr,
                CornerRadius::same(5),
                if tresp.hovered() || tresp.dragged() {
                    col::PANEL_HI
                } else {
                    col::BG1
                },
            );
            p.text(
                tr.center(),
                Align2::CENTER_CENTER,
                if s.transpose == 0 {
                    "0".to_string()
                } else {
                    format!("{:+}", s.transpose)
                },
                bold(12.0),
                alpha(
                    if s.transpose != 0 {
                        col::TEXT
                    } else {
                        col::FAINT
                    },
                    fade,
                ),
            );
            if tresp.hovered() || tresp.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
            }
            if tresp.dragged() {
                let id = ui.id().with(("st-tr-acc", i));
                let acc: f32 = ui.data(|d| d.get_temp(id).unwrap_or(0.0)) - tresp.drag_delta().y;
                let steps_moved = (acc / 8.0).trunc();
                ui.data_mut(|d| d.insert_temp(id, acc - steps_moved * 8.0));
                if steps_moved != 0.0 {
                    next.transpose = (s.transpose as f32 + steps_moved).clamp(-48.0, 48.0) as i8;
                }
            }
            if tresp.double_clicked() {
                next.transpose = 0;
            }
            // tie
            let er = Rect::from_min_size(Pos2::new(x, ys[6]), Vec2::new(w, rows[6].1));
            let eresp = ui.interact(er, ui.id().with(("st-tie", i)), Sense::click());
            p.rect_filled(
                er,
                CornerRadius::same(5),
                if s.tie {
                    alpha(col::GOLD, 0.45 * fade)
                } else if eresp.hovered() {
                    col::PANEL_HI
                } else {
                    col::BG1
                },
            );
            if s.tie {
                p.text(
                    er.center(),
                    Align2::CENTER_CENTER,
                    "TIE",
                    bold(9.5),
                    Color32::WHITE,
                );
            }
            if eresp
                .on_hover_text("Tie: hold into the next step")
                .clicked()
            {
                next.tie = !s.tie;
            }
            if next != s {
                self.set_arp_step(i, next);
            }
        }
    }
}
