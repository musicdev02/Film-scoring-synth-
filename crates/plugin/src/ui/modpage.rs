//! MOD page: the selected layer's 16-slot modulation matrix and the macro assignment editor.

use super::*;
use filmsynth_engine::synth::MAX_MACRO_MAPS;

const ROW_H: f32 = 27.0;

/// Modulation sources grouped for the dropdowns.
fn src_groups(with_none: bool) -> Vec<(&'static str, Vec<(usize, String)>)> {
    let it = |s: &[Src]| {
        s.iter()
            .map(|s| (*s as usize, src_label(*s)))
            .collect::<Vec<_>>()
    };
    let mut g = Vec::new();
    if with_none {
        g.push(("", vec![(Src::None as usize, "None".to_string())]));
    }
    g.push(("Envelopes", it(&[Src::AmpEnv, Src::Env2, Src::Env3])));
    g.push(("LFOs", it(&[Src::Lfo1, Src::Lfo2, Src::Lfo3])));
    g.push(("Note", it(&[Src::Velocity, Src::Key, Src::Random])));
    g.push((
        "Controllers",
        it(&[
            Src::ModWheel,
            Src::Expression,
            Src::Aftertouch,
            Src::PitchBend,
            Src::Slide,
            Src::Pressure,
        ]),
    ));
    g.push((
        "Macros",
        it(&[
            Src::Macro1,
            Src::Macro2,
            Src::Macro3,
            Src::Macro4,
            Src::Macro5,
            Src::Macro6,
            Src::Macro7,
            Src::Macro8,
        ]),
    ));
    g.push(("Other", it(&[Src::Const])));
    g
}

/// Section of a layer parameter, from its id.
fn section(id: &str, mode: usize) -> Option<&'static str> {
    let pre = id.split('.').next().unwrap_or("");
    let engine: &[&str] = match mode {
        0 => &["a"],
        1 => &["wt"],
        2 => &["fm"],
        3 => &["add"],
        4 => &["gr"],
        5..=7 => &["phy"],
        8 => &["md", "phy"],
        9 => &["cine"],
        _ => &["a", "wt", "fm", "add", "gr", "phy", "md", "cine"],
    };
    Some(match pre {
        "layer" | "trem" => "Layer",
        "amp" if id == "amp.gain" => "Layer",
        "osc" => "Oscillator",
        "f1" | "f2" => "Filter",
        "amp" | "e2" | "e3" => "Envelopes",
        "lfo1" | "lfo2" | "lfo3" => "LFOs",
        p if engine.contains(&p) => "Oscillator",
        _ => return None,
    })
}

/// Layer parameters grouped by section for the destination dropdowns; parameters of other
/// engines are left out.
fn layer_param_groups(
    mode: usize,
    keep: impl Fn(usize) -> bool,
) -> Vec<(&'static str, Vec<(usize, String)>)> {
    let mut g: Vec<(&'static str, Vec<(usize, String)>)> =
        ["Oscillator", "Filter", "Envelopes", "LFOs", "Layer"]
            .iter()
            .map(|s| (*s, Vec::new()))
            .collect();
    for (i, d) in LAYER_PARAMS.iter().enumerate() {
        if !keep(i) {
            continue;
        }
        if let Some(s) = section(d.id, mode) {
            if let Some(e) = g.iter_mut().find(|e| e.0 == s) {
                e.1.push((i, d.name.to_string()));
            }
        }
    }
    g.retain(|e| !e.1.is_empty());
    g
}

fn global_param_groups() -> Vec<(&'static str, Vec<(usize, String)>)> {
    let mut g: Vec<(&'static str, Vec<(usize, String)>)> = vec![
        ("Reverb", vec![]),
        ("Delay", vec![]),
        ("Modulation FX", vec![]),
        ("Drive and EQ", vec![]),
        ("Dynamics", vec![]),
        ("Master", vec![]),
    ];
    for (i, d) in GLOBAL_PARAMS.iter().enumerate() {
        if d.scale == Scale::Choice || d.id.starts_with("macro.") || d.id.starts_with("arp.") {
            continue;
        }
        let k = match d.id.split('.').next().unwrap_or("") {
            "rev" => 0,
            "dly" => 1,
            "chorus" | "flanger" | "phaser" | "pan" => 2,
            "sat" | "bit" | "eq1" | "eq2" | "eq3" | "eq4" => 3,
            "trans" | "comp" | "width" => 4,
            _ => 5,
        };
        g[k].1.push((i, d.name.to_string()));
    }
    g
}

impl State {
    pub(super) fn modpage(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        let m = Rect::from_min_size(r.min, Vec2::new(752.0, r.height()));
        let mac = Rect::from_min_max(Pos2::new(m.max.x + 12.0, r.min.y), r.max);
        self.matrix(ui, m);
        self.macro_editor(ui, mac, setter);
    }

    fn matrix(&mut self, ui: &mut Ui, r: Rect) {
        let li = self.sel_layer.min(self.cur.layers.len() - 1);
        let accent = widgets::layer_color(li);
        widgets::card(ui.painter(), r);
        let inner = r.shrink(14.0);
        widgets::caption(
            ui.painter(),
            inner.min,
            &format!("Modulation \u{00B7} {}", self.cur.layers[li].name),
            accent,
        );
        let used = self.cur.layers[li]
            .slots
            .iter()
            .filter(|s| s.src != Src::None)
            .count();
        ui.painter().text(
            Pos2::new(inner.max.x, inner.min.y + 1.0),
            Align2::RIGHT_TOP,
            format!(
                "{used} of {NSLOTS} slots  \u{00B7}  per voice  \u{00B7}  amount in % of the range"
            ),
            font(11.0),
            col::FAINT,
        );
        let mode = (self.cur.layers[li].p[L::OscMode as usize] as usize).min(OSC_MODES.len() - 1);
        // column layout
        let x0 = inner.min.x;
        let cols = [
            ("#", 22.0),
            ("Source", 122.0),
            ("Via (scales)", 112.0),
            ("Curve", 86.0),
            ("Destination", 176.0),
            ("Amount", 0.0),
            ("", 22.0),
        ];
        let gap = 6.0;
        let fixed: f32 = cols.iter().map(|c| c.1).sum::<f32>() + gap * (cols.len() - 1) as f32;
        let amount_w = inner.width() - fixed;
        let widths: Vec<f32> = cols
            .iter()
            .map(|c| if c.1 == 0.0 { amount_w } else { c.1 })
            .collect();
        let mut xs = vec![x0];
        for w in &widths {
            let last = *xs.last().unwrap();
            xs.push(last + w + gap);
        }
        let hy = inner.min.y + 30.0;
        for (k, (name, _)) in cols.iter().enumerate() {
            ui.painter().text(
                Pos2::new(xs[k] + 2.0, hy),
                Align2::LEFT_TOP,
                widgets::spaced(name),
                bold(9.5),
                col::FAINT,
            );
        }
        let srcs = src_groups(true);
        let dsts = layer_param_groups(mode, is_modulatable);
        let curves: Vec<(usize, String)> = CURVE_NAMES
            .iter()
            .enumerate()
            .map(|(i, c)| {
                (
                    i,
                    if *c == "scurve" {
                        "S-curve".into()
                    } else {
                        title_case(c)
                    },
                )
            })
            .collect();
        for si in 0..NSLOTS {
            let s = self.cur.layers[li].slots[si];
            let on = s.src != Src::None;
            let y = hy + 18.0 + si as f32 * (ROW_H + 1.0);
            let row = Rect::from_min_size(
                Pos2::new(x0 - 6.0, y),
                Vec2::new(inner.width() + 12.0, ROW_H),
            );
            if si % 2 == 0 {
                ui.painter()
                    .rect_filled(row, CornerRadius::same(5), alpha(col::BG1, 0.6));
            }
            let cell = |k: usize| {
                Rect::from_min_size(
                    Pos2::new(xs[k], y + (ROW_H - 22.0) * 0.5),
                    Vec2::new(widths[k], 22.0),
                )
            };
            ui.painter().text(
                cell(0).center(),
                Align2::CENTER_CENTER,
                format!("{}", si + 1),
                bold(11.0),
                if on { accent } else { col::FAINT },
            );
            let mut next = s;
            let mut c = ui.new_child(UiBuilder::new().max_rect(cell(1)));
            if let Some(v) = widgets::dropdown(
                &mut c,
                Id::new(("slot-src", li, si)),
                widths[1],
                &if on {
                    src_label(s.src)
                } else {
                    "\u{2014}".to_string()
                },
                accent,
                &srcs,
                Some(s.src as usize),
            ) {
                next.src = Src::from_index(v);
                if !on && next.src != Src::None {
                    // a fresh slot: give it a useful default target and amount
                    next.dst = L::F1Cut as u16;
                    next.amount = 0.25;
                    next.via = Src::None;
                    next.curve = Curve::Linear;
                }
            }
            if on {
                let mut c = ui.new_child(UiBuilder::new().max_rect(cell(2)));
                if let Some(v) = widgets::dropdown(
                    &mut c,
                    Id::new(("slot-via", li, si)),
                    widths[2],
                    &if s.via == Src::None {
                        "\u{2014}".to_string()
                    } else {
                        src_label(s.via)
                    },
                    accent,
                    &srcs,
                    Some(s.via as usize),
                ) {
                    next.via = Src::from_index(v);
                }
                let mut c = ui.new_child(UiBuilder::new().max_rect(cell(3)));
                if let Some(v) = widgets::dropdown(
                    &mut c,
                    Id::new(("slot-curve", li, si)),
                    widths[3],
                    &curves[s.curve as usize].1,
                    accent,
                    &[("", curves.clone())],
                    Some(s.curve as usize),
                ) {
                    next.curve = Curve::from_index(v);
                }
                let mut c = ui.new_child(UiBuilder::new().max_rect(cell(4)));
                let dname = LAYER_PARAMS.get(s.dst as usize).map_or("?", |d| d.name);
                if let Some(v) = widgets::dropdown(
                    &mut c,
                    Id::new(("slot-dst", li, si)),
                    widths[4],
                    dname,
                    accent,
                    &dsts,
                    Some(s.dst as usize),
                ) {
                    next.dst = v as u16;
                }
                let mut c = ui.new_child(UiBuilder::new().max_rect(cell(5)));
                let k = widgets::hslider(
                    &mut c,
                    widths[5],
                    (s.amount + 1.0) * 0.5,
                    0.5,
                    true,
                    accent,
                    &format!("{:+.0}%", s.amount * 100.0),
                );
                if let Some(v) = k.value {
                    next.amount = (v * 2.0 - 1.0).clamp(-1.0, 1.0);
                }
                k.resp
                    .on_hover_text("Drag to set the depth, double-click for zero");
                let xr = cell(6);
                let xresp = ui.interact(xr, ui.id().with(("slot-x", li, si)), Sense::click());
                ui.painter().text(
                    xr.center(),
                    Align2::CENTER_CENTER,
                    "\u{00D7}",
                    bold(16.0),
                    if xresp.hovered() {
                        col::ROSE
                    } else {
                        col::FAINT
                    },
                );
                if xresp.on_hover_text("Clear this slot").clicked() {
                    next = ModSlot::default();
                }
            }
            if next != s {
                self.set_slot(li, si, next);
            }
        }
    }

    fn macro_editor(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        widgets::card(ui.painter(), r);
        let inner = r.shrink(14.0);
        let mi = self.mac_sel.min(7);
        let accent = MACRO_COLORS[mi];
        widgets::caption(ui.painter(), inner.min, "Macro assignments", accent);
        // macro chips
        let cw = (inner.width() - 3.0 * 6.0) / 4.0;
        for i in 0..8 {
            let cr = Rect::from_min_size(
                Pos2::new(
                    inner.min.x + (i % 4) as f32 * (cw + 6.0),
                    inner.min.y + 26.0 + (i / 4) as f32 * 30.0,
                ),
                Vec2::new(cw, 24.0),
            );
            let n = self
                .cur
                .macro_maps
                .iter()
                .filter(|m| m.macro_idx as usize == i)
                .count();
            let mut c = ui.new_child(UiBuilder::new().max_rect(cr));
            let label = if n > 0 {
                format!("{} \u{00B7} {n}", title_case(MACRO_NAMES[i]))
            } else {
                title_case(MACRO_NAMES[i])
            };
            if widgets::pill_h(&mut c, &label, i == mi, MACRO_COLORS[i], cw, 24.0).clicked() {
                self.mac_sel = i;
            }
        }
        // the macro itself
        let top = inner.min.y + 92.0;
        let kr = Rect::from_min_size(Pos2::new(inner.min.x, top), Vec2::new(70.0, 80.0));
        let m = self.params.macros()[mi];
        let mut kui = ui.new_child(UiBuilder::new().max_rect(kr));
        let k = widgets::knob(
            &mut kui,
            Knob {
                diameter: 44.0,
                norm: m.unmodulated_normalized_value(),
                default_norm: 0.0,
                label: &title_case(MACRO_NAMES[mi]),
                value_text: &m.to_string(),
                accent,
                bipolar: false,
                mods: &[],
            },
        );
        apply_host(setter, m, &k);
        let maps: Vec<usize> = (0..self.cur.macro_maps.len())
            .filter(|&k| self.cur.macro_maps[k].macro_idx as usize == mi)
            .collect();
        let info = format!(
            "{} target{}. Each moves its parameter by the amount (in % of the parameter's range) \
             as the macro goes from 0 to 100%. Also assign by right-clicking any knob.",
            maps.len(),
            if maps.len() == 1 { "" } else { "s" }
        );
        let g = ui.fonts(|f| f.layout(info, font(11.5), col::DIM, inner.width() - 84.0));
        ui.painter()
            .galley(Pos2::new(inner.min.x + 82.0, top + 8.0), g, col::DIM);

        // assignment rows
        let list = Rect::from_min_max(
            Pos2::new(inner.min.x, top + 92.0),
            Pos2::new(inner.max.x, inner.max.y - 34.0),
        );
        let mut lui = ui.new_child(UiBuilder::new().id_salt("macro-list").max_rect(list));
        let n_layers = self.cur.layers.len();
        let mut scope_items = vec![(0usize, "All layers".to_string())];
        for (i, l) in self.cur.layers.iter().enumerate() {
            scope_items.push((i + 1, format!("{} {}", i + 1, l.name)));
        }
        scope_items.push((n_layers + 1, "Global / FX".to_string()));
        let lgroups = layer_param_groups(usize::MAX, |i| LAYER_PARAMS[i].scale != Scale::Choice);
        let ggroups = global_param_groups();
        let mut remove = None;
        let mut changes: Vec<(usize, MacroMap)> = Vec::new();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(&mut lui, |ui| {
                if maps.is_empty() {
                    ui.add_space(16.0);
                    ui.label(egui::RichText::new("Nothing assigned yet.").color(col::FAINT));
                }
                for &k in &maps {
                    let mm = self.cur.macro_maps[k];
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        let scope = match mm.layer {
                            -2 => 0,
                            -1 => n_layers + 1,
                            l => l as usize + 1,
                        };
                        let mut next = mm;
                        if let Some(v) = widgets::dropdown(
                            ui,
                            Id::new(("mm-scope", k)),
                            96.0,
                            &scope_items.get(scope).map_or("?".into(), |s| s.1.clone()),
                            accent,
                            &[("", scope_items.clone())],
                            Some(scope),
                        ) {
                            let was_global = mm.layer == -1;
                            next.layer = if v == 0 {
                                -2
                            } else if v == n_layers + 1 {
                                -1
                            } else {
                                (v - 1) as i8
                            };
                            let is_global = next.layer == -1;
                            if was_global != is_global {
                                next.param = if is_global {
                                    G::RevReturn as u16
                                } else {
                                    L::F1Cut as u16
                                };
                            }
                        }
                        let (name, groups) = if mm.layer == -1 {
                            (
                                GLOBAL_PARAMS.get(mm.param as usize).map_or("?", |d| d.name),
                                &ggroups,
                            )
                        } else {
                            (
                                LAYER_PARAMS.get(mm.param as usize).map_or("?", |d| d.name),
                                &lgroups,
                            )
                        };
                        if let Some(v) = widgets::dropdown(
                            ui,
                            Id::new(("mm-param", k)),
                            144.0,
                            name,
                            accent,
                            groups,
                            Some(mm.param as usize),
                        ) {
                            next.param = v as u16;
                        }
                        let w = ui.available_width() - 26.0;
                        let ko = widgets::hslider(
                            ui,
                            w,
                            (mm.amount + 1.0) * 0.5,
                            0.5,
                            true,
                            accent,
                            &format!("{:+.0}%", mm.amount * 100.0),
                        );
                        if let Some(v) = ko.value {
                            next.amount = (v * 2.0 - 1.0).clamp(-1.0, 1.0);
                        }
                        let (xr, xresp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                        ui.painter().text(
                            xr.center(),
                            Align2::CENTER_CENTER,
                            "\u{00D7}",
                            bold(16.0),
                            if xresp.hovered() {
                                col::ROSE
                            } else {
                                col::FAINT
                            },
                        );
                        if xresp.on_hover_text("Remove").clicked() {
                            remove = Some(k);
                        }
                        if next != mm {
                            changes.push((k, next));
                        }
                    });
                    ui.add_space(2.0);
                }
            });
        for (k, m) in changes {
            self.set_macro_map(k, m);
        }
        if let Some(k) = remove {
            self.remove_macro_map(k);
        }
        let ar = Rect::from_min_max(Pos2::new(inner.min.x, inner.max.y - 26.0), inner.max);
        let mut aui = ui.new_child(UiBuilder::new().max_rect(ar));
        let full = self.cur.macro_maps.len() >= MAX_MACRO_MAPS;
        if widgets::pill_h(
            &mut aui,
            "+  Add assignment",
            false,
            accent,
            inner.width(),
            26.0,
        )
        .on_hover_text(if full {
            "The preset already has the maximum number of macro assignments"
        } else {
            "Add a target for this macro (starts on the filter cutoff of all layers)"
        })
        .clicked()
        {
            let n = self.cur.macro_maps.len();
            self.set_macro_map(
                n,
                MacroMap {
                    macro_idx: mi as u8,
                    layer: -2,
                    param: L::F1Cut as u16,
                    amount: 0.25,
                },
            );
        }
    }
}
