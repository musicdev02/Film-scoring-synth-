//! The editor: header with preset navigation and meters, preset browser, PERFORM / LAYERS / MOD /
//! PLAY / EFFECTS pages, a spectrum visualiser, performance controls and a playable keyboard.
//!
//! The window is resizable (drag the bottom-right corner) and follows the host's DPI scale. The
//! UI is only redrawn on input, on parameter / preset changes, and at up to 30 Hz while sound is
//! playing, so an idle editor costs next to nothing.

use crate::editor;
use crate::presets::{self, Entry};
use crate::widgets::{
    self, alpha, bold, caption, card, col, font, gradient_rect, mix, pill, MACRO_COLORS,
};
use crate::{read, write, FsParams, GuiMsg, Shared, SCOPE_LEN};
use egui_baseview::egui::{
    self, Align2, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, Pos2,
    Rect, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
};
use filmsynth_engine::params::{
    is_modulatable, Curve, PDef, Scale, Src, CURVE_NAMES, G, GLOBAL_PARAMS, L, LAYER_PARAMS,
    NSLOTS, OSC_MODES, SRC_NAMES,
};
use filmsynth_engine::preset::{
    LayerPatch, MacroMap, Preset, ARTICULATION_NAMES, MACRO_NAMES, MAX_LAYERS,
};
use filmsynth_engine::synth::{PreparedPreset, MAX_MACRO_MAPS};
use filmsynth_engine::tuning::Tuning;
use filmsynth_engine::util::fft;
use nih_plug::prelude::{Editor, Param, ParamSetter};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 800;
pub const MIN_W: u32 = 980;
pub const MIN_H: u32 = 660;

const HEADER_H: f32 = 68.0;
const FOOTER_H: f32 = 132.0;
const BROWSER_W: f32 = 268.0;
const PAD: f32 = 16.0;
const BANDS: usize = 160;
/// Redraw interval while sound is playing.
const ACTIVE_FRAME: Duration = Duration::from_millis(33);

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

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Perform,
    Layers,
    Mod,
    Play,
    Effects,
}

/// An engine parameter edited by a control: global, or (layer, index).
#[derive(Clone, Copy)]
enum P {
    G(usize),
    L(usize, usize),
}

impl P {
    fn def(self) -> &'static PDef {
        match self {
            P::G(g) => &GLOBAL_PARAMS[g],
            P::L(_, i) => &LAYER_PARAMS[i],
        }
    }
    fn layer_index(self) -> (i8, usize) {
        match self {
            P::G(g) => (-1, g),
            P::L(l, i) => (l as i8, i),
        }
    }
}

/// Global parameters whose id starts with one of `prefixes`.
fn globals(prefixes: &[&str]) -> Vec<P> {
    (0..GLOBAL_PARAMS.len())
        .filter(|&g| prefixes.iter().any(|p| GLOBAL_PARAMS[g].id.starts_with(p)))
        .map(P::G)
        .collect()
}

/// Parameters of layer `li` whose id starts with one of `prefixes`.
fn layer_params(li: usize, prefixes: &[&str]) -> Vec<P> {
    (0..LAYER_PARAMS.len())
        .filter(|&i| prefixes.iter().any(|p| LAYER_PARAMS[i].id.starts_with(p)))
        .map(|i| P::L(li, i))
        .collect()
}

struct State {
    params: Arc<FsParams>,
    shared: Arc<Shared>,
    lib: Vec<Entry>,
    cats: Vec<String>,
    cur: Preset,
    cur_index: Option<usize>,
    modified: bool,
    /// GUI edits not yet written to the preset store (written when the mouse is released).
    dirty: bool,
    gen_seen: u32,
    /// Last observed value of every host parameter.
    host_seen: Vec<f32>,
    /// Host parameters with an open edit gesture.
    gestures: Vec<usize>,
    /// Bring the host parameters in line with `cur` on the next frame.
    need_align: bool,
    search: String,
    cat: Option<String>,
    tab: Tab,
    layer_sel: usize,
    spec: Vec<f32>,
    re: Vec<f64>,
    im: Vec<f64>,
    scope: Vec<f32>,
    last_spec: Instant,
    saving: bool,
    save_name: String,
    status: Option<(String, Instant)>,
    mouse_note: Option<u8>,
    modwheel: f32,
    expression: f32,
    bend: f32,
    sustain: bool,
    grain_path: String,
    scl_path: String,
    kbm_path: String,
}

pub fn create(params: Arc<FsParams>, shared: Arc<Shared>) -> Option<Box<dyn Editor>> {
    let lib = presets::load_library();
    let cats = presets::categories(&lib);
    let cur = params.current_preset();
    let host_seen = params.engine.iter().map(|h| h.param.value()).collect();
    let state = State {
        cur_index: lib.iter().position(|e| e.preset.name == cur.name),
        gen_seen: params.store.gen.load(Relaxed),
        params: params.clone(),
        shared,
        lib,
        cats,
        cur,
        modified: false,
        dirty: false,
        host_seen,
        gestures: Vec::new(),
        need_align: true,
        search: String::new(),
        cat: None,
        tab: Tab::Perform,
        layer_sel: 0,
        spec: vec![-120.0; BANDS],
        re: vec![0.0; SCOPE_LEN],
        im: vec![0.0; SCOPE_LEN],
        scope: vec![0.0; SCOPE_LEN],
        last_spec: Instant::now(),
        saving: false,
        save_name: String::new(),
        status: None,
        mouse_note: None,
        modwheel: 0.0,
        expression: 1.0,
        bend: 0.0,
        sustain: false,
        grain_path: String::new(),
        scl_path: String::new(),
        kbm_path: String::new(),
    };
    editor::create(
        params.editor.clone(),
        state,
        |ctx, _| setup_style(ctx),
        |ctx, setter, st| st.frame(ctx, setter),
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
    /// Pick up a preset restored by the host and parameter changes made by the host (automation,
    /// generic editor). Returns true if anything changed.
    fn sync_from_host(&mut self) -> bool {
        let mut changed = false;
        let gen = self.params.store.gen.load(Relaxed);
        if gen != self.gen_seen {
            self.gen_seen = gen;
            self.cur = self.params.current_preset();
            self.cur_index = self.lib.iter().position(|e| e.preset.name == self.cur.name);
            self.modified = false;
            self.dirty = false;
            self.need_align = true;
            changed = true;
        }
        for (i, hp) in self.params.engine.iter().enumerate() {
            let v = hp.param.value();
            if v != self.host_seen[i] {
                self.host_seen[i] = v;
                changed = true;
                let ev = hp.def().denorm(v);
                if hp.layer < 0 {
                    self.cur.global[hp.index as usize] = ev;
                } else if let Some(l) = self.cur.layers.get_mut(hp.layer as usize) {
                    l.p[hp.index as usize] = ev;
                }
            }
        }
        changed
    }

    /// Set every host parameter that differs from `cur` (layers the preset lacks get their
    /// defaults), so automation lanes and the host's generic editor show the real sound.
    fn align_host(&mut self, setter: &ParamSetter) {
        self.end_gestures(setter);
        for hp in &self.params.engine {
            let d = hp.def();
            let v = if hp.layer < 0 {
                self.cur.global[hp.index as usize]
            } else {
                self.cur
                    .layers
                    .get(hp.layer as usize)
                    .map_or(d.def, |l| l.p[hp.index as usize])
            };
            let n = d.norm(v);
            if (hp.param.unmodulated_normalized_value() - n).abs() > 1e-5 {
                setter.begin_set_parameter(&hp.param);
                setter.set_parameter_normalized(&hp.param, n);
                setter.end_set_parameter(&hp.param);
            }
        }
    }

    /// Hand a complete preset to the audio thread (built here, swapped in there) and make it
    /// the stored state.
    fn install(&mut self, p: Preset, setter: &ParamSetter) {
        // a full queue means the audio thread is not running: the newest preset wins
        drop(
            self.shared
                .presets_in
                .force_push(Box::new(PreparedPreset::new(p.clone()))),
        );
        *write(&self.params.store.preset) = p.clone();
        for t in &self.params.touched {
            t.store(false, Relaxed);
        }
        self.cur = p;
        self.dirty = false;
        self.layer_sel = self.layer_sel.min(self.cur.layers.len().saturating_sub(1));
        self.align_host(setter);
    }

    /// Load a library preset. The macros keep their values (they are performance controls,
    /// possibly automated by the host).
    fn load(&mut self, idx: usize, setter: &ParamSetter) {
        let Some(e) = self.lib.get(idx) else { return };
        let p = e.preset.clone();
        self.install(p, setter);
        self.cur_index = Some(idx);
        self.modified = false;
    }

    /// Re-install the edited preset (structural edits: layers, tuning).
    fn reinstall(&mut self, setter: &ParamSetter) {
        let p = self.cur.clone();
        self.install(p, setter);
        self.modified = true;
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

    fn get(&self, p: P) -> f32 {
        match p {
            P::G(g) => self.cur.global[g],
            P::L(l, i) => self
                .cur
                .layers
                .get(l)
                .map_or(LAYER_PARAMS[i].def, |x| x.p[i]),
        }
    }

    /// Edit an engine parameter: through the host when it is a host parameter (so the edit is
    /// recorded as automation), directly otherwise.
    fn set(&mut self, setter: &ParamSetter, p: P, v: f32) {
        let d = p.def();
        let v = d.clamp(v);
        match p {
            P::G(g) => self.cur.global[g] = v,
            P::L(l, i) => match self.cur.layers.get_mut(l) {
                Some(x) => x.p[i] = v,
                None => return,
            },
        }
        self.modified = true;
        self.dirty = true;
        let (layer, idx) = p.layer_index();
        if let Some(hi) = self.params.host_index(layer, idx) {
            let hp = &self.params.engine[hi].param;
            if !self.gestures.contains(&hi) {
                setter.begin_set_parameter(hp);
                self.gestures.push(hi);
            }
            setter.set_parameter_normalized(hp, d.norm(v));
        } else {
            self.shared.send(GuiMsg::Param {
                layer,
                param: idx as u16,
                value: v,
            });
        }
    }

    /// Close edit gestures and commit GUI edits to the saved state once the mouse is up (a
    /// cheap clone; the preset is serialised only when the host saves).
    fn commit(&mut self, ctx: &Context, setter: &ParamSetter) {
        if !ctx.input(|i| i.pointer.any_down()) {
            self.end_gestures(setter);
            if self.dirty {
                self.dirty = false;
                *write(&self.params.store.preset) = self.cur.clone();
            }
        }
    }

    fn end_gestures(&mut self, setter: &ParamSetter) {
        for hi in self.gestures.drain(..) {
            setter.end_set_parameter(&self.params.engine[hi].param);
        }
    }

    fn flash(&mut self, s: impl Into<String>) {
        self.status = Some((s.into(), Instant::now()));
    }

    // ------------------------------------------------------------------------------ frame

    fn frame(&mut self, ctx: &Context, setter: &ParamSetter) {
        self.shared.collect_garbage();
        let changed = self.sync_from_host();
        if self.need_align {
            self.need_align = false;
            self.align_host(setter);
        }
        let playing = self.shared.voices.load(Relaxed) > 0
            || self.shared.peak(0).max(self.shared.peak(1)) > 1e-4;
        let active = playing || self.spec.iter().any(|s| *s > -110.0);
        if active && self.last_spec.elapsed() >= ACTIVE_FRAME {
            self.last_spec = Instant::now();
            self.update_spectrum();
        }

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
                editor::resize_corner(
                    ui,
                    &self.params.editor,
                    Vec2::new(MIN_W as f32, MIN_H as f32),
                );
            });

        self.commit(ctx, setter);

        // input repaints by itself; otherwise redraw only when something changed or plays
        if changed {
            ctx.request_repaint();
        } else if active {
            ctx.request_repaint_after(ACTIVE_FRAME);
        }
        if let Some((_, t)) = &self.status {
            let left = Duration::from_secs(4).saturating_sub(t.elapsed());
            if !left.is_zero() {
                ctx.request_repaint_after(left);
            }
        }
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
                self.dirty = true;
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
                (Tab::Mod, "Mod"),
                (Tab::Play, "Play"),
                (Tab::Effects, "Effects"),
            ] {
                if pill(ui, &widgets::spaced(name), self.tab == t, col::GOLD, 96.0).clicked() {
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
            Tab::Layers => self.layers(ui, body, setter),
            Tab::Mod => self.mod_page(ui, body, setter),
            Tab::Play => self.play_page(ui, body, setter),
            Tab::Effects => self.effects(ui, body, setter),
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

    // ------------------------------------------------------------------------------ controls

    /// A control for any engine parameter: a knob for continuous values, a menu for choices, a
    /// number field for integers (note names for key ranges). Every control is one cell high,
    /// so wrapped rows line up.
    fn ctl(&mut self, ui: &mut Ui, setter: &ParamSetter, p: P, accent: Color32) {
        let d = p.def();
        let v = self.get(p);
        let label = short_label(d.name);
        match d.scale {
            Scale::Lin | Scale::Log => {
                let bip = d.min < 0.0 && d.max > 0.0;
                let k = widgets::knob(
                    ui,
                    36.0,
                    d.norm(v),
                    d.norm(d.def),
                    &label,
                    &widgets::fmt_value(d, v),
                    accent,
                    bip,
                );
                if let Some(n) = k.value {
                    self.set(setter, p, d.denorm(n));
                }
            }
            Scale::Choice => {
                let mut new = None;
                cell(ui, &label, |ui| {
                    egui::ComboBox::from_id_salt(("param", p.layer_index()))
                        .width(CELL_W - 10.0)
                        .height(320.0)
                        .selected_text(widgets::fmt_value(d, v))
                        .show_ui(ui, |ui| {
                            for i in 0..d.choices.len() {
                                let t = widgets::fmt_value(d, i as f32);
                                if ui.selectable_label(v.round() as usize == i, t).clicked() {
                                    new = Some(i as f32);
                                }
                            }
                        });
                });
                if let Some(n) = new {
                    self.set(setter, p, n);
                }
            }
            Scale::Int => {
                let mut x = v;
                let is_note = matches!(
                    p,
                    P::L(_, i) if i == L::KeyLo as usize || i == L::KeyHi as usize
                ) || matches!(p, P::G(g) if g == G::KsBase as usize);
                cell(ui, &label, |ui| {
                    let mut dv = egui::DragValue::new(&mut x)
                        .range(d.min..=d.max)
                        .speed(0.15);
                    if is_note {
                        dv = dv
                            .custom_formatter(|n, _| note_name(n.round().clamp(0.0, 127.0) as u8))
                            .custom_parser(parse_note);
                    } else {
                        dv = dv
                            .custom_formatter(|n, _| widgets::fmt_value(d, n as f32))
                            .custom_parser(|s| parse_int(d, s));
                    }
                    ui.add_sized([CELL_W - 10.0, 22.0], dv);
                });
                if x != v {
                    self.set(setter, p, x);
                }
            }
        }
    }

    /// A titled card holding a wrapped row of controls, with an optional on/off switch.
    fn section(
        &mut self,
        ui: &mut Ui,
        setter: &ParamSetter,
        title: &str,
        accent: Color32,
        on: Option<P>,
        ps: &[P],
    ) {
        section_frame(ui, |ui| {
            let enabled = self.section_head(ui, setter, title, accent, on);
            ui.horizontal_wrapped(|ui| {
                if !enabled {
                    ui.multiply_opacity(0.45);
                }
                for p in ps {
                    self.ctl(ui, setter, *p, accent);
                }
            });
        });
    }

    /// Section title plus its on/off switch; returns whether the section is on.
    fn section_head(
        &mut self,
        ui: &mut Ui,
        setter: &ParamSetter,
        title: &str,
        accent: Color32,
        on: Option<P>,
    ) -> bool {
        let mut enabled = true;
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(widgets::spaced(title))
                    .font(bold(11.0))
                    .color(accent),
            );
            if let Some(o) = on {
                enabled = self.get(o) > 0.5;
                if pill(
                    ui,
                    if enabled { "On" } else { "Off" },
                    enabled,
                    accent,
                    48.0,
                )
                .on_hover_text("Bypass")
                .clicked()
                {
                    self.set(setter, o, if enabled { 0.0 } else { 1.0 });
                }
            }
        });
        enabled
    }

    /// Layer selector; with `edit`, also add / remove buttons.
    fn layer_strip(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter, edit: bool) {
        let n = self.cur.layers.len();
        self.layer_sel = self.layer_sel.min(n.saturating_sub(1));
        let mut sui = ui.new_child(UiBuilder::new().id_salt("layer-strip").max_rect(r));
        sui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for li in 0..n {
                let name = format!("{}  {}", li + 1, self.cur.layers[li].name);
                if pill(ui, &name, self.layer_sel == li, layer_color(li), 0.0).clicked() {
                    self.layer_sel = li;
                }
            }
            if !edit {
                return;
            }
            if n < MAX_LAYERS
                && pill(ui, "+  Add", false, col::GOLD, 0.0)
                    .on_hover_text("Add a layer with default settings")
                    .clicked()
            {
                let l = LayerPatch {
                    name: format!("Layer {}", n + 1),
                    ..LayerPatch::default()
                };
                self.cur.layers.push(l);
                self.layer_sel = n;
                self.reinstall(setter);
            }
            if n > 1
                && pill(ui, "Remove", false, col::ROSE, 0.0)
                    .on_hover_text("Remove the selected layer")
                    .clicked()
            {
                self.remove_layer(self.layer_sel, setter);
            }
        });
    }

    fn remove_layer(&mut self, li: usize, setter: &ParamSetter) {
        self.cur.layers.remove(li);
        // routing that points at layers keeps pointing at the same layers
        let fix = |l: &mut i8| -> bool {
            if *l == li as i8 {
                return false;
            }
            if *l > li as i8 {
                *l -= 1;
            }
            true
        };
        self.cur.macro_maps.retain_mut(|m| fix(&mut m.layer));
        for a in &mut self.cur.articulations {
            a.overrides.retain_mut(|o| fix(&mut o.layer));
        }
        // user grain sources move with their layers
        let paths: Vec<String> = {
            let mut g = write(&self.params.store.grain_paths);
            g.remove(li);
            g.push(String::new());
            g.clone()
        };
        for (i, path) in paths.iter().enumerate().skip(li) {
            if let Ok((s, sr)) = crate::load_grain_wav(path) {
                drop(self.shared.grains_in.force_push((i as u8, s, sr)));
            }
        }
        self.reinstall(setter);
    }

    // ------------------------------------------------------------------------------ layers

    fn layers(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        let strip = Rect::from_min_size(r.min, Vec2::new(r.width(), 30.0));
        self.layer_strip(ui, strip, setter, true);
        let li = self.layer_sel;
        if li >= self.cur.layers.len() {
            return;
        }
        let accent = layer_color(li);
        let body = Rect::from_min_max(r.min + Vec2::new(0.0, 40.0), r.max);
        let mut child = ui.new_child(UiBuilder::new().id_salt("layers-page").max_rect(body));
        egui::ScrollArea::vertical()
            .id_salt(("layer-scroll", li))
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                let l = |ps: &[L]| ps.iter().map(|p| P::L(li, *p as usize)).collect::<Vec<_>>();
                section_frame(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(widgets::spaced("Layer name"))
                                .font(bold(11.0))
                                .color(accent),
                        );
                        let mut name = self.cur.layers[li].name.clone();
                        if ui
                            .add(egui::TextEdit::singleline(&mut name).desired_width(220.0))
                            .changed()
                        {
                            self.cur.layers[li].name = name;
                            self.modified = true;
                            self.dirty = true;
                        }
                    });
                });
                self.section(
                    ui,
                    setter,
                    "Voice",
                    accent,
                    None,
                    &l(&[
                        L::OscMode,
                        L::VoiceMode,
                        L::Uni,
                        L::Detune,
                        L::Spread,
                        L::Phase,
                        L::Glide,
                        L::Transpose,
                        L::Tune,
                        L::Pitch,
                        L::PbRange,
                        L::VelSens,
                        L::Gain,
                        L::VoicePan,
                        L::Drift,
                    ]),
                );
                self.section(
                    ui,
                    setter,
                    "Mix",
                    col::BLUE,
                    None,
                    &l(&[L::Level, L::Pan, L::SendRev, L::SendDly, L::SendCho]),
                );
                self.section(
                    ui,
                    setter,
                    "Key, velocity and dynamics zones",
                    col::GOLD,
                    None,
                    &l(&[
                        L::KeyLo,
                        L::KeyHi,
                        L::VelLo,
                        L::VelHi,
                        L::DynSrc,
                        L::DynLo,
                        L::DynHi,
                        L::DynFade,
                        L::ArtMask,
                    ]),
                );
                let mode = OSC_MODES
                    [(self.get(P::L(li, L::OscMode as usize)) as usize).min(OSC_MODES.len() - 1)];
                let prefixes: &[&str] = match mode {
                    "analog" => &["a."],
                    "wavetable" => &["wt."],
                    "fm" => &["fm."],
                    "additive" => &["add."],
                    "granular" => &["gr."],
                    "string" | "bowed" | "blown" => &["phy."],
                    "modal" => &["md.", "phy.decay", "phy.damp", "phy.bright"],
                    _ => &["cine."],
                };
                self.section(
                    ui,
                    setter,
                    &format!("{} engine", title_case(mode)),
                    accent,
                    None,
                    &layer_params(li, prefixes),
                );
                if mode == "granular" {
                    self.grain_loader(ui, setter, li, accent);
                }
                self.section(
                    ui,
                    setter,
                    "Filter 1",
                    col::TEAL,
                    None,
                    &layer_params(li, &["f1."]),
                );
                self.section(
                    ui,
                    setter,
                    "Filter 2",
                    col::TEAL,
                    None,
                    &layer_params(li, &["f2."]),
                );
                self.section(
                    ui,
                    setter,
                    "Amp envelope",
                    col::GOLD,
                    None,
                    &l(&[L::AmpA, L::AmpD, L::AmpS, L::AmpR, L::AmpCurve]),
                );
                self.section(
                    ui,
                    setter,
                    "Envelope 2",
                    col::AMBER,
                    None,
                    &layer_params(li, &["e2."]),
                );
                self.section(
                    ui,
                    setter,
                    "Envelope 3  (6-stage, looping)",
                    col::AMBER,
                    None,
                    &layer_params(li, &["e3."]),
                );
                for (k, c) in [(1, col::VIOLET), (2, col::BLUE), (3, col::ROSE)] {
                    self.section(
                        ui,
                        setter,
                        &format!("LFO {k}"),
                        c,
                        None,
                        &layer_params(li, &[&format!("lfo{k}.")]),
                    );
                }
                self.section(
                    ui,
                    setter,
                    "Tremolo",
                    col::VIOLET,
                    None,
                    &layer_params(li, &["trem."]),
                );
            });
    }

    /// Path entry for a granular layer's user WAV source.
    fn grain_loader(&mut self, ui: &mut Ui, setter: &ParamSetter, li: usize, accent: Color32) {
        let cur = read(&self.params.store.grain_paths)
            .get(li)
            .cloned()
            .unwrap_or_default();
        section_frame(ui, |ui| {
            ui.label(
                egui::RichText::new(widgets::spaced("User grain source"))
                    .font(bold(11.0))
                    .color(accent),
            );
            ui.horizontal(|ui| {
                let hint = if cur.is_empty() {
                    "/path/to/sample.wav".to_string()
                } else {
                    cur.clone()
                };
                let te = ui.add(
                    egui::TextEdit::singleline(&mut self.grain_path)
                        .hint_text(hint)
                        .desired_width(360.0),
                );
                let enter = te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Load WAV").clicked() || enter {
                    self.load_grain(li, setter);
                }
            });
            ui.label(
                egui::RichText::new(if cur.is_empty() {
                    "Loads a mono or stereo WAV and selects the \u{201C}user\u{201D} source.".into()
                } else {
                    format!("Loaded: {cur}")
                })
                .color(col::DIM)
                .size(12.0),
            );
        });
    }

    fn load_grain(&mut self, li: usize, setter: &ParamSetter) {
        let path = self.grain_path.trim().to_string();
        match crate::load_grain_wav(&path) {
            Ok((s, sr)) => {
                drop(self.shared.grains_in.force_push((li as u8, s, sr)));
                if let Some(slot) = write(&self.params.store.grain_paths).get_mut(li) {
                    *slot = path.clone();
                }
                let d = &LAYER_PARAMS[L::GrSource as usize];
                if let Some(u) = d.choice_index("user") {
                    self.set(setter, P::L(li, L::GrSource as usize), u as f32);
                }
                self.flash(format!("Loaded {path}"));
            }
            Err(e) => self.flash(format!("Could not load: {e}")),
        }
    }

    // ------------------------------------------------------------------------------ mod

    fn mod_page(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        let strip = Rect::from_min_size(r.min, Vec2::new(r.width(), 30.0));
        self.layer_strip(ui, strip, setter, false);
        let li = self.layer_sel;
        if li >= self.cur.layers.len() {
            return;
        }
        let body = Rect::from_min_max(r.min + Vec2::new(0.0, 40.0), r.max);
        let mut child = ui.new_child(UiBuilder::new().id_salt("mod-page").max_rect(body));
        egui::ScrollArea::vertical()
            .id_salt("mod-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                section_frame(ui, |ui| {
                    ui.label(
                        egui::RichText::new(widgets::spaced(&format!(
                            "Mod matrix \u{00B7} layer {}",
                            li + 1
                        )))
                        .font(bold(11.0))
                        .color(layer_color(li)),
                    );
                    egui::Grid::new(("slots", li))
                        .num_columns(6)
                        .spacing([10.0, 4.0])
                        .show(ui, |ui| {
                            for h in ["", "Source", "Via", "Destination", "Amount", "Curve"] {
                                ui.label(egui::RichText::new(h).color(col::DIM).size(12.0));
                            }
                            ui.end_row();
                            for s in 0..NSLOTS {
                                let old = self.cur.layers[li].slots[s];
                                let mut v = old;
                                ui.label(
                                    egui::RichText::new(format!("{}", s + 1)).color(col::FAINT),
                                );
                                src_combo(ui, ("src", li, s), &mut v.src);
                                src_combo(ui, ("via", li, s), &mut v.via);
                                dst_combo(ui, ("dst", li, s), &mut v.dst);
                                ui.add(
                                    egui::DragValue::new(&mut v.amount)
                                        .range(-1.0..=1.0)
                                        .speed(0.005)
                                        .fixed_decimals(3),
                                );
                                let mut c = v.curve as usize;
                                name_combo(ui, ("curve", li, s), &CURVE_NAMES, &mut c, 90.0);
                                v.curve = Curve::from_index(c);
                                ui.end_row();
                                if v != old {
                                    self.cur.layers[li].slots[s] = v;
                                    self.shared.send(GuiMsg::Slot {
                                        layer: li as u8,
                                        slot: s as u8,
                                        value: v,
                                    });
                                    self.modified = true;
                                    self.dirty = true;
                                }
                            }
                        });
                });
                self.macro_routing(ui);
            });
    }

    /// Macro -> parameter assignments (shared by all layers).
    fn macro_routing(&mut self, ui: &mut Ui) {
        section_frame(ui, |ui| {
            ui.label(
                egui::RichText::new(widgets::spaced("Macro routing"))
                    .font(bold(11.0))
                    .color(col::GOLD),
            );
            let nl = self.cur.layers.len();
            let mut remove = None;
            egui::Grid::new("macro-maps")
                .num_columns(5)
                .spacing([10.0, 4.0])
                .show(ui, |ui| {
                    for h in ["Macro", "Target", "Parameter", "Amount", ""] {
                        ui.label(egui::RichText::new(h).color(col::DIM).size(12.0));
                    }
                    ui.end_row();
                    for i in 0..self.cur.macro_maps.len() {
                        let old = self.cur.macro_maps[i];
                        let mut m = old;
                        let mut mi = m.macro_idx as usize;
                        name_combo(ui, ("mm-macro", i), &MACRO_NAMES, &mut mi, 100.0);
                        m.macro_idx = mi as u8;
                        let target = |l: i8| match l {
                            -2 => "All layers".to_string(),
                            -1 => "Global".to_string(),
                            l => format!("Layer {}", l + 1),
                        };
                        egui::ComboBox::from_id_salt(("mm-target", i))
                            .width(100.0)
                            .selected_text(target(m.layer))
                            .show_ui(ui, |ui| {
                                for l in -2..nl as i8 {
                                    ui.selectable_value(&mut m.layer, l, target(l));
                                }
                            });
                        if (m.layer == -1) != (old.layer == -1) {
                            m.param = if m.layer == -1 {
                                G::RevReturn as u16
                            } else {
                                L::F1Cut as u16
                            };
                        }
                        if m.layer == -1 {
                            global_combo(ui, ("mm-param", i), &mut m.param);
                        } else {
                            let mut p = m.param;
                            dst_combo(ui, ("mm-param", i), &mut p);
                            m.param = p;
                        }
                        ui.add(
                            egui::DragValue::new(&mut m.amount)
                                .range(-1.0..=1.0)
                                .speed(0.005)
                                .fixed_decimals(3),
                        );
                        if ui
                            .small_button("\u{2715}")
                            .on_hover_text("Remove")
                            .clicked()
                        {
                            remove = Some(i);
                        }
                        ui.end_row();
                        if m != old {
                            self.cur.macro_maps[i] = m;
                            self.shared.send(GuiMsg::MacroMap {
                                idx: i as u8,
                                map: Some(m),
                            });
                            self.modified = true;
                            self.dirty = true;
                        }
                    }
                });
            if let Some(i) = remove {
                self.cur.macro_maps.remove(i);
                self.shared.send(GuiMsg::MacroMap {
                    idx: i as u8,
                    map: None,
                });
                self.modified = true;
                self.dirty = true;
            }
            let n = self.cur.macro_maps.len();
            if n < MAX_MACRO_MAPS && ui.button("+  Add routing").clicked() {
                let m = MacroMap {
                    macro_idx: 0,
                    layer: -2,
                    param: L::F1Cut as u16,
                    amount: 0.25,
                };
                self.cur.macro_maps.push(m);
                self.shared.send(GuiMsg::MacroMap {
                    idx: n as u8,
                    map: Some(m),
                });
                self.modified = true;
                self.dirty = true;
            }
        });
    }

    // ------------------------------------------------------------------------------ play

    fn play_page(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        let mut child = ui.new_child(UiBuilder::new().id_salt("play-page").max_rect(r));
        egui::ScrollArea::vertical()
            .id_salt("play-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                self.section(
                    ui,
                    setter,
                    "Arpeggiator / pulse sequencer",
                    col::TEAL,
                    None,
                    &globals(&["arp."]),
                );
                self.step_editor(ui);
                self.tuning(ui, setter);
                self.section(
                    ui,
                    setter,
                    "Voices and keyswitches",
                    col::BLUE,
                    None,
                    &[
                        P::G(G::Polyphony as usize),
                        P::G(G::Steal as usize),
                        P::G(G::KsOn as usize),
                        P::G(G::KsBase as usize),
                    ],
                );
            });
    }

    fn step_editor(&mut self, ui: &mut Ui) {
        let used = self.cur.global[G::ArpSteps as usize] as usize;
        section_frame(ui, |ui| {
            ui.label(
                egui::RichText::new(widgets::spaced("Steps"))
                    .font(bold(11.0))
                    .color(col::TEAL),
            );
            egui::ScrollArea::horizontal()
                .id_salt("steps-scroll")
                .show(ui, |ui| {
                    egui::Grid::new("arp-steps")
                        .spacing([4.0, 4.0])
                        .show(ui, |ui| {
                            let rows = ["", "On", "Velocity", "Gate", "Transpose", "Chance", "Tie"];
                            for (row, name) in rows.iter().enumerate() {
                                ui.label(egui::RichText::new(*name).color(col::DIM).size(12.0));
                                for i in 0..self.cur.arp_steps.len() {
                                    let old = self.cur.arp_steps[i];
                                    let mut s = old;
                                    let w = [44.0, 22.0];
                                    match row {
                                        0 => {
                                            let c = if i < used { col::TEXT } else { col::FAINT };
                                            ui.label(
                                                egui::RichText::new(format!("{}", i + 1)).color(c),
                                            );
                                        }
                                        1 => {
                                            ui.checkbox(&mut s.on, "");
                                        }
                                        2 => {
                                            ui.add_sized(
                                                w,
                                                egui::DragValue::new(&mut s.vel)
                                                    .range(0.0..=1.5)
                                                    .speed(0.01)
                                                    .fixed_decimals(2),
                                            );
                                        }
                                        3 => {
                                            ui.add_sized(
                                                w,
                                                egui::DragValue::new(&mut s.gate)
                                                    .range(0.1..=2.0)
                                                    .speed(0.01)
                                                    .fixed_decimals(2),
                                            );
                                        }
                                        4 => {
                                            ui.add_sized(
                                                w,
                                                egui::DragValue::new(&mut s.transpose)
                                                    .range(-24..=24)
                                                    .speed(0.1),
                                            );
                                        }
                                        5 => {
                                            ui.add_sized(
                                                w,
                                                egui::DragValue::new(&mut s.prob)
                                                    .range(0.0..=1.0)
                                                    .speed(0.01)
                                                    .fixed_decimals(2),
                                            );
                                        }
                                        _ => {
                                            ui.checkbox(&mut s.tie, "");
                                        }
                                    }
                                    if s != old {
                                        self.cur.arp_steps[i] = s;
                                        self.shared.send(GuiMsg::ArpStep {
                                            idx: i as u8,
                                            step: s,
                                        });
                                        self.modified = true;
                                        self.dirty = true;
                                    }
                                }
                                ui.end_row();
                            }
                        });
                });
        });
    }

    /// Scala scale / keyboard mapping loader (the files' text is stored in the preset).
    fn tuning(&mut self, ui: &mut Ui, setter: &ParamSetter) {
        section_frame(ui, |ui| {
            self.section_head(ui, setter, "Tuning", col::VIOLET, None);
            ui.horizontal_wrapped(|ui| {
                self.ctl(ui, setter, P::G(G::A4 as usize), col::VIOLET);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("Scale (.scl)");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.scl_path)
                                .hint_text("/path/to/scale.scl")
                                .desired_width(300.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Mapping (.kbm)");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.kbm_path)
                                .hint_text("optional")
                                .desired_width(285.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Load Scala").clicked() {
                            self.load_scala(setter);
                        }
                        if self.cur.scl.is_some() && ui.button("Equal temperament").clicked() {
                            self.cur.scl = None;
                            self.cur.kbm = None;
                            self.reinstall(setter);
                            self.flash("12-tone equal temperament");
                        }
                    });
                    let desc = match &self.cur.scl {
                        Some(s) => format!(
                            "Scale: {}{}",
                            scl_description(s),
                            if self.cur.kbm.is_some() {
                                " (with mapping)"
                            } else {
                                ""
                            }
                        ),
                        None => "12-tone equal temperament".into(),
                    };
                    ui.label(egui::RichText::new(desc).color(col::DIM).size(12.0));
                });
            });
        });
    }

    fn load_scala(&mut self, setter: &ParamSetter) {
        let rd =
            |p: &str| std::fs::read_to_string(p.trim()).map_err(|e| format!("{}: {e}", p.trim()));
        let res = rd(&self.scl_path).and_then(|scl| {
            let kbm = if self.kbm_path.trim().is_empty() {
                None
            } else {
                Some(rd(&self.kbm_path)?)
            };
            Tuning::from_scl(&scl, kbm.as_deref(), 440.0)?;
            Ok((scl, kbm))
        });
        match res {
            Ok((scl, kbm)) => {
                let d = scl_description(&scl);
                self.cur.scl = Some(scl);
                self.cur.kbm = kbm;
                self.reinstall(setter);
                self.flash(format!("Tuning: {d}"));
            }
            Err(e) => self.flash(format!("Could not load scale: {e}")),
        }
    }

    // ------------------------------------------------------------------------------ effects

    fn effects(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        let mut child = ui.new_child(UiBuilder::new().id_salt("fx-page").max_rect(r));
        let g = |x: G| Some(P::G(x as usize));
        let fx: [(&str, Color32, &[&str], Option<P>); 12] = [
            ("Reverb", col::VIOLET, &["rev."], None),
            ("Delay", col::BLUE, &["dly."], None),
            ("Chorus", col::TEAL, &["chorus."], None),
            ("Drive", col::AMBER, &["sat."], g(G::SatOn)),
            ("Bit crusher", col::ROSE, &["bit."], g(G::BitOn)),
            (
                "Equaliser",
                col::GOLD,
                &["eq1.", "eq2.", "eq3.", "eq4."],
                g(G::EqOn),
            ),
            ("Transient shaper", col::AMBER, &["trans."], g(G::TrOn)),
            ("Flanger", col::TEAL, &["flanger."], g(G::FlOn)),
            ("Phaser", col::VIOLET, &["phaser."], g(G::PhOn)),
            ("Auto-pan", col::BLUE, &["pan."], g(G::PanOn)),
            ("Compressor", col::ROSE, &["comp."], g(G::CompOn)),
            (
                "Master",
                col::GOLD,
                &["master.gain", "master.ceiling", "width."],
                None,
            ),
        ];
        egui::ScrollArea::vertical()
            .id_salt("fx-scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                for (title, c, prefixes, on) in fx {
                    let mut ps = globals(prefixes);
                    if let Some(P::G(o)) = on {
                        ps.retain(|p| !matches!(p, P::G(x) if *x == o));
                    }
                    self.section(ui, setter, title, c, on, &ps);
                }
            });
    }

    // ------------------------------------------------------------------------------ footer

    fn footer(&mut self, ui: &mut Ui, r: Rect) {
        let inner = r.shrink2(Vec2::new(PAD, 14.0));
        // pitch bend (springs back), mod wheel, expression, sustain pedal
        let strips = [
            (
                "PB",
                col::VIOLET,
                "Pitch bend: drag, springs back on release",
            ),
            ("MOD", col::GOLD, "Mod wheel (CC 1)"),
            ("EXP", col::TEAL, "Expression (CC 11)"),
            ("SUS", col::ROSE, "Sustain pedal (CC 64): click to toggle"),
        ];
        let mut x = inner.min.x;
        for (i, (name, c, tip)) in strips.into_iter().enumerate() {
            let sr =
                Rect::from_min_size(Pos2::new(x, inner.min.y), Vec2::new(26.0, inner.height()));
            let track = Rect::from_min_max(sr.min, Pos2::new(sr.max.x, sr.max.y - 14.0));
            let resp = ui.interact(sr, ui.id().with(("strip", i)), Sense::click_and_drag());
            let at = resp
                .interact_pointer_pos()
                .map(|pp| ((track.max.y - pp.y) / track.height()).clamp(0.0, 1.0));
            match i {
                0 => {
                    let b = match (resp.is_pointer_button_down_on(), at) {
                        (true, Some(t)) => t * 2.0 - 1.0,
                        _ => 0.0,
                    };
                    if b != self.bend {
                        self.bend = b;
                        self.shared.send(GuiMsg::PitchBend(b));
                    }
                }
                1 | 2 => {
                    if let (true, Some(t)) = (resp.dragged() || resp.clicked(), at) {
                        let (val, cc) = if i == 1 {
                            (&mut self.modwheel, 1)
                        } else {
                            (&mut self.expression, 11)
                        };
                        if (t - *val).abs() > 1.0 / 254.0 {
                            *val = t;
                            self.shared.send(GuiMsg::Cc {
                                cc,
                                val: (t * 127.0).round() as u8,
                            });
                        }
                    }
                }
                _ => {
                    if resp.clicked() {
                        self.sustain = !self.sustain;
                        self.shared.send(GuiMsg::Cc {
                            cc: 64,
                            val: if self.sustain { 127 } else { 0 },
                        });
                    }
                }
            }
            // value range drawn: from the centre for the bend, from the bottom otherwise
            let (lo, hi) = match i {
                0 => {
                    let t = 0.5 + 0.5 * self.bend;
                    (t.min(0.5), t.max(0.5))
                }
                1 => (0.0, self.modwheel),
                2 => (0.0, self.expression),
                _ => (0.0, if self.sustain { 1.0 } else { 0.0 }),
            };
            let p = ui.painter();
            p.rect_filled(track, CornerRadius::same(6), col::BG1);
            p.rect_stroke(
                track,
                CornerRadius::same(6),
                Stroke::new(1.0_f32, col::LINE),
                StrokeKind::Inside,
            );
            let y = |t: f32| track.max.y - track.height() * t;
            let fill =
                Rect::from_min_max(Pos2::new(track.min.x, y(hi)), Pos2::new(track.max.x, y(lo)));
            if hi > lo {
                p.rect_filled(fill.shrink(2.0), CornerRadius::same(4), alpha(c, 0.55));
            }
            let mark = if i == 0 {
                y(0.5 + 0.5 * self.bend)
            } else {
                y(hi)
            };
            p.line_segment(
                [
                    Pos2::new(
                        track.min.x + 4.0,
                        mark.clamp(track.min.y + 2.0, track.max.y - 2.0),
                    ),
                    Pos2::new(
                        track.max.x - 4.0,
                        mark.clamp(track.min.y + 2.0, track.max.y - 2.0),
                    ),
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
            resp.on_hover_text(tip);
            x += 34.0;
        }
        let kb = Rect::from_min_max(Pos2::new(x + 6.0, inner.min.y), inner.max);
        self.keyboard(ui, kb);
    }

    fn keyboard(&mut self, ui: &mut Ui, r: Rect) {
        const LO: u8 = 21; // A0
        const HI: u8 = 108; // C8
        let w0 = white_index(LO);
        let ww = r.width() / (white_index(HI) - w0 + 1) as f32;
        let bh = r.height() * 0.62;
        let white_rect = |n: u8| -> Rect {
            let i = white_index(n) - w0;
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
        // constant-time hit test: the white key under x, then its black neighbours
        let hit = |pos: Pos2| -> Option<(u8, f32)> {
            if !r.contains(pos) {
                return None;
            }
            let wi = w0 + ((pos.x - r.min.x) / ww).floor().max(0.0) as i32;
            let n = white_note(wi).clamp(LO, HI);
            if pos.y < r.min.y + bh {
                for b in [n.checked_add(1), n.checked_sub(1)].into_iter().flatten() {
                    if (LO..=HI).contains(&b) && is_black(b) && black_rect(b).contains(pos) {
                        let k = black_rect(b);
                        return Some((b, (pos.y - k.min.y) / k.height()));
                    }
                }
            }
            Some((n, (pos.y - r.min.y) / r.height()))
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
        for n in (LO..=HI).filter(|n| !is_black(*n)) {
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
            gradient_rect(&p, k, top, bot);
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
            let round = CornerRadius {
                nw: 0,
                ne: 0,
                sw: 3,
                se: 3,
            };
            p.rect_filled(
                k.translate(Vec2::new(1.5, 2.0)),
                round,
                Color32::from_black_alpha(110),
            );
            gradient_rect(&p, k, bot, top);
            p.rect_stroke(
                k,
                round,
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

fn is_black(n: u8) -> bool {
    matches!(n % 12, 1 | 3 | 6 | 8 | 10)
}

/// Index of the white key at or below note `n`, counted from C-1.
fn white_index(n: u8) -> i32 {
    const W: [i32; 12] = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6];
    (n / 12) as i32 * 7 + W[(n % 12) as usize]
}

/// Note of the white key with index `wi` (inverse of [`white_index`]).
fn white_note(wi: i32) -> u8 {
    const N: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
    let wi = wi.max(0);
    ((wi / 7) * 12 + N[(wi % 7) as usize]).min(127) as u8
}

const CELL_W: f32 = 112.0;

/// A labelled cell the height of a knob, for menus and number fields.
fn cell(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(
        Vec2::new(CELL_W, 66.0),
        egui::Layout::top_down(egui::Align::Center),
        |ui| {
            ui.set_min_size(Vec2::new(CELL_W, 66.0));
            ui.add_space(10.0);
            add(ui);
            ui.label(egui::RichText::new(label).font(bold(12.0)).color(col::TEXT));
        },
    );
}

/// A full-width card for one group of controls.
fn section_frame(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(col::PANEL)
        .stroke(Stroke::new(1.0_f32, col::LINE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    ui.add_space(8.0);
}

fn layer_color(li: usize) -> Color32 {
    MACRO_COLORS[(li * 3 + 4) % 8]
}

fn name_combo(ui: &mut Ui, id: impl std::hash::Hash, names: &[&str], i: &mut usize, w: f32) {
    egui::ComboBox::from_id_salt(id)
        .width(w)
        .selected_text(title_case(names.get(*i).copied().unwrap_or("?")))
        .show_ui(ui, |ui| {
            for (k, n) in names.iter().enumerate() {
                ui.selectable_value(i, k, title_case(n));
            }
        });
}

fn src_combo(ui: &mut Ui, id: impl std::hash::Hash, s: &mut Src) {
    let mut i = *s as usize;
    egui::ComboBox::from_id_salt(id)
        .width(110.0)
        .height(320.0)
        .selected_text(title_case(SRC_NAMES[i]))
        .show_ui(ui, |ui| {
            for (k, n) in SRC_NAMES.iter().enumerate() {
                ui.selectable_value(&mut i, k, title_case(n));
            }
        });
    *s = Src::from_index(i);
}

/// Modulatable layer parameter.
fn dst_combo(ui: &mut Ui, id: impl std::hash::Hash, dst: &mut u16) {
    egui::ComboBox::from_id_salt(id)
        .width(170.0)
        .height(320.0)
        .selected_text(if is_modulatable(*dst as usize) {
            LAYER_PARAMS.get(*dst as usize).map_or("?", |d| d.name)
        } else {
            "\u{2014}"
        })
        .show_ui(ui, |ui| {
            for (k, d) in LAYER_PARAMS.iter().enumerate() {
                if is_modulatable(k) {
                    ui.selectable_value(dst, k as u16, d.name);
                }
            }
        });
}

fn global_combo(ui: &mut Ui, id: impl std::hash::Hash, dst: &mut u16) {
    egui::ComboBox::from_id_salt(id)
        .width(170.0)
        .height(320.0)
        .selected_text(GLOBAL_PARAMS.get(*dst as usize).map_or("?", |d| d.name))
        .show_ui(ui, |ui| {
            for (k, d) in GLOBAL_PARAMS.iter().enumerate() {
                if !d.id.starts_with("macro.") && k != G::Bpm as usize {
                    ui.selectable_value(dst, k as u16, d.name);
                }
            }
        });
}

/// The description line of a Scala file (first non-comment line).
fn scl_description(scl: &str) -> String {
    scl.lines()
        .map(str::trim)
        .find(|l| !l.starts_with('!'))
        .filter(|l| !l.is_empty())
        .unwrap_or("untitled scale")
        .to_string()
}

/// Parse an integer parameter typed as shown ("1/8T", "+3 st", "12").
fn parse_int(d: &PDef, s: &str) -> Option<f64> {
    let s = s.trim();
    if widgets::is_division(d) {
        if let Some(i) = filmsynth_engine::params::DIV_NAMES
            .iter()
            .position(|n| n.eq_ignore_ascii_case(s))
        {
            return Some(i as f64);
        }
    }
    s.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ')
        .parse::<f64>()
        .ok()
}

fn parse_note(s: &str) -> Option<f64> {
    const N: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let s = s.trim();
    if let Ok(v) = s.parse::<f64>() {
        return Some(v);
    }
    let split = s.find(|c: char| c == '-' || c.is_ascii_digit())?;
    let (name, oct) = s.split_at(split);
    let k = N.iter().position(|n| n.eq_ignore_ascii_case(name))? as f64;
    Some((oct.parse::<f64>().ok()? + 1.0) * 12.0 + k)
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

fn apply_host<T: Param>(setter: &ParamSetter, p: &T, k: &widgets::KnobOut) {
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
        "Phase Randomisation" => "Phase",
        "Velocity Sensitivity" => "Vel Sens",
        "Random Voice Pan" => "Voice Pan",
        "Analog Drift" => "Drift",
        "Voice Gain" => "Gain",
        "Pitch Offset" => "Pitch",
        "Glide Time" => "Glide",
        "Dynamics Low" => "Dyn Low",
        "Dynamics High" => "Dyn High",
        "Dynamics Fade" => "Dyn Fade",
        "Dynamics Source" => "Dyn Source",
        "Feedback Saturation" => "Saturation",
        "Modulation Rate" => "Mod Rate",
        "Reverse Probability" => "Reverse",
        "Partial Decay Tilt" => "Decay Tilt",
        "Partial Decay Time" => "Decay Time",
        "Continuous Excitation" => "Excitation",
        "Bow Speed / Breath" => "Bow / Breath",
        other => other,
    };
    // the section title already says which module a control belongs to
    let s = [
        "LFO1 ",
        "LFO2 ",
        "LFO3 ",
        "Env2 ",
        "Env3 ",
        "Filter 2 ",
        "Flanger ",
        "Phaser ",
        "Comp ",
        "Auto-pan ",
        "Arp ",
        "Chorus ",
        "Tremolo ",
        "EQ1 ",
        "EQ2 ",
        "EQ3 ",
        "EQ4 ",
        "Transient ",
        "Crusher ",
        "Saturation ",
    ]
    .iter()
    .find_map(|p| s.strip_prefix(p))
    .unwrap_or(s);
    let mut c = s.chars();
    let t: String = c.by_ref().take(13).collect();
    if c.next().is_some() {
        format!("{}\u{2026}", t.trim_end())
    } else {
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_key_index_round_trips() {
        let whites: Vec<u8> = (0..=127).filter(|n| !is_black(*n)).collect();
        for (i, &n) in whites.iter().enumerate() {
            assert_eq!(white_index(n), i as i32);
            assert_eq!(white_note(i as i32), n);
        }
        // a black key shares the index of the white key below it
        assert_eq!(white_index(61), white_index(60));
    }

    #[test]
    fn note_names_parse() {
        for n in [0u8, 21, 60, 61, 108, 127] {
            assert_eq!(parse_note(&note_name(n)), Some(n as f64));
        }
        assert_eq!(parse_note("64"), Some(64.0));
        assert_eq!(parse_note("H3"), None);
    }

    #[test]
    fn parameter_groups_are_complete() {
        // every effect parameter is reachable from the effects page
        let fx = globals(&[
            "rev.",
            "dly.",
            "chorus.",
            "sat.",
            "bit.",
            "eq",
            "trans.",
            "flanger.",
            "phaser.",
            "pan.",
            "comp.",
            "master.gain",
            "master.ceiling",
            "width.",
        ]);
        for g in [
            G::BitBits,
            G::Eq4Q,
            G::TrSustain,
            G::FlFb,
            G::PhStages,
            G::PanMode,
            G::CompKnee,
            G::CompPos,
        ] {
            assert!(fx.iter().any(|p| matches!(p, P::G(x) if *x == g as usize)));
        }
        assert_eq!(layer_params(0, &["e3."]).len(), 17);
        assert_eq!(layer_params(0, &["lfo2."]).len(), 7);
    }
}
