//! The `Synth`: event queue, voice allocation, layers, articulations, arpeggiator and FX chain.

use crate::fx::FxChain;
use crate::params::*;
use crate::preset::{MacroMap, Preset, MAX_LAYERS, NUM_ARTICULATIONS};
use crate::seq::{Actions, Arp, ArpAction, ArpParams, ArpStep};
use crate::tuning::Tuning;
use crate::util::{sanitize, BLOCK};
use crate::voice::{Bus, LayerRt, NoteReq, Voice, VoiceCtx};

#[derive(Clone, Debug)]
pub struct SynthConfig {
    pub sample_rate: f32,
    pub max_voices: usize,
    pub seed: u64,
}

impl Default for SynthConfig {
    fn default() -> Self {
        SynthConfig {
            sample_rate: 48000.0,
            max_voices: 128,
            seed: 0xF11A_5EED,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    NoteOn {
        ch: u8,
        note: u8,
        vel: u8,
    },
    NoteOff {
        ch: u8,
        note: u8,
    },
    Cc {
        ch: u8,
        cc: u8,
        val: u8,
    },
    PitchBend {
        ch: u8,
        val: f32,
    },
    ChannelPressure {
        ch: u8,
        val: f32,
    },
    PolyPressure {
        ch: u8,
        note: u8,
        val: f32,
    },
    AllNotesOff,
    AllSoundOff,
    /// layer: -1 = global parameter, 0..7 = layer parameter
    SetParam {
        layer: i8,
        param: u16,
        value: f32,
    },
    SetArticulation(u8),
    SetBpm(f32),
    /// Replace one mod-matrix slot of a layer (no voice is interrupted).
    SetModSlot {
        layer: u8,
        slot: u8,
        value: ModSlot,
    },
    /// Replace macro assignment `index`; `index` equal to the current count appends one.
    SetMacroMap {
        index: u8,
        map: MacroMap,
    },
    RemoveMacroMap {
        index: u8,
    },
    SetArpStep {
        index: u8,
        step: ArpStep,
    },
}

/// Most macro assignments a preset can hold (storage is reserved up front, so edits on the audio
/// thread never allocate).
pub const MAX_MACRO_MAPS: usize = 64;

#[derive(Clone, Copy)]
struct Timed {
    time: u64,
    seq: u64,
    ev: Event,
}

/// Fixed-capacity time-sorted event queue (no allocation after construction).
struct EventQueue {
    buf: Vec<Timed>,
    head: usize,
    cap: usize,
}

impl EventQueue {
    fn new(cap: usize) -> Self {
        EventQueue {
            buf: Vec::with_capacity(cap),
            head: 0,
            cap,
        }
    }
    fn len(&self) -> usize {
        self.buf.len() - self.head
    }
    fn push(&mut self, t: Timed) -> bool {
        if self.buf.len() == self.cap {
            if self.head == 0 {
                return false;
            }
            self.buf.drain(..self.head);
            self.head = 0;
        }
        // insert sorted (stable for equal times)
        let mut i = self.buf.len();
        self.buf.push(t);
        while i > self.head && (self.buf[i - 1].time, self.buf[i - 1].seq) > (t.time, t.seq) {
            self.buf[i] = self.buf[i - 1];
            i -= 1;
        }
        self.buf[i] = t;
        true
    }
    fn peek_time(&self) -> Option<u64> {
        self.buf.get(self.head).map(|t| t.time)
    }
    fn pop_due(&mut self, now: u64) -> Option<Event> {
        let t = self.buf.get(self.head)?;
        if t.time <= now {
            let ev = t.ev;
            self.head += 1;
            if self.head == self.buf.len() {
                self.buf.clear();
                self.head = 0;
            }
            Some(ev)
        } else {
            None
        }
    }
}

pub struct Synth {
    cfg: SynthConfig,
    sr: f32,
    preset: Preset,
    layers: Vec<LayerRt>,
    nlayers: usize,
    gbase: [f32; NG],
    gtgt: [f32; NG],
    gcur: [f32; NG],
    geff: [f32; NG],
    lmaps: Vec<(i8, u16, u8, f32)>,
    gmaps: Vec<(u16, u8, f32)>,
    mod_dsts: Vec<Vec<u16>>,
    voices: Vec<Voice>,
    buses: Vec<Bus>,
    fx: FxChain,
    tuning: Tuning,
    tuning_a4: f32,
    arp: Arp,
    arp_steps: [ArpStep; 16],
    actions: Actions,
    queue: EventQueue,
    time: u64,
    seq: u64,
    voice_counter: u64,
    art: usize,
    modwheel: f32,
    expression: f32,
    aftertouch: f32,
    mw_s: f32,
    ex_s: f32,
    at_s: f32,
    bend: [f32; 16],
    pressure: [f32; 16],
    slide: [f32; 16],
    pedal: bool,
    mpe: bool,
    out_l: [f32; BLOCK],
    out_r: [f32; BLOCK],
}

impl Synth {
    pub fn new(cfg: SynthConfig) -> Synth {
        // Pre-generate shared tables so the first note-on never allocates or stalls.
        crate::osc::wavetable::bank();
        crate::osc::wavetable::classic();
        crate::osc::granular::builtin_source(0);
        let sr = cfg.sample_rate;
        let voices = (0..cfg.max_voices.clamp(1, 256))
            .map(|i| Voice::new(cfg.seed.wrapping_add(i as u64 * 1000)))
            .collect();
        let mut s = Synth {
            sr,
            preset: Preset::default(),
            layers: (0..MAX_LAYERS).map(|_| LayerRt::new()).collect(),
            nlayers: 1,
            gbase: global_defaults(),
            gtgt: global_defaults(),
            gcur: global_defaults(),
            geff: global_defaults(),
            lmaps: Vec::with_capacity(64),
            gmaps: Vec::with_capacity(64),
            mod_dsts: (0..MAX_LAYERS)
                .map(|_| Vec::with_capacity(NSLOTS + 64))
                .collect(),
            voices,
            buses: vec![[[0.0; BLOCK]; 2]; MAX_LAYERS],
            fx: FxChain::new(sr),
            tuning: Tuning::equal(440.0),
            tuning_a4: 440.0,
            arp: Arp::new(cfg.seed ^ 0xA9),
            arp_steps: [ArpStep::default(); 16],
            actions: Actions::default(),
            queue: EventQueue::new(4096),
            time: 0,
            seq: 0,
            voice_counter: 0,
            art: 0,
            modwheel: 0.0,
            expression: 1.0,
            aftertouch: 0.0,
            mw_s: 0.0,
            ex_s: 1.0,
            at_s: 0.0,
            bend: [0.0; 16],
            pressure: [0.0; 16],
            slide: [0.0; 16],
            pedal: false,
            mpe: false,
            out_l: [0.0; BLOCK],
            out_r: [0.0; BLOCK],
            cfg,
        };
        let p = Preset::default();
        s.load_preset(&p);
        s
    }

    pub fn sample_rate(&self) -> f32 {
        self.sr
    }
    pub fn time(&self) -> u64 {
        self.time
    }
    pub fn preset(&self) -> &Preset {
        &self.preset
    }
    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }
    pub fn max_voices(&self) -> usize {
        self.voices.len()
    }
    pub fn articulation(&self) -> usize {
        self.art
    }
    pub fn latency_samples(&self) -> usize {
        self.fx.limiter_latency()
    }
    pub fn set_mpe(&mut self, on: bool) {
        self.mpe = on;
    }

    // ------------------------------------------------------------------ presets / params

    /// Load a preset (allocates; call from a control thread or between blocks).
    pub fn load_preset(&mut self, p: &Preset) {
        self.preset = p.clone();
        self.gbase = p.global;
        self.nlayers = p.layers.len().clamp(1, MAX_LAYERS);
        for (i, lr) in self.layers.iter_mut().enumerate() {
            if i < p.layers.len() {
                lr.active = true;
                lr.base = p.layers[i].p;
                lr.slots = p.layers[i].slots;
                lr.last_level = 0.0;
            } else {
                lr.active = false;
                lr.base = layer_defaults();
                lr.slots = [ModSlot::default(); NSLOTS];
            }
            lr.nheld = 0;
        }
        if p.layers.is_empty() {
            self.layers[0].active = true;
        }
        self.preset.macro_maps.reserve(MAX_MACRO_MAPS);
        self.refresh_routing();
        self.arp_steps = p.arp_steps;
        self.art = 0;
        self.rebuild_targets();
        self.layers.iter_mut().for_each(|lr| {
            lr.sm = lr.tgt;
            lr.cur = lr.tgt;
        });
        self.gcur = self.gtgt;
        self.geff = self.gtgt;
        for lr in self.layers.iter_mut() {
            if lr.active {
                lr.last_level = lr.tgt[L::Level as usize];
            }
        }
        // tuning
        self.rebuild_tuning();
        // hard reset of voices
        for v in self.voices.iter_mut() {
            v.active = false;
            v.pending = None;
        }
        self.arp.reset();
    }

    /// Derive the macro lookup tables, the mod-matrix destination lists and the per-layer drive
    /// flag from the preset's assignments and the layers' slots. Allocation free as long as the
    /// assignments fit `MAX_MACRO_MAPS`.
    fn refresh_routing(&mut self) {
        self.lmaps.clear();
        self.gmaps.clear();
        for m in &self.preset.macro_maps {
            if m.layer == -1 {
                self.gmaps.push((m.param, m.macro_idx, m.amount));
            } else {
                self.lmaps.push((m.layer, m.param, m.macro_idx, m.amount));
            }
        }
        let drive = L::F1Drive as u16;
        for (i, lr) in self.layers.iter_mut().enumerate() {
            let d = &mut self.mod_dsts[i];
            d.clear();
            for s in lr.slots.iter() {
                if s.src != Src::None && !d.contains(&s.dst) {
                    d.push(s.dst);
                }
            }
            // macros are excluded on purpose: they move slowly and a note started with the macro
            // already up sees a non-zero drive at note start anyway
            lr.drive_live = d.contains(&drive);
        }
    }

    /// The step the arpeggiator / pulse sequencer played last, while it runs.
    pub fn arp_step(&self) -> Option<usize> {
        self.arp.last_step(self.geff[G::ArpSteps as usize] as usize)
    }

    fn rebuild_tuning(&mut self) {
        let a4 = self.gtgt[G::A4 as usize];
        self.tuning_a4 = a4;
        self.tuning = match &self.preset.scl {
            Some(scl) => Tuning::from_scl(scl, self.preset.kbm.as_deref(), a4)
                .unwrap_or_else(|_| Tuning::equal(a4)),
            None => Tuning::equal(a4),
        };
    }

    /// Replace the tuning with a Scala scale (and optional keyboard map).
    pub fn set_scala(&mut self, scl: &str, kbm: Option<&str>) -> Result<(), String> {
        let a4 = self.gtgt[G::A4 as usize];
        self.tuning = Tuning::from_scl(scl, kbm, a4)?;
        self.preset.scl = Some(scl.to_string());
        self.preset.kbm = kbm.map(|s| s.to_string());
        Ok(())
    }

    pub fn set_equal_temperament(&mut self) {
        self.preset.scl = None;
        self.preset.kbm = None;
        self.rebuild_tuning();
    }

    /// Provide a user grain source for a layer (selected with `gr.source = user`).
    pub fn load_grain_source(&mut self, layer: usize, samples: Vec<f32>, sample_rate: f32) {
        if let Some(lr) = self.layers.get_mut(layer) {
            lr.user_src = samples;
            lr.user_sr = sample_rate;
        }
    }

    fn rebuild_targets(&mut self) {
        // Borrow, don't clone: this runs on the audio thread for every parameter change.
        let art = self.preset.articulations.get(self.art);
        for (li, lr) in self.layers.iter_mut().enumerate() {
            lr.tgt = lr.base;
            if let Some(a) = art {
                for ov in &a.overrides {
                    if ov.layer == -2 || ov.layer == li as i8 {
                        lr.tgt[ov.param as usize] = ov.value;
                    }
                }
            }
        }
        self.gtgt = self.gbase;
        if let Some(a) = art {
            for ov in &a.overrides {
                if ov.layer == -1 {
                    self.gtgt[ov.param as usize] = ov.value;
                }
            }
        }
    }

    pub fn set_articulation(&mut self, i: usize) {
        self.queue_event(
            0,
            Event::SetArticulation(i.min(NUM_ARTICULATIONS - 1) as u8),
        );
    }

    pub fn set_global_param(&mut self, id: &str, v: f32) -> bool {
        match global_param_index(id) {
            Some(i) => {
                self.queue_event(
                    0,
                    Event::SetParam {
                        layer: -1,
                        param: i as u16,
                        value: v,
                    },
                );
                true
            }
            None => false,
        }
    }

    pub fn set_layer_param(&mut self, layer: usize, id: &str, v: f32) -> bool {
        match layer_param_index(id) {
            Some(i) if layer < MAX_LAYERS => {
                self.queue_event(
                    0,
                    Event::SetParam {
                        layer: layer as i8,
                        param: i as u16,
                        value: v,
                    },
                );
                true
            }
            _ => false,
        }
    }

    pub fn set_macro(&mut self, idx: usize, v: f32) {
        self.queue_event(
            0,
            Event::SetParam {
                layer: -1,
                param: (G::Macro1 as usize + idx.min(7)) as u16,
                value: v,
            },
        );
    }

    pub fn set_bpm(&mut self, bpm: f32) {
        self.queue_event(0, Event::SetBpm(bpm));
    }

    pub fn global_param(&self, p: G) -> f32 {
        self.geff[p as usize]
    }

    // ------------------------------------------------------------------ events

    fn queue_event(&mut self, delay: u64, ev: Event) -> bool {
        self.seq += 1;
        self.queue.push(Timed {
            time: self.time + delay,
            seq: self.seq,
            ev,
        })
    }

    /// Schedule an event at an absolute sample time (sample-accurate).
    pub fn schedule_at(&mut self, time: u64, ev: Event) -> bool {
        self.seq += 1;
        self.queue.push(Timed {
            time: time.max(self.time),
            seq: self.seq,
            ev,
        })
    }

    /// Schedule an event `delay` samples from the current position.
    pub fn schedule(&mut self, delay: u64, ev: Event) -> bool {
        self.queue_event(delay, ev)
    }

    pub fn pending_events(&self) -> usize {
        self.queue.len()
    }

    pub fn note_on(&mut self, note: u8, vel: u8) {
        self.queue_event(0, Event::NoteOn { ch: 0, note, vel });
    }
    pub fn note_off(&mut self, note: u8) {
        self.queue_event(0, Event::NoteOff { ch: 0, note });
    }
    pub fn note_on_ch(&mut self, ch: u8, note: u8, vel: u8) {
        self.queue_event(0, Event::NoteOn { ch, note, vel });
    }
    pub fn note_off_ch(&mut self, ch: u8, note: u8) {
        self.queue_event(0, Event::NoteOff { ch, note });
    }
    pub fn cc(&mut self, cc: u8, val: u8) {
        self.queue_event(0, Event::Cc { ch: 0, cc, val });
    }
    /// `val` in -1..1
    pub fn pitch_bend(&mut self, val: f32) {
        self.queue_event(0, Event::PitchBend { ch: 0, val });
    }
    /// Channel aftertouch, `val` in 0..1
    pub fn aftertouch(&mut self, val: f32) {
        self.queue_event(0, Event::ChannelPressure { ch: 0, val });
    }
    pub fn poly_aftertouch(&mut self, note: u8, val: f32) {
        self.queue_event(0, Event::PolyPressure { ch: 0, note, val });
    }
    pub fn all_notes_off(&mut self) {
        self.queue_event(0, Event::AllNotesOff);
    }

    fn ci(&self, ch: u8) -> usize {
        if self.mpe {
            (ch & 15) as usize
        } else {
            0
        }
    }

    fn handle(&mut self, ev: Event) {
        match ev {
            Event::NoteOn { ch, note, vel } => {
                if vel == 0 {
                    self.handle(Event::NoteOff { ch, note });
                    return;
                }
                if self.geff[G::KsOn as usize] > 0.5 {
                    let base = self.geff[G::KsBase as usize] as i32;
                    let k = note as i32 - base;
                    if (0..NUM_ARTICULATIONS as i32).contains(&k) {
                        self.art = k as usize;
                        self.rebuild_targets();
                        return;
                    }
                }
                if self.geff[G::ArpOn as usize] > 0.5 {
                    let latch = self.geff[G::ArpLatch as usize] > 0.5;
                    self.arp.note_on(note, vel, latch, self.time);
                } else {
                    self.trigger(note, vel, ch);
                }
            }
            Event::NoteOff { ch, note } => {
                if self.geff[G::KsOn as usize] > 0.5 {
                    let k = note as i32 - self.geff[G::KsBase as usize] as i32;
                    if (0..NUM_ARTICULATIONS as i32).contains(&k) {
                        return;
                    }
                }
                if self.geff[G::ArpOn as usize] > 0.5 {
                    let latch = self.geff[G::ArpLatch as usize] > 0.5;
                    self.arp.note_off(note, latch);
                } else {
                    self.release_note(note, ch);
                }
            }
            Event::Cc { ch, cc, val } => {
                let v = val as f32 / 127.0;
                match cc {
                    1 => self.modwheel = v,
                    11 => self.expression = v,
                    64 => {
                        let down = val >= 64;
                        if self.pedal && !down {
                            for vo in self.voices.iter_mut() {
                                if vo.active && vo.sustained {
                                    vo.release();
                                }
                            }
                        }
                        self.pedal = down;
                    }
                    74 => {
                        let i = self.ci(ch);
                        self.slide[i] = v;
                    }
                    21..=28 => {
                        self.gbase[G::Macro1 as usize + (cc - 21) as usize] = v;
                        self.gtgt[G::Macro1 as usize + (cc - 21) as usize] = v;
                    }
                    120 => self.handle(Event::AllSoundOff),
                    121 => {
                        self.modwheel = 0.0;
                        self.expression = 1.0;
                        self.bend = [0.0; 16];
                        self.pressure = [0.0; 16];
                        self.slide = [0.0; 16];
                        self.aftertouch = 0.0;
                    }
                    123 => self.handle(Event::AllNotesOff),
                    _ => {}
                }
            }
            Event::PitchBend { ch, val } => {
                let i = self.ci(ch);
                self.bend[i] = val.clamp(-1.0, 1.0);
            }
            Event::ChannelPressure { ch, val } => {
                let i = self.ci(ch);
                self.pressure[i] = val.clamp(0.0, 1.0);
                self.aftertouch = val.clamp(0.0, 1.0);
            }
            Event::PolyPressure { note, val, .. } => {
                for v in self
                    .voices
                    .iter_mut()
                    .filter(|v| v.active && v.note == note)
                {
                    v.poly_at = val.clamp(0.0, 1.0);
                }
            }
            Event::AllNotesOff => {
                self.actions.n = 0;
                self.arp.stop(&mut self.actions);
                self.actions.n = 0;
                self.pedal = false;
                for l in self.layers.iter_mut() {
                    l.nheld = 0;
                }
                for v in self.voices.iter_mut() {
                    v.pending = None;
                    if v.active && v.gate {
                        v.release();
                    }
                    v.sustained = false;
                }
            }
            Event::AllSoundOff => {
                self.actions.n = 0;
                self.arp.stop(&mut self.actions);
                self.actions.n = 0;
                self.pedal = false;
                for l in self.layers.iter_mut() {
                    l.nheld = 0;
                }
                for v in self.voices.iter_mut() {
                    v.pending = None;
                    if v.active {
                        v.kill();
                    }
                }
            }
            Event::SetParam {
                layer,
                param,
                value,
            } => {
                if layer < 0 {
                    let i = (param as usize).min(NG - 1);
                    let v = GLOBAL_PARAMS[i].clamp(value);
                    self.gbase[i] = v;
                    self.gtgt[i] = v;
                    // re-apply articulation overrides
                    self.rebuild_targets();
                    if i == G::A4 as usize {
                        self.rebuild_tuning();
                    }
                } else if (layer as usize) < MAX_LAYERS {
                    let i = (param as usize).min(NL - 1);
                    self.layers[layer as usize].base[i] = LAYER_PARAMS[i].clamp(value);
                    self.rebuild_targets();
                }
            }
            Event::SetArticulation(i) => {
                self.art = (i as usize).min(NUM_ARTICULATIONS - 1);
                self.rebuild_targets();
            }
            Event::SetBpm(b) => {
                self.gbase[G::Bpm as usize] = GLOBAL_PARAMS[G::Bpm as usize].clamp(b);
                self.gtgt[G::Bpm as usize] = self.gbase[G::Bpm as usize];
            }
            Event::SetModSlot { layer, slot, value } => {
                let (li, si) = (layer as usize, slot as usize);
                if li < MAX_LAYERS && si < NSLOTS && (value.dst as usize) < NL {
                    let mut v = value;
                    if !is_modulatable(v.dst as usize) {
                        v.src = Src::None;
                    }
                    self.layers[li].slots[si] = v;
                    if let Some(l) = self.preset.layers.get_mut(li) {
                        l.slots[si] = v;
                    }
                    self.refresh_routing();
                }
            }
            Event::SetMacroMap { index, map } => {
                let i = index as usize;
                let n = if map.layer == -1 { NG } else { NL };
                let maps = &mut self.preset.macro_maps;
                if (map.param as usize) < n && map.macro_idx < 8 {
                    if i < maps.len() {
                        maps[i] = map;
                    } else if i == maps.len() && i < MAX_MACRO_MAPS {
                        maps.push(map);
                    }
                    self.refresh_routing();
                }
            }
            Event::RemoveMacroMap { index } => {
                if (index as usize) < self.preset.macro_maps.len() {
                    self.preset.macro_maps.remove(index as usize);
                    self.refresh_routing();
                }
            }
            Event::SetArpStep { index, step } => {
                if let Some(s) = self.arp_steps.get_mut(index as usize) {
                    *s = step;
                }
            }
        }
    }

    // ------------------------------------------------------------------ voice management

    fn trigger(&mut self, note: u8, vel: u8, ch: u8) {
        if !self.tuning.is_mapped(note) {
            return;
        }
        let velf = vel as f32 / 127.0;
        for li in 0..MAX_LAYERS {
            if !self.layers[li].active {
                continue;
            }
            let t = self.layers[li].tgt;
            if (note as f32) < t[L::KeyLo as usize]
                || (note as f32) > t[L::KeyHi as usize]
                || vel as f32 > t[L::VelHi as usize]
                || (vel as f32) < t[L::VelLo as usize]
            {
                continue;
            }
            if (t[L::ArtMask as usize] as u32) & (1 << self.art) == 0 {
                continue;
            }
            let mode = t[L::VoiceMode as usize] as usize;
            let glide = t[L::Glide as usize] > 0.0;
            let last_pitch = self.layers[li].last_pitch;
            let req = NoteReq {
                layer: li as u8,
                note,
                vel: velf,
                channel: ch,
                glide_from: if glide { Some(last_pitch) } else { None },
            };
            self.layers[li].last_pitch = note as f32;
            if mode == 0 {
                self.alloc_voice(req);
                continue;
            }
            // mono / legato
            {
                let lr = &mut self.layers[li];
                if lr.nheld < 16 {
                    lr.held[lr.nheld] = (note, velf);
                    lr.nheld += 1;
                }
            }
            let idx = self
                .voices
                .iter()
                .enumerate()
                .filter(|(_, v)| v.active && v.layer as usize == li && v.kill_left == 0)
                .max_by_key(|(_, v)| v.id)
                .map(|(i, _)| i);
            match idx {
                Some(i) => {
                    let v = &mut self.voices[i];
                    let was_gate = v.gate;
                    v.legato_to(note, velf);
                    if mode == 1 || !was_gate {
                        v.retrigger_envelopes();
                    }
                }
                None => self.alloc_voice(req),
            }
        }
    }

    fn alloc_voice(&mut self, req: NoteReq) {
        let limit = (self.geff[G::Polyphony as usize] as usize).clamp(1, self.voices.len());
        let active = self
            .voices
            .iter()
            .filter(|v| v.active && v.kill_left == 0)
            .count();
        self.voice_counter += 1;
        let seed = self.cfg.seed ^ self.voice_counter.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let free = if active < limit {
            self.voices.iter().position(|v| !v.active)
        } else {
            None
        };
        match free {
            Some(i) => {
                let lr = &self.layers[req.layer as usize];
                self.voices[i].start(req, seed, self.voice_counter, lr);
            }
            None => {
                // steal
                let mode = self.geff[G::Steal as usize] as usize;
                let cand = self
                    .voices
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| v.active && v.kill_left == 0);
                let pick = match mode {
                    0 => cand.min_by_key(|(_, v)| v.id).map(|(i, _)| i),
                    1 => cand
                        .min_by(|a, b| {
                            a.1.level_est
                                .partial_cmp(&b.1.level_est)
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .map(|(i, _)| i),
                    _ => {
                        let c: Vec<(usize, &Voice)> = cand.collect();
                        let rel = c
                            .iter()
                            .filter(|(_, v)| !v.gate)
                            .min_by_key(|(_, v)| v.id)
                            .map(|(i, _)| *i);
                        rel.or_else(|| c.iter().min_by_key(|(_, v)| v.id).map(|(i, _)| *i))
                    }
                };
                if let Some(i) = pick {
                    let v = &mut self.voices[i];
                    v.pending = Some(req);
                    v.kill();
                } else if let Some(i) = self.voices.iter().position(|v| !v.active) {
                    let lr = &self.layers[req.layer as usize];
                    self.voices[i].start(req, seed, self.voice_counter, lr);
                }
            }
        }
    }

    fn release_note(&mut self, note: u8, ch: u8) {
        let mpe = self.mpe;
        for li in 0..MAX_LAYERS {
            let lr = &mut self.layers[li];
            if lr.nheld > 0 {
                if let Some(pos) = lr.held[..lr.nheld].iter().position(|h| h.0 == note) {
                    for k in pos..lr.nheld - 1 {
                        lr.held[k] = lr.held[k + 1];
                    }
                    lr.nheld -= 1;
                    // mono: fall back to the previous held note
                    if lr.nheld > 0 {
                        let (pn, pv) = lr.held[lr.nheld - 1];
                        let mode = lr.tgt[L::VoiceMode as usize] as usize;
                        lr.last_pitch = pn as f32;
                        let target = self
                            .voices
                            .iter_mut()
                            .filter(|v| {
                                v.active && v.layer as usize == li && v.gate && v.note == note
                            })
                            .max_by_key(|v| v.id);
                        if let Some(v) = target {
                            v.legato_to(pn, pv);
                            if mode == 1 {
                                v.retrigger_envelopes();
                            }
                        }
                    }
                }
            }
        }
        for v in self.voices.iter_mut() {
            if v.active && v.gate && v.note == note && (!mpe || v.channel == ch) {
                if self.pedal {
                    v.sustained = true;
                    v.gate = false;
                } else {
                    v.release();
                }
            }
        }
    }

    // ------------------------------------------------------------------ rendering

    /// Render `l.len()` (== `r.len()`) samples of stereo audio.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        let total = l.len().min(r.len());
        let mut pos = 0;
        while pos < total {
            while let Some(ev) = self.queue.pop_due(self.time) {
                self.handle(ev);
            }
            self.tick_arp();
            let mut n = (total - pos).min(BLOCK);
            if let Some(t) = self.queue.peek_time() {
                n = n.min((t.saturating_sub(self.time)) as usize);
            }
            let ap = self.arp_params();
            let a = self.arp.next_event_in(self.time, &ap, self.sr);
            if a != u64::MAX {
                n = n.min(a as usize);
            }
            let n = n.max(1);
            self.render_chunk(n);
            l[pos..pos + n].copy_from_slice(&self.out_l[..n]);
            r[pos..pos + n].copy_from_slice(&self.out_r[..n]);
            pos += n;
            self.time += n as u64;
        }
    }

    fn arp_params(&self) -> ArpParams {
        let g = &self.geff;
        ArpParams {
            mode: g[G::ArpOn as usize] as usize,
            pattern: g[G::ArpMode as usize] as usize,
            rate: g[G::ArpRate as usize] as usize,
            octaves: g[G::ArpOct as usize] as usize,
            gate: g[G::ArpGate as usize],
            swing: g[G::ArpSwing as usize],
            steps: g[G::ArpSteps as usize] as usize,
            latch: g[G::ArpLatch as usize] > 0.5,
            humanize: g[G::ArpHuman as usize],
            fixed_vel: g[G::ArpVel as usize] as u8,
            bpm: g[G::Bpm as usize],
        }
    }

    fn tick_arp(&mut self) {
        let p = self.arp_params();
        self.actions.n = 0;
        if p.mode == 0 {
            if self.arp.is_running() {
                self.arp.stop(&mut self.actions);
            }
        } else {
            self.arp
                .tick(self.time, &p, &self.arp_steps, self.sr, &mut self.actions);
        }
        let n = self.actions.n;
        for i in 0..n {
            match self.actions.items[i] {
                ArpAction::On(note, vel) => self.trigger(note, vel, 0),
                ArpAction::Off(note) => self.release_note(note, 0),
            }
        }
        self.actions.n = 0;
    }

    fn update_params(&mut self, n: usize) {
        let sr = self.sr;
        let mut coef = [1.0f32; 5];
        for (c, ms) in coef.iter_mut().zip(SMOOTH_MS.iter()).skip(1) {
            *c = 1.0 - (-(n as f32) / (sr * ms * 0.001)).exp();
        }
        for i in 0..NG {
            let c = coef[GLOBAL_PARAMS[i].smooth as usize];
            self.gcur[i] += c * (self.gtgt[i] - self.gcur[i]);
            if c >= 1.0 {
                self.gcur[i] = self.gtgt[i];
            }
        }
        self.geff = self.gcur;
        for k in 0..self.gmaps.len() {
            let (pi, m, amt) = self.gmaps[k];
            let mv = self.gcur[G::Macro1 as usize + m as usize];
            let def = &GLOBAL_PARAMS[pi as usize];
            let nv = def.norm(self.geff[pi as usize]) + mv * amt;
            self.geff[pi as usize] = def.denorm(nv);
        }
        let macros: [f32; 8] = std::array::from_fn(|i| self.gcur[G::Macro1 as usize + i]);
        for li in 0..MAX_LAYERS {
            let lr = &mut self.layers[li];
            if !lr.active {
                continue;
            }
            for i in 0..NL {
                let c = coef[LAYER_PARAMS[i].smooth as usize];
                lr.sm[i] += c * (lr.tgt[i] - lr.sm[i]);
                if c >= 1.0 {
                    lr.sm[i] = lr.tgt[i];
                }
            }
            lr.cur = lr.sm;
            for k in 0..self.lmaps.len() {
                let (layer, pi, m, amt) = self.lmaps[k];
                if layer == -2 || layer == li as i8 {
                    let def = &LAYER_PARAMS[pi as usize];
                    let nv = def.norm(lr.cur[pi as usize]) + macros[m as usize] * amt;
                    lr.cur[pi as usize] = def.denorm(nv);
                }
            }
            for &d in &self.mod_dsts[li] {
                lr.cur_n[d as usize] = LAYER_PARAMS[d as usize].norm(lr.cur[d as usize]);
            }
        }
        let k = 1.0 - (-(n as f32) / (sr * 0.01)).exp();
        self.mw_s += k * (self.modwheel - self.mw_s);
        self.ex_s += k * (self.expression - self.ex_s);
        self.at_s += k * (self.aftertouch - self.at_s);
        if (self.geff[G::A4 as usize] - self.tuning_a4).abs() > 1.0e-3 {
            self.rebuild_tuning();
        }
    }

    fn render_chunk(&mut self, n: usize) {
        self.update_params(n);
        let macros: [f32; 8] = std::array::from_fn(|i| self.gcur[G::Macro1 as usize + i]);
        for li in 0..MAX_LAYERS {
            if self.layers[li].active {
                for ch in self.buses[li].iter_mut() {
                    ch[..n].iter_mut().for_each(|x| *x = 0.0);
                }
            }
        }
        self.fx.clear(n);
        let ctx = VoiceCtx {
            sr: self.sr,
            bpm: self.geff[G::Bpm as usize],
            tuning: &self.tuning,
            modwheel: self.mw_s,
            expression: self.ex_s,
            aftertouch: self.at_s,
            bend: &self.bend,
            pressure: &self.pressure,
            slide: &self.slide,
            mpe: self.mpe,
            macros,
        };
        for v in self.voices.iter_mut() {
            if !v.active {
                continue;
            }
            let li = v.layer as usize;
            v.render(&ctx, &self.layers[li], n, &mut self.buses[li]);
        }
        // start voices that were waiting for a steal fade-out
        for i in 0..self.voices.len() {
            if !self.voices[i].active {
                if let Some(req) = self.voices[i].pending.take() {
                    self.voice_counter += 1;
                    let seed =
                        self.cfg.seed ^ self.voice_counter.wrapping_mul(0x9E37_79B9_7F4A_7C15);
                    let lr = &self.layers[req.layer as usize];
                    self.voices[i].start(req, seed, self.voice_counter, lr);
                }
            }
        }
        // layer mix into FX buses
        for li in 0..MAX_LAYERS {
            let lr = &mut self.layers[li];
            if !lr.active {
                continue;
            }
            let lvl_end = lr.cur[L::Level as usize];
            let lvl_start = lr.last_level;
            lr.last_level = lvl_end;
            let pan = lr.cur[L::Pan as usize];
            let ang = (pan * 0.5 + 0.5) * std::f32::consts::FRAC_PI_2;
            let (gl, gr) = (
                ang.cos() * std::f32::consts::SQRT_2,
                ang.sin() * std::f32::consts::SQRT_2,
            );
            let (sr_, sd, sc) = (
                lr.cur[L::SendRev as usize],
                lr.cur[L::SendDly as usize],
                lr.cur[L::SendCho as usize],
            );
            let step = (lvl_end - lvl_start) / n as f32;
            let mut lvl = lvl_start;
            let bus = &self.buses[li];
            for i in 0..n {
                lvl += step;
                let (l, r) = (bus[0][i] * lvl * gl, bus[1][i] * lvl * gr);
                self.fx.dry[0][i] += l;
                self.fx.dry[1][i] += r;
                self.fx.rev_send[0][i] += l * sr_;
                self.fx.rev_send[1][i] += r * sr_;
                self.fx.dly_send[0][i] += l * sd;
                self.fx.dly_send[1][i] += r * sd;
                self.fx.cho_send[0][i] += l * sc;
                self.fx.cho_send[1][i] += r * sc;
            }
        }
        let bpm = self.geff[G::Bpm as usize];
        self.fx
            .process(&self.geff, bpm, n, &mut self.out_l, &mut self.out_r);
        for i in 0..n {
            self.out_l[i] = sanitize(self.out_l[i]);
            self.out_r[i] = sanitize(self.out_r[i]);
        }
    }
}
