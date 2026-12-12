//! FX page: the signal flow at a glance and three sub-pages (Space, Color, Dynamics).

use super::*;
use filmsynth_engine::fx::dynamics::{EqBand, ParametricEq};

const DIA: f32 = 34.0;

fn g(x: G) -> Target {
    Target::Global(x as usize)
}

/// (name, sub-page, is a send)
const FLOW: [(&str, usize, bool); 13] = [
    ("Drive", 1, false),
    ("Crusher", 1, false),
    ("EQ", 1, false),
    ("Transient", 2, false),
    ("Flanger", 1, false),
    ("Phaser", 1, false),
    ("Auto-pan", 2, false),
    ("Comp", 2, false),
    ("Chorus", 0, true),
    ("Delay", 0, true),
    ("Reverb", 0, true),
    ("Width", 2, false),
    ("Master", 2, false),
];

impl State {
    pub(super) fn fxpage(&mut self, ui: &mut Ui, r: Rect) {
        let strip = Rect::from_min_size(r.min, Vec2::new(r.width(), 44.0));
        self.flow_strip(ui, strip);
        let tr = Rect::from_min_size(
            Pos2::new(r.min.x, strip.max.y + 10.0),
            Vec2::new(330.0, 26.0),
        );
        let mut c = ui.new_child(UiBuilder::new().max_rect(tr));
        if let Some(i) = widgets::segmented(
            &mut c,
            &["Space", "Color", "Dynamics"],
            self.fx_tab,
            col::TEAL,
            330.0,
            26.0,
        ) {
            self.fx_tab = i;
        }
        let body = Rect::from_min_max(Pos2::new(r.min.x, tr.max.y + 12.0), r.max);
        let c1 = Rect::from_min_size(body.min, Vec2::new(560.0, body.height()));
        let c2 = Rect::from_min_size(
            Pos2::new(c1.max.x + 12.0, body.min.y),
            Vec2::new(290.0, body.height()),
        );
        let c3 = Rect::from_min_max(Pos2::new(c2.max.x + 12.0, body.min.y), body.max);
        let half = |c: Rect, k: usize| {
            let h = (c.height() - 12.0) * 0.5;
            Rect::from_min_size(
                Pos2::new(c.min.x, c.min.y + k as f32 * (h + 12.0)),
                Vec2::new(c.width(), h),
            )
        };
        match self.fx_tab {
            0 => {
                self.reverb_card(ui, c1);
                self.fx_card(
                    ui,
                    c2,
                    "Delay",
                    col::BLUE,
                    &[
                        (
                            "Level",
                            vec![g(G::DlyReturn), g(G::DlyToRev), g(G::DlyMode)],
                        ),
                        ("Time", vec![g(G::DlySync), g(G::DlyTime), g(G::DlyFb)]),
                        (
                            "Tone",
                            vec![g(G::DlyDamp), g(G::DlyHp), g(G::DlySat), g(G::DlyMod)],
                        ),
                    ],
                    "send effect: layers feed it with their delay send",
                );
                self.fx_card(
                    ui,
                    c3,
                    "Chorus",
                    col::VIOLET,
                    &[
                        ("Level", vec![g(G::ChReturn)]),
                        ("Motion", vec![g(G::ChRate), g(G::ChDepth), g(G::ChDelay)]),
                        ("Ensemble", vec![g(G::ChVoices), g(G::ChSpread)]),
                    ],
                    "send effect: layers feed it with their chorus send",
                );
            }
            1 => {
                self.eq_card(ui, c1);
                self.fx_card(
                    ui,
                    half(c2, 0),
                    "Drive",
                    col::AMBER,
                    &[
                        ("", vec![g(G::SatMode), g(G::SatDrive), g(G::SatTone)]),
                        ("", vec![g(G::SatMix), g(G::SatOut)]),
                    ],
                    "",
                );
                self.fx_card(
                    ui,
                    half(c2, 1),
                    "Crusher",
                    col::ROSE,
                    &[("", vec![g(G::BitMix), g(G::BitBits), g(G::BitRate)])],
                    "",
                );
                self.fx_card(
                    ui,
                    half(c3, 0),
                    "Flanger",
                    col::VIOLET,
                    &[
                        ("", vec![g(G::FlMix), g(G::FlRate), g(G::FlDepth)]),
                        ("", vec![g(G::FlFb), g(G::FlDelay)]),
                    ],
                    "",
                );
                self.fx_card(
                    ui,
                    half(c3, 1),
                    "Phaser",
                    col::BLUE,
                    &[
                        ("", vec![g(G::PhMix), g(G::PhRate), g(G::PhDepth)]),
                        ("", vec![g(G::PhFb), g(G::PhCenter), g(G::PhStages)]),
                    ],
                    "",
                );
            }
            _ => {
                self.comp_card(ui, c1);
                self.fx_card(
                    ui,
                    half(c2, 0),
                    "Transient",
                    col::AMBER,
                    &[("", vec![g(G::TrAttack), g(G::TrSustain)])],
                    "",
                );
                self.fx_card(
                    ui,
                    half(c2, 1),
                    "Stereo",
                    col::TEAL,
                    &[("", vec![g(G::WidthAmt), g(G::WidthBass)])],
                    "",
                );
                self.fx_card(
                    ui,
                    half(c3, 0),
                    "Auto-pan",
                    col::VIOLET,
                    &[
                        ("", vec![g(G::PanDepth), g(G::PanRate), g(G::PanSync)]),
                        ("", vec![g(G::PanShape), g(G::PanMode)]),
                    ],
                    "",
                );
                self.fx_card(
                    ui,
                    half(c3, 1),
                    "Master",
                    col::GOLD,
                    &[("", vec![g(G::MasterGain), g(G::Ceiling)])],
                    "then a lookahead limiter",
                );
            }
        }
    }

    fn fx_active(&self, i: usize) -> bool {
        let v = |x: G| self.cur.global[x as usize];
        match i {
            0 => v(G::SatDrive) > 0.0 && v(G::SatMix) > 0.0,
            1 => v(G::BitMix) > 0.0,
            2 => (0..4).any(|k| {
                let b = G::Eq1Type as usize + 4 * k;
                self.cur.global[b] >= 3.0 || self.cur.global[b + 2].abs() > 0.01
            }),
            3 => v(G::TrAttack) != 0.0 || v(G::TrSustain) != 0.0,
            4 => v(G::FlMix) > 0.0,
            5 => v(G::PhMix) > 0.0,
            6 => v(G::PanDepth) > 0.0,
            7 => v(G::CompRatio) > 1.001,
            8 => v(G::ChReturn) > 0.0,
            9 => v(G::DlyReturn) > 0.0,
            10 => v(G::RevReturn) > 0.0,
            11 => v(G::WidthAmt) != 1.0 || v(G::WidthBass) > 0.0,
            _ => true,
        }
    }

    fn flow_strip(&mut self, ui: &mut Ui, r: Rect) {
        let n = FLOW.len() + 1;
        let gap = 10.0;
        let w = (r.width() - gap * (n - 1) as f32) / n as f32;
        let p = ui.painter().clone();
        let at = |k: usize| {
            Rect::from_min_size(
                Pos2::new(r.min.x + k as f32 * (w + gap), r.min.y),
                Vec2::new(w, r.height()),
            )
        };
        let lr = at(0);
        p.rect_filled(lr, CornerRadius::same(8), col::BG1);
        p.text(
            lr.center() - Vec2::new(0.0, 6.0),
            Align2::CENTER_CENTER,
            "Layers",
            bold(12.0),
            col::TEXT,
        );
        p.text(
            lr.center() + Vec2::new(0.0, 9.0),
            Align2::CENTER_CENTER,
            format!("{}", self.cur.layers.len()),
            font(10.0),
            col::DIM,
        );
        for (k, (name, page, send)) in FLOW.iter().enumerate() {
            let br = at(k + 1);
            let on = self.fx_active(k);
            let ac = if *send { col::TEAL } else { col::GOLD };
            let resp = ui.interact(br, ui.id().with(("flow", k)), Sense::click());
            let sel = self.fx_tab == *page;
            p.rect_filled(
                br,
                CornerRadius::same(8),
                if resp.hovered() {
                    col::PANEL_HI
                } else if on {
                    mix(col::BG1, ac, 0.12)
                } else {
                    col::BG1
                },
            );
            p.rect_stroke(
                br,
                CornerRadius::same(8),
                Stroke::new(
                    1.0_f32,
                    if on && sel {
                        alpha(ac, 0.8)
                    } else if on {
                        alpha(ac, 0.4)
                    } else {
                        col::LINE
                    },
                ),
                StrokeKind::Inside,
            );
            p.text(
                br.center() - Vec2::new(0.0, 6.0),
                Align2::CENTER_CENTER,
                *name,
                bold(11.5),
                if on { col::TEXT } else { col::FAINT },
            );
            p.text(
                br.center() + Vec2::new(0.0, 9.0),
                Align2::CENTER_CENTER,
                if *send {
                    "send"
                } else if on {
                    "on"
                } else {
                    "off"
                },
                font(9.5),
                if on { alpha(ac, 0.9) } else { col::FAINT },
            );
            // arrow from the previous block
            let a = Pos2::new(br.min.x - gap + 2.0, br.center().y);
            p.line_segment(
                [a, a + Vec2::new(gap - 4.0, 0.0)],
                Stroke::new(1.0_f32, col::FAINT),
            );
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp
                .on_hover_text(if *send {
                    "Send effect, fed by each layer's send level. Click to edit."
                } else {
                    "Insert effect on the summed layers. Click to edit."
                })
                .clicked()
            {
                self.fx_tab = *page;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn fx_card(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        title: &str,
        accent: Color32,
        groups: &[(&str, Vec<Target>)],
        note: &str,
    ) {
        widgets::card(ui.painter(), r);
        let inner = r.shrink(14.0);
        widgets::caption(ui.painter(), inner.min, title, accent);
        if !note.is_empty() {
            ui.painter().text(
                Pos2::new(inner.min.x, inner.max.y),
                Align2::LEFT_BOTTOM,
                note,
                font(10.5),
                col::FAINT,
            );
        }
        let body = Rect::from_min_max(inner.min + Vec2::new(-4.0, 26.0), inner.max);
        if groups.iter().all(|g| g.0.is_empty()) {
            // untitled rows: one row per group, no headings
            for (k, (_, items)) in groups.iter().enumerate() {
                let rr = Rect::from_min_max(
                    body.min + Vec2::new(0.0, k as f32 * (DIA + 34.0)),
                    body.max,
                );
                self.controls_row(ui, rr, items, DIA, accent);
            }
        } else {
            self.control_groups(ui, body, groups, DIA, accent);
        }
    }

    fn reverb_card(&mut self, ui: &mut Ui, r: Rect) {
        let accent = col::TEAL;
        widgets::card(ui.painter(), r);
        let inner = r.shrink(14.0);
        widgets::caption(ui.painter(), inner.min, "Reverb", accent);
        ui.painter().text(
            Pos2::new(inner.max.x, inner.min.y + 1.0),
            Align2::RIGHT_TOP,
            "16-line FDN  \u{00B7}  send effect",
            font(10.5),
            col::FAINT,
        );
        let gr = Rect::from_min_size(
            inner.min + Vec2::new(0.0, 26.0),
            Vec2::new(inner.width(), 120.0),
        );
        self.rt_graph(ui, gr, accent);
        let body = Rect::from_min_max(Pos2::new(inner.min.x - 4.0, gr.max.y + 12.0), inner.max);
        self.control_groups(
            ui,
            body,
            &[
                ("Level", vec![g(G::RevReturn), g(G::RevPre), g(G::RevWidth)]),
                ("Room", vec![g(G::RevSize), g(G::RevDiff), g(G::RevDecay)]),
                ("Tone", vec![g(G::RevDamp), g(G::RevBass), g(G::RevLow)]),
                (
                    "Motion",
                    vec![g(G::RevModDepth), g(G::RevModRate), g(G::RevShimmer)],
                ),
                ("Hold", vec![g(G::RevFreeze)]),
            ],
            DIA,
            accent,
        );
    }

    /// Decay time by frequency, from the reverb's own loop filters.
    fn rt_graph(&self, ui: &Ui, gr: Rect, accent: Color32) {
        widgets::well(ui.painter(), gr);
        let v = |x: G| self.cur.global[x as usize];
        let (decay, damp, bass) = (v(G::RevDecay), v(G::RevDamp), v(G::RevBass));
        let pts: Vec<(f32, f32)> = (0..120)
            .map(|i| {
                let f = 20.0 * 1000f32.powf(i as f32 / 119.0);
                (f, reverb_rt(decay, damp, bass, f))
            })
            .collect();
        let top = pts.iter().map(|p| p.1).fold(decay, f32::max) * 1.15;
        let p = ui.painter_at(gr);
        let fx = |f: f32| gr.min.x + 8.0 + (gr.width() - 16.0) * ((f / 20.0).log10() / 3.0);
        let fy = |t: f32| gr.max.y - 18.0 - (gr.height() - 34.0) * (t / top).clamp(0.0, 1.0);
        for (f, t) in [(100.0, "100"), (1000.0, "1k"), (10000.0, "10k")] {
            p.line_segment(
                [
                    Pos2::new(fx(f), gr.min.y),
                    Pos2::new(fx(f), gr.max.y - 16.0),
                ],
                Stroke::new(1.0_f32, alpha(col::LINE, 0.6)),
            );
            p.text(
                Pos2::new(fx(f), gr.max.y - 3.0),
                Align2::CENTER_BOTTOM,
                t,
                font(9.5),
                col::FAINT,
            );
        }
        let line: Vec<Pos2> = pts.iter().map(|(f, t)| Pos2::new(fx(*f), fy(*t))).collect();
        let mut m = egui::Mesh::default();
        for (i, q) in line.iter().enumerate() {
            m.colored_vertex(*q, alpha(accent, 0.22));
            m.colored_vertex(Pos2::new(q.x, gr.max.y - 18.0), alpha(accent, 0.0));
            if i > 0 {
                let k = (i * 2) as u32;
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k + 1, k);
            }
        }
        p.add(egui::Shape::mesh(m));
        p.add(egui::Shape::line(line, Stroke::new(1.8_f32, accent)));
        let label = |f: f32| {
            let t = reverb_rt(decay, damp, bass, f);
            if t >= 10.0 {
                format!("{t:.0} s")
            } else {
                format!("{t:.1} s")
            }
        };
        p.text(
            gr.min + Vec2::new(8.0, 6.0),
            Align2::LEFT_TOP,
            format!(
                "Decay  \u{00B7}  125 Hz {}  \u{00B7}  1 kHz {}  \u{00B7}  8 kHz {}",
                label(125.0),
                label(1000.0),
                label(8000.0)
            ),
            font(11.0),
            col::DIM,
        );
        if v(G::RevFreeze) > 0.5 {
            p.text(
                gr.right_top() + Vec2::new(-8.0, 6.0),
                Align2::RIGHT_TOP,
                "FROZEN",
                bold(11.0),
                col::TEAL,
            );
        }
    }

    fn eq_card(&mut self, ui: &mut Ui, r: Rect) {
        let accent = col::GOLD;
        widgets::card(ui.painter(), r);
        let inner = r.shrink(14.0);
        widgets::caption(ui.painter(), inner.min, "Equaliser", accent);
        ui.painter().text(
            Pos2::new(inner.max.x, inner.min.y + 1.0),
            Align2::RIGHT_TOP,
            "drag the points  \u{00B7}  scroll over a point for Q",
            font(10.5),
            col::FAINT,
        );
        let gr = Rect::from_min_size(
            inner.min + Vec2::new(0.0, 26.0),
            Vec2::new(inner.width(), 170.0),
        );
        self.eq_graph(ui, gr, accent);
        let body = Rect::from_min_max(Pos2::new(inner.min.x - 4.0, gr.max.y + 12.0), inner.max);
        let band = |k: usize| {
            let b = G::Eq1Type as usize + 4 * k;
            (0..4).map(|j| Target::Global(b + j)).collect::<Vec<_>>()
        };
        self.control_groups(
            ui,
            body,
            &[
                ("Band 1", band(0)),
                ("Band 2", band(1)),
                ("Band 3", band(2)),
                ("Band 4", band(3)),
            ],
            DIA,
            accent,
        );
    }

    fn eq_graph(&mut self, ui: &mut Ui, gr: Rect, accent: Color32) {
        widgets::well(ui.painter(), gr);
        let gl = self.cur.global;
        let bands: [EqBand; 4] = std::array::from_fn(|k| {
            let b = G::Eq1Type as usize + 4 * k;
            EqBand {
                ty: gl[b] as usize,
                freq: gl[b + 1],
                gain_db: gl[b + 2],
                q: gl[b + 3],
            }
        });
        let key: Vec<f32> = gl[G::Eq1Type as usize..G::Eq4Q as usize + 1].to_vec();
        let curve = self
            .eq_curve
            .get(&key, || {
                let mut eq = ParametricEq::new(48000.0);
                response_db(48000.0, |x| {
                    let mut r = [0.0f32; 32];
                    let r = &mut r[..x.len()];
                    r.copy_from_slice(x);
                    eq.process(&bands, x, r);
                })
            })
            .to_vec();
        let p = ui.painter_at(gr);
        let fx = |f: f32| gr.min.x + 8.0 + (gr.width() - 16.0) * ((f / 20.0).log10() / 3.0);
        let ffx = |x: f32| {
            20.0 * 1000f32.powf(((x - gr.min.x - 8.0) / (gr.width() - 16.0)).clamp(0.0, 1.0) * 3.0)
        };
        let range = 18.0;
        let fy =
            |db: f32| gr.center().y - (gr.height() * 0.5 - 12.0) * (db / range).clamp(-1.2, 1.2);
        for db in [-12.0, 0.0, 12.0] {
            p.line_segment(
                [Pos2::new(gr.min.x, fy(db)), Pos2::new(gr.max.x, fy(db))],
                Stroke::new(1.0_f32, alpha(col::LINE, if db == 0.0 { 1.0 } else { 0.5 })),
            );
            p.text(
                Pos2::new(gr.min.x + 4.0, fy(db) - 1.0),
                Align2::LEFT_BOTTOM,
                format!("{db:+.0}"),
                font(9.0),
                col::FAINT,
            );
        }
        for (f, t) in [(100.0, "100"), (1000.0, "1k"), (10000.0, "10k")] {
            p.line_segment(
                [Pos2::new(fx(f), gr.min.y), Pos2::new(fx(f), gr.max.y)],
                Stroke::new(1.0_f32, alpha(col::LINE, 0.5)),
            );
            p.text(
                Pos2::new(fx(f) + 3.0, gr.max.y - 3.0),
                Align2::LEFT_BOTTOM,
                t,
                font(9.5),
                col::FAINT,
            );
        }
        let line: Vec<Pos2> = curve
            .iter()
            .enumerate()
            .map(|(i, db)| {
                Pos2::new(
                    fx(20.0 * 1000f32.powf(i as f32 / (curve.len() - 1) as f32)),
                    fy(*db),
                )
            })
            .collect();
        let mut m = egui::Mesh::default();
        for (i, q) in line.iter().enumerate() {
            m.colored_vertex(*q, alpha(accent, 0.2));
            m.colored_vertex(Pos2::new(q.x, fy(0.0)), alpha(accent, 0.02));
            if i > 0 {
                let k = (i * 2) as u32;
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k + 1, k);
            }
        }
        p.add(egui::Shape::mesh(m));
        p.add(egui::Shape::line(line, Stroke::new(1.8_f32, accent)));
        for (k, b) in bands.iter().enumerate() {
            let base = G::Eq1Type as usize + 4 * k;
            let cut = b.ty >= 3;
            let pos = Pos2::new(fx(b.freq), fy(if cut { 0.0 } else { b.gain_db }));
            let id = ui.id().with(("eq-pt", k));
            let resp = ui.interact(
                Rect::from_center_size(pos, Vec2::splat(18.0)),
                id,
                Sense::drag(),
            );
            let hot = resp.hovered() || resp.dragged();
            let c = MACRO_COLORS[(k * 2 + 1) % 8];
            ui.painter().circle_filled(
                pos,
                if hot { 8.0 } else { 6.5 },
                if hot { c } else { alpha(c, 0.8) },
            );
            ui.painter().text(
                pos,
                Align2::CENTER_CENTER,
                format!("{}", k + 1),
                bold(10.0),
                col::BG0,
            );
            if hot {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                let d = &GLOBAL_PARAMS[base];
                ui.painter().text(
                    Pos2::new(
                        pos.x.clamp(gr.min.x + 70.0, gr.max.x - 70.0),
                        gr.min.y + 4.0,
                    ),
                    Align2::CENTER_TOP,
                    format!(
                        "{}  \u{00B7}  {}  \u{00B7}  {}  \u{00B7}  Q {:.2}",
                        fmt_param(d, gl[base]),
                        fmt_param(&GLOBAL_PARAMS[base + 1], b.freq),
                        fmt_param(&GLOBAL_PARAMS[base + 2], b.gain_db),
                        b.q
                    ),
                    bold(11.0),
                    Color32::WHITE,
                );
                let s = ui.input(|i| i.raw_scroll_delta.y);
                if s != 0.0 {
                    let dq = &GLOBAL_PARAMS[base + 3];
                    self.set_global(base + 3, dq.denorm(dq.norm(b.q) + s.signum() * 0.03));
                }
            }
            if resp.dragged() {
                if let Some(pp) = resp.interact_pointer_pos() {
                    self.set_global(base + 1, ffx(pp.x));
                    if !cut {
                        let db = (gr.center().y - pp.y) / (gr.height() * 0.5 - 12.0) * range;
                        self.set_global(base + 2, db);
                    }
                }
            }
        }
    }

    fn comp_card(&mut self, ui: &mut Ui, r: Rect) {
        let accent = col::AMBER;
        widgets::card(ui.painter(), r);
        let inner = r.shrink(14.0);
        widgets::caption(ui.painter(), inner.min, "Compressor", accent);
        let gr = Rect::from_min_size(inner.min + Vec2::new(0.0, 30.0), Vec2::splat(190.0));
        widgets::well(ui.painter(), gr);
        let v = |x: G| self.cur.global[x as usize];
        let (t, ratio, knee, makeup) = (
            v(G::CompThresh),
            v(G::CompRatio),
            v(G::CompKnee),
            v(G::CompMakeup),
        );
        let curve = |x: f32| {
            let o = if knee > 0.0 && (x - t).abs() <= knee * 0.5 {
                x + (1.0 / ratio - 1.0) * (x - t + knee * 0.5).powi(2) / (2.0 * knee)
            } else if x > t {
                t + (x - t) / ratio
            } else {
                x
            };
            o + makeup
        };
        let p = ui.painter_at(gr);
        let map = |db: f32, lo: f32| (db + 60.0) / 60.0 * (gr.width() - 16.0) + lo;
        let pt = |x: f32, y: f32| {
            Pos2::new(
                map(x, gr.min.x + 8.0),
                gr.max.y - 8.0 - (map(y, 0.0)).clamp(0.0, gr.height() - 16.0),
            )
        };
        p.line_segment(
            [pt(-60.0, -60.0), pt(0.0, 0.0)],
            Stroke::new(1.0_f32, alpha(col::LINE, 0.9)),
        );
        if t > -60.0 {
            p.line_segment(
                [pt(t, -60.0), pt(t, 0.0)],
                Stroke::new(1.0_f32, alpha(accent, 0.25)),
            );
        }
        let pts: Vec<Pos2> = (0..=120)
            .map(|i| {
                let x = -60.0 + i as f32 * 0.5;
                pt(x, curve(x))
            })
            .collect();
        p.add(egui::Shape::line(pts, Stroke::new(2.0_f32, accent)));
        p.text(
            gr.min + Vec2::new(8.0, 6.0),
            Align2::LEFT_TOP,
            "input vs output level",
            font(10.0),
            col::FAINT,
        );
        if ratio <= 1.001 {
            p.text(
                gr.center(),
                Align2::CENTER_CENTER,
                "off (ratio 1:1)",
                font(11.0),
                col::DIM,
            );
        }
        let body = Rect::from_min_max(Pos2::new(gr.max.x + 14.0, inner.min.y + 26.0), inner.max);
        self.control_groups(
            ui,
            body,
            &[
                (
                    "Threshold",
                    vec![g(G::CompThresh), g(G::CompRatio), g(G::CompKnee)],
                ),
                ("Timing", vec![g(G::CompAttack), g(G::CompRelease)]),
                ("Output", vec![g(G::CompMakeup), g(G::CompMix)]),
            ],
            DIA,
            accent,
        );
    }
}

/// Reverb decay time (s) at `f`, from the loop filters the reverb designs for a representative
/// line (see `fx::reverb`): the line gain, a one-pole HF damper solved for the 8 kHz target and
/// a 250 Hz low shelf for the bass decay.
fn reverb_rt(decay: f32, damp: f32, bass: f32, f: f32) -> f32 {
    use std::f32::consts::TAU;
    let sr = 48000.0f32;
    let loop_s = 0.06f32;
    let decay = decay.max(0.1);
    let g = 10.0f32.powf(-3.0 * loop_s / decay);
    let hf_ratio = (0.92 * (1.0 - 0.95 * damp.clamp(0.0, 1.0).powf(0.75))).max(0.04);
    let cos_w = (TAU * 8000.0 / sr).cos();
    let a = g.powf(2.0 * (1.0 / hf_ratio - 1.0));
    let pd = if a >= 0.9999 {
        0.0
    } else {
        let b = 1.0 - a * cos_w;
        let c = 1.0 - a;
        ((b - (b * b - c * c).max(0.0).sqrt()) / c).clamp(0.0, 0.995)
    };
    let bass_k = 1.0 - (-TAU * 250.0 / sr).exp();
    let g_lo = 10.0f32.powf(-3.0 * loop_s / (decay * bass.clamp(0.1, 4.0)));
    let bb = g_lo / g - 1.0;
    // complex response of (1-p)/(1-p z^-1) + bb * k/(1-(1-k) z^-1) at f
    let w = TAU * f / sr;
    let (c, s) = (w.cos(), -w.sin());
    let one_pole = |num: f32, pole: f32| {
        // num / (1 - pole * e^{-jw})
        let (dr, di) = (1.0 - pole * c, -pole * s);
        let d2 = dr * dr + di * di;
        (num * dr / d2, -num * di / d2)
    };
    let (ar, ai) = one_pole(1.0 - pd, pd);
    let (br, bi) = one_pole(bass_k, 1.0 - bass_k);
    let mag = ((ar + bb * br).powi(2) + (ai + bb * bi).powi(2)).sqrt() * g;
    if mag >= 1.0 {
        return 999.0;
    }
    -3.0 * loop_s / mag.log10()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverb_rt_follows_the_controls() {
        // mid band equals the decay setting, damping shortens the top, bass decay scales the bottom
        assert!((reverb_rt(6.0, 0.4, 1.0, 1000.0) - 6.0).abs() < 0.8);
        assert!(reverb_rt(6.0, 0.8, 1.0, 8000.0) < reverb_rt(6.0, 0.2, 1.0, 8000.0) * 0.6);
        assert!(
            (reverb_rt(6.0, 0.4, 2.0, 40.0) / reverb_rt(6.0, 0.4, 1.0, 40.0) - 2.0).abs() < 0.2
        );
    }
}
