//! The editor: header with preset navigation and meters, preset browser, PERFORM / LAYERS /
//! EFFECTS pages, a spectrum visualiser and a playable keyboard.

use crate::presets::{self, Entry};
use crate::widgets::{
    self, alpha, bold, caption, card, col, font, gradient_rect, mix, pill, MACRO_COLORS,
};
use crate::{FsParams, GuiMsg, Shared, SCOPE_LEN};
use filmsynth_engine::params::{PDef, G, GLOBAL_PARAMS, L, LAYER_PARAMS, OSC_MODES};
use filmsynth_engine::preset::{io, Preset, ARTICULATION_NAMES, MACRO_NAMES};
use filmsynth_engine::util::fft;
use nih_plug::prelude::{Editor, Param, ParamSetter};
use nih_plug_egui::create_egui_editor;
use nih_plug_egui::egui::{
    self, Align2, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, Pos2,
    Rect, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 800;

const HEADER_H: f32 = 68.0;
const FOOTER_H: f32 = 132.0;
const BROWSER_W: f32 = 268.0;
const PAD: f32 = 16.0;
const BANDS: usize = 160;

pub fn title_case(s: &str) -> String {
    s.split([' ', '_'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// (title, accent, [(parameter, bipolar)])
type KnobGroup<'a> = (&'a str, Color32, Vec<(L, bool)>);

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Perform,
    Layers,
    Effects,
}

struct State {
    params: Arc<FsParams>,
    shared: Arc<Shared>,
    lib: Vec<Entry>,
    cats: Vec<String>,
    cur: Preset,
    cur_index: Option<usize>,
    modified: bool,
    json_dirty: bool,
    gen_seen: u32,
    search: String,
    cat: Option<String>,
    tab: Tab,
    spec: Vec<f32>,
    re: Vec<f64>,
    im: Vec<f64>,
    scope: Vec<f32>,
    saving: bool,
    save_name: String,
    status: Option<(String, Instant)>,
    mouse_note: Option<u8>,
    modwheel: f32,
    expression: f32,
}

pub fn create(params: Arc<FsParams>, shared: Arc<Shared>) -> Option<Box<dyn Editor>> {
    let lib = presets::load_library();
    let cats = presets::categories(&lib);
    let cur = crate::stored_or_default(&params.preset_json.lock().unwrap());
    let state = State {
        cur_index: lib.iter().position(|e| e.preset.name == cur.name),
        params: params.clone(),
        shared,
        lib,
        cats,
        cur,
        modified: false,
        json_dirty: false,
        gen_seen: u32::MAX,
        search: String::new(),
        cat: None,
        tab: Tab::Perform,
        spec: vec![-120.0; BANDS],
        re: vec![0.0; SCOPE_LEN],
        im: vec![0.0; SCOPE_LEN],
        scope: vec![0.0; SCOPE_LEN],
        saving: false,
        save_name: String::new(),
        status: None,
        mouse_note: None,
        modwheel: 0.0,
        expression: 1.0,
    };
    create_egui_editor(
        params.editor_state.clone(),
        state,
        |ctx, _| setup_style(ctx),
        |ctx, setter, st| {
            st.sync_from_host();
            st.frame(ctx, setter);
            ctx.request_repaint();
        },
    )
}

fn setup_style(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "barlow".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/Barlow-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "barlow-sb".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/Barlow-SemiBold.ttf"
        ))),
    );
    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .unwrap()
        .insert(0, "barlow".into());
    let mut b = vec!["barlow-sb".to_string()];
    b.extend(fallback);
    fonts.families.insert(FontFamily::Name("bold".into()), b);
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    v.panel_fill = col::BG0;
    v.window_fill = col::PANEL;
    v.extreme_bg_color = col::BG1;
    v.faint_bg_color = col::PANEL;
    v.override_text_color = Some(col::TEXT);
    v.selection.bg_fill = alpha(col::GOLD, 0.35);
    v.selection.stroke = Stroke::new(1.0_f32, col::GOLD);
    v.text_cursor.stroke = Stroke::new(2.0_f32, col::GOLD);
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.noninteractive,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(8);
        w.bg_stroke = Stroke::new(1.0_f32, col::LINE);
    }
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, col::FAINT);
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, col::GOLD);
    v.widgets.inactive.weak_bg_fill = col::BG1;
    v.widgets.hovered.weak_bg_fill = col::PANEL_HI;
    v.widgets.active.weak_bg_fill = col::PANEL_HI;
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0, 6.0);
        s.spacing.scroll.floating = true;
        s.spacing.scroll.bar_width = 6.0;
        s.text_styles.insert(egui::TextStyle::Body, font(14.0));
        s.text_styles.insert(egui::TextStyle::Button, font(14.0));
    });
}

impl State {
    /// Pick up a preset restored by the host (state load) while the editor is open.
    fn sync_from_host(&mut self) {
        let gen = self.shared.preset_gen.load(Relaxed);
        if gen != self.gen_seen {
            self.gen_seen = gen;
            self.cur = crate::stored_or_default(&self.params.preset_json.lock().unwrap());
            self.cur_index = self.lib.iter().position(|e| e.preset.name == self.cur.name);
            self.modified = false;
        }
    }

    fn load(&mut self, idx: usize, setter: &ParamSetter) {
        let Some(e) = self.lib.get(idx) else { return };
        let p = e.preset.clone();
        *self.params.preset_json.lock().unwrap() = io::to_json(&p);
        *self.shared.pending.lock().unwrap() = Some(Box::new(p.clone()));
        self.cur = p;
        self.cur_index = Some(idx);
        self.modified = false;
        self.json_dirty = false;
        // presets are authored with every macro at zero
        for m in self.params.macros() {
            if m.value() != 0.0 {
                setter.begin_set_parameter(m);
                setter.set_parameter(m, 0.0);
                setter.end_set_parameter(m);
            }
        }
    }

    fn filtered(&self) -> Vec<usize> {
        let q = self.search.to_lowercase();
        (0..self.lib.len())
            .filter(|&i| {
                let p = &self.lib[i].preset;
                self.cat.as_ref().is_none_or(|c| &p.category == c)
                    && (q.is_empty()
                        || p.name.to_lowercase().contains(&q)
                        || p.category.to_lowercase().contains(&q)
                        || p.description.to_lowercase().contains(&q))
            })
            .collect()
    }

    fn step_preset(&mut self, dir: i32, setter: &ParamSetter) {
        let list = self.filtered();
        let list = if list.is_empty() {
            (0..self.lib.len()).collect()
        } else {
            list
        };
        if list.is_empty() {
            return;
        }
        let pos = self
            .cur_index
            .and_then(|c| list.iter().position(|&i| i == c))
            .map(|p| (p as i32 + dir).rem_euclid(list.len() as i32) as usize)
            .unwrap_or(0);
        self.load(list[pos], setter);
    }

    fn set_global(&mut self, g: usize, v: f32) {
        let v = GLOBAL_PARAMS[g].clamp(v);
        self.cur.global[g] = v;
        self.shared.send(GuiMsg::Param {
            layer: -1,
            param: g as u16,
            value: v,
        });
        self.modified = true;
        self.json_dirty = true;
    }

    fn set_layer(&mut self, li: usize, i: usize, v: f32) {
        let v = LAYER_PARAMS[i].clamp(v);
        if let Some(l) = self.cur.layers.get_mut(li) {
            l.p[i] = v;
            self.shared.send(GuiMsg::Param {
                layer: li as i8,
                param: i as u16,
                value: v,
            });
            self.modified = true;
            self.json_dirty = true;
        }
    }

    fn flash(&mut self, s: impl Into<String>) {
        self.status = Some((s.into(), Instant::now()));
    }

    // ------------------------------------------------------------------------------ frame

    fn frame(&mut self, ctx: &Context, setter: &ParamSetter) {
        // commit GUI edits to the persisted state once the mouse is released
        if self.json_dirty && !ctx.input(|i| i.pointer.any_down()) {
            *self.params.preset_json.lock().unwrap() = io::to_json(&self.cur);
            self.json_dirty = false;
        }
        self.update_spectrum();

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(col::BG0))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let p = ui.painter();
                gradient_rect(p, full, col::BG1, col::BG0);
                // letterbox bars
                let header = Rect::from_min_size(full.min, Vec2::new(full.width(), HEADER_H));
                let footer =
                    Rect::from_min_max(Pos2::new(full.min.x, full.max.y - FOOTER_H), full.max);
                gradient_rect(
                    p,
                    header,
                    Color32::from_rgb(3, 4, 6),
                    Color32::from_rgb(9, 11, 16),
                );
                gradient_rect(
                    p,
                    footer,
                    Color32::from_rgb(9, 11, 16),
                    Color32::from_rgb(3, 4, 6),
                );
                p.line_segment(
                    [header.left_bottom(), header.right_bottom()],
                    Stroke::new(1.0_f32, alpha(col::GOLD, 0.25)),
                );
                p.line_segment(
                    [footer.left_top(), footer.right_top()],
                    Stroke::new(1.0_f32, alpha(col::GOLD, 0.18)),
                );

                self.header(ui, header, setter);

                let body = Rect::from_min_max(
                    Pos2::new(full.min.x + PAD, header.max.y + PAD),
                    Pos2::new(full.max.x - PAD, footer.min.y - PAD),
                );
                let browser = Rect::from_min_size(body.min, Vec2::new(BROWSER_W, body.height()));
                let main = Rect::from_min_max(Pos2::new(browser.max.x + PAD, body.min.y), body.max);
                self.browser(ui, browser, setter);
                self.main(ui, main, setter);
                self.footer(ui, footer);
            });
    }

    // ------------------------------------------------------------------------------ header

    fn header(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        let p = ui.painter().clone();
        // logo: an aperture of six lenses
        let lc = Pos2::new(r.min.x + 40.0, r.center().y);
        p.circle_stroke(lc, 17.0, Stroke::new(2.0_f32, col::GOLD));
        for i in 0..6 {
            let a = i as f32 * std::f32::consts::TAU / 6.0 - 0.3;
            p.circle_filled(
                lc + Vec2::new(a.cos(), a.sin()) * 9.5,
                3.6,
                alpha(col::GOLD, 0.9),
            );
        }
        p.circle_filled(lc, 2.5, col::GOLD);
        p.text(
            Pos2::new(r.min.x + 68.0, r.center().y - 3.0),
            Align2::LEFT_BOTTOM,
            widgets::spaced("FilmSynth"),
            bold(21.0),
            col::TEXT,
        );
        p.text(
            Pos2::new(r.min.x + 69.0, r.center().y + 2.0),
            Align2::LEFT_TOP,
            widgets::spaced("cinematic sound design"),
            font(10.5),
            alpha(col::GOLD, 0.8),
        );

        // preset display
        let pw = 440.0;
        let pr = Rect::from_center_size(r.center(), Vec2::new(pw, 46.0));
        p.rect_filled(pr, CornerRadius::same(12), col::BG1);
        p.rect_stroke(
            pr,
            CornerRadius::same(12),
            Stroke::new(1.0_f32, col::LINE),
            StrokeKind::Inside,
        );
        let mut child = ui.new_child(UiBuilder::new().max_rect(pr.shrink2(Vec2::new(8.0, 7.0))));
        child.horizontal_centered(|ui| {
            if widgets::icon_button(ui, 32.0, |p, r, c| widgets::chevron(p, r, c, true))
                .on_hover_text("Previous preset")
                .clicked()
            {
                self.step_preset(-1, setter);
            }
            let (tr, resp) = ui.allocate_exact_size(Vec2::new(pw - 96.0, 32.0), Sense::click());
            let name = if self.modified {
                format!("{}  \u{2022}", self.cur.name)
            } else {
                self.cur.name.clone()
            };
            ui.painter().text(
                Pos2::new(tr.center().x, tr.min.y + 1.0),
                Align2::CENTER_TOP,
                &name,
                bold(17.0),
                if resp.hovered() {
                    Color32::WHITE
                } else {
                    col::TEXT
                },
            );
            ui.painter().text(
                Pos2::new(tr.center().x, tr.max.y + 1.0),
                Align2::CENTER_BOTTOM,
                widgets::spaced(&self.cur.category),
                font(10.0),
                col::GOLD,
            );
            if resp
                .on_hover_text("Click to show this preset in the browser")
                .clicked()
            {
                self.cat = Some(self.cur.category.clone());
                self.search.clear();
            }
            if widgets::icon_button(ui, 32.0, |p, r, c| widgets::chevron(p, r, c, false))
                .on_hover_text("Next preset")
                .clicked()
            {
                self.step_preset(1, setter);
            }
        });

        // right: status / voices / output / meters
        let mx = r.max.x - PAD;
        // meters
        let mr = Rect::from_min_max(
            Pos2::new(mx - 18.0, r.min.y + 12.0),
            Pos2::new(mx, r.max.y - 12.0),
        );
        for ch in 0..2 {
            let x0 = mr.min.x + ch as f32 * 10.0;
            let bar = Rect::from_min_max(Pos2::new(x0, mr.min.y), Pos2::new(x0 + 7.0, mr.max.y));
            p.rect_filled(bar, CornerRadius::same(2), col::BG1);
            let db = 20.0 * self.shared.peak(ch).max(1e-6).log10();
            let t = ((db + 60.0) / 60.0).clamp(0.0, 1.0);
            let fill =
                Rect::from_min_max(Pos2::new(bar.min.x, bar.max.y - bar.height() * t), bar.max);
            let top = if db > -1.0 {
                col::ROSE
            } else if db > -9.0 {
                col::GOLD
            } else {
                col::TEAL
            };
            if t > 0.0 {
                let mut m = egui::Mesh::default();
                m.colored_vertex(fill.left_top(), top);
                m.colored_vertex(fill.right_top(), top);
                m.colored_vertex(fill.right_bottom(), alpha(col::TEAL, 0.5));
                m.colored_vertex(fill.left_bottom(), alpha(col::TEAL, 0.5));
                m.add_triangle(0, 1, 2);
                m.add_triangle(0, 2, 3);
                p.add(Shape::mesh(m));
            }
        }
        // output knob (host parameter)
        let kr = Rect::from_min_size(Pos2::new(mx - 92.0, r.min.y + 4.0), Vec2::new(66.0, 62.0));
        let mut kui = ui.new_child(UiBuilder::new().max_rect(kr));
        let out = &self.params.output;
        let k = widgets::knob(
            &mut kui,
            30.0,
            out.unmodulated_normalized_value(),
            out.default_normalized_value(),
            "Output",
            &out.to_string(),
            col::GOLD,
            false,
        );
        apply_host(setter, out, &k);

        let voices = self.shared.voices.load(Relaxed);
        p.text(
            Pos2::new(mx - 104.0, r.center().y - 9.0),
            Align2::RIGHT_CENTER,
            format!("{voices}"),
            bold(18.0),
            if voices > 0 { col::TEAL } else { col::FAINT },
        );
        p.text(
            Pos2::new(mx - 104.0, r.center().y + 10.0),
            Align2::RIGHT_CENTER,
            widgets::spaced("voices"),
            font(9.5),
            col::DIM,
        );
        if let Some((s, t)) = &self.status {
            if t.elapsed() < Duration::from_secs(4) {
                p.text(
                    Pos2::new(pr.max.x + 18.0, r.center().y),
                    Align2::LEFT_CENTER,
                    s,
                    font(12.0),
                    col::GOLD,
                );
            }
        }
    }

    // ------------------------------------------------------------------------------ browser

    fn browser(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        card(ui.painter(), r);
        let inner = r.shrink(14.0);
        caption(ui.painter(), inner.min, "Presets", col::GOLD);
        let mut child = ui.new_child(UiBuilder::new().id_salt("browser").max_rect(
            Rect::from_min_max(inner.min + Vec2::new(0.0, 24.0), inner.max),
        ));
        let ui = &mut child;
        ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .hint_text("\u{1F50D}  Search presets")
                .desired_width(inner.width())
                .margin(Vec2::new(10.0, 7.0))
                .font(font(14.0)),
        );
        ui.add_space(4.0);
        // category chips
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            if chip(ui, "All", self.cat.is_none()).clicked() {
                self.cat = None;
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
                    let w = ui.available_width();
                    let (rr, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
                    let p = ui.painter();
                    if sel {
                        p.rect_filled(rr, CornerRadius::same(7), mix(col::PANEL, col::GOLD, 0.12));
                        p.rect_filled(
                            Rect::from_min_size(rr.min + Vec2::new(0.0, 6.0), Vec2::new(3.0, 18.0)),
                            CornerRadius::same(1),
                            col::GOLD,
                        );
                    } else if resp.hovered() {
                        p.rect_filled(rr, CornerRadius::same(7), col::PANEL_HI);
                    }
                    p.text(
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
                        Pos2::new(rr.max.x - 10.0, rr.center().y),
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
                }
            });
        if let Some(i) = clicked {
            self.load(i, setter);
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
                if pill(ui, "Save", true, col::GOLD, w).clicked() || enter {
                    self.save_user();
                }
                if pill(ui, "Cancel", false, col::GOLD, w).clicked() {
                    self.saving = false;
                }
            });
        } else if pill(
            ui,
            "+  Save as user preset",
            false,
            col::GOLD,
            inner.width(),
        )
        .on_hover_text(
            presets::user_dir()
                .map(|d| format!("Saved to {}", d.display()))
                .unwrap_or_default(),
        )
        .clicked()
        {
            self.saving = true;
            self.save_name = self.cur.name.clone();
        }
    }

    fn save_user(&mut self) {
        let name = self.save_name.trim().to_string();
        if name.is_empty() {
            return;
        }
        match presets::save_user(&self.cur, &name) {
            Ok(_) => {
                self.lib = presets::load_library();
                self.cats = presets::categories(&self.lib);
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

    // ------------------------------------------------------------------------------ main

    fn main(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        // tab bar
        let tabs = Rect::from_min_size(r.min, Vec2::new(r.width(), 30.0));
        let mut tui = ui.new_child(UiBuilder::new().max_rect(tabs));
        tui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (t, name) in [
                (Tab::Perform, "Perform"),
                (Tab::Layers, "Layers"),
                (Tab::Effects, "Effects"),
            ] {
                if pill(ui, &widgets::spaced(name), self.tab == t, col::GOLD, 112.0).clicked() {
                    self.tab = t;
                }
            }
        });
        // engines used by the preset, right-aligned
        let mut x = r.max.x;
        let engines: Vec<String> = {
            let mut v: Vec<String> = Vec::new();
            for l in &self.cur.layers {
                let m = OSC_MODES[(l.p[L::OscMode as usize] as usize).min(OSC_MODES.len() - 1)];
                let m = title_case(m);
                if !v.contains(&m) {
                    v.push(m);
                }
            }
            v
        };
        for e in engines.iter().rev() {
            let g = ui.fonts(|f| f.layout_no_wrap(e.clone(), font(11.5), col::DIM));
            let w = g.size().x + 16.0;
            let cr = Rect::from_min_size(Pos2::new(x - w, r.min.y + 5.0), Vec2::new(w, 20.0));
            ui.painter().rect_stroke(
                cr,
                CornerRadius::same(10),
                Stroke::new(1.0_f32, col::LINE),
                StrokeKind::Inside,
            );
            ui.painter()
                .galley(cr.center() - g.size() * 0.5, g, col::DIM);
            x -= w + 6.0;
        }
        let body = Rect::from_min_max(r.min + Vec2::new(0.0, 42.0), r.max);
        match self.tab {
            Tab::Perform => self.perform(ui, body, setter),
            Tab::Layers => self.layers(ui, body),
            Tab::Effects => self.effects(ui, body),
        }
    }

    fn perform(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        let art_h = 74.0;
        let mac_h = 168.0;
        let vis = Rect::from_min_max(
            r.min,
            Pos2::new(r.max.x, r.max.y - mac_h - art_h - 2.0 * PAD),
        );
        let mac = Rect::from_min_size(
            Pos2::new(r.min.x, vis.max.y + PAD),
            Vec2::new(r.width(), mac_h),
        );
        let art = Rect::from_min_size(
            Pos2::new(r.min.x, mac.max.y + PAD),
            Vec2::new(r.width(), art_h),
        );

        self.visualiser(ui, vis);

        // macros
        card(ui.painter(), mac);
        caption(
            ui.painter(),
            mac.min + Vec2::new(16.0, 14.0),
            "Performance macros",
            col::GOLD,
        );
        ui.painter().text(
            Pos2::new(mac.max.x - 16.0, mac.min.y + 14.0),
            Align2::RIGHT_TOP,
            "CC 21\u{2013}28  \u{00B7}  automatable",
            font(11.0),
            col::FAINT,
        );
        let slot = (mac.width() - 24.0) / 8.0;
        for (i, m) in self.params.macros().into_iter().enumerate() {
            let kr = Rect::from_min_size(
                Pos2::new(mac.min.x + 12.0 + slot * i as f32, mac.min.y + 40.0),
                Vec2::new(slot, mac_h - 44.0),
            );
            let mut kui = ui.new_child(
                UiBuilder::new()
                    .max_rect(kr)
                    .layout(egui::Layout::top_down(egui::Align::Center)),
            );
            let k = widgets::knob(
                &mut kui,
                (slot - 34.0).min(76.0),
                m.unmodulated_normalized_value(),
                0.0,
                &title_case(MACRO_NAMES[i]),
                &m.to_string(),
                MACRO_COLORS[i],
                false,
            );
            apply_host(setter, m, &k);
        }

        // articulations
        card(ui.painter(), art);
        caption(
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
                if pill(ui, &title_case(a), engine_art == i, col::TEAL, w).clicked() {
                    let pa = &self.params.articulation;
                    setter.begin_set_parameter(pa);
                    setter.set_parameter(pa, i as i32);
                    setter.end_set_parameter(pa);
                }
            }
        });
    }

    fn visualiser(&mut self, ui: &mut Ui, r: Rect) {
        card(ui.painter(), r);
        let p = ui.painter_at(r.shrink(1.0));
        let plot = r.shrink2(Vec2::new(18.0, 16.0));
        let plot = Rect::from_min_max(
            plot.min + Vec2::new(0.0, 20.0),
            plot.max - Vec2::new(0.0, 14.0),
        );
        let fx = |f: f32| plot.min.x + plot.width() * ((f / 20.0).log10() / 3.0);
        let fy = |db: f32| plot.max.y - plot.height() * ((db + 84.0) / 84.0).clamp(0.0, 1.0);
        // grid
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
        // spectrum fill + line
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
        p.add(Shape::mesh(m));
        for (w, a) in [(7.0_f32, 0.07), (3.5_f32, 0.16)] {
            p.add(Shape::line(
                pts.clone(),
                Stroke::new(w, alpha(col::TEAL, a * level)),
            ));
        }
        // gradient-coloured top line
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
            p.add(Shape::line(
                wave,
                Stroke::new(1.3_f32, alpha(col::GOLD, 0.55 * level)),
            ));
        }

        // titles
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
                "Play a note on your controller or the keyboard below",
                font(13.0),
                col::FAINT,
            );
        }
    }

    fn update_spectrum(&mut self) {
        let n = SCOPE_LEN;
        let pos = self.shared.scope_pos.load(Relaxed);
        for i in 0..n {
            self.scope[i] = f32::from_bits(self.shared.scope[(pos + i) & (n - 1)].load(Relaxed));
        }
        for i in 0..n {
            let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n as f64).cos();
            self.re[i] = self.scope[i] as f64 * w;
            self.im[i] = 0.0;
        }
        fft(&mut self.re, &mut self.im, false);
        let sr = self.shared.sample_rate.load(Relaxed).max(8000) as f32;
        let bin_hz = sr / n as f32;
        let mag = |k: usize| -> f32 {
            let k = k.min(n / 2);
            ((self.re[k] * self.re[k] + self.im[k] * self.im[k]).sqrt() * 4.0 / n as f64) as f32
        };
        for (b, s) in self.spec.iter_mut().enumerate() {
            let f0 = 20.0 * 1000f32.powf(b as f32 / BANDS as f32);
            let f1 = 20.0 * 1000f32.powf((b + 1) as f32 / BANDS as f32);
            let (b0, b1) = (f0 / bin_hz, f1 / bin_hz);
            let m = if b1 - b0 < 1.0 {
                // narrower than a bin: interpolate the magnitude at the band centre
                let c = 0.5 * (b0 + b1);
                let k = c as usize;
                let t = c - k as f32;
                mag(k) * (1.0 - t) + mag(k + 1) * t
            } else {
                (b0 as usize..=b1.ceil() as usize).fold(0.0f32, |a, k| a.max(mag(k)))
            };
            // pink tilt so a balanced mix reads flat
            let fc = (f0 * f1).sqrt();
            let db = 20.0 * m.max(1e-7).log10() + 3.0 * (fc / 1000.0).log2();
            *s = if db > *s {
                db * 0.65 + *s * 0.35
            } else {
                (*s - 1.4).max(db)
            };
        }
    }

    // ------------------------------------------------------------------------------ layers

    fn layers(&mut self, ui: &mut Ui, r: Rect) {
        let n = self.cur.layers.len();
        let mut child = ui.new_child(UiBuilder::new().id_salt("layers-page").max_rect(r));
        egui::ScrollArea::vertical()
            .id_salt("layers-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                for li in 0..n {
                    let w = ui.available_width() - 4.0;
                    let (lr, _) = ui.allocate_exact_size(Vec2::new(w, 226.0), Sense::hover());
                    self.layer_card(ui, lr, li);
                    ui.add_space(10.0);
                }
            });
    }

    /// A clickable selector for a choice / integer parameter; returns the new value.
    fn choice_pill(
        ui: &mut Ui,
        at: Rect,
        d: &PDef,
        v: f32,
        text: &str,
        accent: Color32,
        on: bool,
    ) -> Option<f32> {
        let mut pui = ui.new_child(UiBuilder::new().max_rect(at));
        let resp = pill(&mut pui, text, on, accent, at.width()).on_hover_text(format!(
            "{}: click for next, right-click for previous",
            d.name
        ));
        let span = (d.max - d.min).round() as i32 + 1;
        let step = if resp.clicked() {
            1
        } else if resp.secondary_clicked() {
            -1
        } else {
            0
        };
        (step != 0).then(|| ((v - d.min).round() as i32 + step).rem_euclid(span) as f32 + d.min)
    }

    fn layer_card(&mut self, ui: &mut Ui, r: Rect, li: usize) {
        let accent = MACRO_COLORS[(li * 3 + 4) % 8];
        card(ui.painter(), r);
        let lp = self.cur.layers[li].p;
        let mode = (lp[L::OscMode as usize] as usize).min(OSC_MODES.len() - 1);
        let p = ui.painter().clone();
        let badge = r.min + Vec2::new(30.0, 32.0);
        p.circle_filled(badge, 14.0, alpha(accent, 0.16));
        p.circle_stroke(badge, 14.0, Stroke::new(1.5_f32, accent));
        p.text(
            badge,
            Align2::CENTER_CENTER,
            format!("{}", li + 1),
            bold(13.0),
            accent,
        );
        let name_g = ui.fonts(|f| {
            f.layout(
                self.cur.layers[li].name.clone(),
                bold(15.0),
                col::TEXT,
                100.0,
            )
        });
        p.galley(r.min + Vec2::new(52.0, 22.0), name_g, col::TEXT);
        p.text(
            r.min + Vec2::new(18.0, 62.0),
            Align2::LEFT_TOP,
            widgets::spaced(OSC_MODES[mode]),
            bold(10.5),
            accent,
        );

        let (lo, hi) = (lp[L::KeyLo as usize] as u8, lp[L::KeyHi as usize] as u8);
        let range = if lo == 0 && hi >= 127 {
            "Full keyboard".to_string()
        } else {
            format!("{}\u{2013}{}", note_name(lo), note_name(hi))
        };
        let vm = filmsynth_engine::params::VOICE_MODES[(lp[L::VoiceMode as usize] as usize).min(2)];
        let info = [
            ("Keys", range),
            ("Voice", title_case(vm)),
            ("Unison", format!("{}", lp[L::Uni as usize] as i32)),
        ];
        for (k, (a, b)) in info.iter().enumerate() {
            let y = r.min.y + 86.0 + k as f32 * 18.0;
            p.text(
                Pos2::new(r.min.x + 18.0, y),
                Align2::LEFT_TOP,
                *a,
                font(11.0),
                col::FAINT,
            );
            p.text(
                Pos2::new(r.min.x + 150.0, y),
                Align2::RIGHT_TOP,
                b,
                font(11.5),
                col::DIM,
            );
        }
        // amp envelope sketch (log-ish time axis)
        let g = Rect::from_min_size(
            Pos2::new(r.min.x + 18.0, r.max.y - 64.0),
            Vec2::new(132.0, 48.0),
        );
        p.rect_filled(g, CornerRadius::same(6), col::BG1);
        let t = |s: f32| (1.0 + s * 4.0).ln();
        let (a, d, sus, rel) = (
            lp[L::AmpA as usize],
            lp[L::AmpD as usize],
            lp[L::AmpS as usize],
            lp[L::AmpR as usize],
        );
        let hold = 0.6;
        let total = t(a) + t(d) + hold + t(rel);
        let sx = |x: f32| g.min.x + 6.0 + (g.width() - 12.0) * x / total;
        let sy = |y: f32| g.max.y - 6.0 - (g.height() - 12.0) * y;
        let pts = vec![
            Pos2::new(sx(0.0), sy(0.0)),
            Pos2::new(sx(t(a)), sy(1.0)),
            Pos2::new(sx(t(a) + t(d)), sy(sus)),
            Pos2::new(sx(t(a) + t(d) + hold), sy(sus)),
            Pos2::new(sx(total), sy(0.0)),
        ];
        let mut m = egui::Mesh::default();
        for (i, q) in pts.iter().enumerate() {
            m.colored_vertex(*q, alpha(accent, 0.28));
            m.colored_vertex(Pos2::new(q.x, sy(0.0)), alpha(accent, 0.02));
            if i > 0 {
                let k = (i * 2) as u32;
                m.add_triangle(k - 2, k - 1, k);
                m.add_triangle(k - 1, k + 1, k);
            }
        }
        p.add(Shape::mesh(m));
        p.add(Shape::line(pts, Stroke::new(1.6_f32, accent)));

        // knob groups: two rows
        let x0 = r.min.x + 172.0;
        let wide = r.max.x - x0 - 12.0;
        let row_h = 102.0;
        let character: [L; 4] = match OSC_MODES[mode] {
            "analog" => [L::Detune, L::Spread, L::Sub, L::Noise],
            "wavetable" => [L::WtPos, L::WtFine, L::Detune, L::Spread],
            "fm" => [L::FmFb, L::FmLevel2, L::FmLevel3, L::FmRatio2],
            "additive" => [L::AddTilt, L::AddOdd, L::AddStretch, L::AddRipple],
            "granular" => [L::GrDensity, L::GrSize, L::GrPosJit, L::GrPitchJit],
            "string" | "bowed" | "blown" => [L::PhyBright, L::PhyDamp, L::PhyDecay, L::PhyPressure],
            "modal" => [L::MdStrike, L::PhyDecay, L::MdStretch, L::PhyBright],
            _ => [L::CineTone, L::CineDrive, L::CineNoise, L::CineSpan],
        };
        let groups: [KnobGroup; 4] = [
            (
                "Mix",
                col::BLUE,
                vec![
                    (L::Level, false),
                    (L::Pan, true),
                    (L::SendRev, false),
                    (L::SendDly, false),
                    (L::SendCho, false),
                ],
            ),
            (
                "Filter",
                col::TEAL,
                vec![
                    (L::F1Cut, false),
                    (L::F1Res, false),
                    (L::F1EnvAmt, true),
                    (L::F1Drive, false),
                ],
            ),
            (
                "Amp envelope",
                col::GOLD,
                vec![
                    (L::AmpA, false),
                    (L::AmpD, false),
                    (L::AmpS, false),
                    (L::AmpR, false),
                ],
            ),
            (
                OSC_MODES[mode],
                accent,
                character
                    .iter()
                    .map(|c| (*c, matches!(c, L::AddOdd | L::MdStretch | L::WtFine)))
                    .collect(),
            ),
        ];
        let slot = wide / 9.0;
        for (gi, (title, c, knobs)) in groups.iter().enumerate() {
            let row = gi / 2;
            let col_start = if gi % 2 == 0 {
                0.0
            } else if row == 0 {
                5.0
            } else {
                4.0
            };
            let gx = x0 + slot * col_start;
            let gy = r.min.y + 14.0 + row as f32 * (row_h + 4.0);
            let gw = slot * knobs.len() as f32;
            p.text(
                Pos2::new(gx + 8.0, gy),
                Align2::LEFT_TOP,
                widgets::spaced(title),
                bold(10.0),
                alpha(*c, 0.85),
            );
            p.line_segment(
                [
                    Pos2::new(gx + 8.0, gy + 15.0),
                    Pos2::new(gx + gw - 8.0, gy + 15.0),
                ],
                Stroke::new(1.0_f32, alpha(col::LINE, 0.8)),
            );
            if *title == "Filter" {
                let d = &LAYER_PARAMS[L::F1Type as usize];
                let v = lp[L::F1Type as usize];
                let text = widgets::fmt_value(d, v);
                let w = ui.fonts(|f| {
                    f.layout_no_wrap(text.clone(), bold(12.0), col::TEXT)
                        .size()
                        .x
                }) + 22.0;
                let at = Rect::from_min_size(Pos2::new(gx + 72.0, gy - 7.0), Vec2::new(w, 22.0));
                if let Some(nv) = Self::choice_pill(ui, at, d, v, &text, *c, false) {
                    self.set_layer(li, L::F1Type as usize, nv);
                }
            }
            for (k, (pl, bip)) in knobs.iter().enumerate() {
                let pi = *pl as usize;
                let kr = Rect::from_min_size(
                    Pos2::new(gx + slot * k as f32, gy + 22.0),
                    Vec2::new(slot, row_h - 22.0),
                );
                let mut kui = ui.new_child(
                    UiBuilder::new()
                        .max_rect(kr)
                        .layout(egui::Layout::top_down(egui::Align::Center)),
                );
                let d = &LAYER_PARAMS[pi];
                let v = lp[pi];
                let ko = widgets::knob(
                    &mut kui,
                    40.0,
                    d.norm(v),
                    d.norm(d.def),
                    &short_label(d.name),
                    &widgets::fmt_value(d, v),
                    *c,
                    *bip,
                );
                if let Some(nv) = ko.value {
                    self.set_layer(li, pi, d.denorm(nv));
                }
            }
        }
    }

    // ------------------------------------------------------------------------------ effects

    fn effects(&mut self, ui: &mut Ui, r: Rect) {
        let gap = PAD;
        let row_h = (r.height() - 2.0 * gap) / 3.0;
        let rows: [Rect; 3] = std::array::from_fn(|i| {
            Rect::from_min_size(
                Pos2::new(r.min.x, r.min.y + i as f32 * (row_h + gap)),
                Vec2::new(r.width(), row_h),
            )
        });
        let split = |row: Rect, frac: f32| {
            let w = (row.width() - gap) * frac;
            (
                Rect::from_min_size(row.min, Vec2::new(w, row.height())),
                Rect::from_min_max(Pos2::new(row.min.x + w + gap, row.min.y), row.max),
            )
        };
        self.fx_card(
            ui,
            rows[0],
            "Reverb",
            col::VIOLET,
            &[
                G::RevReturn,
                G::RevPre,
                G::RevSize,
                G::RevDecay,
                G::RevDamp,
                G::RevLow,
                G::RevModDepth,
                G::RevShimmer,
                G::RevWidth,
            ],
            &[G::RevFreeze],
        );
        let (a, b) = split(rows[1], 0.6);
        self.fx_card(
            ui,
            a,
            "Delay",
            col::BLUE,
            &[G::DlyReturn, G::DlyTime, G::DlyFb, G::DlyDamp, G::DlyToRev],
            &[G::DlyMode, G::DlySync],
        );
        self.fx_card(
            ui,
            b,
            "Chorus",
            col::TEAL,
            &[G::ChReturn, G::ChRate, G::ChDepth],
            &[],
        );
        let (a, b) = split(rows[2], 0.5);
        self.fx_card(
            ui,
            a,
            "Drive",
            col::AMBER,
            &[G::SatDrive, G::SatTone, G::SatMix],
            &[G::SatMode],
        );
        self.fx_card(
            ui,
            b,
            "Master",
            col::GOLD,
            &[G::WidthAmt, G::WidthBass, G::MasterGain, G::Ceiling],
            &[],
        );
    }

    fn fx_card(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        title: &str,
        accent: Color32,
        knobs: &[G],
        choices: &[G],
    ) {
        card(ui.painter(), r);
        caption(ui.painter(), r.min + Vec2::new(16.0, 14.0), title, accent);
        // choice selectors in the caption row, right-aligned
        let mut x = r.max.x - 14.0;
        for g in choices.iter().rev() {
            let gi = *g as usize;
            let d = &GLOBAL_PARAMS[gi];
            let v = self.cur.global[gi];
            let text = if *g == G::DlySync {
                if v < 0.5 {
                    "Free".to_string()
                } else {
                    format!(
                        "Sync {}",
                        filmsynth_engine::params::DIV_NAMES[(v as usize).min(17)]
                    )
                }
            } else if *g == G::RevFreeze {
                if v > 0.5 {
                    "Freeze on".into()
                } else {
                    "Freeze".into()
                }
            } else {
                widgets::fmt_value(d, v)
            };
            let w = ui.fonts(|f| {
                f.layout_no_wrap(text.clone(), bold(12.0), col::TEXT)
                    .size()
                    .x
            }) + 26.0;
            let pr = Rect::from_min_size(Pos2::new(x - w, r.min.y + 8.0), Vec2::new(w, 26.0));
            let on = *g == G::RevFreeze && v > 0.5;
            if let Some(nv) = Self::choice_pill(ui, pr, d, v, &text, accent, on) {
                self.set_global(gi, nv);
            }
            x -= w + 6.0;
        }
        let x0 = r.min.x + 8.0;
        let slot = ((r.width() - 16.0) / knobs.len() as f32).min(104.0);
        let dia = (r.height() - 86.0).clamp(36.0, 58.0);
        for (k, g) in knobs.iter().enumerate() {
            let gi = *g as usize;
            let d = &GLOBAL_PARAMS[gi];
            let v = self.cur.global[gi];
            let kr = Rect::from_min_size(
                Pos2::new(x0 + slot * k as f32, r.min.y + 44.0),
                Vec2::new(slot, r.height() - 48.0),
            );
            let mut kui = ui.new_child(
                UiBuilder::new()
                    .max_rect(kr)
                    .layout(egui::Layout::top_down(egui::Align::Center)),
            );
            let ko = widgets::knob(
                &mut kui,
                dia,
                d.norm(v),
                d.norm(d.def),
                &short_label(d.name),
                &widgets::fmt_value(d, v),
                accent,
                false,
            );
            if let Some(nv) = ko.value {
                self.set_global(gi, d.denorm(nv));
            }
        }
    }

    // ------------------------------------------------------------------------------ footer

    fn footer(&mut self, ui: &mut Ui, r: Rect) {
        let inner = r.shrink2(Vec2::new(PAD, 14.0));
        // mod wheel and expression strips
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
            x += 34.0;
        }
        let kb = Rect::from_min_max(Pos2::new(x + 6.0, inner.min.y), inner.max);
        self.keyboard(ui, kb);
    }

    fn keyboard(&mut self, ui: &mut Ui, r: Rect) {
        const LO: u8 = 21; // A0
        const HI: u8 = 108; // C8
        let is_black = |n: u8| matches!(n % 12, 1 | 3 | 6 | 8 | 10);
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
        let p = ui.painter_at(r.expand(2.0));
        let ks_on = self.cur.global[G::KsOn as usize] > 0.5;
        let ks = self.cur.global[G::KsBase as usize] as u8;
        let held = |n: u8| self.shared.notes[n as usize].load(Relaxed);
        // layer key ranges as a thin colour band above the keys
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
        for n in LO..=HI {
            if !is_black(n) {
                continue;
            }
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
            p.rect_filled(
                k.translate(Vec2::new(1.5, 2.0)),
                CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: 3,
                    se: 3,
                },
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
                CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: 3,
                    se: 3,
                },
                Stroke::new(1.0_f32, Color32::from_rgb(4, 4, 6)),
                StrokeKind::Inside,
            );
        }
        // glow on held keys
        for n in LO..=HI {
            let v = held(n);
            if v > 0 {
                let k = if is_black(n) {
                    black_rect(n)
                } else {
                    white_rect(n)
                };
                let a = 0.25 + 0.5 * v as f32 / 127.0;
                p.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(k.min.x, r.min.y - 4.0),
                        Vec2::new(k.width(), 3.0),
                    ),
                    CornerRadius::same(1),
                    alpha(col::TEAL, a),
                );
            }
        }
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
    }
}

fn chip(ui: &mut Ui, text: &str, selected: bool) -> egui::Response {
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

fn apply_host<P: Param>(setter: &ParamSetter, p: &P, k: &widgets::KnobOut) {
    if k.started {
        setter.begin_set_parameter(p);
    }
    if let Some(v) = k.value {
        setter.set_parameter_normalized(p, v);
    }
    if k.stopped {
        setter.end_set_parameter(p);
    }
}

fn note_name(n: u8) -> String {
    const N: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!("{}{}", N[(n % 12) as usize], n as i32 / 12 - 1)
}

/// Shorten registry names for knob captions ("Filter 2 Cutoff" -> "Cutoff", etc.).
fn short_label(name: &str) -> String {
    let s = match name {
        "Layer Level" => "Level",
        "Layer Pan" => "Pan",
        "Amp Attack" => "Attack",
        "Amp Release" => "Release",
        "Reverb Send" => "Reverb",
        "Delay Send" => "Delay",
        "Reverb Return" => "Mix",
        "Delay Return" => "Mix",
        "Chorus Return" => "Mix",
        "Decay (RT60)" => "Decay",
        "HF Damping" => "Damping",
        "Modulation Depth" => "Modulation",
        "Delay Time" => "Time",
        "Damping (LP)" => "Damping",
        "Delay to Reverb" => "To Reverb",
        "Chorus Rate" => "Rate",
        "Chorus Depth" => "Depth",
        "Saturation Mix" => "Mix",
        "Stereo Width" => "Width",
        "Bass Mono Freq" => "Bass Mono",
        "Master Gain" => "Gain",
        "Limiter Ceiling" => "Ceiling",
        "Unison Detune" => "Detune",
        "Unison Spread" => "Spread",
        "Table Position" => "Position",
        "Spectral Tilt" => "Tilt",
        "Grain Density" => "Density",
        "Grain Size" => "Grain",
        "Strike Hardness" => "Strike",
        "Decay Time" => "Decay",
        "Op2 Level" => "Op 2",
        "Op3 Level" => "Op 3",
        "Op2 Ratio" => "Ratio 2",
        "Amp Decay" => "Decay",
        "Amp Sustain" => "Sustain",
        "Chorus Send" => "Chorus",
        "Env Amount" => "Env",
        "Sub Level" => "Sub",
        "Noise Level" => "Noise",
        "Wavetable Fine" => "Fine",
        "Odd/Even Balance" => "Odd/Even",
        "Inharmonicity" => "Stretch",
        "Spectral Ripple" => "Ripple",
        "Position Jitter" => "Scatter",
        "Pitch Jitter" => "Pitch Var",
        "Mode Stretch" => "Stretch",
        "Noise Mix" => "Noise",
        "Sweep Span" => "Span",
        other => other,
    };
    s.to_string()
}
