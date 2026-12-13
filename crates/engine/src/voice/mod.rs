//! Voices and per-layer runtime state.
//!
//! A `Voice` renders one note of one layer: generator -> filters -> amp envelope -> layer bus.
//! Modulation is evaluated once per processing chunk (at most `BLOCK` samples) and gains are
//! ramped linearly across the chunk.

use crate::filter::{Filter2, VoiceFilter};
use crate::gen::{Cine, CineParams};
use crate::modulation::env::{Adsr, AdsrParams, MultiEnv, MultiParams, Stage};
use crate::modulation::lfo::Lfo;
use crate::osc::additive::{AddOsc, AddParams};
use crate::osc::analog::{AnalogOsc, AnalogParams};
use crate::osc::fm::{FmOsc, FmParams};
use crate::osc::granular::{builtin_source, GrainParams, GranularOsc, SOURCE_SR};
use crate::osc::physical::{
    Blown, BlownParams, BowParams, Bowed, KarplusStrong, Modal, ModalParams, StringParams,
};
use crate::osc::wavetable::WtOsc;
use crate::params::*;
use crate::tuning::Tuning;
use crate::util::{semi_to_ratio, sin_turns, smoothstep, Rng, BLOCK};

pub type Bus = [[f32; BLOCK]; 2];

/// Runtime state of one layer (part): parameter targets, smoothing, matrix and user grain source.
pub struct LayerRt {
    pub active: bool,
    pub base: [f32; NL],
    pub tgt: [f32; NL],
    /// smoothed parameter values (before macro assignments)
    pub sm: [f32; NL],
    /// final per-layer values used by voices (smoothed + macro assignments)
    pub cur: [f32; NL],
    /// normalised `cur` for destinations of the mod matrix
    pub cur_n: [f32; NL],
    pub slots: [ModSlot; NSLOTS],
    pub user_src: Vec<f32>,
    pub user_sr: f32,
    pub last_level: f32,
    pub last_pan: f32,
    pub last_pitch: f32,
    pub held: [(u8, f32); 16],
    pub nheld: usize,
}

impl LayerRt {
    pub fn new() -> Self {
        let d = layer_defaults();
        LayerRt {
            active: false,
            base: d,
            tgt: d,
            sm: d,
            cur: d,
            cur_n: [0.0; NL],
            slots: [ModSlot::default(); NSLOTS],
            user_src: Vec::new(),
            user_sr: 44100.0,
            last_level: 0.0,
            last_pan: 0.0,
            last_pitch: 60.0,
            held: [(0, 0.0); 16],
            nheld: 0,
        }
    }
}

impl Default for LayerRt {
    fn default() -> Self {
        Self::new()
    }
}

/// Per-chunk global context for voices.
pub struct VoiceCtx<'a> {
    pub sr: f32,
    pub bpm: f32,
    pub tuning: &'a Tuning,
    pub modwheel: f32,
    pub expression: f32,
    pub aftertouch: f32,
    pub bend: &'a [f32; 16],
    pub pressure: &'a [f32; 16],
    pub slide: &'a [f32; 16],
    pub mpe: bool,
    pub macros: [f32; 8],
}

#[derive(Clone, Copy, Debug)]
pub struct NoteReq {
    pub layer: u8,
    pub note: u8,
    pub vel: f32,
    pub channel: u8,
    /// start gliding from this pitch instead of the note pitch
    pub glide_from: Option<f32>,
}

pub struct Voice {
    pub active: bool,
    pub layer: u8,
    pub note: u8,
    pub channel: u8,
    pub vel: f32,
    pub id: u64,
    pub gate: bool,
    pub sustained: bool,
    pub pending: Option<NoteReq>,
    pub kill_left: i32,
    pub level_est: f32,
    pub poly_at: f32,
    // pitch
    pitch: f32,
    target: f32,
    // state
    fresh: bool,
    amp: Adsr,
    e2: Adsr,
    e3: MultiEnv,
    lfo: [Lfo; 3],
    rng: Rng,
    rand: f32,
    drift: f32,
    drift_target: f32,
    pan_rand: f32,
    trem_phase: f32,
    gain_last: f32,
    last_freq: f32,
    quiet: f32,
    age: f32,
    release_deferred: bool,
    cine_oneshot: bool,
    // generators
    analog: AnalogOsc,
    wt: WtOsc,
    fm: FmOsc,
    add: AddOsc,
    gran: GranularOsc,
    ks: KarplusStrong,
    bow: Bowed,
    blown: Blown,
    modal: Modal,
    cine: Cine,
    filt: [VoiceFilter; 2],
    filt2: [Filter2; 2],
    buf: [[f32; BLOCK]; 2],
}

impl Voice {
    pub fn new(seed: u64) -> Self {
        Voice {
            active: false,
            layer: 0,
            note: 60,
            channel: 0,
            vel: 0.0,
            id: 0,
            gate: false,
            sustained: false,
            pending: None,
            kill_left: 0,
            level_est: 0.0,
            poly_at: 0.0,
            pitch: 60.0,
            target: 60.0,
            fresh: true,
            amp: Adsr::default(),
            e2: Adsr::default(),
            e3: MultiEnv::default(),
            lfo: [Lfo::new(seed + 1), Lfo::new(seed + 2), Lfo::new(seed + 3)],
            rng: Rng::new(seed),
            rand: 0.0,
            drift: 0.0,
            drift_target: 0.0,
            pan_rand: 0.0,
            trem_phase: 0.0,
            gain_last: 0.0,
            last_freq: 0.0,
            quiet: 0.0,
            age: 0.0,
            release_deferred: false,
            cine_oneshot: false,
            analog: AnalogOsc::new(seed + 4),
            wt: WtOsc::new(),
            fm: FmOsc::default(),
            add: AddOsc::default(),
            gran: GranularOsc::new(seed + 5),
            ks: KarplusStrong::new(),
            bow: Bowed::new(seed + 6),
            blown: Blown::new(seed + 7),
            modal: Modal::new(seed + 8),
            cine: Cine::new(seed + 9),
            filt: [VoiceFilter::default(), VoiceFilter::default()],
            filt2: [Filter2::default(); 2],
            buf: [[0.0; BLOCK]; 2],
        }
    }

    /// Begin a new note on this voice.
    pub fn start(&mut self, req: NoteReq, seed: u64, id: u64, lr: &LayerRt) {
        let p = &lr.cur;
        self.active = true;
        self.layer = req.layer;
        self.note = req.note;
        self.channel = req.channel;
        self.vel = req.vel;
        self.id = id;
        self.gate = true;
        self.sustained = false;
        self.pending = None;
        self.kill_left = 0;
        self.level_est = 0.0;
        self.poly_at = 0.0;
        self.fresh = true;
        self.rng = Rng::new(seed);
        self.rand = self.rng.bipolar();
        self.pan_rand = self.rng.bipolar() * p[L::VoicePan as usize];
        self.drift = 0.0;
        self.drift_target = 0.0;
        self.trem_phase = 0.0;
        self.gain_last = 0.0;
        self.last_freq = 0.0;
        self.quiet = 0.0;
        self.age = 0.0;
        self.release_deferred = false;
        self.target = req.note as f32;
        self.pitch = if p[L::Glide as usize] > 0.0 {
            req.glide_from.unwrap_or(req.note as f32)
        } else {
            req.note as f32
        };
        self.amp.reset();
        self.amp.note_on();
        self.e2.reset();
        self.e2.note_on();
        self.e3.reset();
        self.e3.note_on();
        for k in 0..3 {
            let b = L::Lfo1Shape as usize + 7 * k;
            let key = p[b + 5] as usize == 1;
            let ph = if key { p[b + 3] } else { self.rng.next_f32() };
            self.lfo[k].reset(ph, seed.wrapping_add(100 + k as u64));
        }
        self.analog.reset(&mut self.rng, p[L::Phase as usize]);
        self.wt.reset(&mut self.rng, p[L::Phase as usize]);
        self.fm.reset();
        self.add.reset();
        self.gran.reset(seed ^ 0xABCD);
        self.bow.reset(seed ^ 0x77);
        self.blown.reset(seed ^ 0x99);
        for f in self.filt.iter_mut() {
            f.reset();
        }
        for f in self.filt2.iter_mut() {
            f.reset();
        }
    }

    /// Legato note change: glide to a new pitch without retriggering envelopes.
    pub fn legato_to(&mut self, note: u8, vel: f32) {
        self.note = note;
        self.target = note as f32;
        self.vel = vel;
        self.gate = true;
        self.sustained = false;
    }

    pub fn retrigger_envelopes(&mut self) {
        self.amp.note_on();
        self.e2.note_on();
        self.e3.note_on();
        self.gate = true;
        self.sustained = false;
        self.release_deferred = false;
    }

    pub fn release(&mut self) {
        self.gate = false;
        self.sustained = false;
        if self.cine_blocks_release() {
            self.release_deferred = true;
            return;
        }
        self.amp.note_off();
        self.e2.note_off();
        self.e3.note_off();
    }

    fn cine_blocks_release(&self) -> bool {
        self.cine_oneshot && !self.cine.finished
    }

    /// Fast fade-out (128 samples) used when stealing the voice.
    pub fn kill(&mut self) {
        self.kill_left = 128;
    }

    pub fn is_releasing(&self) -> bool {
        !self.gate
    }

    pub fn current_pitch(&self) -> f32 {
        self.pitch
    }

    /// Render `n` samples and add into `bus`. Returns nothing; may deactivate the voice.
    pub fn render(&mut self, ctx: &VoiceCtx, lr: &LayerRt, n: usize, bus: &mut Bus) {
        let sr = ctx.sr;
        let dt = n as f32 / sr;
        let ch = if ctx.mpe {
            (self.channel as usize) & 15
        } else {
            0
        };
        self.age += dt;
        let cur = &lr.cur;
        let pc = |x: L| cur[x as usize];

        // ---- envelopes (advance first so sources reflect this chunk's end) ----
        let ap = AdsrParams {
            a: pc(L::AmpA),
            d: pc(L::AmpD),
            s: pc(L::AmpS),
            r: pc(L::AmpR),
            curve: pc(L::AmpCurve),
        };
        let e2p = AdsrParams {
            a: pc(L::E2A),
            d: pc(L::E2D),
            s: pc(L::E2S),
            r: pc(L::E2R),
            curve: 0.0,
        };
        let mut mp = MultiParams {
            times: [0.0; 6],
            levels: [0.0; 6],
            sus: pc(L::E3Sus) as usize,
            loop_start: pc(L::E3LoopStart) as usize,
            loop_end: pc(L::E3LoopEnd) as usize,
            looping: pc(L::E3Loop) > 0.5,
            rel: pc(L::E3Rel),
        };
        for i in 0..6 {
            mp.times[i] = cur[L::E3T1 as usize + i];
            mp.levels[i] = cur[L::E3L1 as usize + i];
        }
        let amp_lvl = self.amp.advance(&ap, dt);
        let e2 = self.e2.advance(&e2p, dt);
        let e3 = self.e3.advance(&mp, dt);

        // ---- LFOs ----
        let mut lfo_v = [0.0f32; 3];
        for (k, lv) in lfo_v.iter_mut().enumerate() {
            let b = L::Lfo1Shape as usize + 7 * k;
            let sync = cur[b + 2] as usize;
            let rate = if sync > 0 {
                ctx.bpm / 60.0 / DIV_BEATS[sync.min(17)]
            } else {
                cur[b + 1]
            };
            *lv = self.lfo[k].tick(cur[b] as usize, rate, dt, cur[b + 4], cur[b + 6] > 0.5);
        }

        // ---- sources ----
        let mut s = [0.0f32; NSRC];
        let bend = ctx.bend[ch];
        s[Src::AmpEnv as usize] = amp_lvl;
        s[Src::Env2 as usize] = e2;
        s[Src::Env3 as usize] = e3;
        s[Src::Lfo1 as usize] = lfo_v[0];
        s[Src::Lfo2 as usize] = lfo_v[1];
        s[Src::Lfo3 as usize] = lfo_v[2];
        s[Src::Velocity as usize] = self.vel;
        s[Src::Key as usize] = ((self.note as f32 - 60.0) / 60.0).clamp(-1.0, 1.0);
        s[Src::Aftertouch as usize] = ctx.aftertouch;
        s[Src::ModWheel as usize] = ctx.modwheel;
        s[Src::Expression as usize] = ctx.expression;
        s[Src::PitchBend as usize] = bend;
        s[Src::Slide as usize] = ctx.slide[ch];
        s[Src::Pressure as usize] = self.poly_at.max(ctx.pressure[ch]);
        s[Src::Random as usize] = self.rand;
        for m in 0..8 {
            s[Src::Macro1 as usize + m] = ctx.macros[m];
        }
        s[Src::Const as usize] = 1.0;

        // ---- apply mod matrix ----
        let mut pv = *cur;
        let mut delta = [0.0f32; NL];
        let mut any = false;
        for sl in lr.slots.iter() {
            if sl.src == Src::None || sl.amount == 0.0 {
                continue;
            }
            let mut v = sl.curve.apply(s[sl.src as usize]);
            if sl.via != Src::None {
                v *= s[sl.via as usize];
            }
            delta[sl.dst as usize] += v * sl.amount;
            any = true;
        }
        if any {
            for sl in lr.slots.iter() {
                if sl.src == Src::None || sl.amount == 0.0 {
                    continue;
                }
                let d = sl.dst as usize;
                pv[d] = LAYER_PARAMS[d].denorm(lr.cur_n[d] + delta[d]);
            }
        }
        let p = |x: L| pv[x as usize];

        // ---- pitch ----
        let glide = p(L::Glide);
        if (self.pitch - self.target).abs() > 1.0e-4 {
            if glide > 0.0 {
                let k = 1.0 - (-dt / (glide * 0.35)).exp();
                self.pitch += (self.target - self.pitch) * k;
            } else {
                self.pitch = self.target;
            }
        }
        // slow analog drift
        if p(L::Drift) > 0.0 {
            if self.rng.next_f32() < dt * 2.0 {
                self.drift_target = self.rng.bipolar();
            }
            self.drift += (self.drift_target - self.drift) * (dt * 0.8);
        }
        let semis = self.pitch
            + p(L::Transpose)
            + p(L::Tune) * 0.01
            + p(L::Pitch)
            + bend * p(L::PbRange)
            + self.drift * p(L::Drift) * 0.25;
        let freq = ctx.tuning.freq(semis).clamp(8.0, sr * 0.45);

        let mode = p(L::OscMode) as usize;
        let fresh = self.fresh;
        let vel_amp = 0.35 + 0.65 * self.vel;
        let uni = p(L::Uni) as usize;
        let mut stereo = true;
        // zero buffers
        for c in 0..2 {
            self.buf[c][..n].iter_mut().for_each(|x| *x = 0.0);
        }
        let [bl, br] = &mut self.buf;
        let (bl, br) = (&mut bl[..n], &mut br[..n]);

        // Iteration 21: skip oscillator+filter rendering while the amp envelope
        // is exactly silent (sustain-0 voices between decay end and retirement
        // were burning full DSP for zero output — the dominant pulse-sequencer
        // CPU cost, Alarm Cluster measured 118% of a core). Envelopes/LFOs have
        // already advanced above; gains/lifetime below still run. The attack
        // stage always renders (fresh-trigger excitation lives there), as do
        // cinematic one-shots (stateful generators).
        let silent_skip = amp_lvl < 1e-6 && self.amp.stage != Stage::Attack && mode != 9;
        if !silent_skip {
            match mode {
                0 => {
                    let ratio = |semi: f32, fine: f32| semi_to_ratio(semi + fine * 0.01);
                    let ap = AnalogParams {
                        f1: freq * ratio(p(L::Semi1), p(L::Fine1)),
                        f2: freq * ratio(p(L::Semi2), p(L::Fine2)),
                        wave1: p(L::Wave1) as u8,
                        wave2: p(L::Wave2) as u8,
                        pw: p(L::Pw),
                        level1: p(L::Level1),
                        level2: p(L::Level2),
                        sub: p(L::Sub),
                        sub_square: p(L::SubWave) > 0.5,
                        sub_oct: p(L::SubOct) as u8,
                        noise: p(L::Noise),
                        noise_kind: p(L::NoiseType) as u8,
                        uni,
                        detune_cents: p(L::Detune),
                        spread: p(L::Spread),
                        sr,
                    };
                    self.analog.render(&ap, bl, br);
                }
                1 => {
                    let f = freq * semi_to_ratio(p(L::WtFine) * 0.01);
                    self.wt.render(
                        p(L::WtTable) as usize,
                        p(L::WtPos),
                        f,
                        uni,
                        p(L::Detune),
                        p(L::Spread),
                        sr,
                        bl,
                        br,
                    );
                    bl.iter_mut().zip(br.iter_mut()).for_each(|(a, b)| {
                        *a *= 0.5;
                        *b *= 0.5;
                    });
                }
                2 => {
                    let mut fp = FmParams {
                        f0: freq * semi_to_ratio(p(L::FmDetune) * 0.01),
                        ratios: [0.0; 4],
                        levels: [0.0; 4],
                        dec: [0.0; 4],
                        sus: [0.0; 4],
                        algo: p(L::FmAlgo) as usize,
                        fb: p(L::FmFb),
                        sr,
                    };
                    for i in 0..4 {
                        fp.ratios[i] = pv[L::FmRatio1 as usize + i];
                        fp.levels[i] = pv[L::FmLevel1 as usize + i];
                        fp.dec[i] = pv[L::FmDec1 as usize + i];
                        fp.sus[i] = pv[L::FmSus1 as usize + i];
                    }
                    self.fm.render(&fp, bl);
                    br.copy_from_slice(bl);
                    stereo = false;
                    bl.iter_mut().zip(br.iter_mut()).for_each(|(a, b)| {
                        *a *= 0.6;
                        *b *= 0.6;
                    });
                }
                3 => {
                    let ap = AddParams {
                        f0: freq,
                        partials: p(L::AddPartials) as usize,
                        spectrum: p(L::AddSpectrum) as usize,
                        tilt: p(L::AddTilt),
                        odd: p(L::AddOdd),
                        stretch: p(L::AddStretch),
                        decay: p(L::AddDecay),
                        time: p(L::AddTime),
                        ripple: p(L::AddRipple),
                        ripple_rate: p(L::AddRippleRate),
                        ripple_size: p(L::AddRippleSize),
                        sr,
                    };
                    self.add.render(&ap, bl);
                    br.copy_from_slice(bl);
                    stereo = false;
                }
                4 => {
                    let srcsel = p(L::GrSource) as usize;
                    let src: &[f32] = if srcsel == 4 && !lr.user_src.is_empty() {
                        &lr.user_src
                    } else {
                        builtin_source(srcsel.min(3))
                    };
                    let src_sr = if srcsel == 4 && !lr.user_src.is_empty() {
                        lr.user_sr
                    } else {
                        SOURCE_SR
                    };
                    let key_semi = 12.0 * (freq / 261.6256).log2() * p(L::GrKey);
                    let gp = GrainParams {
                        pos: p(L::GrPos),
                        pos_jit: p(L::GrPosJit),
                        size_ms: p(L::GrSize),
                        density: p(L::GrDensity),
                        semi: p(L::GrPitch) + key_semi,
                        semi_jit: p(L::GrPitchJit),
                        spread: p(L::GrSpread),
                        scan: p(L::GrScan),
                        reverse: p(L::GrRev),
                        sr,
                        src_sr,
                    };
                    self.gran.render(&gp, src, bl, br);
                    bl.iter_mut().zip(br.iter_mut()).for_each(|(a, b)| {
                        *a *= 1.6;
                        *b *= 1.6;
                    });
                }
                5 => {
                    let sp = StringParams {
                        f0: freq,
                        decay: p(L::PhyDecay),
                        damp: p(L::PhyDamp),
                        bright: p(L::PhyBright),
                        pos: p(L::PhyPos),
                        velocity: vel_amp,
                        sr,
                    };
                    if fresh {
                        self.ks.pluck(&sp, &mut self.rng);
                    } else if (freq / self.last_freq - 1.0).abs() > 0.0005 {
                        self.ks.set_pitch(&sp);
                    }
                    self.ks.render(bl);
                    br.copy_from_slice(bl);
                    stereo = false;
                    bl.iter_mut().zip(br.iter_mut()).for_each(|(a, b)| {
                        *a *= 2.2;
                        *b *= 2.2;
                    });
                }
                6 => {
                    let bp = BowParams {
                        f0: freq,
                        pressure: p(L::PhyPressure),
                        speed: p(L::PhySpeed),
                        pos: p(L::PhyPos).clamp(0.05, 0.5),
                        bright: p(L::PhyBright),
                        noise: p(L::PhyNoise),
                        gate: self.gate,
                        sr,
                    };
                    self.bow.render(&bp, bl);
                    br.copy_from_slice(bl);
                    stereo = false;
                }
                7 => {
                    let bp = BlownParams {
                        f0: freq,
                        pressure: p(L::PhyPressure),
                        noise: p(L::PhyNoise),
                        bright: p(L::PhyBright),
                        gate: self.gate,
                        sr,
                    };
                    self.blown.render(&bp, bl);
                    br.copy_from_slice(bl);
                    stereo = false;
                }
                8 => {
                    let mpar = ModalParams {
                        f0: freq,
                        set: p(L::MdSet) as usize,
                        modes: p(L::MdModes) as usize,
                        decay: p(L::PhyDecay),
                        damp: p(L::PhyDamp),
                        stretch: p(L::MdStretch),
                        hardness: p(L::MdStrike),
                        pos: p(L::PhyPos),
                        bow: p(L::MdBow),
                        velocity: vel_amp,
                        sr,
                    };
                    if fresh {
                        self.modal.strike(&mpar);
                    } else if (freq / self.last_freq - 1.0).abs() > 0.0005 {
                        self.modal.set_pitch(&mpar);
                    }
                    self.modal.render(self.gate, bl, br);
                }
                _ => {
                    let beats = p(L::CineBeats);
                    let len = if p(L::CineSync) > 0.5 {
                        beats * 60.0 / ctx.bpm.max(20.0)
                    } else {
                        p(L::CineLen)
                    };
                    if fresh {
                        let cp = CineParams {
                            kind: p(L::CineKind) as usize,
                            len,
                            tone: p(L::CineTone),
                            noise: p(L::CineNoise),
                            span: p(L::CineSpan),
                            curve: p(L::CineCurve),
                            slice_beats: DIV_BEATS[(p(L::CineRate) as usize).clamp(1, 17)],
                            bpm: ctx.bpm,
                            drive: p(L::CineDrive),
                            width: p(L::CineWidth),
                            f0: freq,
                            velocity: self.vel,
                            sr,
                        };
                        self.cine.start(cp, self.rng.next_u32() as u64);
                    }
                    self.cine.render(bl, br);
                    if self.release_deferred && self.cine.finished {
                        self.release_deferred = false;
                        self.amp.note_off();
                        self.e2.note_off();
                        self.e3.note_off();
                    }
                }
            }
            self.cine_oneshot = mode == 9 && p(L::CineOneshot) > 0.5;
            self.fresh = false;
            self.last_freq = freq;

            // ---- filters ----
            let key_oct = (self.note as f32 - 60.0) / 12.0;
            let f1_oct =
                e2 * p(L::F1EnvAmt) + key_oct * p(L::F1Key) + (self.vel - 0.5) * 2.0 * p(L::F1Vel);
            let cutoff = (p(L::F1Cut) * f1_oct.exp2()).clamp(16.0, 20000.0);
            let nch = if stereo { 2 } else { 1 };
            let f1t = p(L::F1Type) as u8;
            let f2t = p(L::F2Type) as u8;
            let f2cut = (p(L::F2Cut) * (key_oct * p(L::F2Key)).exp2()).clamp(16.0, 20000.0);
            for c in 0..nch {
                self.filt[c].set(
                    f1t,
                    cutoff,
                    p(L::F1Res),
                    p(L::F1Drive),
                    p(L::F1Vowel),
                    p(L::F1Gender),
                    sr,
                );
                self.filt2[c].set(f2t, f2cut, p(L::F2Res), sr);
                let b = &mut self.buf[c][..n];
                self.filt[c].process(b);
                self.filt2[c].process(b);
            }
            if !stereo {
                let (a, b) = self.buf.split_at_mut(1);
                b[0][..n].copy_from_slice(&a[0][..n]);
            }
        }

        // ---- gains ----
        let vs = p(L::VelSens);
        let vel_gain = (1.0 - vs) + vs * self.vel;
        // tremolo
        let tsync = p(L::TremSync) as usize;
        let trate = if tsync > 0 {
            ctx.bpm / 60.0 / DIV_BEATS[tsync.min(17)]
        } else {
            p(L::TremRate)
        };
        self.trem_phase += trate * dt;
        self.trem_phase -= self.trem_phase.floor();
        let trem = 1.0 - p(L::TremDepth) * (0.5 - 0.5 * sin_turns(self.trem_phase));
        // dynamics crossfade
        let dyn_src = p(L::DynSrc) as usize;
        let dyn_gain = if dyn_src == 0 {
            1.0
        } else {
            let pos = if dyn_src == 1 { ctx.modwheel } else { self.vel };
            let (lo, hi, fade) = (p(L::DynLo), p(L::DynHi), p(L::DynFade).max(0.01));
            let rise = if lo <= 0.0 {
                1.0
            } else {
                smoothstep((pos - lo) / fade + 0.5)
            };
            let fall = if hi >= 1.0 {
                1.0
            } else {
                1.0 - smoothstep((pos - hi) / fade + 0.5)
            };
            (rise * fall).sqrt()
        };
        let g = amp_lvl * vel_gain * p(L::Gain) * trem * dyn_gain * ctx.expression;
        let start = self.gain_last;
        let step = (g - start) / n as f32;
        let (pl, pr) = {
            let a = (self.pan_rand * 0.5 + 0.5) * std::f32::consts::FRAC_PI_2;
            (
                a.cos() * std::f32::consts::SQRT_2,
                a.sin() * std::f32::consts::SQRT_2,
            )
        };
        let kl = self.kill_left;
        let mut gg = start;
        let mut peak = 0.0f32;
        for i in 0..n {
            gg += step;
            let kf = if kl > 0 {
                ((kl - i as i32).max(0) as f32) / 128.0
            } else {
                1.0
            };
            let l = self.buf[0][i] * gg * kf;
            let r = self.buf[1][i] * gg * kf;
            peak = peak.max(l.abs()).max(r.abs());
            bus[0][i] += l * pl;
            bus[1][i] += r * pr;
        }
        if kl > 0 {
            self.kill_left -= n as i32;
            if self.kill_left <= 0 {
                self.active = false;
            }
        }
        self.gain_last = g;
        self.level_est = peak.max(self.level_est * 0.9);

        // ---- lifetime ----
        if self.amp.stage == Stage::Idle {
            self.active = false;
        }
        // Iteration 21b: a poly voice parked at sustain 0 is permanently silent
        // (note-off only releases from 0); retire it immediately instead of
        // rendering silence until the quiet timer fires. Mono/legato voices
        // must stay alive for glides; cinematic one-shots keep their state.
        if self.amp.stage == Stage::Sustain
            && amp_lvl <= 1.0e-9
            && p(L::VoiceMode) < 0.5
            && mode != 9
        {
            self.active = false;
        }
        if peak < 1.0e-6 && self.age > 0.1 && self.amp.stage != Stage::Attack {
            self.quiet += dt;
            if self.quiet > 0.3 {
                self.active = false;
            }
        } else {
            self.quiet = 0.0;
        }
    }
}
