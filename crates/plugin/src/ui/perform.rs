//! PERFORM page: preset browser, visualiser, macros and articulations.

use super::*;
use filmsynth_engine::preset::ARTICULATION_NAMES;

const BROWSER_W: f32 = 284.0;

impl State {
    pub(super) fn perform(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        let browser = Rect::from_min_size(r.min, Vec2::new(BROWSER_W, r.height()));
        self.browser(ui, browser, setter);

        let right = Rect::from_min_max(Pos2::new(browser.max.x + 14.0, r.min.y), r.max);
        let art_h = 74.0;
        let mac_h = 168.0;
        let vis = Rect::from_min_max(
            right.min,
            Pos2::new(right.max.x, right.max.y - mac_h - art_h - 24.0),
        );
        let mac = Rect::from_min_size(
            Pos2::new(right.min.x, vis.max.y + 12.0),
            Vec2::new(right.width(), mac_h),
        );
        let art = Rect::from_min_size(
            Pos2::new(right.min.x, mac.max.y + 12.0),
            Vec2::new(right.width(), art_h),
        );
        self.visualiser(ui, vis);
        self.macros(ui, mac, setter);
        self.articulations(ui, art, setter);
    }

    fn browser(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        widgets::card(ui.painter(), r);
        let inner = r.shrink(14.0);
        widgets::caption(ui.painter(), inner.min, "Presets", col::GOLD);
        ui.painter().text(
            Pos2::new(inner.max.x, inner.min.y + 1.0),
            Align2::RIGHT_TOP,
            format!("{}", self.filtered().len()),
            font(11.0),
            col::FAINT,
        );
        let mut child = ui.new_child(UiBuilder::new().id_salt("browser").max_rect(
            Rect::from_min_max(inner.min + Vec2::new(0.0, 24.0), inner.max),
        ));
        let ui = &mut child;
        ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .hint_text("Search name, category, description")
                .desired_width(inner.width())
                .margin(Vec2::new(10.0, 7.0))
                .font(font(14.0)),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            if chip(ui, "All", self.cat.is_none() && !self.favs_only).clicked() {
                self.cat = None;
                self.favs_only = false;
            }
            if chip(ui, "\u{2605} Favourites", self.favs_only)
                .on_hover_text("Show only presets you starred")
                .clicked()
            {
                self.favs_only = !self.favs_only;
            }
            for c in self.cats.clone() {
                let sel = self.cat.as_deref() == Some(c.as_str());
                if chip(ui, &c, sel).clicked() {
                    self.cat = if sel { None } else { Some(c.clone()) };
                }
            }
        });
        ui.add_space(6.0);
        let save_h = if self.saving { 74.0 } else { 34.0 };
        let list_h = (ui.available_height() - save_h - 6.0).max(60.0);
        let list = self.filtered();
        let mut clicked = None;
        let mut star = None;
        let mut delete = None;
        egui::ScrollArea::vertical()
            .id_salt("preset-list")
            .max_height(list_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if list.is_empty() {
                    ui.add_space(20.0);
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("No presets match").color(col::DIM));
                    });
                }
                for &i in &list {
                    let e = &self.lib[i];
                    let sel = self.cur_index == Some(i);
                    let fav = self.favorites.contains(&e.preset.name);
                    let w = ui.available_width();
                    let (rr, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
                    let star_r = Rect::from_center_size(
                        Pos2::new(rr.max.x - 14.0, rr.center().y),
                        Vec2::splat(20.0),
                    );
                    let sresp = ui.interact(star_r, ui.id().with(("star", i)), Sense::click());
                    let p = ui.painter();
                    if sel {
                        p.rect_filled(rr, CornerRadius::same(7), mix(col::PANEL, col::GOLD, 0.12));
                        p.rect_filled(
                            Rect::from_min_size(rr.min + Vec2::new(0.0, 6.0), Vec2::new(3.0, 18.0)),
                            CornerRadius::same(1),
                            col::GOLD,
                        );
                    } else if resp.hovered() || sresp.hovered() {
                        p.rect_filled(rr, CornerRadius::same(7), col::PANEL_HI);
                    }
                    p.with_clip_rect(rr.shrink2(Vec2::new(0.0, 0.0)).with_max_x(rr.max.x - 96.0))
                        .text(
                            Pos2::new(rr.min.x + 12.0, rr.center().y),
                            Align2::LEFT_CENTER,
                            &e.preset.name,
                            if sel { bold(14.0) } else { font(14.0) },
                            if sel {
                                mix(col::GOLD, Color32::WHITE, 0.6)
                            } else {
                                col::TEXT
                            },
                        );
                    p.text(
                        Pos2::new(rr.max.x - 30.0, rr.center().y),
                        Align2::RIGHT_CENTER,
                        &e.preset.category,
                        font(11.0),
                        if e.user {
                            col::TEAL
                        } else if sel {
                            col::DIM
                        } else {
                            col::FAINT
                        },
                    );
                    if fav || resp.hovered() || sresp.hovered() {
                        widgets::star(
                            p,
                            star_r.center(),
                            6.5,
                            if fav {
                                col::GOLD
                            } else if sresp.hovered() {
                                col::TEXT
                            } else {
                                col::FAINT
                            },
                            fav,
                        );
                    }
                    if sresp
                        .on_hover_text(if fav {
                            "Remove from favourites"
                        } else {
                            "Add to favourites"
                        })
                        .clicked()
                    {
                        star = Some(e.preset.name.clone());
                    }
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let resp = if e.preset.description.is_empty() {
                        resp
                    } else {
                        resp.on_hover_text(&e.preset.description)
                    };
                    if resp.clicked() {
                        clicked = Some(i);
                    }
                    if e.user {
                        resp.context_menu(|ui| {
                            if ui.button("Delete user preset").clicked() {
                                delete = Some(i);
                                ui.close_menu();
                            }
                        });
                    }
                }
            });
        if let Some(i) = clicked {
            self.load(i, setter);
        }
        if let Some(name) = star {
            if !self.favorites.remove(&name) {
                self.favorites.insert(name);
            }
            if let Err(e) = presets::save_favorites(&self.favorites) {
                self.flash(format!("Could not save favourites: {e}"));
            }
        }
        if let Some(i) = delete {
            let name = self.lib[i].preset.name.clone();
            match presets::delete_user(&name) {
                Ok(()) => {
                    self.reload_library();
                    self.flash(format!("Deleted \u{201C}{name}\u{201D}"));
                }
                Err(e) => self.flash(format!("Could not delete: {e}")),
            }
        }
        ui.add_space(6.0);
        if self.saving {
            let te = ui.add(
                egui::TextEdit::singleline(&mut self.save_name)
                    .hint_text("Preset name")
                    .desired_width(inner.width())
                    .margin(Vec2::new(10.0, 6.0)),
            );
            let enter = te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            ui.horizontal(|ui| {
                let w = (inner.width() - 8.0) / 2.0;
                if widgets::pill(ui, "Save", true, col::GOLD, w).clicked() || enter {
                    self.save_user();
                }
                if widgets::pill(ui, "Cancel", false, col::GOLD, w).clicked() {
                    self.saving = false;
                }
            });
        } else {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let w = (inner.width() - 12.0) / 3.0;
                if widgets::pill(ui, "Save", false, col::GOLD, w)
                    .on_hover_text(
                        presets::user_dir()
                            .map(|d| format!("Save as a user preset in {}", d.display()))
                            .unwrap_or_default(),
                    )
                    .clicked()
                {
                    self.saving = true;
                    self.save_name = self.cur.name.clone();
                }
                if widgets::pill(ui, "Vary", false, col::TEAL, w)
                    .on_hover_text(
                        "Make a subtle variation of the current sound (tone, envelopes, motion). \
                         Undo to go back.",
                    )
                    .clicked()
                {
                    self.vary();
                }
                if widgets::pill(ui, "Init", false, col::GOLD, w)
                    .on_hover_text("Start from a plain single-layer patch")
                    .clicked()
                {
                    self.init_patch(setter);
                }
            });
        }
    }

    fn reload_library(&mut self) {
        let name = self.cur_index.map(|i| self.lib[i].preset.name.clone());
        self.lib = presets::load_library();
        self.cats = presets::categories(&self.lib);
        self.cur_index = name.and_then(|n| self.lib.iter().position(|e| e.preset.name == n));
    }

    fn save_user(&mut self) {
        let name = self.save_name.trim().to_string();
        if name.is_empty() {
            return;
        }
        match presets::save_user(&self.cur, &name) {
            Ok(_) => {
                self.reload_library();
                self.cur.name = name.clone();
                self.cur.category = "User".into();
                self.cur_index = self
                    .lib
                    .iter()
                    .position(|e| e.user && e.preset.name == name);
                self.modified = false;
                self.json_dirty = true;
                self.saving = false;
                self.flash(format!("Saved \u{201C}{name}\u{201D}"));
            }
            Err(e) => self.flash(format!("Could not save: {e}")),
        }
    }

    fn init_patch(&mut self, setter: &ParamSetter) {
        let mut p = Preset::new("Init", "User");
        p.add_layer("Layer 1");
        self.load_preset(p, None, setter);
    }

    /// Nudge the continuous sound-shaping parameters of every layer by a small random amount.
    fn vary(&mut self) {
        let mut seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64)
            ^ (self.undo.len() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ 0x2545_F491_4F6C_DD1D;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f32 / (1u64 << 53) as f32 * 2.0 - 1.0
        };
        let mut next = self.cur.clone();
        let keep = [
            L::Level,
            L::Pan,
            L::Gain,
            L::KeyLo,
            L::KeyHi,
            L::VelLo,
            L::VelHi,
            L::Transpose,
            L::Pitch,
            L::DynLo,
            L::DynHi,
            L::DynFade,
            L::ArtMask,
            L::PbRange,
            L::Uni,
            L::FmRatio1,
            L::FmRatio2,
            L::FmRatio3,
            L::FmRatio4,
        ];
        for l in next.layers.iter_mut() {
            for (i, d) in LAYER_PARAMS.iter().enumerate() {
                if matches!(d.scale, Scale::Choice | Scale::Int)
                    || keep.iter().any(|k| *k as usize == i)
                {
                    continue;
                }
                let n = d.norm(l.p[i]) + 0.07 * rnd();
                l.p[i] = d.denorm(n);
            }
        }
        self.apply(next);
        self.edit_open = true;
        self.flash("Variation (Ctrl+Z to undo)");
    }

    fn visualiser(&mut self, ui: &mut Ui, r: Rect) {
        widgets::card(ui.painter(), r);
        let p = ui.painter_at(r.shrink(1.0));
        let plot = r.shrink2(Vec2::new(18.0, 16.0));
        let plot = Rect::from_min_max(
            plot.min + Vec2::new(0.0, 20.0),
            plot.max - Vec2::new(0.0, 14.0),
        );
        let fx = |f: f32| plot.min.x + plot.width() * ((f / 20.0).log10() / 3.0);
        let fy = |db: f32| plot.max.y - plot.height() * ((db + 84.0) / 84.0).clamp(0.0, 1.0);
        for f in [50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10000.0] {
            let x = fx(f);
            p.line_segment(
                [Pos2::new(x, plot.min.y), Pos2::new(x, plot.max.y)],
                Stroke::new(1.0_f32, alpha(col::LINE, 0.55)),
            );
            let t = if f >= 1000.0 {
                format!("{}k", f / 1000.0)
            } else {
                format!("{f}")
            };
            p.text(
                Pos2::new(x, plot.max.y + 3.0),
                Align2::CENTER_TOP,
                t,
                font(10.0),
                col::FAINT,
            );
        }
        for db in [-72.0, -48.0, -24.0] {
            let y = fy(db);
            p.line_segment(
                [Pos2::new(plot.min.x, y), Pos2::new(plot.max.x, y)],
                Stroke::new(1.0_f32, alpha(col::LINE, 0.4)),
            );
        }
        let pts: Vec<Pos2> = (0..BANDS)
            .map(|b| {
                let t = b as f32 / (BANDS - 1) as f32;
                Pos2::new(plot.min.x + plot.width() * t, fy(self.spec[b]))
            })
            .collect();
        let peak = self.scope[SCOPE_LEN / 2..]
            .iter()
            .fold(0.0f32, |a, b| a.max(b.abs()));
        let level = ((20.0 * peak.max(1e-6).log10() + 70.0) / 30.0).clamp(0.0, 1.0);
        let mut m = egui::Mesh::default();
        for (i, q) in pts.iter().enumerate() {
            let t = i as f32 / (BANDS - 1) as f32;
            let c = mix(col::VIOLET, col::TEAL, t);
            m.colored_vertex(*q, alpha(c, 0.42 * level));
            m.colored_vertex(Pos2::new(q.x, plot.max.y), alpha(c, 0.0));
            if i > 0 {
                let k = (i * 2) as u32;
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k + 1, k);
            }
        }
        p.add(egui::Shape::mesh(m));
        for (w, a) in [(7.0_f32, 0.07), (3.5_f32, 0.16)] {
            p.add(egui::Shape::line(
                pts.clone(),
                Stroke::new(w, alpha(col::TEAL, a * level)),
            ));
        }
        for i in 1..pts.len() {
            let t = i as f32 / (BANDS - 1) as f32;
            let c = mix(col::VIOLET, col::TEAL, t);
            p.line_segment(
                [pts[i - 1], pts[i]],
                Stroke::new(1.6_f32, alpha(c, 0.25 + 0.75 * level)),
            );
        }
        // oscilloscope, triggered on a rising zero crossing
        let n = self.scope.len();
        let span = 900usize;
        let mut start = n - span - 1;
        for i in (n / 2..n - span - 1).rev() {
            if self.scope[i - 1] <= 0.0 && self.scope[i] > 0.0 {
                start = i;
                break;
            }
        }
        let gain = (0.42 / peak.max(1e-4)).min(8.0);
        let mid = plot.min.y + plot.height() * 0.38;
        let wave: Vec<Pos2> = (0..span)
            .step_by(2)
            .map(|i| {
                Pos2::new(
                    plot.min.x + plot.width() * i as f32 / span as f32,
                    mid - self.scope[start + i] * gain * plot.height() * 0.35,
                )
            })
            .collect();
        if level > 0.0 {
            p.add(egui::Shape::line(
                wave,
                Stroke::new(1.3_f32, alpha(col::GOLD, 0.55 * level)),
            ));
        }
        p.text(
            r.min + Vec2::new(18.0, 14.0),
            Align2::LEFT_TOP,
            &self.cur.name,
            bold(15.0),
            col::TEXT,
        );
        let desc = if self.cur.description.is_empty() {
            format!("{} layer(s)", self.cur.layers.len())
        } else {
            self.cur.description.clone()
        };
        let g = ui.fonts(|f| f.layout(desc, font(12.0), col::DIM, r.width() * 0.6));
        p.galley(r.min + Vec2::new(18.0, 34.0), g, col::DIM);
        if self.shared.voices.load(Relaxed) == 0 && peak < 1e-3 {
            p.text(
                Pos2::new(plot.center().x, plot.center().y + 10.0),
                Align2::CENTER_CENTER,
                "Play a note on your controller, the keyboard below or your computer keys (A W S E D ...)",
                font(13.0),
                col::FAINT,
            );
        }
    }

    fn macros(&mut self, ui: &mut Ui, mac: Rect, setter: &ParamSetter) {
        widgets::card(ui.painter(), mac);
        widgets::caption(
            ui.painter(),
            mac.min + Vec2::new(16.0, 14.0),
            "Performance macros",
            col::GOLD,
        );
        ui.painter().text(
            Pos2::new(mac.max.x - 16.0, mac.min.y + 14.0),
            Align2::RIGHT_TOP,
            "CC 21\u{2013}28  \u{00B7}  automatable  \u{00B7}  right-click a knob to assign",
            font(11.0),
            col::FAINT,
        );
        let slot = (mac.width() - 24.0) / 8.0;
        for (i, m) in self.params.macros().into_iter().enumerate() {
            let kr = Rect::from_min_size(
                Pos2::new(mac.min.x + 12.0 + slot * i as f32, mac.min.y + 40.0),
                Vec2::new(slot, mac.height() - 44.0),
            );
            let mut kui = ui.new_child(
                UiBuilder::new()
                    .max_rect(kr)
                    .layout(egui::Layout::top_down(egui::Align::Center)),
            );
            let targets: Vec<String> = self
                .cur
                .macro_maps
                .iter()
                .filter(|mm| mm.macro_idx as usize == i)
                .map(|mm| self.map_label(mm))
                .collect();
            let k = widgets::knob(
                &mut kui,
                Knob {
                    diameter: (slot - 34.0).min(76.0),
                    norm: m.unmodulated_normalized_value(),
                    default_norm: 0.0,
                    label: &title_case(MACRO_NAMES[i]),
                    value_text: &m.to_string(),
                    accent: MACRO_COLORS[i],
                    bipolar: false,
                    mods: &[],
                },
            );
            apply_host(setter, m, &k);
            let tip = if targets.is_empty() {
                "Not assigned in this preset. Assign targets on the MOD page.".to_string()
            } else {
                format!("Moves:\n{}", targets.join("\n"))
            };
            let resp = k.resp.on_hover_text(tip);
            resp.context_menu(|ui| {
                if ui.button("Edit assignments").clicked() {
                    self.mac_sel = i;
                    self.tab = Tab::Mod;
                    ui.close_menu();
                }
            });
        }
    }

    fn articulations(&mut self, ui: &mut Ui, art: Rect, setter: &ParamSetter) {
        widgets::card(ui.painter(), art);
        widgets::caption(
            ui.painter(),
            art.min + Vec2::new(16.0, 14.0),
            "Articulation",
            col::TEAL,
        );
        let ks_on = self.cur.global[G::KsOn as usize] > 0.5;
        let ks_base = self.cur.global[G::KsBase as usize] as u8;
        ui.painter().text(
            Pos2::new(art.max.x - 16.0, art.min.y + 14.0),
            Align2::RIGHT_TOP,
            if ks_on {
                format!(
                    "keyswitches {}\u{2013}{}",
                    note_name(ks_base),
                    note_name(ks_base + 5)
                )
            } else {
                "keyswitches off".to_string()
            },
            font(11.0),
            col::FAINT,
        );
        let engine_art = self.shared.art.load(Relaxed);
        let mut aui = ui.new_child(UiBuilder::new().max_rect(Rect::from_min_max(
            art.min + Vec2::new(16.0, 38.0),
            art.max - Vec2::new(16.0, 8.0),
        )));
        aui.horizontal(|ui| {
            let w = (art.width() - 32.0 - 5.0 * 8.0) / 6.0;
            for (i, a) in ARTICULATION_NAMES.iter().enumerate() {
                let name = self
                    .cur
                    .articulations
                    .get(i)
                    .map_or_else(|| title_case(a), |x| title_case(&x.name));
                if widgets::pill(ui, &name, engine_art == i, col::TEAL, w).clicked() {
                    let pa = &self.params.articulation;
                    setter.begin_set_parameter(pa);
                    setter.set_parameter(pa, i as i32);
                    setter.end_set_parameter(pa);
                }
            }
        });
    }

    /// "Layer 2 · Cutoff +25%" style description of a macro assignment.
    pub(super) fn map_label(&self, m: &MacroMap) -> String {
        let (scope, d) = match m.layer {
            -1 => ("Global".to_string(), GLOBAL_PARAMS.get(m.param as usize)),
            -2 => ("All layers".to_string(), LAYER_PARAMS.get(m.param as usize)),
            l => (
                self.cur
                    .layers
                    .get(l as usize)
                    .map_or_else(|| format!("Layer {}", l + 1), |x| x.name.clone()),
                LAYER_PARAMS.get(m.param as usize),
            ),
        };
        let name = d.map_or("?", |d| d.name);
        format!("{scope} \u{00B7} {name} {:+.0}%", m.amount * 100.0)
    }
}

pub(super) fn chip(ui: &mut Ui, text: &str, selected: bool) -> egui::Response {
    let g = ui.fonts(|f| f.layout_no_wrap(text.to_string(), font(12.0), col::TEXT));
    let (r, resp) = ui.allocate_exact_size(Vec2::new(g.size().x + 16.0, 22.0), Sense::click());
    let p = ui.painter();
    if selected {
        p.rect_filled(r, CornerRadius::same(11), alpha(col::GOLD, 0.2));
        p.rect_stroke(
            r,
            CornerRadius::same(11),
            Stroke::new(1.0_f32, alpha(col::GOLD, 0.8)),
            StrokeKind::Inside,
        );
    } else {
        p.rect_filled(
            r,
            CornerRadius::same(11),
            if resp.hovered() {
                col::PANEL_HI
            } else {
                col::BG1
            },
        );
    }
    p.galley(
        r.center() - g.size() * 0.5,
        g,
        if selected {
            Color32::WHITE
        } else if resp.hovered() {
            col::TEXT
        } else {
            col::DIM
        },
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}
