//! EDIT page: layer strip (select, mute / solo, add / duplicate / delete / rename) and the
//! oscillator, filter, envelope, LFO and voice cards of the selected layer.

use super::*;
use filmsynth_engine::filter::{Filter2, VoiceFilter};
use filmsynth_engine::modulation::lfo::Lfo;
use filmsynth_engine::osc::fm::{CARRIERS, MODS};
use filmsynth_engine::preset::ARTICULATION_NAMES;
use filmsynth_engine::synth::MAX_MACRO_MAPS;

const DIA: f32 = 34.0;

fn lt(li: usize, l: L) -> Target {
    Target::Layer(li, l as usize)
}

impl State {
    pub(super) fn edit(&mut self, ui: &mut Ui, r: Rect) {
        let strip = Rect::from_min_size(r.min, Vec2::new(r.width(), 36.0));
        self.layer_strip(ui, strip);
        let li = self.sel_layer.min(self.cur.layers.len() - 1);
        let accent = widgets::layer_color(li);
        let top = strip.max.y + 10.0;
        let row_h = (r.max.y - top - 12.0) / 2.0;
        let osc = Rect::from_min_size(Pos2::new(r.min.x, top), Vec2::new(640.0, row_h));
        let filt = Rect::from_min_max(
            Pos2::new(osc.max.x + 12.0, top),
            Pos2::new(r.max.x, top + row_h),
        );
        let y2 = top + row_h + 12.0;
        let env = Rect::from_min_size(Pos2::new(r.min.x, y2), Vec2::new(400.0, row_h));
        let lfo = Rect::from_min_size(Pos2::new(env.max.x + 12.0, y2), Vec2::new(360.0, row_h));
        let voice =
            Rect::from_min_max(Pos2::new(lfo.max.x + 12.0, y2), Pos2::new(r.max.x, r.max.y));
        self.osc_card(ui, osc, li, accent);
        self.filter_card(ui, filt, li);
        self.env_card(ui, env, li);
        self.lfo_card(ui, lfo, li);
        self.voice_card(ui, voice, li);
    }

    // ------------------------------------------------------------------------------ layers

    fn layer_strip(&mut self, ui: &mut Ui, r: Rect) {
        let n = self.cur.layers.len();
        let tools_w = 262.0;
        let w = ((r.width() - tools_w) / n as f32 - 6.0).min(196.0);
        let mut action: Option<(&str, usize)> = None;
        for li in 0..n {
            let cr = Rect::from_min_size(
                Pos2::new(r.min.x + li as f32 * (w + 6.0), r.min.y),
                Vec2::new(w, r.height()),
            );
            let c = widgets::layer_color(li);
            let sel = li == self.sel_layer;
            let resp = ui.interact(cr, ui.id().with(("layer-chip", li)), Sense::click());
            let silent = self.mute[li] || self.solo.is_some_and(|s| s != li);
            let p = ui.painter();
            p.rect_filled(
                cr,
                CornerRadius::same(8),
                if sel {
                    mix(col::BG1, c, 0.16)
                } else if resp.hovered() {
                    col::PANEL_HI
                } else {
                    col::BG1
                },
            );
            p.rect_stroke(
                cr,
                CornerRadius::same(8),
                Stroke::new(1.0_f32, if sel { alpha(c, 0.85) } else { col::LINE }),
                StrokeKind::Inside,
            );
            p.rect_filled(
                Rect::from_min_size(
                    cr.min + Vec2::new(6.0, 8.0),
                    Vec2::new(3.0, cr.height() - 16.0),
                ),
                CornerRadius::same(1),
                if silent { col::FAINT } else { c },
            );
            let mode =
                (self.cur.layers[li].p[L::OscMode as usize] as usize).min(OSC_MODES.len() - 1);
            let renaming = matches!(&self.rename, Some((i, _)) if *i == li);
            if !renaming {
                let clip = p.with_clip_rect(cr.with_max_x(cr.max.x - 52.0));
                clip.text(
                    Pos2::new(cr.min.x + 16.0, cr.center().y - 1.0),
                    Align2::LEFT_BOTTOM,
                    format!("{}  {}", li + 1, self.cur.layers[li].name),
                    bold(12.5),
                    if silent {
                        col::FAINT
                    } else if sel {
                        Color32::WHITE
                    } else {
                        col::TEXT
                    },
                );
                clip.text(
                    Pos2::new(cr.min.x + 16.0, cr.center().y + 1.0),
                    Align2::LEFT_TOP,
                    widgets::spaced(OSC_MODES[mode]),
                    font(9.0),
                    alpha(c, if silent { 0.4 } else { 0.9 }),
                );
            }
            // mute / solo
            for (k, (t, on, ac)) in [
                ("M", self.mute[li], col::ROSE),
                ("S", self.solo == Some(li), col::GOLD),
            ]
            .into_iter()
            .enumerate()
            {
                let br = Rect::from_center_size(
                    Pos2::new(cr.max.x - 40.0 + k as f32 * 22.0, cr.center().y),
                    Vec2::splat(19.0),
                );
                let bresp = ui.interact(br, ui.id().with(("ms", li, k)), Sense::click());
                let p = ui.painter();
                p.rect_filled(
                    br,
                    CornerRadius::same(4),
                    if on {
                        alpha(ac, 0.3)
                    } else if bresp.hovered() {
                        col::PANEL_HI
                    } else {
                        col::BG0
                    },
                );
                p.rect_stroke(
                    br,
                    CornerRadius::same(4),
                    Stroke::new(1.0_f32, if on { ac } else { col::LINE }),
                    StrokeKind::Inside,
                );
                p.text(
                    br.center(),
                    Align2::CENTER_CENTER,
                    t,
                    bold(10.5),
                    if on { Color32::WHITE } else { col::DIM },
                );
                let bresp = bresp.on_hover_text(if k == 0 {
                    "Mute this layer (not saved with the preset)"
                } else {
                    "Solo this layer (not saved with the preset)"
                });
                if bresp.clicked() {
                    if k == 0 {
                        self.set_mute(li, !self.mute[li]);
                    } else {
                        self.set_solo(if self.solo == Some(li) {
                            None
                        } else {
                            Some(li)
                        });
                    }
                }
            }
            if renaming {
                let id = ui.id().with(("rename", li));
                let tr = Rect::from_min_max(
                    cr.min + Vec2::new(14.0, 6.0),
                    Pos2::new(cr.max.x - 52.0, cr.max.y - 6.0),
                );
                let mut text = self
                    .rename
                    .as_ref()
                    .map(|r| r.1.clone())
                    .unwrap_or_default();
                let te = ui.put(
                    tr,
                    egui::TextEdit::singleline(&mut text)
                        .id(id)
                        .font(bold(12.5))
                        .margin(Vec2::new(4.0, 2.0)),
                );
                if let Some(rn) = self.rename.as_mut() {
                    rn.1 = text;
                }
                if te.lost_focus() {
                    let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
                    if let Some((i, name)) = self.rename.take() {
                        let name = name.trim().to_string();
                        if !cancel && !name.is_empty() && name != self.cur.layers[i].name {
                            self.cur.layers[i].name = name;
                            self.touch();
                        }
                    }
                } else if !te.has_focus() {
                    te.request_focus();
                }
            }
            let resp =
                resp.on_hover_text("Click to edit, double-click to rename, right-click for more");
            if resp.clicked() {
                self.sel_layer = li;
            }
            if resp.double_clicked() {
                self.rename = Some((li, self.cur.layers[li].name.clone()));
            }
            resp.context_menu(|ui| {
                if ui.button("Rename").clicked() {
                    action = Some(("rename", li));
                    ui.close_menu();
                }
                if ui.button("Duplicate").clicked() {
                    action = Some(("dup", li));
                    ui.close_menu();
                }
                if ui.button("Delete").clicked() {
                    action = Some(("del", li));
                    ui.close_menu();
                }
            });
        }
        // tools
        let tr = Rect::from_min_max(Pos2::new(r.max.x - tools_w + 10.0, r.min.y), r.max);
        let mut tui = ui.new_child(
            UiBuilder::new()
                .max_rect(tr)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        tui.spacing_mut().item_spacing.x = 6.0;
        let sel = self.sel_layer;
        if widgets::pill_h(&mut tui, "Delete", false, col::ROSE, 70.0, 28.0)
            .on_hover_text("Delete the selected layer")
            .clicked()
        {
            action = Some(("del", sel));
        }
        if widgets::pill_h(&mut tui, "Duplicate", false, col::GOLD, 84.0, 28.0)
            .on_hover_text("Copy the selected layer, with its macro assignments")
            .clicked()
        {
            action = Some(("dup", sel));
        }
        if widgets::pill_h(&mut tui, "+ Layer", false, col::GOLD, 76.0, 28.0)
            .on_hover_text(format!("Add a layer (up to {MAX_LAYERS})"))
            .clicked()
        {
            action = Some(("add", sel));
        }
        match action {
            Some(("rename", li)) => self.rename = Some((li, self.cur.layers[li].name.clone())),
            Some(("dup", li)) => self.duplicate_layer(li),
            Some(("del", li)) => self.delete_layer(li),
            Some(("add", _)) => self.add_layer(),
            _ => {}
        }
    }

    fn add_layer(&mut self) {
        let n = self.cur.layers.len();
        if n >= MAX_LAYERS {
            self.flash(format!("A preset holds up to {MAX_LAYERS} layers"));
            return;
        }
        self.structural(|p| {
            p.add_layer(&format!("Layer {}", n + 1));
        });
        self.sel_layer = n;
    }

    fn duplicate_layer(&mut self, li: usize) {
        if self.cur.layers.len() >= MAX_LAYERS {
            self.flash(format!("A preset holds up to {MAX_LAYERS} layers"));
            return;
        }
        let at = li as i8 + 1;
        self.structural(|p| {
            let mut l = p.layers[li].clone();
            l.name = format!("{} copy", l.name);
            p.layers.insert(li + 1, l);
            for m in p.macro_maps.iter_mut() {
                if m.layer >= at {
                    m.layer += 1;
                }
            }
            let copies: Vec<MacroMap> = p
                .macro_maps
                .iter()
                .filter(|m| m.layer == li as i8)
                .map(|m| MacroMap { layer: at, ..*m })
                .collect();
            let room = MAX_MACRO_MAPS.saturating_sub(p.macro_maps.len());
            p.macro_maps.extend(copies.into_iter().take(room));
            for a in p.articulations.iter_mut() {
                for o in a.overrides.iter_mut() {
                    if o.layer >= at {
                        o.layer += 1;
                    }
                }
                let copies: Vec<_> = a
                    .overrides
                    .iter()
                    .filter(|o| o.layer == li as i8)
                    .map(|o| filmsynth_engine::preset::ArtOverride { layer: at, ..*o })
                    .collect();
                a.overrides.extend(copies);
            }
        });
        self.sel_layer = li + 1;
    }

    fn delete_layer(&mut self, li: usize) {
        if self.cur.layers.len() <= 1 {
            self.flash("A preset needs at least one layer");
            return;
        }
        let l = li as i8;
        self.structural(|p| {
            p.layers.remove(li);
            p.macro_maps.retain(|m| m.layer != l);
            for m in p.macro_maps.iter_mut() {
                if m.layer > l {
                    m.layer -= 1;
                }
            }
            for a in p.articulations.iter_mut() {
                a.overrides.retain(|o| o.layer != l);
                for o in a.overrides.iter_mut() {
                    if o.layer > l {
                        o.layer -= 1;
                    }
                }
            }
        });
    }

    // ------------------------------------------------------------------------------ oscillator

    fn osc_card(&mut self, ui: &mut Ui, r: Rect, li: usize, accent: Color32) {
        widgets::card(ui.painter(), r);
        let inner = r.shrink2(Vec2::new(14.0, 14.0));
        widgets::caption(ui.painter(), inner.min, "Oscillator", accent);
        let mode = (self.cur.layers[li].p[L::OscMode as usize] as usize).min(OSC_MODES.len() - 1);
        let dr = Rect::from_min_size(
            Pos2::new(inner.max.x - 170.0, inner.min.y - 3.0),
            Vec2::new(170.0, 22.0),
        );
        let mut c = ui.new_child(UiBuilder::new().max_rect(dr));
        let item = |i: usize| (i, title_case(OSC_MODES[i]));
        if let Some(m) = widgets::dropdown(
            &mut c,
            Id::new(("engine", li)),
            170.0,
            &format!("Engine: {}", title_case(OSC_MODES[mode])),
            accent,
            &[
                ("Synthesis", vec![item(0), item(1), item(2), item(3)]),
                ("Texture", vec![item(4)]),
                ("Physical models", vec![item(5), item(6), item(7), item(8)]),
                ("Generators", vec![item(9)]),
            ],
            Some(mode),
        ) {
            self.set_layer(li, L::OscMode as usize, m as f32);
        }
        let body = Rect::from_min_max(inner.min + Vec2::new(0.0, 30.0), inner.max);
        let t = |l: L| lt(li, l);
        let unison = (
            "Unison",
            vec![t(L::Uni), t(L::Detune), t(L::Spread), t(L::Phase)],
        );
        let groups: Vec<(&str, Vec<Target>)> = match mode {
            0 => vec![
                (
                    "Osc 1",
                    vec![t(L::Wave1), t(L::Semi1), t(L::Fine1), t(L::Level1)],
                ),
                (
                    "Osc 2",
                    vec![t(L::Wave2), t(L::Semi2), t(L::Fine2), t(L::Level2)],
                ),
                ("Pulse", vec![t(L::Pw)]),
                ("Sub", vec![t(L::Sub), t(L::SubOct), t(L::SubWave)]),
                ("Noise", vec![t(L::Noise), t(L::NoiseType)]),
                unison,
            ],
            1 => vec![
                ("Wavetable", vec![t(L::WtTable), t(L::WtPos), t(L::WtFine)]),
                unison,
            ],
            2 => {
                self.fm_panel(ui, body, li, accent);
                return;
            }
            3 => vec![
                (
                    "Spectrum",
                    vec![
                        t(L::AddSpectrum),
                        t(L::AddPartials),
                        t(L::AddTilt),
                        t(L::AddOdd),
                        t(L::AddStretch),
                    ],
                ),
                ("Decay", vec![t(L::AddDecay), t(L::AddTime)]),
                (
                    "Ripple",
                    vec![t(L::AddRipple), t(L::AddRippleRate), t(L::AddRippleSize)],
                ),
            ],
            4 => vec![
                (
                    "Source",
                    vec![t(L::GrSource), t(L::GrPos), t(L::GrPosJit), t(L::GrScan)],
                ),
                (
                    "Grains",
                    vec![t(L::GrSize), t(L::GrDensity), t(L::GrSpread)],
                ),
                (
                    "Pitch",
                    vec![t(L::GrPitch), t(L::GrPitchJit), t(L::GrRev), t(L::GrKey)],
                ),
            ],
            5 => vec![(
                "String",
                vec![t(L::PhyDecay), t(L::PhyDamp), t(L::PhyBright), t(L::PhyPos)],
            )],
            6 => vec![(
                "Bow",
                vec![
                    t(L::PhyPressure),
                    t(L::PhySpeed),
                    t(L::PhyPos),
                    t(L::PhyBright),
                    t(L::PhyNoise),
                ],
            )],
            7 => vec![(
                "Breath",
                vec![t(L::PhyPressure), t(L::PhyNoise), t(L::PhyBright)],
            )],
            8 => vec![
                (
                    "Resonator",
                    vec![
                        t(L::MdSet),
                        t(L::MdModes),
                        t(L::MdStretch),
                        t(L::PhyDecay),
                        t(L::PhyDamp),
                    ],
                ),
                (
                    "Excitation",
                    vec![t(L::MdStrike), t(L::PhyPos), t(L::MdBow)],
                ),
            ],
            _ => {
                let p = &self.cur.layers[li].p;
                let len = if p[L::CineSync as usize] > 0.5 {
                    L::CineBeats
                } else {
                    L::CineLen
                };
                let mut g = vec![
                    ("Generator", vec![t(L::CineKind), t(L::CineOneshot)]),
                    ("Length", vec![t(L::CineSync), t(len)]),
                ];
                if CINE_KINDS.get(p[L::CineKind as usize] as usize) == Some(&"glitch") {
                    g.push(("Slices", vec![t(L::CineRate)]));
                }
                g.push((
                    "Character",
                    vec![
                        t(L::CineTone),
                        t(L::CineNoise),
                        t(L::CineSpan),
                        t(L::CineCurve),
                        t(L::CineDrive),
                        t(L::CineWidth),
                    ],
                ));
                g
            }
        };
        self.control_groups(ui, body, &groups, DIA, accent);
    }

    fn fm_panel(&mut self, ui: &mut Ui, body: Rect, li: usize, accent: Color32) {
        let left = Rect::from_min_size(body.min, Vec2::new(146.0, body.height()));
        let algo = (self.cur.layers[li].p[L::FmAlgo as usize] as usize).min(7);
        widgets::subhead(
            ui.painter(),
            Rect::from_min_size(
                left.min + Vec2::new(4.0, 0.0),
                Vec2::new(left.width() - 8.0, 16.0),
            ),
            "Algorithm",
            accent,
        );
        let dr = Rect::from_min_size(
            left.min + Vec2::new(0.0, 20.0),
            Vec2::new(left.width(), 22.0),
        );
        let mut c = ui.new_child(UiBuilder::new().max_rect(dr));
        let d = &LAYER_PARAMS[L::FmAlgo as usize];
        if let Some(i) = widgets::dropdown(
            &mut c,
            Id::new(("fm-algo", li)),
            left.width(),
            &fmt_param(d, algo as f32),
            accent,
            &[("", menu_items(d))],
            Some(algo),
        ) {
            self.set_layer(li, L::FmAlgo as usize, i as f32);
        }
        // routing diagram: modulators above the operators they modulate, carriers at the bottom
        let g = Rect::from_min_size(
            left.min + Vec2::new(0.0, 48.0),
            Vec2::new(left.width(), 86.0),
        );
        widgets::well(ui.painter(), g);
        let mods = MODS[algo];
        let modulates = |i: usize, j: usize| mods[j] & (1 << i) != 0;
        let mut level = [0usize; 4];
        for _ in 0..4 {
            for i in 0..4 {
                level[i] = (0..4)
                    .filter(|&j| modulates(i, j))
                    .map(|j| level[j] + 1)
                    .max()
                    .unwrap_or(0);
            }
        }
        let rows = level.iter().max().copied().unwrap_or(0) + 1;
        let mut pos = [Pos2::ZERO; 4];
        for lv in 0..rows {
            let ops: Vec<usize> = (0..4).filter(|&i| level[i] == lv).collect();
            for (k, &i) in ops.iter().enumerate() {
                let x = g.min.x + g.width() * (k as f32 + 0.5) / ops.len() as f32;
                let y = g.max.y - 22.0 - lv as f32 * (g.height() - 30.0) / rows.max(2) as f32 * 1.2;
                pos[i] = Pos2::new(x, y.max(g.min.y + 12.0));
            }
        }
        let p = ui.painter();
        let out_y = g.max.y - 6.0;
        for i in 0..4 {
            for j in 0..4 {
                if modulates(i, j) {
                    p.line_segment([pos[i], pos[j]], Stroke::new(1.4_f32, alpha(accent, 0.7)));
                }
            }
            if CARRIERS[algo] & (1 << i) != 0 {
                p.line_segment(
                    [pos[i], Pos2::new(pos[i].x, out_y)],
                    Stroke::new(1.4_f32, alpha(col::TEXT, 0.5)),
                );
            }
        }
        p.line_segment(
            [
                Pos2::new(g.min.x + 12.0, out_y),
                Pos2::new(g.max.x - 12.0, out_y),
            ],
            Stroke::new(2.0_f32, alpha(col::TEXT, 0.35)),
        );
        for (i, q) in pos.iter().enumerate() {
            let br = Rect::from_center_size(*q, Vec2::new(24.0, 18.0));
            let carrier = CARRIERS[algo] & (1 << i) != 0;
            p.rect_filled(
                br,
                CornerRadius::same(4),
                if carrier {
                    mix(col::BG1, accent, 0.35)
                } else {
                    col::PANEL_HI
                },
            );
            p.rect_stroke(
                br,
                CornerRadius::same(4),
                Stroke::new(1.0_f32, accent),
                StrokeKind::Inside,
            );
            p.text(
                br.center(),
                Align2::CENTER_CENTER,
                format!("{}", i + 1),
                bold(11.0),
                Color32::WHITE,
            );
            if i == 3 && self.cur.layers[li].p[L::FmFb as usize] > 0.0 {
                p.circle_stroke(
                    br.right_top() + Vec2::new(2.0, 0.0),
                    5.0,
                    Stroke::new(1.2_f32, accent),
                );
            }
        }
        let kr = Rect::from_min_max(
            Pos2::new(left.min.x, g.max.y + 6.0),
            Pos2::new(left.max.x + 10.0, body.max.y),
        );
        self.controls_row(
            ui,
            kr,
            &[lt(li, L::FmFb), lt(li, L::FmDetune)],
            28.0,
            accent,
        );

        let right = Rect::from_min_max(Pos2::new(left.max.x + 14.0, body.min.y), body.max);
        let op = |k: usize| {
            vec![
                Target::Layer(li, L::FmRatio1 as usize + k),
                Target::Layer(li, L::FmLevel1 as usize + k),
                Target::Layer(li, L::FmDec1 as usize + k),
                Target::Layer(li, L::FmSus1 as usize + k),
            ]
        };
        let names: Vec<String> = (0..4)
            .map(|k| {
                if CARRIERS[algo] & (1 << k) != 0 {
                    format!("Operator {} \u{00B7} carrier", k + 1)
                } else {
                    format!("Operator {}", k + 1)
                }
            })
            .collect();
        let groups: Vec<(&str, Vec<Target>)> = (0..4).map(|k| (names[k].as_str(), op(k))).collect();
        self.control_groups(ui, right, &groups, DIA, accent);
    }

    // ------------------------------------------------------------------------------ filter

    fn filter_card(&mut self, ui: &mut Ui, r: Rect, li: usize) {
        let accent = col::AMBER;
        widgets::card(ui.painter(), r);
        let inner = r.shrink2(Vec2::new(14.0, 14.0));
        widgets::caption(ui.painter(), inner.min, "Filter", accent);
        let p = self.cur.layers[li].p;
        let t = |l: L| lt(li, l);
        let ty = p[L::F1Type as usize] as usize;
        let f1: Vec<Target> = match ty {
            9 => vec![
                t(L::F1Type),
                t(L::F1Vowel),
                t(L::F1Gender),
                t(L::F1Res),
                t(L::F1Vel),
            ],
            10 | 11 => vec![
                t(L::F1Type),
                t(L::F1Cut),
                t(L::F1Res),
                t(L::F1EnvAmt),
                t(L::F1Key),
                t(L::F1Vel),
            ],
            _ => vec![
                t(L::F1Type),
                t(L::F1Cut),
                t(L::F1Res),
                t(L::F1Drive),
                t(L::F1EnvAmt),
                t(L::F1Key),
                t(L::F1Vel),
            ],
        };
        let body = Rect::from_min_max(inner.min + Vec2::new(0.0, 30.0), inner.max);
        let f2 = vec![t(L::F2Type), t(L::F2Cut), t(L::F2Res), t(L::F2Key)];
        self.control_groups(
            ui,
            body,
            &[("Filter 1", f1), ("Filter 2 (serial)", f2)],
            DIA,
            accent,
        );
        ui.painter().text(
            Pos2::new(inner.max.x, inner.min.y + 1.0),
            Align2::RIGHT_TOP,
            "Env amount follows Env 2",
            font(10.5),
            col::FAINT,
        );
        // response of both filters, measured from the engine's own filters
        let g = Rect::from_min_max(
            Pos2::new(body.min.x + 262.0, body.min.y + 104.0),
            Pos2::new(body.max.x, body.max.y - 2.0),
        );
        self.filter_graph(ui, g, li, accent);
    }

    fn filter_graph(&mut self, ui: &mut Ui, g: Rect, li: usize, accent: Color32) {
        let p = self.cur.layers[li].p;
        let key = [
            p[L::F1Type as usize],
            p[L::F1Cut as usize],
            p[L::F1Res as usize],
            p[L::F1Drive as usize],
            p[L::F1Vowel as usize],
            p[L::F1Gender as usize],
            p[L::F2Type as usize],
            p[L::F2Cut as usize],
            p[L::F2Res as usize],
        ];
        let resp = self.filt_curve.get(&key, || filter_response(&key)).to_vec();
        widgets::well(ui.painter(), g);
        let painter = ui.painter_at(g);
        let fx = |f: f32| g.min.x + g.width() * ((f / 20.0).log10() / 3.0);
        for f in [100.0, 1000.0, 10000.0] {
            painter.line_segment(
                [Pos2::new(fx(f), g.min.y), Pos2::new(fx(f), g.max.y)],
                Stroke::new(1.0_f32, alpha(col::LINE, 0.6)),
            );
        }
        let fy =
            |db: f32| g.min.y + 8.0 + (g.height() - 10.0) * ((18.0 - db) / 66.0).clamp(0.0, 1.0);
        painter.line_segment(
            [Pos2::new(g.min.x, fy(0.0)), Pos2::new(g.max.x, fy(0.0))],
            Stroke::new(1.0_f32, alpha(col::LINE, 0.9)),
        );
        let pts: Vec<Pos2> = resp
            .iter()
            .enumerate()
            .map(|(i, db)| {
                Pos2::new(
                    g.min.x + g.width() * i as f32 / (resp.len() - 1) as f32,
                    fy(*db),
                )
            })
            .collect();
        let mut m = egui::Mesh::default();
        for (i, q) in pts.iter().enumerate() {
            m.colored_vertex(*q, alpha(accent, 0.22));
            m.colored_vertex(Pos2::new(q.x, g.max.y), alpha(accent, 0.0));
            if i > 0 {
                let k = (i * 2) as u32;
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k + 1, k);
            }
        }
        painter.add(egui::Shape::mesh(m));
        painter.add(egui::Shape::line(pts, Stroke::new(1.8_f32, accent)));
        if p[L::F1Type as usize] == 9.0 {
            painter.text(
                g.right_top() + Vec2::new(-6.0, 4.0),
                Align2::RIGHT_TOP,
                "formant",
                font(10.0),
                col::DIM,
            );
        }
    }

    // ------------------------------------------------------------------------------ envelopes

    fn env_card(&mut self, ui: &mut Ui, r: Rect, li: usize) {
        let accent = col::GREEN;
        widgets::card(ui.painter(), r);
        let inner = r.shrink2(Vec2::new(14.0, 14.0));
        widgets::caption(ui.painter(), inner.min, "Envelopes", accent);
        let sr = Rect::from_min_size(
            Pos2::new(inner.max.x - 196.0, inner.min.y - 4.0),
            Vec2::new(196.0, 22.0),
        );
        let mut c = ui.new_child(UiBuilder::new().max_rect(sr));
        if let Some(i) = widgets::segmented(
            &mut c,
            &["Amp", "Env 2", "Env 3"],
            self.env_tab,
            accent,
            196.0,
            22.0,
        ) {
            self.env_tab = i;
        }
        let g = Rect::from_min_size(
            inner.min + Vec2::new(0.0, 30.0),
            Vec2::new(inner.width(), 92.0),
        );
        let kr = Rect::from_min_max(Pos2::new(inner.min.x - 4.0, g.max.y + 10.0), inner.max);
        let t = |l: L| lt(li, l);
        match self.env_tab {
            0 => {
                self.adsr_graph(
                    ui,
                    g,
                    li,
                    [L::AmpA, L::AmpD, L::AmpS, L::AmpR],
                    Some(L::AmpCurve),
                    accent,
                );
                self.controls_row(
                    ui,
                    kr,
                    &[
                        t(L::AmpA),
                        t(L::AmpD),
                        t(L::AmpS),
                        t(L::AmpR),
                        t(L::AmpCurve),
                    ],
                    DIA,
                    accent,
                );
            }
            1 => {
                self.adsr_graph(ui, g, li, [L::E2A, L::E2D, L::E2S, L::E2R], None, accent);
                self.controls_row(
                    ui,
                    kr,
                    &[t(L::E2A), t(L::E2D), t(L::E2S), t(L::E2R)],
                    DIA,
                    accent,
                );
            }
            _ => {
                self.multi_graph(ui, g, li, accent);
                self.controls_row(
                    ui,
                    kr,
                    &[
                        t(L::E3Sus),
                        t(L::E3Loop),
                        t(L::E3LoopStart),
                        t(L::E3LoopEnd),
                        t(L::E3Rel),
                    ],
                    DIA,
                    accent,
                );
            }
        }
    }

    /// Draggable ADSR: drag the peak for attack, the knee for decay / sustain and the end for
    /// release. Times are drawn on a compressed (normalised) axis.
    fn adsr_graph(
        &mut self,
        ui: &mut Ui,
        g: Rect,
        li: usize,
        ids: [L; 4],
        curve: Option<L>,
        accent: Color32,
    ) {
        widgets::well(ui.painter(), g);
        let p = self.cur.layers[li].p;
        let d = |l: L| &LAYER_PARAMS[l as usize];
        let v = |l: L| p[l as usize];
        let inner = g.shrink2(Vec2::new(10.0, 10.0));
        let span = inner.width() * 0.26;
        let seg = |l: L| 6.0 + span * d(l).norm(v(l));
        let (wa, wd, wr) = (seg(ids[0]), seg(ids[1]), seg(ids[3]));
        let hold = inner.width() - wa - wd - wr - 4.0;
        let s = v(ids[2]);
        let c = curve.map_or(0.0, v);
        let pw = |c: f32| (c * 1.5).exp2();
        let x0 = inner.min.x;
        let y = |lvl: f32| inner.max.y - inner.height() * lvl;
        let mut pts = Vec::with_capacity(120);
        for k in 0..=30 {
            let x = k as f32 / 30.0;
            pts.push(Pos2::new(x0 + wa * x, y(x.powf(pw(-c)))));
        }
        for k in 1..=30 {
            let x = k as f32 / 30.0;
            pts.push(Pos2::new(
                x0 + wa + wd * x,
                y(s + (1.0 - s) * (1.0 - x).powf(2.0 * pw(c))),
            ));
        }
        pts.push(Pos2::new(x0 + wa + wd + hold, y(s)));
        for k in 1..=30 {
            let x = k as f32 / 30.0;
            pts.push(Pos2::new(
                x0 + wa + wd + hold + wr * x,
                y(s * (1.0 - x).powf(2.0 * pw(c))),
            ));
        }
        self.env_fill(ui, g, &pts, accent);
        let handles = [
            (Pos2::new(x0 + wa, y(1.0)), 0usize),
            (Pos2::new(x0 + wa + wd, y(s)), 1),
            (Pos2::new(x0 + wa + wd + hold + wr, y(0.0)), 3),
        ];
        for (pos, k) in handles {
            let id = ui.id().with(("adsr", li, ids[k] as usize));
            let resp = ui.interact(
                Rect::from_center_size(pos, Vec2::splat(16.0)),
                id,
                Sense::drag(),
            );
            let hot = resp.hovered() || resp.dragged();
            ui.painter().circle_filled(
                pos,
                if hot { 6.0 } else { 4.5 },
                if hot { Color32::WHITE } else { accent },
            );
            if hot {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                let txt = if k == 1 {
                    format!(
                        "{}  \u{00B7}  {}",
                        fmt_param(d(ids[1]), v(ids[1])),
                        fmt_param(d(ids[2]), s)
                    )
                } else {
                    fmt_param(d(ids[k]), v(ids[k]))
                };
                ui.painter().text(
                    Pos2::new(pos.x.clamp(g.min.x + 40.0, g.max.x - 40.0), g.min.y + 3.0),
                    Align2::CENTER_TOP,
                    txt,
                    bold(11.0),
                    Color32::WHITE,
                );
            }
            if resp.dragged() {
                let dd = resp.drag_delta();
                let l = ids[k];
                let nv = d(l).denorm(d(l).norm(v(l)) + dd.x / span);
                self.set_layer(li, l as usize, nv);
                if k == 1 {
                    let sl = ids[2];
                    self.set_layer(li, sl as usize, (s - dd.y / inner.height()).clamp(0.0, 1.0));
                }
            }
        }
    }

    /// Six-stage envelope: drag each breakpoint for its time (x) and level (y).
    fn multi_graph(&mut self, ui: &mut Ui, g: Rect, li: usize, accent: Color32) {
        widgets::well(ui.painter(), g);
        let p = self.cur.layers[li].p;
        let inner = g.shrink2(Vec2::new(10.0, 10.0));
        let d = |i: usize| &LAYER_PARAMS[i];
        let span = inner.width() * 0.1;
        let seg = |i: usize| 4.0 + span * d(i).norm(p[i]);
        let y = |lvl: f32| inner.max.y - inner.height() * lvl;
        let t0 = L::E3T1 as usize;
        let l0 = L::E3L1 as usize;
        let sus = p[L::E3Sus as usize] as usize;
        let looping = p[L::E3Loop as usize] > 0.5;
        let (ls, le) = (
            p[L::E3LoopStart as usize] as usize,
            p[L::E3LoopEnd as usize] as usize,
        );
        let mut xs = [0.0f32; 7];
        xs[0] = inner.min.x;
        for k in 0..6 {
            xs[k + 1] = xs[k] + seg(t0 + k);
        }
        let rel_w = seg(L::E3Rel as usize);
        let hold_x = xs[6] + (inner.max.x - xs[6] - rel_w) * 0.5;
        if looping && ls <= le {
            let lr = Rect::from_min_max(
                Pos2::new(xs[ls - 1], g.min.y + 2.0),
                Pos2::new(xs[le], g.max.y - 2.0),
            );
            ui.painter()
                .rect_filled(lr, CornerRadius::same(3), alpha(col::TEAL, 0.09));
            ui.painter().text(
                lr.center_top() + Vec2::new(0.0, 2.0),
                Align2::CENTER_TOP,
                "loop",
                font(9.5),
                alpha(col::TEAL, 0.8),
            );
        }
        let mut pts = vec![Pos2::new(xs[0], y(0.0))];
        for k in 0..6 {
            pts.push(Pos2::new(xs[k + 1], y(p[l0 + k])));
        }
        let end_lvl = p[l0 + 5];
        pts.push(Pos2::new(hold_x, y(end_lvl)));
        pts.push(Pos2::new(inner.max.x, y(0.0)));
        self.env_fill(ui, g, &pts, accent);
        if (1..=6).contains(&sus) {
            let x = xs[sus];
            ui.painter().line_segment(
                [Pos2::new(x, g.min.y + 4.0), Pos2::new(x, g.max.y - 4.0)],
                Stroke::new(1.0_f32, alpha(col::GOLD, 0.6)),
            );
        }
        for k in 0..6 {
            let pos = Pos2::new(xs[k + 1], y(p[l0 + k]));
            let id = ui.id().with(("e3", li, k));
            let resp = ui.interact(
                Rect::from_center_size(pos, Vec2::splat(14.0)),
                id,
                Sense::drag(),
            );
            let hot = resp.hovered() || resp.dragged();
            ui.painter().circle_filled(
                pos,
                if hot { 5.5 } else { 4.0 },
                if hot { Color32::WHITE } else { accent },
            );
            if hot {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                ui.painter().text(
                    Pos2::new(pos.x.clamp(g.min.x + 50.0, g.max.x - 50.0), g.min.y + 3.0),
                    Align2::CENTER_TOP,
                    format!(
                        "Stage {}: {}  \u{00B7}  {:.0}%",
                        k + 1,
                        fmt_param(d(t0 + k), p[t0 + k]),
                        p[l0 + k] * 100.0
                    ),
                    bold(11.0),
                    Color32::WHITE,
                );
            }
            if resp.dragged() {
                let dd = resp.drag_delta();
                let ti = t0 + k;
                self.set_layer(li, ti, d(ti).denorm(d(ti).norm(p[ti]) + dd.x / span));
                self.set_layer(
                    li,
                    l0 + k,
                    (p[l0 + k] - dd.y / inner.height()).clamp(0.0, 1.0),
                );
            }
        }
    }

    fn env_fill(&self, ui: &Ui, g: Rect, pts: &[Pos2], accent: Color32) {
        let painter = ui.painter_at(g);
        let base = g.max.y - 10.0;
        let mut m = egui::Mesh::default();
        for (i, q) in pts.iter().enumerate() {
            m.colored_vertex(*q, alpha(accent, 0.25));
            m.colored_vertex(Pos2::new(q.x, base), alpha(accent, 0.02));
            if i > 0 {
                let k = (i * 2) as u32;
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k + 1, k);
            }
        }
        painter.add(egui::Shape::mesh(m));
        painter.add(egui::Shape::line(
            pts.to_vec(),
            Stroke::new(1.8_f32, accent),
        ));
    }

    // ------------------------------------------------------------------------------ LFOs

    fn lfo_card(&mut self, ui: &mut Ui, r: Rect, li: usize) {
        let accent = col::VIOLET;
        widgets::card(ui.painter(), r);
        let inner = r.shrink2(Vec2::new(14.0, 14.0));
        widgets::caption(ui.painter(), inner.min, "LFOs", accent);
        let sr = Rect::from_min_size(
            Pos2::new(inner.max.x - 132.0, inner.min.y - 4.0),
            Vec2::new(132.0, 22.0),
        );
        let mut c = ui.new_child(UiBuilder::new().max_rect(sr));
        if let Some(i) =
            widgets::segmented(&mut c, &["1", "2", "3"], self.lfo_tab, accent, 132.0, 22.0)
        {
            self.lfo_tab = i;
        }
        let base = L::Lfo1Shape as usize + 7 * self.lfo_tab.min(2);
        let p = self.cur.layers[li].p;
        let g = Rect::from_min_size(
            inner.min + Vec2::new(0.0, 30.0),
            Vec2::new(inner.width(), 58.0),
        );
        widgets::well(ui.painter(), g);
        // preview two cycles with the engine's LFO
        let shape = p[base] as usize;
        let bi = p[base + 6] > 0.5;
        let mut lfo = Lfo::new(7);
        lfo.reset(p[base + 3], 7);
        let n = 160;
        let pts: Vec<Pos2> = (0..n)
            .map(|k| {
                let v = lfo.tick(shape, 1.0, 2.0 / n as f32, 0.0, bi);
                let v = if bi { v * 0.5 + 0.5 } else { v };
                Pos2::new(
                    g.min.x + 6.0 + (g.width() - 12.0) * k as f32 / (n - 1) as f32,
                    g.max.y - 6.0 - (g.height() - 12.0) * v,
                )
            })
            .collect();
        let mid = if bi { g.center().y } else { g.max.y - 6.0 };
        ui.painter().line_segment(
            [Pos2::new(g.min.x + 4.0, mid), Pos2::new(g.max.x - 4.0, mid)],
            Stroke::new(1.0_f32, alpha(col::LINE, 0.9)),
        );
        ui.painter()
            .add(egui::Shape::line(pts, Stroke::new(1.8_f32, accent)));
        let sync = p[base + 2] > 0.5;
        ui.painter().text(
            g.right_top() + Vec2::new(-6.0, 4.0),
            Align2::RIGHT_TOP,
            if sync {
                fmt_param(&LAYER_PARAMS[base + 2], p[base + 2])
            } else {
                fmt_param(&LAYER_PARAMS[base + 1], p[base + 1])
            },
            font(10.0),
            col::DIM,
        );
        let t = |k: usize| Target::Layer(li, base + k);
        let r1 = Rect::from_min_max(Pos2::new(inner.min.x - 4.0, g.max.y + 8.0), inner.max);
        self.controls_row(ui, r1, &[t(0), t(2), t(1), t(3)], 30.0, accent);
        let r2 = Rect::from_min_max(Pos2::new(inner.min.x - 4.0, g.max.y + 68.0), inner.max);
        self.controls_row(ui, r2, &[t(4), t(5), t(6)], 30.0, accent);
    }

    // ------------------------------------------------------------------------------ voice

    fn voice_card(&mut self, ui: &mut Ui, r: Rect, li: usize) {
        let accent = col::BLUE;
        widgets::card(ui.painter(), r);
        let inner = r.shrink2(Vec2::new(14.0, 14.0));
        widgets::caption(ui.painter(), inner.min, "Layer", accent);
        let sr = Rect::from_min_size(
            Pos2::new(inner.max.x - 196.0, inner.min.y - 4.0),
            Vec2::new(196.0, 22.0),
        );
        let mut c = ui.new_child(UiBuilder::new().max_rect(sr));
        if let Some(i) = widgets::segmented(
            &mut c,
            &["Mix", "Voice", "Zones"],
            self.voice_tab,
            accent,
            196.0,
            22.0,
        ) {
            self.voice_tab = i;
        }
        let body = Rect::from_min_max(inner.min + Vec2::new(0.0, 30.0), inner.max);
        let t = |l: L| lt(li, l);
        match self.voice_tab {
            0 => self.control_groups(
                ui,
                body,
                &[
                    ("Output", vec![t(L::Level), t(L::Pan), t(L::Gain)]),
                    ("Sends", vec![t(L::SendRev), t(L::SendDly), t(L::SendCho)]),
                    (
                        "Tremolo",
                        vec![t(L::TremDepth), t(L::TremRate), t(L::TremSync)],
                    ),
                ],
                DIA,
                accent,
            ),
            1 => self.control_groups(
                ui,
                body,
                &[
                    (
                        "Playing",
                        vec![t(L::VoiceMode), t(L::Glide), t(L::PbRange), t(L::VelSens)],
                    ),
                    ("Pitch", vec![t(L::Transpose), t(L::Tune), t(L::Pitch)]),
                    ("Life", vec![t(L::VoicePan), t(L::Drift)]),
                ],
                DIA,
                accent,
            ),
            _ => {
                self.control_groups(
                    ui,
                    body,
                    &[
                        ("Keys", vec![t(L::KeyLo), t(L::KeyHi)]),
                        ("Velocity", vec![t(L::VelLo), t(L::VelHi)]),
                        ("Dynamics", vec![t(L::DynSrc)]),
                    ],
                    DIA,
                    accent,
                );
                let row2 = Rect::from_min_max(body.min + Vec2::new(0.0, 88.0), body.max);
                self.control_groups(
                    ui,
                    Rect::from_min_size(row2.min, Vec2::new(180.0, row2.height())),
                    &[("Crossfade", vec![t(L::DynLo), t(L::DynHi), t(L::DynFade)])],
                    DIA,
                    accent,
                );
                // articulation mask: 2 rows of 3 toggles
                let mask = self.cur.layers[li].p[L::ArtMask as usize] as u32;
                let ar = Rect::from_min_max(Pos2::new(row2.min.x + 188.0, row2.min.y), row2.max);
                widgets::subhead(
                    ui.painter(),
                    Rect::from_min_size(
                        ar.min + Vec2::new(4.0, 0.0),
                        Vec2::new(ar.width() - 8.0, 16.0),
                    ),
                    "Plays in",
                    accent,
                );
                let w = (ar.width() - 8.0) / 3.0;
                for (i, default) in ARTICULATION_NAMES.iter().enumerate() {
                    let name = self
                        .cur
                        .articulations
                        .get(i)
                        .map_or_else(|| default.to_string(), |a| a.name.clone());
                    let on = mask & (1 << i) != 0;
                    let cr = Rect::from_min_size(
                        Pos2::new(
                            ar.min.x + (i % 3) as f32 * (w + 4.0),
                            ar.min.y + 22.0 + (i / 3) as f32 * 26.0,
                        ),
                        Vec2::new(w, 22.0),
                    );
                    let mut c = ui.new_child(UiBuilder::new().max_rect(cr));
                    if widgets::pill_h(&mut c, &title_case(&name), on, col::TEAL, w, 22.0)
                        .on_hover_text(format!(
                            "Layer sounds in the {} articulation",
                            title_case(&name)
                        ))
                        .clicked()
                    {
                        self.set_layer(li, L::ArtMask as usize, (mask ^ (1 << i)) as f32);
                    }
                }
            }
        }
    }
}

/// Response (dB) of filter 1 and filter 2 in series, measured from the engine's filters.
fn filter_response(k: &[f32; 9]) -> Vec<f32> {
    const SR: f32 = 48000.0;
    let mut f1 = VoiceFilter::default();
    f1.os_ladder = false;
    let mut f2 = Filter2::default();
    response_db(SR, |c| {
        f1.set(k[0] as u8, k[1], k[2], k[3], k[4], k[5], SR);
        f2.set(k[6] as u8, k[7], k[8], SR);
        f1.process(c);
        f2.process(c);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_response_matches_the_filter_type() {
        let at = |r: &[f32], f: f32| r[((f / 20.0).log10() / 3.0 * 159.0).round() as usize];
        // svf low-pass at 1 kHz: flat below, falling 12 dB / octave above
        let lp = filter_response(&[1.0, 1000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 400.0, 0.0]);
        assert!(at(&lp, 100.0).abs() < 1.0, "{}", at(&lp, 100.0));
        assert!(at(&lp, 8000.0) < -30.0, "{}", at(&lp, 8000.0));
        // high-pass plus filter-2 low-pass makes a band
        let band = filter_response(&[2.0, 300.0, 0.0, 0.0, 0.0, 0.0, 1.0, 3000.0, 0.0]);
        assert!(at(&band, 1000.0) > -3.0 && at(&band, 50.0) < -20.0 && at(&band, 15000.0) < -20.0);
        // resonance peaks at the cutoff
        let res = filter_response(&[6.0, 1000.0, 0.8, 0.0, 0.0, 0.0, 0.0, 400.0, 0.0]);
        assert!(at(&res, 1000.0) > at(&res, 200.0) + 3.0);
    }
}
