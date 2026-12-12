//! The editor: header (preset navigation, undo / redo, A/B compare, meters, settings), five
//! pages (PERFORM, EDIT, MOD, FX, ARP) and a playable keyboard. Everything is laid out on a
//! 1200 x 800 point canvas that is scaled as a whole (UI size in the settings, or drag the
//! bottom-right corner).

mod arp;
mod edit;
mod fxpage;
mod keys;
mod modpage;
mod perform;

use crate::presets::{self, Entry};
use crate::widgets::{self, alpha, bold, col, font, gradient_rect, mix, Knob, MACRO_COLORS};
use crate::{FsParams, GuiMsg, Shared, SCOPE_LEN};
use filmsynth_engine::params::*;
use filmsynth_engine::preset::{io, MacroMap, Preset, MACRO_NAMES, MAX_LAYERS};
use filmsynth_engine::seq::ArpStep;
use nih_plug::params::persist::PersistentField;
use nih_plug::prelude::{Editor, Param, ParamSetter};
use nih_plug_egui::egui::{
    self, Align2, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, Id, Pos2,
    Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
};
use nih_plug_egui::{create_egui_editor, EguiState};
use std::collections::BTreeSet;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 800;

const HEADER_H: f32 = 68.0;
const FOOTER_H: f32 = 118.0;
const PAD: f32 = 16.0;
const BANDS: usize = 160;
const UNDO_DEPTH: usize = 200;
pub const ZOOMS: [f32; 7] = [0.75, 0.9, 1.0, 1.25, 1.5, 1.75, 2.0];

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

pub fn note_name(n: u8) -> String {
    const N: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!("{}{}", N[(n % 12) as usize], n as i32 / 12 - 1)
}

fn parse_note(t: &str) -> Option<f32> {
    const N: [&str; 12] = [
        "c", "c#", "d", "d#", "e", "f", "f#", "g", "g#", "a", "a#", "b",
    ];
    let t = t.trim().to_lowercase();
    let split = t.find(|c: char| c.is_ascii_digit() || c == '-')?;
    let (name, oct) = t.split_at(split);
    let k = N.iter().position(|n| *n == name)? as i32;
    let o: i32 = oct.parse().ok()?;
    Some(((o + 1) * 12 + k) as f32)
}

/// Parameters shown with tempo-division names instead of numbers.
fn is_division(id: &str) -> bool {
    id.ends_with(".sync") && id != "cine.sync" || id == "arp.rate" || id == "cine.rate"
}

fn is_note(id: &str) -> bool {
    matches!(id, "layer.key_lo" | "layer.key_hi" | "ks.base")
}

/// Shown as a dropdown rather than a knob.
pub fn is_menu(d: &PDef) -> bool {
    d.scale == Scale::Choice || is_division(d.id)
}

/// Bipolar knobs fill from the centre.
pub fn is_bipolar(d: &PDef) -> bool {
    d.min < 0.0 && (d.max + d.min).abs() <= 0.26 * (d.max - d.min)
}

/// Value text with the UI's special cases (tempo divisions, note names).
pub fn fmt_param(d: &PDef, v: f32) -> String {
    if is_division(d.id) {
        let i = (v.round().max(0.0) as usize).min(DIV_NAMES.len() - 1);
        return if i == 0 && d.id != "arp.rate" && d.id != "cine.rate" {
            "Free".into()
        } else {
            DIV_NAMES[i].into()
        };
    }
    if is_note(d.id) {
        return note_name(v.round().clamp(0.0, 127.0) as u8);
    }
    if d.id == "arp.velocity" && v < 0.5 {
        return "Played".into();
    }
    widgets::fmt_value(d, v)
}

fn parse_param(d: &PDef, t: &str) -> Option<f32> {
    if is_division(d.id) {
        let t = t.trim().to_lowercase();
        if let Some(i) = DIV_NAMES.iter().position(|n| *n == t) {
            return Some(i as f32);
        }
    }
    if is_note(d.id) {
        if let Some(n) = parse_note(t) {
            return Some(d.clamp(n));
        }
    }
    if d.id == "arp.velocity" && t.trim().to_lowercase().starts_with("play") {
        return Some(0.0);
    }
    widgets::parse_value(d, t)
}

/// Items of a menu parameter for `widgets::dropdown`.
pub fn menu_items(d: &PDef) -> Vec<(usize, String)> {
    let n = (d.max - d.min).round() as usize + 1;
    (0..n)
        .map(|i| (i, fmt_param(d, d.min + i as f32)))
        .collect()
}

/// Shorten registry names for knob captions ("Filter 2 Cutoff" -> "Cutoff", etc.).
pub fn short_label(name: &str) -> String {
    let s = match name {
        "Layer Level" => "Level",
        "Layer Pan" => "Pan",
        "Amp Attack" | "Env2 Attack" => "Attack",
        "Amp Release" | "Env2 Release" | "Env3 Release" => "Release",
        "Amp Decay" | "Env2 Decay" => "Decay",
        "Amp Sustain" | "Env2 Sustain" => "Sustain",
        "Amp Curve" => "Curve",
        "Reverb Send" => "Reverb",
        "Delay Send" => "Delay",
        "Chorus Send" => "Chorus",
        "Reverb Return" | "Delay Return" | "Chorus Return" | "Saturation Mix" | "Crusher Mix"
        | "Flanger Mix" | "Phaser Mix" | "Comp Mix" => "Mix",
        "Decay (RT60)" => "Decay",
        "HF Damping" => "Damping",
        "Modulation Depth" => "Mod Depth",
        "Modulation Rate" => "Mod Rate",
        "Delay Time" => "Time",
        "Damping (LP)" => "Damping",
        "Low Cut (HP)" => "Low Cut",
        "Delay to Reverb" => "To Reverb",
        "Feedback Saturation" => "Saturate",
        "Chorus Rate" | "Flanger Rate" | "Phaser Rate" | "Auto-pan Rate" | "Tremolo Rate" => "Rate",
        "Chorus Depth" | "Flanger Depth" | "Phaser Depth" | "Auto-pan Depth" | "Tremolo Depth" => {
            "Depth"
        }
        "Chorus Voices" => "Voices",
        "Chorus Delay" | "Flanger Delay" => "Delay",
        "Chorus Spread" => "Spread",
        "Flanger Feedback" | "Phaser Feedback" => "Feedback",
        "Phaser Centre" => "Centre",
        "Phaser Stages" => "Stages",
        "Saturation Output" => "Output",
        "Rate Reduction" => "Downsample",
        "Transient Attack" => "Attack",
        "Transient Sustain" => "Sustain",
        "Comp Threshold" => "Threshold",
        "Comp Ratio" => "Ratio",
        "Comp Attack" => "Attack",
        "Comp Release" => "Release",
        "Comp Makeup" => "Makeup",
        "Comp Knee" => "Knee",
        "Stereo Width" => "Width",
        "Bass Mono Freq" => "Bass Mono",
        "Master Gain" => "Gain",
        "Limiter Ceiling" => "Ceiling",
        "Unison Voices" => "Voices",
        "Unison Detune" => "Detune",
        "Unison Spread" => "Spread",
        "Phase Randomisation" => "Phase Rnd",
        "Table Position" => "Position",
        "Wavetable Fine" | "Osc 1 Fine" | "Osc 2 Fine" => "Fine",
        "Osc 1 Semitone" | "Osc 2 Semitone" => "Semi",
        "Osc 1 Level" | "Osc 2 Level" => "Level",
        "Osc 1 Wave" | "Osc 2 Wave" => "Wave",
        "Pulse Width" => "PW",
        "Sub Level" => "Sub",
        "Sub Octave" => "Octave",
        "Sub Wave" => "Wave",
        "Noise Level" => "Noise",
        "Noise Colour" => "Colour",
        "Spectral Tilt" => "Tilt",
        "Odd/Even Balance" => "Odd/Even",
        "Inharmonicity" => "Stretch",
        "Partial Decay Tilt" => "Decay Tilt",
        "Partial Decay Time" => "Decay Time",
        "Spectral Ripple" => "Ripple",
        "Ripple Period" => "Period",
        "Grain Source" => "Source",
        "Grain Position" => "Position",
        "Grain Density" => "Density",
        "Grain Size" => "Grain",
        "Grain Pitch" => "Pitch",
        "Grain Spread" => "Spread",
        "Scan Speed" => "Scan",
        "Reverse Probability" => "Reverse",
        "Key Tracking" | "Filter 2 Key Tracking" => "Key Track",
        "Position Jitter" => "Scatter",
        "Pitch Jitter" => "Pitch Var",
        "Decay Time" => "Decay",
        "Excite Position" => "Position",
        "Breath Noise" => "Breath",
        "Bow Speed / Breath" => "Speed",
        "Modal Set" => "Set",
        "Mode Stretch" => "Stretch",
        "Strike Hardness" => "Strike",
        "Continuous Excitation" => "Bow",
        "Length Mode" => "Length",
        "Length (beats)" => "Beats",
        "Noise Mix" => "Noise",
        "Sweep Span" => "Span",
        "Glitch Rate" => "Rate",
        "One Shot" => "One Shot",
        "Filter Type" | "Filter 2 Type" => "Type",
        "Filter 2 Cutoff" => "Cutoff",
        "Filter 2 Resonance" => "Resonance",
        "Env Amount" => "Env",
        "Velocity Amount" => "Velocity",
        "Formant Shift" => "Shift",
        "Velocity Sensitivity" => "Vel Sens",
        "Random Voice Pan" => "Voice Pan",
        "Analog Drift" => "Drift",
        "Voice Gain" => "Gain",
        "Pitch Offset" => "Pitch",
        "Fine Tune" => "Fine",
        "Pitch Bend Range" => "Bend",
        "Glide Time" => "Glide",
        "Dynamics Source" => "Source",
        "Dynamics Low" => "From",
        "Dynamics High" => "To",
        "Dynamics Fade" => "Fade",
        "Tremolo Sync" | "Auto-pan Sync" | "Delay Sync" => "Sync",
        "Key Low" => "Low Key",
        "Key High" => "High Key",
        "Velocity Low" => "Low Vel",
        "Velocity High" => "High Vel",
        "Op1 Ratio" | "Op2 Ratio" | "Op3 Ratio" | "Op4 Ratio" => "Ratio",
        "Op1 Level" | "Op2 Level" | "Op3 Level" | "Op4 Level" => "Level",
        "Op1 Decay" | "Op2 Decay" | "Op3 Decay" | "Op4 Decay" => "Decay",
        "Op1 Sustain" | "Op2 Sustain" | "Op3 Sustain" | "Op4 Sustain" => "Sustain",
        "FM Detune" => "Detune",
        "Algorithm" => "Algorithm",
        "Auto-pan Shape" => "Shape",
        "Auto-pan Mode" => "Mode",
        "Saturation Mode" => "Mode",
        "Delay Mode" => "Mode",
        "Bit Depth" => "Bits",
        "Bass Decay" => "Bass",
        "Pre-delay" => "Pre-delay",
        "Arp Pattern" => "Pattern",
        "Arp Rate" => "Rate",
        "Arp Octaves" => "Octaves",
        "Arp Gate" => "Gate",
        "Arp Swing" => "Swing",
        "Arp Steps" => "Steps",
        "Arp Humanize" => "Humanize",
        "Arp Fixed Velocity" => "Velocity",
        "Arp Latch" => "Latch",
        "Articulation Mask" => "Plays In",
        "Env3 Sustain Stage" => "Sustain",
        "Env3 Loop Start" => "Loop From",
        "Env3 Loop End" => "Loop To",
        "Env3 Loop" => "Loop",
        "Keyswitch Base Note" => "Base Note",
        other => {
            if let Some(rest) = other.strip_prefix("LFO1 ").or(other.strip_prefix("LFO2 ")) {
                return rest.replace("Fade-in", "Fade").to_string();
            }
            if let Some(rest) = other.strip_prefix("LFO3 ") {
                return rest.replace("Fade-in", "Fade").to_string();
            }
            if let Some(rest) = other.strip_prefix("EQ") {
                return rest.get(2..).unwrap_or(rest).to_string();
            }
            other
        }
    };
    s.to_string()
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Tab {
    Perform,
    Edit,
    Mod,
    Fx,
    Arp,
}

/// Which parameter table a control edits.
#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    Layer(usize, usize),
    Global(usize),
}

pub struct State {
    params: Arc<FsParams>,
    shared: Arc<Shared>,
    lib: Vec<Entry>,
    cats: Vec<String>,
    cur: Preset,
    cur_index: Option<usize>,
    modified: bool,
    json_dirty: bool,
    gen_seen: u32,
    // browser
    search: String,
    cat: Option<String>,
    favs_only: bool,
    favorites: BTreeSet<String>,
    saving: bool,
    save_name: String,
    // pages
    tab: Tab,
    sel_layer: usize,
    env_tab: usize,
    lfo_tab: usize,
    voice_tab: usize,
    fx_tab: usize,
    mac_sel: usize,
    rename: Option<(usize, String)>,
    // visualiser
    spec: Vec<f32>,
    re: Vec<f64>,
    im: Vec<f64>,
    scope: Vec<f32>,
    status: Option<(String, Instant)>,
    // keyboard
    mouse_note: Option<u8>,
    modwheel: f32,
    expression: f32,
    octave: i32,
    qwerty: Vec<(egui::Key, u8)>,
    // editing history
    committed: Preset,
    undo: Vec<Preset>,
    redo: Vec<Preset>,
    edit_open: bool,
    ab: [Option<Preset>; 2],
    ab_cur: usize,
    mute: [bool; MAX_LAYERS],
    solo: Option<usize>,
    // window
    zoom: f32,
    settings_open: bool,
    resize_from: Option<(Pos2, f32)>,
    /// text typed into a control's context menu
    entry: String,
    filt_curve: Cached,
    eq_curve: Cached,
}

/// A curve recomputed only when its inputs change.
#[derive(Default)]
pub struct Cached {
    key: Vec<f32>,
    val: Vec<f32>,
}

impl Cached {
    pub fn get(&mut self, key: &[f32], make: impl FnOnce() -> Vec<f32>) -> &[f32] {
        if self.key != key || self.val.is_empty() {
            self.key = key.to_vec();
            self.val = make();
        }
        &self.val
    }
}

/// Magnitude response (dB) of a linear process at 160 log-spaced points from 20 Hz to 20 kHz,
/// measured with an impulse (fed in blocks of 32 samples, as the engine runs).
pub fn response_db(sr: f32, mut process: impl FnMut(&mut [f32])) -> Vec<f32> {
    const N: usize = 4096;
    const AMP: f32 = 0.01; // small enough to keep drive stages linear
    let mut x = vec![0.0f32; N];
    x[0] = AMP;
    for c in x.chunks_mut(32) {
        process(c);
    }
    let mut re: Vec<f64> = x.iter().map(|v| (*v / AMP) as f64).collect();
    let mut im = vec![0.0f64; N];
    filmsynth_engine::util::fft(&mut re, &mut im, false);
    (0..160)
        .map(|i| {
            let f = 20.0 * 1000f32.powf(i as f32 / 159.0);
            let b = (f / sr * N as f32).min(N as f32 / 2.0 - 2.0);
            let (k0, t) = (b as usize, b.fract() as f64);
            let mag = |k: usize| (re[k] * re[k] + im[k] * im[k]).sqrt();
            let m = mag(k0) * (1.0 - t) + mag(k0 + 1) * t;
            (20.0 * m.max(1e-6).log10()) as f32
        })
        .collect()
}

pub fn create(params: Arc<FsParams>, shared: Arc<Shared>) -> Option<Box<dyn Editor>> {
    let lib = presets::load_library();
    let cats = presets::categories(&lib);
    let cur = crate::stored_or_default(&params.preset_json.lock().unwrap());
    let zoom = (params.editor_state.size().0 as f32 / WIDTH as f32).clamp(0.5, 2.5);
    let state = State {
        cur_index: lib.iter().position(|e| e.preset.name == cur.name),
        params: params.clone(),
        shared,
        lib,
        cats,
        committed: cur.clone(),
        cur,
        modified: false,
        json_dirty: false,
        gen_seen: u32::MAX,
        search: String::new(),
        cat: None,
        favs_only: false,
        favorites: presets::load_favorites(),
        saving: false,
        save_name: String::new(),
        tab: Tab::Perform,
        sel_layer: 0,
        env_tab: 0,
        lfo_tab: 0,
        voice_tab: 0,
        fx_tab: 0,
        mac_sel: 0,
        rename: None,
        spec: vec![-120.0; BANDS],
        re: vec![0.0; SCOPE_LEN],
        im: vec![0.0; SCOPE_LEN],
        scope: vec![0.0; SCOPE_LEN],
        status: None,
        mouse_note: None,
        modwheel: 0.0,
        expression: 1.0,
        octave: 4,
        qwerty: Vec::new(),
        undo: Vec::new(),
        redo: Vec::new(),
        edit_open: false,
        ab: [None, None],
        ab_cur: 0,
        mute: [false; MAX_LAYERS],
        solo: None,
        zoom,
        settings_open: false,
        resize_from: None,
        entry: String::new(),
        filt_curve: Cached::default(),
        eq_curve: Cached::default(),
    };
    create_egui_editor(
        params.editor_state.clone(),
        state,
        |ctx, st| {
            setup_style(ctx);
            let _ = st;
        },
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
            "../../assets/Barlow-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "barlow-sb".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/Barlow-SemiBold.ttf"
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
    v.window_stroke = Stroke::new(1.0_f32, col::LINE);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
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
        w.corner_radius = CornerRadius::same(6);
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
        s.spacing.menu_margin = egui::Margin::same(8);
        s.text_styles.insert(egui::TextStyle::Body, font(14.0));
        s.text_styles.insert(egui::TextStyle::Button, font(14.0));
        s.interaction.tooltip_delay = 0.45;
    });
}

impl State {
    // ------------------------------------------------------------------------------ host sync

    /// Pick up a preset restored by the host (state load) while the editor is open.
    fn sync_from_host(&mut self) {
        let gen = self.shared.preset_gen.load(Relaxed);
        if gen != self.gen_seen {
            self.gen_seen = gen;
            self.cur = crate::stored_or_default(&self.params.preset_json.lock().unwrap());
            self.cur_index = self.lib.iter().position(|e| e.preset.name == self.cur.name);
            self.modified = false;
            self.reset_history();
        }
    }

    fn reset_history(&mut self) {
        self.committed = self.cur.clone();
        self.undo.clear();
        self.redo.clear();
        self.edit_open = false;
        self.ab = [None, None];
        self.ab_cur = 0;
        self.mute = [false; MAX_LAYERS];
        self.solo = None;
        self.sel_layer = self.sel_layer.min(self.cur.layers.len().saturating_sub(1));
    }

    fn flash(&mut self, s: impl Into<String>) {
        self.status = Some((s.into(), Instant::now()));
    }

    // ------------------------------------------------------------------------------ presets

    fn load_preset(&mut self, p: Preset, index: Option<usize>, setter: &ParamSetter) {
        *self.params.preset_json.lock().unwrap() = io::to_json(&p);
        *self.shared.pending.lock().unwrap() = Some(Box::new(p.clone()));
        self.cur = p;
        self.cur_index = index;
        self.modified = false;
        self.json_dirty = false;
        self.reset_history();
        // presets are authored with every macro at zero
        for m in self.params.macros() {
            if m.value() != 0.0 {
                setter.begin_set_parameter(m);
                setter.set_parameter(m, 0.0);
                setter.end_set_parameter(m);
            }
        }
    }

    fn load(&mut self, idx: usize, setter: &ParamSetter) {
        if let Some(e) = self.lib.get(idx) {
            let p = e.preset.clone();
            self.load_preset(p, Some(idx), setter);
        }
    }

    fn filtered(&self) -> Vec<usize> {
        let q = self.search.to_lowercase();
        (0..self.lib.len())
            .filter(|&i| {
                let p = &self.lib[i].preset;
                self.cat.as_ref().is_none_or(|c| &p.category == c)
                    && (!self.favs_only || self.favorites.contains(&p.name))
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

    // ------------------------------------------------------------------------------ edits

    /// Every edit goes through here: it marks the preset modified and opens an undo step that
    /// is committed once the mouse is released.
    fn touch(&mut self) {
        self.modified = true;
        self.json_dirty = true;
        self.edit_open = true;
    }

    fn layer_level_out(&self, li: usize) -> f32 {
        let silent = self.mute[li] || self.solo.is_some_and(|s| s != li);
        if silent {
            0.0
        } else {
            self.cur.layers[li].p[L::Level as usize]
        }
    }

    fn send_layer(&self, li: usize, i: usize) {
        let v = if i == L::Level as usize {
            self.layer_level_out(li)
        } else {
            self.cur.layers[li].p[i]
        };
        self.shared.send(GuiMsg::Param {
            layer: li as i8,
            param: i as u16,
            value: v,
        });
    }

    fn send_levels(&self) {
        for li in 0..self.cur.layers.len() {
            self.send_layer(li, L::Level as usize);
        }
    }

    fn set_global(&mut self, g: usize, v: f32) {
        let v = GLOBAL_PARAMS[g].clamp(v);
        if self.cur.global[g] == v {
            return;
        }
        self.cur.global[g] = v;
        self.shared.send(GuiMsg::Param {
            layer: -1,
            param: g as u16,
            value: v,
        });
        self.touch();
    }

    fn set_layer(&mut self, li: usize, i: usize, v: f32) {
        let v = LAYER_PARAMS[i].clamp(v);
        if li < self.cur.layers.len() && self.cur.layers[li].p[i] != v {
            self.cur.layers[li].p[i] = v;
            self.send_layer(li, i);
            self.touch();
        }
    }

    fn set(&mut self, t: Target, v: f32) {
        match t {
            Target::Layer(li, i) => self.set_layer(li, i, v),
            Target::Global(g) => self.set_global(g, v),
        }
    }

    fn get(&self, t: Target) -> f32 {
        match t {
            Target::Layer(li, i) => self.cur.layers.get(li).map_or(0.0, |l| l.p[i]),
            Target::Global(g) => self.cur.global[g],
        }
    }

    fn set_slot(&mut self, li: usize, si: usize, s: ModSlot) {
        if let Some(l) = self.cur.layers.get_mut(li) {
            l.slots[si] = s;
            self.shared.send(GuiMsg::Slot {
                layer: li as u8,
                slot: si as u8,
                value: s,
            });
            self.touch();
        }
    }

    fn set_macro_map(&mut self, i: usize, m: MacroMap) {
        if i < self.cur.macro_maps.len() {
            self.cur.macro_maps[i] = m;
        } else if i == self.cur.macro_maps.len() && i < filmsynth_engine::synth::MAX_MACRO_MAPS {
            self.cur.macro_maps.push(m);
        } else {
            self.flash("Macro assignments are full");
            return;
        }
        self.shared.send(GuiMsg::MacroMap {
            index: i as u8,
            map: m,
        });
        self.touch();
    }

    fn remove_macro_map(&mut self, i: usize) {
        if i < self.cur.macro_maps.len() {
            self.cur.macro_maps.remove(i);
            self.shared.send(GuiMsg::RemoveMacroMap(i as u8));
            self.touch();
        }
    }

    fn set_arp_step(&mut self, i: usize, s: ArpStep) {
        if i < self.cur.arp_steps.len() && self.cur.arp_steps[i] != s {
            self.cur.arp_steps[i] = s;
            self.shared.send(GuiMsg::ArpStep {
                index: i as u8,
                step: s,
            });
            self.touch();
        }
    }

    /// Structural edit (layers added / removed / reordered): the engine reloads the preset.
    fn structural(&mut self, f: impl FnOnce(&mut Preset)) {
        f(&mut self.cur);
        *self.shared.pending.lock().unwrap() = Some(Box::new(self.cur.clone()));
        self.mute = [false; MAX_LAYERS];
        self.solo = None;
        self.sel_layer = self.sel_layer.min(self.cur.layers.len().saturating_sub(1));
        self.touch();
    }

    /// Switch the engine to `target`, sending only what differs so sounding notes carry on
    /// (a different layer count reloads the preset).
    fn apply(&mut self, target: Preset) {
        let same_shape = target.layers.len() == self.cur.layers.len()
            && target.scl == self.cur.scl
            && target.kbm == self.cur.kbm;
        if !same_shape {
            self.cur = target;
            *self.shared.pending.lock().unwrap() = Some(Box::new(self.cur.clone()));
            self.mute = [false; MAX_LAYERS];
            self.solo = None;
        } else {
            let old = std::mem::replace(&mut self.cur, target);
            let macros = G::Macro1 as usize..=G::Macro8 as usize;
            for g in 0..NG {
                if old.global[g] != self.cur.global[g] && !macros.contains(&g) {
                    self.shared.send(GuiMsg::Param {
                        layer: -1,
                        param: g as u16,
                        value: self.cur.global[g],
                    });
                }
            }
            for li in 0..self.cur.layers.len() {
                for i in 0..NL {
                    if old.layers[li].p[i] != self.cur.layers[li].p[i] {
                        self.send_layer(li, i);
                    }
                }
                for si in 0..NSLOTS {
                    if old.layers[li].slots[si] != self.cur.layers[li].slots[si] {
                        self.shared.send(GuiMsg::Slot {
                            layer: li as u8,
                            slot: si as u8,
                            value: self.cur.layers[li].slots[si],
                        });
                    }
                }
            }
            if old.macro_maps != self.cur.macro_maps {
                for _ in 0..old.macro_maps.len() {
                    self.shared.send(GuiMsg::RemoveMacroMap(0));
                }
                for (i, m) in self.cur.macro_maps.iter().enumerate() {
                    self.shared.send(GuiMsg::MacroMap {
                        index: i as u8,
                        map: *m,
                    });
                }
            }
            for i in 0..self.cur.arp_steps.len() {
                if old.arp_steps[i] != self.cur.arp_steps[i] {
                    self.shared.send(GuiMsg::ArpStep {
                        index: i as u8,
                        step: self.cur.arp_steps[i],
                    });
                }
            }
        }
        self.sel_layer = self.sel_layer.min(self.cur.layers.len().saturating_sub(1));
        self.modified = true;
        self.json_dirty = true;
    }

    fn commit_if_idle(&mut self, ctx: &Context) {
        if self.edit_open && !ctx.input(|i| i.pointer.any_down()) {
            let prev = std::mem::replace(&mut self.committed, self.cur.clone());
            self.undo.push(prev);
            if self.undo.len() > UNDO_DEPTH {
                self.undo.remove(0);
            }
            self.redo.clear();
            self.edit_open = false;
        }
        // commit GUI edits to the persisted state once the mouse is released
        if self.json_dirty && !ctx.input(|i| i.pointer.any_down()) {
            *self.params.preset_json.lock().unwrap() = io::to_json(&self.cur);
            self.json_dirty = false;
        }
    }

    fn undo(&mut self) {
        if let Some(p) = self.undo.pop() {
            self.redo.push(self.cur.clone());
            self.apply(p);
            self.committed = self.cur.clone();
            self.flash("Undo");
        }
    }

    fn redo(&mut self) {
        if let Some(p) = self.redo.pop() {
            self.undo.push(self.cur.clone());
            self.apply(p);
            self.committed = self.cur.clone();
            self.flash("Redo");
        }
    }

    fn ab_switch(&mut self, to: usize) {
        if to == self.ab_cur {
            return;
        }
        self.ab[self.ab_cur] = Some(self.cur.clone());
        let target = self.ab[to].clone().unwrap_or_else(|| self.cur.clone());
        self.ab_cur = to;
        self.apply(target);
        self.committed = self.cur.clone();
        self.flash(format!("Comparing {}", if to == 0 { "A" } else { "B" }));
    }

    fn ab_copy(&mut self) {
        let other = 1 - self.ab_cur;
        self.ab[other] = Some(self.cur.clone());
        self.flash(format!(
            "Copied {} to {}",
            if other == 1 { "A" } else { "B" },
            if other == 1 { "B" } else { "A" }
        ));
    }

    fn set_mute(&mut self, li: usize, on: bool) {
        self.mute[li] = on;
        self.send_levels();
    }

    fn set_solo(&mut self, li: Option<usize>) {
        self.solo = li;
        self.send_levels();
    }

    // ------------------------------------------------------------------------------ window

    fn set_zoom(&mut self, ctx: &Context, setter: &ParamSetter, z: f32) {
        let z = z.clamp(0.6, 2.0);
        let size = (
            (WIDTH as f32 * z).round() as u32,
            (HEIGHT as f32 * z).round() as u32,
        );
        let old = self.params.editor_state.size();
        let state = |s: (u32, u32)| {
            Arc::try_unwrap(EguiState::from_size(s.0, s.1)).expect("fresh editor state")
        };
        self.params.editor_state.set(state(size));
        if setter.raw_context.request_resize() {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(
                size.0 as f32,
                size.1 as f32,
            )));
            self.zoom = z;
        } else {
            self.params.editor_state.set(state(old));
            self.flash("The host did not allow resizing");
        }
    }

    // ------------------------------------------------------------------------------ frame

    /// Scale the 1200 x 800 canvas to the window. egui's own zoom factor is not supported by
    /// the baseview backend, so every layer gets the same scaling transform instead (it scales
    /// input too).
    fn apply_zoom(&mut self, ctx: &Context) {
        let screen = ctx.screen_rect();
        let z = (screen.width() / WIDTH as f32)
            .min(screen.height() / HEIGHT as f32)
            .clamp(0.5, 3.0);
        self.zoom = z;
        let t = egui::emath::TSTransform::from_scaling(z);
        let mut ids: Vec<egui::LayerId> = ctx.memory(|m| m.layer_ids().collect());
        ids.push(egui::LayerId::background());
        for id in ids {
            if ctx.layer_transform_to_global(id) != Some(t) {
                ctx.set_transform_layer(id, t);
            }
        }
    }

    fn frame(&mut self, ctx: &Context, setter: &ParamSetter) {
        self.apply_zoom(ctx);
        self.commit_if_idle(ctx);
        self.shortcuts(ctx);
        self.qwerty_keys(ctx);
        self.update_spectrum();

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(col::BG0))
            .show(ctx, |ui| {
                let full =
                    Rect::from_min_size(ui.max_rect().min, Vec2::new(WIDTH as f32, HEIGHT as f32));
                let p = ui.painter();
                gradient_rect(p, ui.max_rect(), col::BG1, col::BG0);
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

                let body = Rect::from_min_max(
                    Pos2::new(full.min.x + PAD, header.max.y + 12.0),
                    Pos2::new(full.max.x - PAD, footer.min.y - 12.0),
                );
                self.tab_bar(
                    ui,
                    Rect::from_min_size(body.min, Vec2::new(body.width(), 28.0)),
                );
                let page = Rect::from_min_max(body.min + Vec2::new(0.0, 40.0), body.max);
                match self.tab {
                    Tab::Perform => self.perform(ui, page, setter),
                    Tab::Edit => self.edit(ui, page),
                    Tab::Mod => self.modpage(ui, page, setter),
                    Tab::Fx => self.fxpage(ui, page),
                    Tab::Arp => self.arp(ui, page),
                }
                self.footer(ui, footer);
                self.header(ui, header, setter);
                self.resize_corner(ui, full, setter);
            });
    }

    fn shortcuts(&mut self, ctx: &Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let (undo, redo) = ctx.input(|i| {
            let cmd = i.modifiers.command || i.modifiers.ctrl;
            let z = i.key_pressed(egui::Key::Z);
            (
                cmd && z && !i.modifiers.shift,
                cmd && (i.key_pressed(egui::Key::Y) || (z && i.modifiers.shift)),
            )
        });
        if undo {
            self.undo();
        } else if redo {
            self.redo();
        }
    }

    fn tab_bar(&mut self, ui: &mut Ui, r: Rect) {
        let mut tui = ui.new_child(UiBuilder::new().max_rect(r));
        tui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (t, name, tip) in [
                (
                    Tab::Perform,
                    "Perform",
                    "Browse presets and play: macros, articulations",
                ),
                (
                    Tab::Edit,
                    "Edit",
                    "Sound design: layers, oscillators, filters, envelopes, LFOs",
                ),
                (Tab::Mod, "Mod", "Modulation matrix and macro assignments"),
                (
                    Tab::Fx,
                    "FX",
                    "Effects: reverb, delay, chorus, drive, EQ, dynamics",
                ),
                (Tab::Arp, "Arp", "Arpeggiator and pulse sequencer"),
            ] {
                let active = match t {
                    Tab::Arp => self.cur.global[G::ArpOn as usize] > 0.5,
                    _ => false,
                };
                let label = if active {
                    format!("{} \u{2022}", widgets::spaced(name))
                } else {
                    widgets::spaced(name)
                };
                if widgets::pill(ui, &label, self.tab == t, col::GOLD, 100.0)
                    .on_hover_text(tip)
                    .clicked()
                {
                    self.tab = t;
                }
            }
        });
        // right side: layer chips on editing pages, engines on PERFORM
        let mut x = r.max.x;
        match self.tab {
            Tab::Mod => {
                for li in (0..self.cur.layers.len()).rev() {
                    let name = format!("{}  {}", li + 1, self.cur.layers[li].name);
                    let w = widgets::text_width(ui, &name, bold(11.5)) + 22.0;
                    let cr =
                        Rect::from_min_size(Pos2::new(x - w, r.min.y + 2.0), Vec2::new(w, 24.0));
                    let mut c = ui.new_child(UiBuilder::new().max_rect(cr));
                    if widgets::pill_h(
                        &mut c,
                        &name,
                        self.sel_layer == li,
                        widgets::layer_color(li),
                        w,
                        24.0,
                    )
                    .clicked()
                    {
                        self.sel_layer = li;
                    }
                    x -= w + 6.0;
                }
            }
            _ => {
                let mut engines: Vec<String> = Vec::new();
                for l in &self.cur.layers {
                    let m = OSC_MODES[(l.p[L::OscMode as usize] as usize).min(OSC_MODES.len() - 1)];
                    let m = title_case(m);
                    if !engines.contains(&m) {
                        engines.push(m);
                    }
                }
                for e in engines.iter().rev() {
                    let g = ui.fonts(|f| f.layout_no_wrap(e.clone(), font(11.5), col::DIM));
                    let w = g.size().x + 16.0;
                    let cr =
                        Rect::from_min_size(Pos2::new(x - w, r.min.y + 4.0), Vec2::new(w, 20.0));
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
            }
        }
    }

    // ------------------------------------------------------------------------------ header

    fn header(&mut self, ui: &mut Ui, r: Rect, setter: &ParamSetter) {
        let p = ui.painter().clone();
        // logo: an aperture of six lenses
        let lc = Pos2::new(r.min.x + 38.0, r.center().y);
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
            Pos2::new(r.min.x + 64.0, r.center().y - 3.0),
            Align2::LEFT_BOTTOM,
            widgets::spaced("FilmSynth"),
            bold(20.0),
            col::TEXT,
        );
        p.text(
            Pos2::new(r.min.x + 65.0, r.center().y + 2.0),
            Align2::LEFT_TOP,
            widgets::spaced("cinematic sound design"),
            font(10.0),
            alpha(col::GOLD, 0.8),
        );

        // undo / redo / A-B
        let hr = Rect::from_min_size(
            Pos2::new(r.min.x + 232.0, r.min.y + 18.0),
            Vec2::new(150.0, 32.0),
        );
        let mut hui = ui.new_child(UiBuilder::new().max_rect(hr));
        hui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let can_undo = !self.undo.is_empty();
            if widgets::icon_button(ui, 30.0, |p, r, c| {
                widgets::undo_glyph(p, r, if can_undo { c } else { col::FAINT }, true)
            })
            .on_hover_text("Undo (Ctrl+Z)")
            .clicked()
            {
                self.undo();
            }
            let can_redo = !self.redo.is_empty();
            if widgets::icon_button(ui, 30.0, |p, r, c| {
                widgets::undo_glyph(p, r, if can_redo { c } else { col::FAINT }, false)
            })
            .on_hover_text("Redo (Ctrl+Shift+Z)")
            .clicked()
            {
                self.redo();
            }
            ui.add_space(6.0);
            if let Some(i) = widgets::segmented(ui, &["A", "B"], self.ab_cur, col::TEAL, 56.0, 26.0)
            {
                self.ab_switch(i);
            }
        });
        let copy_r = Rect::from_min_size(
            Pos2::new(hr.min.x + 72.0, hr.max.y + 1.0),
            Vec2::new(56.0, 14.0),
        );
        let cresp = ui.interact(copy_r, ui.id().with("ab-copy"), Sense::click());
        p.text(
            copy_r.center(),
            Align2::CENTER_CENTER,
            if self.ab_cur == 0 {
                "copy to B"
            } else {
                "copy to A"
            },
            font(9.5),
            if cresp.hovered() {
                col::TEAL
            } else {
                col::FAINT
            },
        );
        if cresp
            .on_hover_text("Copy the current sound to the other compare slot")
            .clicked()
        {
            self.ab_copy();
        }

        // preset display
        let pw = 420.0;
        let pr = Rect::from_center_size(
            Pos2::new(r.min.x + 600.0, r.center().y),
            Vec2::new(pw, 46.0),
        );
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
            if resp.on_hover_text("Open the preset browser").clicked() {
                self.tab = Tab::Perform;
                self.cat = None;
                self.search.clear();
            }
            if widgets::icon_button(ui, 32.0, |p, r, c| widgets::chevron(p, r, c, false))
                .on_hover_text("Next preset")
                .clicked()
            {
                self.step_preset(1, setter);
            }
        });

        // right cluster: voices / cpu, settings, output, meters
        let mx = r.max.x - PAD;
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
                p.add(egui::Shape::mesh(m));
            }
        }
        // output knob (host parameter)
        let kr = Rect::from_min_size(Pos2::new(mx - 92.0, r.min.y + 4.0), Vec2::new(66.0, 62.0));
        let mut kui = ui.new_child(UiBuilder::new().max_rect(kr));
        let out = &self.params.output;
        let k = widgets::knob(
            &mut kui,
            Knob {
                diameter: 30.0,
                norm: out.unmodulated_normalized_value(),
                default_norm: out.default_normalized_value(),
                label: "Output",
                value_text: &out.to_string(),
                accent: col::GOLD,
                bipolar: false,
                mods: &[],
            },
        );
        apply_host(setter, out, &k);

        // settings
        let gr = Rect::from_min_size(
            Pos2::new(mx - 134.0, r.center().y - 15.0),
            Vec2::new(30.0, 30.0),
        );
        let mut gui = ui.new_child(UiBuilder::new().max_rect(gr));
        let gresp =
            widgets::icon_button_on(&mut gui, 30.0, self.settings_open, col::GOLD, widgets::gear)
                .on_hover_text("Settings: UI size, polyphony, tuning, keyswitches, MPE");
        if gresp.clicked() {
            self.settings_open = !self.settings_open;
        }

        let voices = self.shared.voices.load(Relaxed);
        let cpu = f32::from_bits(self.shared.cpu.load(Relaxed));
        let tx = mx - 146.0;
        p.text(
            Pos2::new(tx, r.center().y - 10.0),
            Align2::RIGHT_CENTER,
            format!("{voices}"),
            bold(17.0),
            if voices > 0 { col::TEAL } else { col::FAINT },
        );
        p.text(
            Pos2::new(tx, r.center().y + 7.0),
            Align2::RIGHT_CENTER,
            widgets::spaced("voices"),
            font(9.0),
            col::DIM,
        );
        p.text(
            Pos2::new(tx, r.center().y + 19.0),
            Align2::RIGHT_CENTER,
            format!("CPU {:.0}%", (cpu * 100.0).min(999.0)),
            font(9.5),
            if cpu > 0.7 {
                col::ROSE
            } else if cpu > 0.4 {
                col::GOLD
            } else {
                col::FAINT
            },
        );
        if let Some((s, t)) = &self.status {
            if t.elapsed() < Duration::from_secs(3) {
                let a = 1.0 - (t.elapsed().as_secs_f32() - 2.4).max(0.0) / 0.6;
                p.text(
                    Pos2::new(pr.max.x + 14.0, r.center().y),
                    Align2::LEFT_CENTER,
                    s,
                    font(12.0),
                    alpha(col::GOLD, a),
                );
            }
        }
        if self.settings_open {
            self.settings(ui, gresp.rect, setter);
        }
    }

    fn settings(&mut self, ui: &mut Ui, anchor: Rect, setter: &ParamSetter) {
        let ctx = ui.ctx().clone();
        let w = 330.0;
        let area = egui::Area::new(Id::new("fs-settings"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(anchor.max.x - w + 30.0, anchor.max.y + 10.0))
            .show(&ctx, |ui| {
                egui::Frame::NONE
                    .fill(col::PANEL)
                    .stroke(Stroke::new(1.0_f32, col::LINE))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::same(14))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 6],
                        blur: 24,
                        spread: 0,
                        color: Color32::from_black_alpha(120),
                    })
                    .show(ui, |ui| {
                        ui.set_width(w - 28.0);
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 8.0);
                        widgets::caption(ui.painter(), ui.cursor().min, "Settings", col::GOLD);
                        ui.add_space(22.0);
                        ui.label(egui::RichText::new("Interface size").font(bold(11.5)).color(col::DIM));
                        let labels: Vec<String> = ZOOMS.iter().map(|z| format!("{:.0}", z * 100.0)).collect();
                        let lr: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
                        let cur = ZOOMS
                            .iter()
                            .position(|z| (z - self.zoom).abs() < 0.02)
                            .unwrap_or(usize::MAX);
                        if let Some(i) = widgets::segmented(ui, &lr, cur, col::GOLD, w - 28.0, 24.0) {
                            self.set_zoom(&ctx, setter, ZOOMS[i]);
                        }
                        ui.add_space(2.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                            for g in [G::Polyphony, G::Steal, G::A4, G::Bpm] {
                                self.control(ui, Target::Global(g as usize), 34.0, col::GOLD);
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                            let ks = self.cur.global[G::KsOn as usize] > 0.5;
                            ui.vertical(|ui| {
                                ui.add_space(8.0);
                                if widgets::toggle(ui, "Keyswitches", ks, col::GOLD) {
                                    self.set_global(G::KsOn as usize, if ks { 0.0 } else { 1.0 });
                                }
                                let mpe = self.shared.mpe.load(Relaxed);
                                if widgets::toggle(ui, "MPE input", mpe, col::TEAL) {
                                    self.shared.mpe.store(!mpe, Relaxed);
                                    *self.params.mpe.lock().unwrap() = !mpe;
                                }
                            });
                            self.control(ui, Target::Global(G::KsBase as usize), 34.0, col::GOLD);
                        });
                        let tuning = if self.cur.scl.is_some() {
                            "Scala tuning from the preset"
                        } else {
                            "12-tone equal temperament"
                        };
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(format!("Tuning: {tuning}")).font(font(12.0)).color(col::DIM));
                            if self.cur.scl.is_some()
                                && widgets::pill_h(ui, "Use 12-TET", false, col::GOLD, 0.0, 22.0).clicked()
                            {
                                self.structural(|p| {
                                    p.scl = None;
                                    p.kbm = None;
                                });
                            }
                        });
                        ui.separator();
                        ui.label(
                            egui::RichText::new(
                                "Knobs: drag (Shift = fine), scroll, double-click or Ctrl-click to reset, \
                                 right-click to type a value, assign a macro or add modulation.\n\
                                 Keys: Ctrl+Z / Ctrl+Shift+Z undo / redo. Play with A W S E D F T G Y H U J K, \
                                 Z / X change octave.",
                            )
                            .font(font(11.5))
                            .color(col::FAINT),
                        );
                    });
            });
        let clicked_out = ui.input(|i| i.pointer.any_pressed())
            && !area
                .response
                .rect
                .contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()))
            && !anchor.contains(ui.input(|i| i.pointer.interact_pos().unwrap_or_default()))
            && !ui.memory(|m| m.any_popup_open());
        if clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.settings_open = false;
        }
    }

    /// Bottom-right corner: drag to scale the whole interface.
    fn resize_corner(&mut self, ui: &mut Ui, full: Rect, setter: &ParamSetter) {
        let cr = Rect::from_min_max(full.max - Vec2::splat(16.0), full.max);
        let resp = ui.interact(cr, ui.id().with("fs-resize"), Sense::drag());
        let p = ui.painter();
        let c = if resp.hovered() || resp.dragged() {
            col::GOLD
        } else {
            col::FAINT
        };
        for k in 0..3 {
            let o = 4.0 + k as f32 * 4.0;
            p.line_segment(
                [
                    Pos2::new(cr.max.x - o, cr.max.y - 2.0),
                    Pos2::new(cr.max.x - 2.0, cr.max.y - o),
                ],
                Stroke::new(1.2_f32, c),
            );
        }
        if resp.hovered() || resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
        }
        if resp.drag_started() {
            if let Some(pp) = resp.interact_pointer_pos() {
                self.resize_from = Some((pp, self.zoom));
            }
        }
        if let (Some((start, z0)), Some(pp)) = (self.resize_from, resp.interact_pointer_pos()) {
            // pointer positions are in points of the current zoom: convert to window pixels
            let w_px = WIDTH as f32 * z0 + (pp.x - start.x) * self.zoom;
            let h_px = HEIGHT as f32 * z0 + (pp.y - start.y) * self.zoom;
            let z = (w_px / WIDTH as f32)
                .min(h_px / HEIGHT as f32)
                .clamp(0.6, 2.0);
            let outline = Rect::from_min_size(
                full.min,
                Vec2::new(WIDTH as f32, HEIGHT as f32) * (z / self.zoom),
            );
            p.rect_stroke(
                outline,
                CornerRadius::ZERO,
                Stroke::new(2.0_f32, col::GOLD),
                StrokeKind::Inside,
            );
            p.text(
                outline.max - Vec2::new(12.0, 22.0),
                Align2::RIGHT_BOTTOM,
                format!("{:.0}%", z * 100.0),
                bold(14.0),
                col::GOLD,
            );
            if resp.drag_stopped() {
                self.resize_from = None;
                self.set_zoom(ui.ctx(), setter, (z * 20.0).round() / 20.0);
            }
        }
    }

    // ------------------------------------------------------------------------------ controls

    /// Macro assignments and mod slots that move `t`, for the knob overlay.
    fn mods_for(&self, t: Target) -> Vec<(f32, Color32)> {
        let mut v = Vec::new();
        for m in &self.cur.macro_maps {
            let hit = match t {
                Target::Layer(li, i) => {
                    m.param as usize == i && (m.layer == -2 || m.layer == li as i8)
                }
                Target::Global(g) => m.layer == -1 && m.param as usize == g,
            };
            if hit {
                v.push((m.amount, MACRO_COLORS[m.macro_idx as usize % 8]));
            }
        }
        if let Target::Layer(li, i) = t {
            if let Some(l) = self.cur.layers.get(li) {
                for s in l.slots.iter() {
                    if s.src != Src::None && s.dst as usize == i {
                        v.push((s.amount, Color32::WHITE));
                    }
                }
            }
        }
        v
    }

    /// A knob or dropdown for any parameter, with tooltip and a context menu (reset, typed
    /// value, macro assignment, modulation).
    fn control(&mut self, ui: &mut Ui, t: Target, dia: f32, accent: Color32) {
        let d = match t {
            Target::Layer(_, i) => &LAYER_PARAMS[i],
            Target::Global(g) => &GLOBAL_PARAMS[g],
        };
        let v = self.get(t);
        if is_menu(d) {
            self.menu_control(ui, t, dia, accent);
            return;
        }
        let mods = self.mods_for(t);
        let vt = fmt_param(d, v);
        let k = widgets::knob(
            ui,
            Knob {
                diameter: dia,
                norm: d.norm(v),
                default_norm: d.norm(d.def),
                label: &short_label(d.name),
                value_text: &vt,
                accent,
                bipolar: is_bipolar(d),
                mods: &mods,
            },
        );
        if let Some(nv) = k.value {
            self.set(t, d.denorm(nv));
        }
        let resp = k.resp.on_hover_text(format!(
            "{}: {}\nRange {} to {}, default {}\nRight-click for options",
            d.name,
            vt,
            fmt_param(d, d.min),
            fmt_param(d, d.max),
            fmt_param(d, d.def)
        ));
        self.context_menu(&resp, t, d);
    }

    fn menu_control(&mut self, ui: &mut Ui, t: Target, dia: f32, accent: Color32) {
        let d = match t {
            Target::Layer(_, i) => &LAYER_PARAMS[i],
            Target::Global(g) => &GLOBAL_PARAMS[g],
        };
        let v = self.get(t);
        let w = (dia + 40.0).max(84.0);
        let label_h = if dia < 40.0 { 26.0 } else { 30.0 };
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, dia + label_h), Sense::hover());
        let dr = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.min.y + dia * 0.5 + 2.0),
            Vec2::new(w - 6.0, 22.0),
        );
        let mut c = ui.new_child(UiBuilder::new().max_rect(dr));
        let id = ui.id().with((
            "menu",
            d.id,
            match t {
                Target::Layer(li, _) => li,
                Target::Global(_) => 99,
            },
        ));
        let picked = widgets::dropdown(
            &mut c,
            id,
            dr.width(),
            &fmt_param(d, v),
            accent,
            &[("", menu_items(d))],
            Some((v - d.min).round() as usize),
        );
        if let Some(i) = picked {
            self.set(t, d.min + i as f32);
        }
        ui.painter().text(
            Pos2::new(
                rect.center().x,
                rect.min.y + dia + if dia < 40.0 { 4.0 } else { 6.0 },
            ),
            Align2::CENTER_TOP,
            short_label(d.name),
            bold(if dia < 40.0 { 11.0 } else { 12.0 }),
            col::TEXT,
        );
    }

    fn context_menu(&mut self, resp: &egui::Response, t: Target, d: &'static PDef) {
        if resp.secondary_clicked() {
            self.entry = fmt_param(d, self.get(t));
        }
        resp.context_menu(|ui| {
            ui.set_min_width(220.0);
            ui.label(egui::RichText::new(d.name).font(bold(13.0)).color(col::TEXT));
            ui.horizontal(|ui| {
                let te = ui.add(
                    egui::TextEdit::singleline(&mut self.entry)
                        .desired_width(120.0)
                        .hint_text("type a value"),
                );
                let enter = te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (ui.button("Set").clicked() || enter) && !self.entry.is_empty() {
                    match parse_param(d, &self.entry) {
                        Some(v) => {
                            self.set(t, v);
                            ui.close_menu();
                        }
                        None => self.flash("Could not read that value"),
                    }
                }
            });
            if ui.button(format!("Reset to {}", fmt_param(d, d.def))).clicked() {
                self.set(t, d.def);
                ui.close_menu();
            }
            ui.separator();
            // macro assignment
            let (layer, param) = match t {
                Target::Layer(_, i) => (-2i8, i as u16),
                Target::Global(g) => (-1i8, g as u16),
            };
            let can_macro = !(matches!(t, Target::Global(g) if (G::Macro1 as usize..=G::Macro8 as usize).contains(&g)));
            if can_macro {
                ui.menu_button("Assign to macro", |ui| {
                    for (mi, name) in MACRO_NAMES.iter().enumerate() {
                        let existing = self.cur.macro_maps.iter().position(|m| {
                            m.macro_idx as usize == mi
                                && m.param == param
                                && (m.layer == layer
                                    || matches!(t, Target::Layer(li, _) if m.layer == li as i8))
                        });
                        let label = if existing.is_some() {
                            format!("\u{2022} {}", title_case(name))
                        } else {
                            title_case(name)
                        };
                        if ui
                            .add(egui::Button::new(
                                egui::RichText::new(label).color(MACRO_COLORS[mi]),
                            ))
                            .clicked()
                        {
                            match existing {
                                Some(i) => self.remove_macro_map(i),
                                None => {
                                    let layer = match t {
                                        Target::Layer(li, _) => li as i8,
                                        Target::Global(_) => -1,
                                    };
                                    let n = self.cur.macro_maps.len();
                                    self.set_macro_map(
                                        n,
                                        MacroMap {
                                            macro_idx: mi as u8,
                                            layer,
                                            param,
                                            amount: 0.25,
                                        },
                                    );
                                    self.mac_sel = mi;
                                    self.flash(format!(
                                        "{} now moves {} (set the amount on the MOD page)",
                                        title_case(name),
                                        d.name
                                    ));
                                }
                            }
                            ui.close_menu();
                        }
                    }
                });
            }
            if let Target::Layer(li, i) = t {
                if is_modulatable(i) {
                    ui.menu_button("Modulate with", |ui| {
                        for src in [
                            Src::Lfo1,
                            Src::Lfo2,
                            Src::Lfo3,
                            Src::Env2,
                            Src::Env3,
                            Src::AmpEnv,
                            Src::Velocity,
                            Src::Key,
                            Src::ModWheel,
                            Src::Aftertouch,
                            Src::Expression,
                            Src::Random,
                        ] {
                            if ui.button(src_label(src)).clicked() {
                                match self.cur.layers[li].slots.iter().position(|s| s.src == Src::None) {
                                    Some(si) => {
                                        self.set_slot(
                                            li,
                                            si,
                                            ModSlot {
                                                src,
                                                via: Src::None,
                                                dst: i as u16,
                                                amount: 0.2,
                                                curve: Curve::Linear,
                                            },
                                        );
                                        self.sel_layer = li;
                                        self.flash(format!(
                                            "{} modulates {} (slot {})",
                                            src_label(src),
                                            d.name,
                                            si + 1
                                        ));
                                    }
                                    None => self.flash("All 16 mod slots of this layer are in use"),
                                }
                                ui.close_menu();
                            }
                        }
                    });
                }
            }
        });
    }

    /// A row of controls laid out left to right inside `r`; returns nothing, wraps never.
    fn controls_row(&mut self, ui: &mut Ui, r: Rect, items: &[Target], dia: f32, accent: Color32) {
        let mut c = ui.new_child(
            UiBuilder::new()
                .max_rect(r)
                .layout(egui::Layout::left_to_right(egui::Align::Min)),
        );
        c.spacing_mut().item_spacing.x = 2.0;
        for t in items {
            self.control(&mut c, *t, dia, accent);
        }
    }

    /// Groups of controls with small headings, flowing into rows inside `r`.
    fn control_groups(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        groups: &[(&str, Vec<Target>)],
        dia: f32,
        accent: Color32,
    ) {
        let slot_w = |t: &Target| {
            let d = match t {
                Target::Layer(_, i) => &LAYER_PARAMS[*i],
                Target::Global(g) => &GLOBAL_PARAMS[*g],
            };
            if is_menu(d) {
                (dia + 40.0).max(84.0) + 2.0
            } else {
                (dia + 18.0).max(if dia < 40.0 { 54.0 } else { 62.0 }) + 2.0
            }
        };
        let row_h = dia + if dia < 40.0 { 26.0 } else { 30.0 } + 26.0;
        let (mut x, mut y) = (r.min.x, r.min.y);
        for (title, items) in groups {
            let gw: f32 = items.iter().map(slot_w).sum();
            if x > r.min.x && x + gw > r.max.x + 1.0 {
                x = r.min.x;
                y += row_h + 4.0;
            }
            if !title.is_empty() {
                widgets::subhead(
                    ui.painter(),
                    Rect::from_min_size(Pos2::new(x + 4.0, y), Vec2::new(gw - 10.0, 16.0)),
                    title,
                    accent,
                );
            }
            let rr = Rect::from_min_size(Pos2::new(x, y + 20.0), Vec2::new(gw + 4.0, row_h - 20.0));
            self.controls_row(ui, rr, items, dia, accent);
            x += gw + 8.0;
        }
    }

    // ------------------------------------------------------------------------------ visualiser data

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
        filmsynth_engine::util::fft(&mut self.re, &mut self.im, false);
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
}

pub fn src_label(s: Src) -> String {
    match s {
        Src::None => "\u{2014}".into(),
        Src::AmpEnv => "Amp Env".into(),
        Src::Env2 => "Env 2".into(),
        Src::Env3 => "Env 3".into(),
        Src::Lfo1 => "LFO 1".into(),
        Src::Lfo2 => "LFO 2".into(),
        Src::Lfo3 => "LFO 3".into(),
        Src::ModWheel => "Mod Wheel".into(),
        Src::PitchBend => "Pitch Bend".into(),
        Src::Const => "Constant".into(),
        Src::Macro1
        | Src::Macro2
        | Src::Macro3
        | Src::Macro4
        | Src::Macro5
        | Src::Macro6
        | Src::Macro7
        | Src::Macro8 => title_case(MACRO_NAMES[s as usize - Src::Macro1 as usize]),
        other => title_case(other.name()),
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_values_round_trip() {
        let mut bad = Vec::new();
        for d in LAYER_PARAMS.iter().chain(GLOBAL_PARAMS.iter()) {
            for v in [d.min, d.def, d.max] {
                let text = fmt_param(d, v);
                let tol = (d.max - d.min).abs() * 0.01 + 0.02 * v.abs() + 1e-3;
                match parse_param(d, &text) {
                    Some(back) if (back - d.clamp(v)).abs() <= tol => {}
                    other => bad.push(format!("{}: {v} -> {text:?} -> {other:?}", d.id)),
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert_eq!(parse_note("C4"), Some(60.0));
        assert_eq!(parse_note("a#-1"), Some(10.0));
    }

    #[test]
    fn every_parameter_has_a_short_label() {
        let long: Vec<String> = LAYER_PARAMS
            .iter()
            .chain(GLOBAL_PARAMS.iter())
            .map(|d| short_label(d.name))
            .filter(|l| l.chars().count() > 12)
            .collect();
        assert!(long.is_empty(), "{long:?}");
    }
}
