//! FilmSynth as a VST3 / CLAP plugin and standalone application (nih-plug).
//!
//! Host-automatable parameters: the eight performance macros, the articulation, the output
//! level, every global (effects, master, sequencer) parameter and the core sound parameters of
//! each of the eight layers. The full current preset (including edits made in the GUI) is saved
//! with the plugin state as preset JSON, so a project reopens exactly as it was.
//!
//! Threading: the GUI builds presets and user grain sources off the audio thread and hands them
//! over through lock-free queues; the audio thread swaps them in and hands the old data back the
//! same way, so it never allocates, frees or locks.

// nih-plug's VST3 export expands a vst3-sys macro whose trailing `;` rustc flags at our call site
#![allow(semicolon_in_expressions_from_non_local_macros)]

use crossbeam::queue::ArrayQueue;
use filmsynth_engine::params::{G, GLOBAL_PARAMS, L, LAYER_PARAMS, NG, NL};
use filmsynth_engine::preset::json::Json;
use filmsynth_engine::preset::{
    factory, io, MacroMap, Preset, ARTICULATION_NAMES, MACRO_NAMES, MAX_LAYERS,
};
use filmsynth_engine::seq::ArpStep;
use filmsynth_engine::synth::PreparedPreset;
use filmsynth_engine::{params::ModSlot, wav, Event, Synth, SynthConfig};
use nih_plug::prelude::*;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, RwLock};

mod editor;
mod presets;
mod ui;
mod widgets;

pub use editor::EditorState;

/// Preset loaded by a fresh instance.
pub const DEFAULT_PRESET: &str = "Vast Strings";
/// Length of the scope / spectrum ring buffer (power of two).
pub const SCOPE_LEN: usize = 4096;

/// Layer parameters exposed to the host for every layer (the rest are edited in the GUI and
/// saved in the preset).
pub const LAYER_HOST_PARAMS: &[L] = &[
    L::Level,
    L::Pan,
    L::SendRev,
    L::SendDly,
    L::SendCho,
    L::Transpose,
    L::Tune,
    L::Glide,
    L::Gain,
    L::Pitch,
    L::Detune,
    L::Spread,
    L::WtPos,
    L::GrPos,
    L::GrDensity,
    L::GrSize,
    L::PhyBright,
    L::F1Cut,
    L::F1Res,
    L::F1Drive,
    L::F1EnvAmt,
    L::F2Cut,
    L::F2Res,
    L::AmpA,
    L::AmpD,
    L::AmpS,
    L::AmpR,
    L::TremDepth,
    L::Lfo1Rate,
    L::Lfo2Rate,
    L::Lfo3Rate,
];

/// Global parameters that are not host parameters: tempo comes from the host transport and the
/// macros are host parameters of their own.
fn global_is_host(g: usize) -> bool {
    g != G::Bpm as usize && !(G::Macro1 as usize..=G::Macro8 as usize).contains(&g)
}

/// A message from the GUI to the audio thread (lock-free queue).
#[derive(Clone, Copy, Debug)]
pub enum GuiMsg {
    Note {
        note: u8,
        vel: u8,
    },
    /// layer -1 = global parameter
    Param {
        layer: i8,
        param: u16,
        value: f32,
    },
    Cc {
        cc: u8,
        val: u8,
    },
    /// -1..1
    PitchBend(f32),
    Slot {
        layer: u8,
        slot: u8,
        value: ModSlot,
    },
    MacroMap {
        idx: u8,
        map: Option<MacroMap>,
    },
    ArpStep {
        idx: u8,
        step: ArpStep,
    },
    AllNotesOff,
}

/// Data the audio thread is done with, sent back to be freed elsewhere.
pub enum Garbage {
    Preset(Box<PreparedPreset>),
    Samples(Vec<f32>),
}

/// State shared between the audio thread and the editor.
pub struct Shared {
    /// Mono output history for the visualiser (f32 bits).
    pub scope: Vec<AtomicU32>,
    pub scope_pos: AtomicUsize,
    /// Peak level per channel (f32 bits), written by the audio thread.
    pub peak: [AtomicU32; 2],
    pub voices: AtomicUsize,
    /// Velocity of currently held notes (0 = not held), from the host and the on-screen keys.
    pub notes: Vec<AtomicU8>,
    /// Articulation the engine is using (it can change through keyswitches).
    pub art: AtomicUsize,
    pub sample_rate: AtomicU32,
    /// Presets prepared by the GUI, waiting to be installed by the audio thread.
    pub presets_in: ArrayQueue<Box<PreparedPreset>>,
    /// User grain sources (layer, mono samples, sample rate) waiting for the audio thread.
    pub grains_in: ArrayQueue<(u8, Vec<f32>, f32)>,
    /// Old presets / sample buffers coming back from the audio thread.
    pub garbage: ArrayQueue<Garbage>,
    pub gui_q: ArrayQueue<GuiMsg>,
}

impl Shared {
    fn new() -> Self {
        Shared {
            scope: (0..SCOPE_LEN).map(|_| AtomicU32::new(0)).collect(),
            scope_pos: AtomicUsize::new(0),
            peak: [AtomicU32::new(0), AtomicU32::new(0)],
            voices: AtomicUsize::new(0),
            notes: (0..128).map(|_| AtomicU8::new(0)).collect(),
            art: AtomicUsize::new(0),
            sample_rate: AtomicU32::new(48000),
            presets_in: ArrayQueue::new(4),
            grains_in: ArrayQueue::new(MAX_LAYERS),
            garbage: ArrayQueue::new(64),
            gui_q: ArrayQueue::new(2048),
        }
    }
    pub fn peak(&self, ch: usize) -> f32 {
        f32::from_bits(self.peak[ch].load(Relaxed))
    }
    pub fn send(&self, m: GuiMsg) {
        let _ = self.gui_q.push(m);
    }
    /// Free whatever the audio thread handed back (call from a non-audio thread).
    pub fn collect_garbage(&self) {
        while self.garbage.pop().is_some() {}
    }
}

/// The preset the plugin saves: the GUI keeps it current; the host serialises it only when it
/// saves the project. Never touched by the audio thread.
pub struct PresetStore {
    pub preset: RwLock<Preset>,
    /// User grain-source WAV paths, one per layer ("" = none).
    pub grain_paths: RwLock<Vec<String>>,
    /// Bumped whenever the stored preset changes from outside the GUI (state restore).
    pub gen: AtomicU32,
}

/// An engine parameter exposed to the host. The host value is the engine parameter's
/// normalised value (0..1), so every range / scale maps exactly.
pub struct HostParam {
    pub param: FloatParam,
    pub id: String,
    /// -1 = global
    pub layer: i8,
    pub index: u16,
}

impl HostParam {
    pub fn def(&self) -> &'static filmsynth_engine::params::PDef {
        if self.layer < 0 {
            &GLOBAL_PARAMS[self.index as usize]
        } else {
            &LAYER_PARAMS[self.index as usize]
        }
    }
    /// Engine value for the current host value.
    pub fn engine_value(&self) -> f32 {
        self.def().denorm(self.param.value())
    }
}

pub struct FsParams {
    pub editor: Arc<EditorState>,
    pub store: PresetStore,
    pub m1: FloatParam,
    pub m2: FloatParam,
    pub m3: FloatParam,
    pub m4: FloatParam,
    pub m5: FloatParam,
    pub m6: FloatParam,
    pub m7: FloatParam,
    pub m8: FloatParam,
    pub articulation: IntParam,
    pub output: FloatParam,
    pub engine: Vec<HostParam>,
    /// Set when the host changed an engine parameter (automation, generic editor); those values
    /// are written into the preset when the state is saved or the engine is re-initialised.
    pub touched: Vec<AtomicBool>,
    /// (layer, param) / global -> index into `engine`
    layer_host: Vec<[u16; NL]>,
    global_host: [u16; NG],
}

const NONE: u16 = u16::MAX;

impl FsParams {
    pub fn macros(&self) -> [&FloatParam; 8] {
        [
            &self.m1, &self.m2, &self.m3, &self.m4, &self.m5, &self.m6, &self.m7, &self.m8,
        ]
    }
    /// Index into `engine` of a layer (`layer` >= 0) or global (-1) parameter, if exposed.
    pub fn host_index(&self, layer: i8, p: usize) -> Option<usize> {
        let i = if layer < 0 {
            *self.global_host.get(p)?
        } else {
            *self.layer_host.get(layer as usize)?.get(p)?
        };
        (i != NONE).then_some(i as usize)
    }
    /// Host parameter for a layer / global engine parameter, if it is exposed.
    pub fn host_layer(&self, layer: usize, p: usize) -> Option<&HostParam> {
        Some(&self.engine[self.host_index(layer.min(127) as i8, p)?])
    }
    pub fn host_global(&self, g: usize) -> Option<&HostParam> {
        Some(&self.engine[self.host_index(-1, g)?])
    }

    /// The stored preset with every host-changed parameter applied.
    pub fn current_preset(&self) -> Preset {
        let mut p = read(&self.store.preset).clone();
        for (hp, t) in self.engine.iter().zip(&self.touched) {
            if !t.load(Relaxed) {
                continue;
            }
            let v = hp.engine_value();
            if hp.layer < 0 {
                p.global[hp.index as usize] = v;
            } else if let Some(l) = p.layers.get_mut(hp.layer as usize) {
                l.p[hp.index as usize] = v;
            }
        }
        p
    }
}

pub(crate) fn read<T>(l: &RwLock<T>) -> std::sync::RwLockReadGuard<'_, T> {
    l.read().unwrap_or_else(|e| e.into_inner())
}
pub(crate) fn write<T>(l: &RwLock<T>) -> std::sync::RwLockWriteGuard<'_, T> {
    l.write().unwrap_or_else(|e| e.into_inner())
}

fn macro_param(i: usize) -> FloatParam {
    let n = MACRO_NAMES[i];
    let name = format!("{}{}", n[..1].to_uppercase(), &n[1..]);
    FloatParam::new(name, 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_unit("%")
        .with_value_to_string(formatters::v2s_f32_percentage(0))
        .with_string_to_value(formatters::s2v_f32_percentage())
}

fn host_param(layer: i8, index: usize) -> HostParam {
    let d = if layer < 0 {
        &GLOBAL_PARAMS[index]
    } else {
        &LAYER_PARAMS[index]
    };
    let (id, name) = if layer < 0 {
        (d.id.to_string(), d.name.to_string())
    } else {
        (
            format!("l{}.{}", layer + 1, d.id),
            format!("L{} {}", layer + 1, d.name),
        )
    };
    let mut param = FloatParam::new(
        name,
        d.norm(d.def),
        FloatRange::Linear { min: 0.0, max: 1.0 },
    )
    .with_value_to_string(Arc::new(move |v| widgets::fmt_value(d, d.denorm(v))))
    .with_string_to_value(Arc::new(move |s| {
        let s = s.trim();
        d.choice_index(s).map(|c| d.norm(c as f32)).or_else(|| {
            s.trim_end_matches(|c: char| c.is_alphabetic() || c == '%' || c == ' ')
                .parse::<f32>()
                .ok()
                .map(|v| {
                    d.norm(
                        if d.unit == filmsynth_engine::params::Unit::None
                            && d.max <= 2.0
                            && s.ends_with('%')
                        {
                            v / 100.0
                        } else {
                            v
                        },
                    )
                })
        })
    }));
    if matches!(
        d.scale,
        filmsynth_engine::params::Scale::Int | filmsynth_engine::params::Scale::Choice
    ) {
        param = param.with_step_size(1.0 / (d.max - d.min).max(1.0));
    }
    HostParam {
        param,
        id,
        layer,
        index: index as u16,
    }
}

impl Default for FsParams {
    fn default() -> Self {
        let mut engine = Vec::new();
        let mut global_host = [NONE; NG];
        for (g, slot) in global_host.iter_mut().enumerate() {
            if global_is_host(g) {
                *slot = engine.len() as u16;
                engine.push(host_param(-1, g));
            }
        }
        let mut layer_host = vec![[NONE; NL]; MAX_LAYERS];
        for (li, map) in layer_host.iter_mut().enumerate() {
            for p in LAYER_HOST_PARAMS {
                map[*p as usize] = engine.len() as u16;
                engine.push(host_param(li as i8, *p as usize));
            }
        }
        let touched = engine.iter().map(|_| AtomicBool::new(false)).collect();
        let preset = factory::get(DEFAULT_PRESET).unwrap_or_default();
        FsParams {
            editor: EditorState::new(ui::WIDTH, ui::HEIGHT),
            store: PresetStore {
                preset: RwLock::new(preset),
                grain_paths: RwLock::new(vec![String::new(); MAX_LAYERS]),
                gen: AtomicU32::new(0),
            },
            m1: macro_param(0),
            m2: macro_param(1),
            m3: macro_param(2),
            m4: macro_param(3),
            m5: macro_param(4),
            m6: macro_param(5),
            m7: macro_param(6),
            m8: macro_param(7),
            articulation: IntParam::new("Articulation", 0, IntRange::Linear { min: 0, max: 5 })
                .with_value_to_string(Arc::new(|v| {
                    ui::title_case(ARTICULATION_NAMES[(v.clamp(0, 5)) as usize])
                }))
                .with_string_to_value(Arc::new(|s| {
                    ARTICULATION_NAMES
                        .iter()
                        .position(|a| a.eq_ignore_ascii_case(s.trim()))
                        .map(|i| i as i32)
                })),
            output: FloatParam::new(
                "Output",
                util::db_to_gain(0.0),
                FloatRange::Skewed {
                    min: util::db_to_gain(-36.0),
                    max: util::db_to_gain(6.0),
                    factor: FloatRange::gain_skew_factor(-36.0, 6.0),
                },
            )
            .with_smoother(SmoothingStyle::Logarithmic(30.0))
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_gain_to_db(1))
            .with_string_to_value(formatters::s2v_f32_gain_to_db()),
            engine,
            touched,
            layer_host,
            global_host,
        }
    }
}

const MACRO_IDS: [&str; 8] = [
    "tension",
    "intensity",
    "darkness",
    "space",
    "motion",
    "weight",
    "grit",
    "evolve",
];

/// Persisted field values are JSON, as the derived implementation wrote them (`preset-json` is
/// a JSON string holding the preset document), so older projects load unchanged.
unsafe impl Params for FsParams {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        let mut v: Vec<(String, ParamPtr, String)> = self
            .macros()
            .iter()
            .zip(MACRO_IDS)
            .map(|(p, id)| (id.to_string(), p.as_ptr(), String::new()))
            .collect();
        v.push((
            "articulation".into(),
            self.articulation.as_ptr(),
            String::new(),
        ));
        v.push(("output".into(), self.output.as_ptr(), String::new()));
        for hp in &self.engine {
            let group = if hp.layer < 0 {
                "Global".to_string()
            } else {
                format!("Layer {}", hp.layer + 1)
            };
            v.push((hp.id.clone(), hp.param.as_ptr(), group));
        }
        v
    }

    fn serialize_fields(&self) -> BTreeMap<String, String> {
        let mut f = BTreeMap::new();
        let (w, h) = self.editor.size();
        f.insert("editor-state".into(), format!("{{\"size\":[{w},{h}]}}"));
        f.insert(
            "preset-json".into(),
            Json::Str(io::to_json(&self.current_preset())).to_string_pretty(),
        );
        let paths = read(&self.store.grain_paths)
            .iter()
            .map(|p| Json::Str(p.clone()))
            .collect();
        f.insert("grain-paths".into(), Json::Arr(paths).to_string_pretty());
        f
    }

    fn deserialize_fields(&self, fields: &BTreeMap<String, String>) {
        let parse = |k: &str| fields.get(k).and_then(|s| Json::parse(s).ok());
        if let Some(sz) = parse("editor-state")
            .as_ref()
            .and_then(|j| j.get("size"))
            .and_then(|s| s.as_arr().cloned())
        {
            if let [w, h] = sz.as_slice() {
                if let (Some(w), Some(h)) = (w.as_f64(), h.as_f64()) {
                    let (w, h) = (w.max(ui::MIN_W as f64), h.max(ui::MIN_H as f64));
                    self.editor.set_size((w as u32, h as u32));
                }
            }
        }
        if let Some(Json::Str(json)) = parse("preset-json") {
            *write(&self.store.preset) = stored_or_default(&json);
        }
        if let Some(Json::Arr(a)) = parse("grain-paths") {
            let mut paths = write(&self.store.grain_paths);
            for (i, p) in paths.iter_mut().enumerate() {
                *p = a
                    .get(i)
                    .and_then(|j| j.as_str())
                    .unwrap_or_default()
                    .to_string();
            }
        }
        // the restored preset already holds the saved values
        for t in &self.touched {
            t.store(false, Relaxed);
        }
        self.store.gen.fetch_add(1, Relaxed);
    }
}

pub struct FilmSynth {
    params: Arc<FsParams>,
    shared: Arc<Shared>,
    synth: Option<Synth>,
    last_macro: [f32; 8],
    last_art: i32,
    last_bpm: f32,
    /// Last host value seen per engine parameter (normalised).
    last_host: Vec<f32>,
    latency: u32,
    peak_decay: f32,
    peaks: [f32; 2],
}

impl Default for FilmSynth {
    fn default() -> Self {
        let params = Arc::new(FsParams::default());
        let n = params.engine.len();
        FilmSynth {
            params,
            shared: Arc::new(Shared::new()),
            synth: None,
            last_macro: [f32::NAN; 8],
            last_art: -1,
            last_bpm: 0.0,
            last_host: vec![0.0; n],
            latency: 0,
            peak_decay: 0.999,
            peaks: [0.0; 2],
        }
    }
}

/// The preset stored in the plugin state, or the default factory preset.
pub fn stored_or_default(json: &str) -> Preset {
    if !json.trim().is_empty() {
        if let Ok(p) = io::from_json(json) {
            return p;
        }
    }
    factory::get(DEFAULT_PRESET).unwrap_or_default()
}

/// Read a WAV file as a mono grain source.
pub fn load_grain_wav(path: &str) -> Result<(Vec<f32>, f32), String> {
    let w = wav::read_file(path)?;
    let mono = w.mono();
    if mono.is_empty() {
        return Err(format!("{path}: no audio"));
    }
    Ok((mono, w.sample_rate as f32))
}

impl FilmSynth {
    /// Re-send macros, articulation and tempo, and take the host's engine-parameter values as
    /// the baseline (the preset just loaded already reflects them).
    fn resync(&mut self) {
        self.last_macro = [f32::NAN; 8];
        self.last_art = -1;
        self.last_bpm = 0.0;
        for (l, hp) in self.last_host.iter_mut().zip(&self.params.engine) {
            *l = hp.param.value();
        }
    }
}

impl Plugin for FilmSynth {
    const NAME: &'static str = "FilmSynth";
    const VENDOR: &'static str = "FilmSynth";
    const URL: &'static str = "https://github.com/musicdev02/Film-scoring-synth-";
    const EMAIL: &'static str = "noreply@filmsynth.invalid";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];
    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    /// The buffer is split at every parameter change, so automation lands on the exact sample.
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        ui::create(self.params.clone(), self.shared.clone())
    }

    fn initialize(
        &mut self,
        _layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        context: &mut impl InitContext<Self>,
    ) -> bool {
        let sr = buffer_config.sample_rate;
        let mut synth = Synth::new(SynthConfig {
            sample_rate: sr,
            max_voices: 128,
            ..Default::default()
        });
        let preset = self.params.current_preset();
        synth.load_preset(&preset);
        *write(&self.params.store.preset) = preset;
        for (i, path) in read(&self.params.store.grain_paths).iter().enumerate() {
            if !path.is_empty() {
                if let Ok((s, ssr)) = load_grain_wav(path) {
                    synth.load_grain_source(i, s, ssr);
                }
            }
        }
        // anything queued before (re)activation is superseded by the stored state
        while self.shared.presets_in.pop().is_some() {}
        while self.shared.grains_in.pop().is_some() {}
        self.shared.collect_garbage();
        self.params.store.gen.fetch_add(1, Relaxed);
        self.shared.sample_rate.store(sr as u32, Relaxed);
        self.latency = synth.latency_samples() as u32;
        context.set_latency_samples(self.latency);
        self.peak_decay = (-1.0 / (0.3 * sr)).exp();
        self.synth = Some(synth);
        self.resync();
        true
    }

    fn reset(&mut self) {
        if let Some(s) = self.synth.as_mut() {
            s.schedule(0, Event::AllSoundOff);
        }
        for n in self.shared.notes.iter() {
            n.store(0, Relaxed);
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let Some(synth) = self.synth.as_mut() else {
            return ProcessStatus::Normal;
        };
        let shared = &*self.shared;

        // presets / grain sources from the GUI: swap in, hand the old data back
        let mut loaded = false;
        while let Some(mut pp) = shared.presets_in.pop() {
            synth.install_preset(&mut pp);
            // (if the GUI is gone and the return queue is full, this frees here: rare)
            let _ = shared.garbage.push(Garbage::Preset(pp));
            loaded = true;
        }
        while let Some((layer, samples, sr)) = shared.grains_in.pop() {
            let old = synth.load_grain_source(layer as usize, samples, sr);
            let _ = shared.garbage.push(Garbage::Samples(old));
        }
        if loaded {
            self.last_macro = [f32::NAN; 8];
            self.last_art = -1;
            self.last_bpm = 0.0;
            for (l, hp) in self.last_host.iter_mut().zip(&self.params.engine) {
                *l = hp.param.value();
            }
        }
        let lat = synth.latency_samples() as u32;
        if lat != self.latency {
            self.latency = lat;
            context.set_latency_samples(lat);
        }

        while let Some(m) = shared.gui_q.pop() {
            let ev = match m {
                GuiMsg::Note { note, vel } => {
                    let note = note.min(127);
                    shared.notes[note as usize].store(vel, Relaxed);
                    if vel > 0 {
                        Event::NoteOn { ch: 0, note, vel }
                    } else {
                        Event::NoteOff { ch: 0, note }
                    }
                }
                GuiMsg::Param {
                    layer,
                    param,
                    value,
                } => Event::SetParam {
                    layer,
                    param,
                    value,
                },
                GuiMsg::Cc { cc, val } => Event::Cc { ch: 0, cc, val },
                GuiMsg::PitchBend(val) => Event::PitchBend { ch: 0, val },
                GuiMsg::Slot { layer, slot, value } => Event::SetSlot { layer, slot, value },
                GuiMsg::MacroMap { idx, map } => Event::SetMacroMap { idx, map },
                GuiMsg::ArpStep { idx, step } => Event::SetArpStep { idx, step },
                GuiMsg::AllNotesOff => {
                    for n in shared.notes.iter() {
                        n.store(0, Relaxed);
                    }
                    Event::AllNotesOff
                }
            };
            synth.schedule(0, ev);
        }

        // host parameters -> engine, only on change (each write re-targets the engine). With
        // sample-accurate automation this runs at every automation point.
        for (i, p) in self.params.macros().iter().enumerate() {
            let v = p.value();
            if v != self.last_macro[i] {
                synth.set_macro(i, v);
                self.last_macro[i] = v;
            }
        }
        let art = self.params.articulation.value();
        if art != self.last_art {
            synth.set_articulation(art.clamp(0, 5) as usize);
            self.last_art = art;
        }
        for (i, hp) in self.params.engine.iter().enumerate() {
            let v = hp.param.value();
            if v != self.last_host[i] {
                self.last_host[i] = v;
                self.params.touched[i].store(true, Relaxed);
                synth.schedule(
                    0,
                    Event::SetParam {
                        layer: hp.layer,
                        param: hp.index,
                        value: hp.def().denorm(v),
                    },
                );
            }
        }
        if let Some(bpm) = context.transport().tempo {
            let bpm = bpm as f32;
            if (bpm - self.last_bpm).abs() > 1e-3 {
                synth.set_bpm(bpm);
                self.last_bpm = bpm;
            }
        }

        // MIDI, sample accurate (timings are relative to this (sub-)block)
        let t0 = synth.time();
        while let Some(ev) = context.next_event() {
            let at = t0 + ev.timing() as u64;
            let e = match ev {
                NoteEvent::NoteOn {
                    channel,
                    note,
                    velocity,
                    ..
                } => {
                    let vel = (velocity * 127.0).round().clamp(1.0, 127.0) as u8;
                    shared.notes[(note & 127) as usize].store(vel, Relaxed);
                    Some(Event::NoteOn {
                        ch: channel,
                        note,
                        vel,
                    })
                }
                NoteEvent::NoteOff { channel, note, .. } => {
                    shared.notes[(note & 127) as usize].store(0, Relaxed);
                    Some(Event::NoteOff { ch: channel, note })
                }
                NoteEvent::Choke { channel, note, .. } => {
                    shared.notes[(note & 127) as usize].store(0, Relaxed);
                    Some(Event::NoteOff { ch: channel, note })
                }
                NoteEvent::MidiCC {
                    channel, cc, value, ..
                } => Some(Event::Cc {
                    ch: channel,
                    cc,
                    val: (value * 127.0).round().clamp(0.0, 127.0) as u8,
                }),
                NoteEvent::MidiPitchBend { channel, value, .. } => Some(Event::PitchBend {
                    ch: channel,
                    val: value * 2.0 - 1.0,
                }),
                NoteEvent::MidiChannelPressure {
                    channel, pressure, ..
                } => Some(Event::ChannelPressure {
                    ch: channel,
                    val: pressure,
                }),
                NoteEvent::PolyPressure {
                    channel,
                    note,
                    pressure,
                    ..
                } => Some(Event::PolyPressure {
                    ch: channel,
                    note,
                    val: pressure,
                }),
                _ => None,
            };
            if let Some(e) = e {
                synth.schedule_at(at, e);
            }
        }

        // render
        let n = buffer.samples();
        let chans = buffer.as_slice();
        if chans.len() < 2 || n == 0 {
            return ProcessStatus::Normal;
        }
        let (l, r) = chans.split_at_mut(1);
        let (l, r) = (&mut l[0][..n], &mut r[0][..n]);
        synth.process(l, r);

        // output gain, meters, scope
        let mut pos = shared.scope_pos.load(Relaxed);
        let mut pk = self.peaks;
        for i in 0..n {
            let g = self.params.output.smoothed.next();
            l[i] *= g;
            r[i] *= g;
            pk[0] = (pk[0] * self.peak_decay).max(l[i].abs());
            pk[1] = (pk[1] * self.peak_decay).max(r[i].abs());
            shared.scope[pos].store((0.5 * (l[i] + r[i])).to_bits(), Relaxed);
            pos = (pos + 1) & (SCOPE_LEN - 1);
        }
        self.peaks = pk;
        shared.scope_pos.store(pos, Relaxed);
        shared.peak[0].store(pk[0].to_bits(), Relaxed);
        shared.peak[1].store(pk[1].to_bits(), Relaxed);
        shared.voices.store(synth.active_voices(), Relaxed);
        shared.art.store(synth.articulation(), Relaxed);
        ProcessStatus::Normal
    }
}

impl ClapPlugin for FilmSynth {
    const CLAP_ID: &'static str = "com.filmsynth.filmsynth";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Cinematic sound-design synthesizer for film scoring");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::Instrument,
        ClapFeature::Synthesizer,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for FilmSynth {
    const VST3_CLASS_ID: [u8; 16] = *b"FilmSynthCinema1";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nih_export_clap!(FilmSynth);
nih_export_vst3!(FilmSynth);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_preset_round_trips_and_falls_back() {
        assert_eq!(stored_or_default("").name, DEFAULT_PRESET);
        assert_eq!(stored_or_default("not json").name, DEFAULT_PRESET);
        for p in factory::all() {
            let back = stored_or_default(&io::to_json(&p));
            assert_eq!(back.name, p.name);
            assert_eq!(back.global, p.global);
            assert_eq!(back.layers.len(), p.layers.len());
        }
    }

    #[test]
    fn value_text_is_readable() {
        use filmsynth_engine::params::{G, GLOBAL_PARAMS, L, LAYER_PARAMS};
        let f = |d, v| widgets::fmt_value(d, v);
        assert_eq!(f(&LAYER_PARAMS[L::F1Cut as usize], 1400.0), "1.4 kHz");
        assert_eq!(f(&LAYER_PARAMS[L::AmpA as usize], 0.25), "250 ms");
        assert_eq!(f(&LAYER_PARAMS[L::Pan as usize], -0.5), "L50");
        assert_eq!(f(&LAYER_PARAMS[L::F1Type as usize], 6.0), "Ladder LP24");
        assert_eq!(f(&GLOBAL_PARAMS[G::WidthBass as usize], 0.0), "Off");
        assert_eq!(f(&GLOBAL_PARAMS[G::RevReturn as usize], 0.7), "70%");
    }

    /// Host parameters: unique ids (old macro / articulation / output ids kept), every layer's
    /// core parameters and the effects are exposed, and the lookup tables agree.
    #[test]
    fn host_parameters_are_exposed_and_unique() {
        let p = FsParams::default();
        let map = p.param_map();
        let mut ids: Vec<&str> = map.iter().map(|(id, _, _)| id.as_str()).collect();
        for id in [
            "tension",
            "evolve",
            "articulation",
            "output",
            "rev.return",
            "l8.f1.cutoff",
        ] {
            assert!(ids.contains(&id), "{id}");
        }
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n, "duplicate parameter ids");
        for g in [
            G::BitMix,
            G::Eq3Gain,
            G::TrAttack,
            G::FlMix,
            G::PhMix,
            G::PanDepth,
        ] {
            assert!(p.host_global(g as usize).is_some());
        }
        assert!(p.host_global(G::Bpm as usize).is_none());
        let hp = p.host_layer(3, L::F2Cut as usize).unwrap();
        assert_eq!((hp.layer, hp.index), (3, L::F2Cut as u16));
        // default host values equal the engine defaults
        for hp in &p.engine {
            let d = hp.def();
            assert!(
                (hp.engine_value() - d.def).abs() <= (d.max - d.min) * 1e-4,
                "{}",
                hp.id
            );
        }
    }

    /// The saved state keeps the old field format (`preset-json` is a JSON string) and
    /// restoring it brings the preset, window size and grain paths back.
    #[test]
    fn state_fields_round_trip() {
        let a = FsParams::default();
        let mut p = factory::all().pop().unwrap();
        p.layers[0].p[L::F1Cut as usize] = 1234.0;
        *write(&a.store.preset) = p.clone();
        write(&a.store.grain_paths)[2] = "/tmp/a \"b\".wav".into();
        a.editor.set_size((1400, 900));
        let f = a.serialize_fields();
        assert!(f["preset-json"].starts_with('"'));
        let b = FsParams::default();
        b.deserialize_fields(&f);
        let q = read(&b.store.preset).clone();
        assert_eq!(q.name, p.name);
        assert_eq!(q.layers[0].p[L::F1Cut as usize], 1234.0);
        assert_eq!(read(&b.store.grain_paths)[2], "/tmp/a \"b\".wav");
        assert_eq!(b.editor.size(), (1400, 900));
        // old projects: the derived implementation wrote the same keys
        let mut old = BTreeMap::new();
        old.insert(
            "editor-state".to_string(),
            "{\"size\":[1200,800]}".to_string(),
        );
        old.insert(
            "preset-json".to_string(),
            Json::Str(io::to_json(&p)).to_string_pretty(),
        );
        let c = FsParams::default();
        c.deserialize_fields(&old);
        assert_eq!(read(&c.store.preset).name, p.name);
    }
}
