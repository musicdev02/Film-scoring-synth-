//! FilmSynth as a VST3 / CLAP plugin and standalone application (nih-plug).
//!
//! Host-automatable parameters are the eight performance macros, the articulation and the output
//! level. Everything else (layers, effects) is edited in the GUI directly on the current preset,
//! which is saved with the plugin state as preset JSON, so a project reopens exactly as it was.

// nih-plug's VST3 export expands a vst3-sys macro whose trailing `;` rustc flags at our call site
#![allow(semicolon_in_expressions_from_macros)]

use crossbeam::queue::ArrayQueue;
use filmsynth_engine::params::ModSlot;
use filmsynth_engine::preset::{factory, io, MacroMap, Preset, ARTICULATION_NAMES, MACRO_NAMES};
use filmsynth_engine::seq::ArpStep;
use filmsynth_engine::{Event, Synth, SynthConfig};
use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use std::sync::atomic::{
    AtomicBool, AtomicI32, AtomicU32, AtomicU8, AtomicUsize, Ordering::Relaxed,
};
use std::sync::{Arc, Mutex};
use std::time::Instant;

mod presets;
mod ui;
mod widgets;

/// Preset loaded by a fresh instance.
pub const DEFAULT_PRESET: &str = "Vast Strings";
/// Length of the scope / spectrum ring buffer (power of two).
pub const SCOPE_LEN: usize = 4096;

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
    AllNotesOff,
    Slot {
        layer: u8,
        slot: u8,
        value: ModSlot,
    },
    MacroMap {
        index: u8,
        map: MacroMap,
    },
    RemoveMacroMap(u8),
    ArpStep {
        index: u8,
        step: ArpStep,
    },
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
    /// A preset waiting to be loaded by the audio thread.
    pub pending: Mutex<Option<Box<Preset>>>,
    pub gui_q: ArrayQueue<GuiMsg>,
    /// Incremented whenever the persisted preset changes from outside the GUI (state restore).
    pub preset_gen: AtomicU32,
    /// DSP load: render time / buffer duration (f32 bits), smoothed.
    pub cpu: AtomicU32,
    /// Step the sequencer played last (-1 when it is not running).
    pub arp_step: AtomicI32,
    /// MPE mode (per-channel pitch bend / pressure / slide), mirrored from the persisted flag.
    pub mpe: AtomicBool,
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
            pending: Mutex::new(None),
            gui_q: ArrayQueue::new(4096),
            preset_gen: AtomicU32::new(0),
            cpu: AtomicU32::new(0),
            arp_step: AtomicI32::new(-1),
            mpe: AtomicBool::new(false),
        }
    }
    pub fn peak(&self, ch: usize) -> f32 {
        f32::from_bits(self.peak[ch].load(Relaxed))
    }
    pub fn send(&self, m: GuiMsg) {
        let _ = self.gui_q.push(m);
    }
}

#[derive(Params)]
pub struct FsParams {
    #[persist = "editor-state"]
    pub editor_state: Arc<EguiState>,
    /// The full current preset as JSON (including GUI edits).
    #[persist = "preset-json"]
    pub preset_json: Arc<Mutex<String>>,
    /// MPE input mode.
    #[persist = "mpe"]
    pub mpe: Arc<Mutex<bool>>,

    #[id = "tension"]
    pub m1: FloatParam,
    #[id = "intensity"]
    pub m2: FloatParam,
    #[id = "darkness"]
    pub m3: FloatParam,
    #[id = "space"]
    pub m4: FloatParam,
    #[id = "motion"]
    pub m5: FloatParam,
    #[id = "weight"]
    pub m6: FloatParam,
    #[id = "grit"]
    pub m7: FloatParam,
    #[id = "evolve"]
    pub m8: FloatParam,

    #[id = "articulation"]
    pub articulation: IntParam,
    #[id = "output"]
    pub output: FloatParam,
}

impl FsParams {
    pub fn macros(&self) -> [&FloatParam; 8] {
        [
            &self.m1, &self.m2, &self.m3, &self.m4, &self.m5, &self.m6, &self.m7, &self.m8,
        ]
    }
}

fn macro_param(i: usize) -> FloatParam {
    let n = MACRO_NAMES[i];
    let name = format!("{}{}", n[..1].to_uppercase(), &n[1..]);
    FloatParam::new(name, 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_unit("%")
        .with_value_to_string(formatters::v2s_f32_percentage(0))
        .with_string_to_value(formatters::s2v_f32_percentage())
}

impl Default for FsParams {
    fn default() -> Self {
        FsParams {
            editor_state: EguiState::from_size(ui::WIDTH, ui::HEIGHT),
            preset_json: Arc::new(Mutex::new(String::new())),
            mpe: Arc::new(Mutex::new(false)),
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
        }
    }
}

pub struct FilmSynth {
    params: Arc<FsParams>,
    shared: Arc<Shared>,
    synth: Option<Synth>,
    last_macro: [f32; 8],
    last_art: i32,
    last_bpm: f32,
    last_mpe: Option<bool>,
    peak_decay: f32,
    peaks: [f32; 2],
    cpu: f32,
}

impl Default for FilmSynth {
    fn default() -> Self {
        FilmSynth {
            params: Arc::new(FsParams::default()),
            shared: Arc::new(Shared::new()),
            synth: None,
            last_macro: [f32::NAN; 8],
            last_art: -1,
            last_bpm: 0.0,
            last_mpe: None,
            peak_decay: 0.999,
            peaks: [0.0; 2],
            cpu: 0.0,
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

impl FilmSynth {
    fn force_resend(&mut self) {
        self.last_macro = [f32::NAN; 8];
        self.last_art = -1;
        self.last_bpm = 0.0;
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
    const SAMPLE_ACCURATE_AUTOMATION: bool = false;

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
        let preset = {
            let mut json = self.params.preset_json.lock().unwrap();
            let p = stored_or_default(&json);
            if json.trim().is_empty() {
                *json = io::to_json(&p);
            }
            p
        };
        synth.load_preset(&preset);
        // a preset queued by the GUI before activation is superseded by the stored state
        self.shared.pending.lock().unwrap().take();
        self.shared.preset_gen.fetch_add(1, Relaxed);
        self.shared.sample_rate.store(sr as u32, Relaxed);
        context.set_latency_samples(synth.latency_samples() as u32);
        self.peak_decay = (-1.0 / (0.3 * sr)).exp();
        let mpe = *self.params.mpe.lock().unwrap();
        self.shared.mpe.store(mpe, Relaxed);
        self.last_mpe = None;
        self.synth = Some(synth);
        self.force_resend();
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
        let started = Instant::now();
        let Some(synth) = self.synth.as_mut() else {
            return ProcessStatus::Normal;
        };
        let shared = &*self.shared;
        let mpe = shared.mpe.load(Relaxed);
        if self.last_mpe != Some(mpe) {
            synth.set_mpe(mpe);
            self.last_mpe = Some(mpe);
        }

        // preset switch requested by the GUI (never blocks the audio thread)
        let mut loaded = false;
        if let Ok(mut pending) = shared.pending.try_lock() {
            if let Some(p) = pending.take() {
                synth.load_preset(&p);
                loaded = true;
            }
        }
        if loaded {
            self.last_macro = [f32::NAN; 8];
            self.last_art = -1;
            self.last_bpm = 0.0;
        }

        while let Some(m) = shared.gui_q.pop() {
            match m {
                GuiMsg::Note { note, vel } => {
                    let note = note.min(127);
                    shared.notes[note as usize].store(vel, Relaxed);
                    let ev = if vel > 0 {
                        Event::NoteOn { ch: 0, note, vel }
                    } else {
                        Event::NoteOff { ch: 0, note }
                    };
                    synth.schedule(0, ev);
                }
                GuiMsg::Param {
                    layer,
                    param,
                    value,
                } => {
                    synth.schedule(
                        0,
                        Event::SetParam {
                            layer,
                            param,
                            value,
                        },
                    );
                }
                GuiMsg::Cc { cc, val } => {
                    synth.schedule(0, Event::Cc { ch: 0, cc, val });
                }
                GuiMsg::AllNotesOff => {
                    synth.schedule(0, Event::AllNotesOff);
                    for n in shared.notes.iter() {
                        n.store(0, Relaxed);
                    }
                }
                GuiMsg::Slot { layer, slot, value } => {
                    synth.schedule(0, Event::SetModSlot { layer, slot, value });
                }
                GuiMsg::MacroMap { index, map } => {
                    synth.schedule(0, Event::SetMacroMap { index, map });
                }
                GuiMsg::RemoveMacroMap(index) => {
                    synth.schedule(0, Event::RemoveMacroMap { index });
                }
                GuiMsg::ArpStep { index, step } => {
                    synth.schedule(0, Event::SetArpStep { index, step });
                }
            }
        }

        // host parameters -> engine (only on change: each write re-targets the engine)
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
        if let Some(bpm) = context.transport().tempo {
            let bpm = bpm as f32;
            if (bpm - self.last_bpm).abs() > 1e-3 {
                synth.set_bpm(bpm);
                self.last_bpm = bpm;
            }
        }

        // MIDI, sample accurate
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
        shared
            .arp_step
            .store(synth.arp_step().map_or(-1, |s| s as i32), Relaxed);
        let budget = n as f32 / synth.sample_rate();
        let load = started.elapsed().as_secs_f32() / budget.max(1e-6);
        self.cpu += (load - self.cpu) * if load > self.cpu { 0.3 } else { 0.05 };
        shared.cpu.store(self.cpu.to_bits(), Relaxed);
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
}
