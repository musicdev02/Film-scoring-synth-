//! Parameter registry. Every parameter has an id, display name, range, default, unit, scale and
//! smoothing class. Layer parameters (`L`) and global parameters (`G`) live in flat `f32` arrays
//! indexed by the enums defined here, which makes the modulation matrix, macros, articulations and
//! preset I/O uniform.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scale {
    Lin,
    Log,
    Int,
    Choice,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    None,
    Hz,
    Sec,
    Ms,
    Db,
    Semi,
    Cents,
    Percent,
    Ratio,
    Beats,
}

impl Unit {
    pub fn label(self) -> &'static str {
        match self {
            Unit::None => "",
            Unit::Hz => "Hz",
            Unit::Sec => "s",
            Unit::Ms => "ms",
            Unit::Db => "dB",
            Unit::Semi => "st",
            Unit::Cents => "ct",
            Unit::Percent => "%",
            Unit::Ratio => "x",
            Unit::Beats => "beats",
        }
    }
}

/// Smoothing classes: 0 = none (stepped), 1 = 5 ms, 2 = 20 ms, 3 = 80 ms, 4 = 300 ms.
pub const SMOOTH_MS: [f32; 5] = [0.0, 5.0, 20.0, 80.0, 300.0];

#[derive(Clone, Copy, Debug)]
pub struct PDef {
    pub id: &'static str,
    pub name: &'static str,
    pub min: f32,
    pub max: f32,
    pub def: f32,
    pub unit: Unit,
    pub scale: Scale,
    pub smooth: u8,
    pub choices: &'static [&'static str],
}

impl PDef {
    #[inline]
    pub fn clamp(&self, v: f32) -> f32 {
        let v = if v.is_finite() { v } else { self.def };
        let v = v.clamp(self.min, self.max);
        match self.scale {
            Scale::Int | Scale::Choice => v.round(),
            _ => v,
        }
    }
    #[inline]
    pub fn norm(&self, v: f32) -> f32 {
        match self.scale {
            Scale::Log => {
                ((v.max(self.min) / self.min).ln() / (self.max / self.min).ln()).clamp(0.0, 1.0)
            }
            _ => ((v - self.min) / (self.max - self.min)).clamp(0.0, 1.0),
        }
    }
    #[inline]
    pub fn denorm(&self, n: f32) -> f32 {
        let n = n.clamp(0.0, 1.0);
        match self.scale {
            Scale::Log => self.min * (self.max / self.min).powf(n),
            Scale::Int | Scale::Choice => (self.min + n * (self.max - self.min)).round(),
            Scale::Lin => self.min + n * (self.max - self.min),
        }
    }
    pub fn choice_index(&self, name: &str) -> Option<usize> {
        self.choices
            .iter()
            .position(|c| c.eq_ignore_ascii_case(name))
    }
    /// Human readable value, e.g. "1.20 s" or "Saw".
    pub fn display(&self, v: f32) -> String {
        if self.scale == Scale::Choice {
            let i = v.round().max(0.0) as usize;
            return self.choices.get(i).copied().unwrap_or("?").to_string();
        }
        let u = self.unit.label();
        if self.scale == Scale::Int {
            format!("{} {}", v.round() as i64, u).trim().to_string()
        } else {
            format!("{:.3} {}", v, u).trim().to_string()
        }
    }
}

const fn lin(
    id: &'static str,
    name: &'static str,
    min: f32,
    max: f32,
    def: f32,
    unit: Unit,
    smooth: u8,
) -> PDef {
    PDef {
        id,
        name,
        min,
        max,
        def,
        unit,
        scale: Scale::Lin,
        smooth,
        choices: &[],
    }
}
const fn log(
    id: &'static str,
    name: &'static str,
    min: f32,
    max: f32,
    def: f32,
    unit: Unit,
    smooth: u8,
) -> PDef {
    PDef {
        id,
        name,
        min,
        max,
        def,
        unit,
        scale: Scale::Log,
        smooth,
        choices: &[],
    }
}
const fn int(
    id: &'static str,
    name: &'static str,
    min: i32,
    max: i32,
    def: i32,
    unit: Unit,
) -> PDef {
    PDef {
        id,
        name,
        min: min as f32,
        max: max as f32,
        def: def as f32,
        unit,
        scale: Scale::Int,
        smooth: 0,
        choices: &[],
    }
}
const fn choice(
    id: &'static str,
    name: &'static str,
    choices: &'static [&'static str],
    def: usize,
) -> PDef {
    PDef {
        id,
        name,
        min: 0.0,
        max: (choices.len() - 1) as f32,
        def: def as f32,
        unit: Unit::None,
        scale: Scale::Choice,
        smooth: 0,
        choices,
    }
}

macro_rules! param_table {
    ($en:ident, $tab:ident, $cnt:ident; $($name:ident => $def:expr,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(usize)]
        pub enum $en { $($name,)* }
        pub const $cnt: usize = [$($en::$name),*].len();
        pub static $tab: [PDef; $cnt] = [$($def,)*];
        impl $en {
            #[inline(always)]
            pub const fn i(self) -> usize { self as usize }
        }
    };
}

pub const OSC_MODES: &[&str] = &[
    "analog",
    "wavetable",
    "fm",
    "additive",
    "granular",
    "string",
    "bowed",
    "blown",
    "modal",
    "cinematic",
];
pub const WAVES: &[&str] = &["saw", "square", "tri", "sine"];
pub const NOISE_TYPES: &[&str] = &["white", "pink", "brown"];
pub const WT_NAMES: &[&str] = &[
    "basic", "pwm", "formant", "organ", "digital", "glass", "choir", "metallic", "sync", "grit",
    "evolve", "warm",
];
pub const FM_ALGOS: &[&str] = &[
    "stack",
    "y-split",
    "dual-stack",
    "twin",
    "fan",
    "mixed",
    "stack+carrier",
    "parallel",
];
pub const ADD_SPECTRA: &[&str] = &["saw", "square", "organ", "vocal", "bell", "glass"];
pub const GRAIN_SOURCES: &[&str] = &["choir", "noise", "bell", "pad", "user"];
pub const MODAL_SETS: &[&str] = &["bell", "bar", "plate", "bowl", "glass", "tube", "gong"];
pub const CINE_KINDS: &[&str] = &[
    "riser", "downer", "impact", "boom", "braam", "whoosh", "subdrop", "glitch", "reverse",
];
pub const FILTER_TYPES: &[&str] = &[
    "off",
    "svf_lp",
    "svf_hp",
    "svf_bp",
    "svf_notch",
    "svf_peak",
    "ladder_lp24",
    "ladder_lp12",
    "ladder_bp",
    "formant",
    "comb",
    "allpass",
];
pub const FILTER2_TYPES: &[&str] = &["off", "lp", "hp", "bp", "notch", "peak"];
pub const LFO_SHAPES: &[&str] = &[
    "sine",
    "tri",
    "saw_up",
    "saw_down",
    "square",
    "pulse25",
    "sh",
    "smooth_random",
    "step_random",
    "ramp_hold",
    "exp_decay",
    "wobble",
];
pub const VOICE_MODES: &[&str] = &["poly", "mono", "legato"];
pub const DYN_SRC: &[&str] = &["off", "cc1", "velocity"];
pub const OFF_ON: &[&str] = &["off", "on"];
pub const FREE_KEY: &[&str] = &["free", "key"];
pub const UNI_BI: &[&str] = &["uni", "bi"];
pub const SEC_BEATS: &[&str] = &["seconds", "beats"];
pub const STEAL_MODES: &[&str] = &["oldest", "quietest", "released_first"];
pub const DELAY_MODES: &[&str] = &["stereo", "pingpong", "mono"];
pub const SAT_MODES: &[&str] = &["tape", "tube", "fold", "hard", "diode"];
pub const EQ_TYPES: &[&str] = &["lowshelf", "peak", "highshelf", "lowcut", "highcut"];
pub const PAN_SHAPES: &[&str] = &["sine", "tri", "square"];
pub const PAN_MODES: &[&str] = &["pan", "tremolo"];
/// Compressor placement: on the dry insert chain, or on the master bus after the send returns.
pub const COMP_POS: &[&str] = &["insert", "master"];
pub const ARP_ONOFF: &[&str] = &["off", "arp", "pulse"];
pub const ARP_MODES: &[&str] = &["up", "down", "updown", "random", "played", "chord"];
pub const SUB_OCT: &[&str] = &["-1", "-2"];
pub const SUB_WAVE: &[&str] = &["sine", "square"];

/// Tempo division names (index 0 = free running / seconds).
pub const DIV_NAMES: &[&str] = &[
    "free", "1/32", "1/16T", "1/16", "1/16.", "1/8T", "1/8", "1/8.", "1/4T", "1/4", "1/4.", "1/2T",
    "1/2", "1/2.", "1/1", "2/1", "4/1", "8/1",
];
/// Length of each division in quarter-note beats (index 0 unused).
pub const DIV_BEATS: [f32; 18] = [
    0.0,
    0.125,
    1.0 / 6.0,
    0.25,
    0.375,
    1.0 / 3.0,
    0.5,
    0.75,
    2.0 / 3.0,
    1.0,
    1.5,
    4.0 / 3.0,
    2.0,
    3.0,
    4.0,
    8.0,
    16.0,
    32.0,
];

param_table! { L, LAYER_PARAMS, NL;
    // ---- layer / part ----
    Level => lin("layer.level", "Layer Level", 0.0, 2.0, 0.8, Unit::None, 2),
    Pan => lin("layer.pan", "Layer Pan", -1.0, 1.0, 0.0, Unit::None, 2),
    SendRev => lin("layer.send_rev", "Reverb Send", 0.0, 1.0, 0.3, Unit::None, 2),
    SendDly => lin("layer.send_dly", "Delay Send", 0.0, 1.0, 0.0, Unit::None, 2),
    SendCho => lin("layer.send_cho", "Chorus Send", 0.0, 1.0, 0.0, Unit::None, 2),
    KeyLo => int("layer.key_lo", "Key Low", 0, 127, 0, Unit::None),
    KeyHi => int("layer.key_hi", "Key High", 0, 127, 127, Unit::None),
    VelLo => int("layer.vel_lo", "Velocity Low", 1, 127, 1, Unit::None),
    VelHi => int("layer.vel_hi", "Velocity High", 1, 127, 127, Unit::None),
    Transpose => int("layer.transpose", "Transpose", -48, 48, 0, Unit::Semi),
    Tune => lin("layer.tune", "Fine Tune", -100.0, 100.0, 0.0, Unit::Cents, 2),
    DynSrc => choice("layer.dyn_src", "Dynamics Source", DYN_SRC, 0),
    DynLo => lin("layer.dyn_lo", "Dynamics Low", 0.0, 1.0, 0.0, Unit::None, 0),
    DynHi => lin("layer.dyn_hi", "Dynamics High", 0.0, 1.0, 1.0, Unit::None, 0),
    DynFade => lin("layer.dyn_fade", "Dynamics Fade", 0.0, 0.5, 0.15, Unit::None, 0),
    ArtMask => int("layer.art_mask", "Articulation Mask", 0, 63, 63, Unit::None),
    VoiceMode => choice("layer.voice_mode", "Voice Mode", VOICE_MODES, 0),
    Glide => lin("layer.glide", "Glide Time", 0.0, 5.0, 0.0, Unit::Sec, 0),
    PbRange => int("layer.pb_range", "Pitch Bend Range", 0, 24, 2, Unit::Semi),
    VelSens => lin("layer.vel_sens", "Velocity Sensitivity", 0.0, 1.0, 0.5, Unit::None, 0),
    VoicePan => lin("layer.voice_pan", "Random Voice Pan", 0.0, 1.0, 0.0, Unit::None, 0),
    Drift => lin("layer.drift", "Analog Drift", 0.0, 1.0, 0.0, Unit::None, 0),
    Gain => lin("amp.gain", "Voice Gain", 0.0, 1.0, 1.0, Unit::None, 1),
    Pitch => lin("osc.pitch", "Pitch Offset", -48.0, 48.0, 0.0, Unit::Semi, 1),
    TremRate => log("trem.rate", "Tremolo Rate", 0.1, 20.0, 5.0, Unit::Hz, 2),
    TremDepth => lin("trem.depth", "Tremolo Depth", 0.0, 1.0, 0.0, Unit::None, 2),
    TremSync => int("trem.sync", "Tremolo Sync", 0, 17, 0, Unit::None),
    // ---- oscillator common ----
    OscMode => choice("osc.mode", "Engine", OSC_MODES, 0),
    Uni => int("osc.uni", "Unison Voices", 1, 8, 1, Unit::None),
    Detune => lin("osc.detune", "Unison Detune", 0.0, 100.0, 15.0, Unit::Cents, 2),
    Spread => lin("osc.spread", "Unison Spread", 0.0, 1.0, 0.7, Unit::None, 2),
    Phase => lin("osc.phase", "Phase Randomisation", 0.0, 1.0, 1.0, Unit::None, 0),
    // ---- analog ----
    Wave1 => choice("a.wave1", "Osc 1 Wave", WAVES, 0),
    Semi1 => int("a.semi1", "Osc 1 Semitone", -36, 36, 0, Unit::Semi),
    Fine1 => lin("a.fine1", "Osc 1 Fine", -100.0, 100.0, 0.0, Unit::Cents, 1),
    Level1 => lin("a.level1", "Osc 1 Level", 0.0, 1.0, 1.0, Unit::None, 1),
    Pw => lin("a.pw", "Pulse Width", 0.05, 0.95, 0.5, Unit::None, 1),
    Wave2 => choice("a.wave2", "Osc 2 Wave", WAVES, 0),
    Semi2 => int("a.semi2", "Osc 2 Semitone", -36, 36, 0, Unit::Semi),
    Fine2 => lin("a.fine2", "Osc 2 Fine", -100.0, 100.0, 7.0, Unit::Cents, 1),
    Level2 => lin("a.level2", "Osc 2 Level", 0.0, 1.0, 0.0, Unit::None, 1),
    Sub => lin("a.sub", "Sub Level", 0.0, 1.0, 0.0, Unit::None, 1),
    SubOct => choice("a.sub_oct", "Sub Octave", SUB_OCT, 0),
    SubWave => choice("a.sub_wave", "Sub Wave", SUB_WAVE, 0),
    Noise => lin("a.noise", "Noise Level", 0.0, 1.0, 0.0, Unit::None, 1),
    NoiseType => choice("a.noise_type", "Noise Colour", NOISE_TYPES, 0),
    // ---- wavetable ----
    WtTable => choice("wt.table", "Wavetable", WT_NAMES, 0),
    WtPos => lin("wt.pos", "Table Position", 0.0, 1.0, 0.0, Unit::None, 2),
    WtFine => lin("wt.fine", "Wavetable Fine", -100.0, 100.0, 0.0, Unit::Cents, 1),
    // ---- FM ----
    FmAlgo => choice("fm.algo", "Algorithm", FM_ALGOS, 0),
    FmRatio1 => log("fm.ratio1", "Op1 Ratio", 0.125, 16.0, 1.0, Unit::Ratio, 0),
    FmRatio2 => log("fm.ratio2", "Op2 Ratio", 0.125, 16.0, 1.0, Unit::Ratio, 0),
    FmRatio3 => log("fm.ratio3", "Op3 Ratio", 0.125, 16.0, 2.0, Unit::Ratio, 0),
    FmRatio4 => log("fm.ratio4", "Op4 Ratio", 0.125, 16.0, 1.0, Unit::Ratio, 0),
    FmLevel1 => lin("fm.level1", "Op1 Level", 0.0, 1.0, 1.0, Unit::None, 1),
    FmLevel2 => lin("fm.level2", "Op2 Level", 0.0, 1.0, 0.4, Unit::None, 1),
    FmLevel3 => lin("fm.level3", "Op3 Level", 0.0, 1.0, 0.3, Unit::None, 1),
    FmLevel4 => lin("fm.level4", "Op4 Level", 0.0, 1.0, 0.2, Unit::None, 1),
    FmDec1 => log("fm.dec1", "Op1 Decay", 0.02, 20.0, 5.0, Unit::Sec, 0),
    FmDec2 => log("fm.dec2", "Op2 Decay", 0.02, 20.0, 1.0, Unit::Sec, 0),
    FmDec3 => log("fm.dec3", "Op3 Decay", 0.02, 20.0, 1.0, Unit::Sec, 0),
    FmDec4 => log("fm.dec4", "Op4 Decay", 0.02, 20.0, 1.0, Unit::Sec, 0),
    FmSus1 => lin("fm.sus1", "Op1 Sustain", 0.0, 1.0, 1.0, Unit::None, 0),
    FmSus2 => lin("fm.sus2", "Op2 Sustain", 0.0, 1.0, 0.5, Unit::None, 0),
    FmSus3 => lin("fm.sus3", "Op3 Sustain", 0.0, 1.0, 0.5, Unit::None, 0),
    FmSus4 => lin("fm.sus4", "Op4 Sustain", 0.0, 1.0, 0.5, Unit::None, 0),
    FmFb => lin("fm.fb", "Feedback", 0.0, 1.0, 0.0, Unit::None, 1),
    FmDetune => lin("fm.detune", "FM Detune", -50.0, 50.0, 0.0, Unit::Cents, 1),
    // ---- additive ----
    AddPartials => int("add.partials", "Partials", 1, 64, 32, Unit::None),
    AddSpectrum => choice("add.spectrum", "Spectrum", ADD_SPECTRA, 0),
    AddTilt => lin("add.tilt", "Spectral Tilt", -1.0, 3.0, 0.0, Unit::None, 2),
    AddOdd => lin("add.odd", "Odd/Even Balance", -1.0, 1.0, 0.0, Unit::None, 2),
    AddStretch => lin("add.stretch", "Inharmonicity", 0.0, 0.02, 0.0, Unit::None, 2),
    AddDecay => lin("add.decay", "Partial Decay Tilt", 0.0, 1.0, 0.0, Unit::None, 0),
    AddTime => log("add.time", "Partial Decay Time", 0.1, 30.0, 3.0, Unit::Sec, 0),
    AddRipple => lin("add.ripple", "Spectral Ripple", 0.0, 1.0, 0.0, Unit::None, 2),
    AddRippleRate => log("add.ripple_rate", "Ripple Rate", 0.05, 10.0, 0.3, Unit::Hz, 2),
    AddRippleSize => lin("add.ripple_size", "Ripple Period", 1.0, 32.0, 8.0, Unit::None, 2),
    // ---- granular ----
    GrSource => choice("gr.source", "Grain Source", GRAIN_SOURCES, 0),
    GrPos => lin("gr.pos", "Grain Position", 0.0, 1.0, 0.3, Unit::None, 2),
    GrPosJit => lin("gr.pos_jit", "Position Jitter", 0.0, 1.0, 0.1, Unit::None, 2),
    GrSize => log("gr.size", "Grain Size", 5.0, 1000.0, 120.0, Unit::Ms, 2),
    GrDensity => log("gr.density", "Grain Density", 1.0, 200.0, 20.0, Unit::Hz, 2),
    GrPitch => lin("gr.pitch", "Grain Pitch", -24.0, 24.0, 0.0, Unit::Semi, 2),
    GrPitchJit => lin("gr.pitch_jit", "Pitch Jitter", 0.0, 12.0, 0.0, Unit::Semi, 2),
    GrSpread => lin("gr.spread", "Grain Spread", 0.0, 1.0, 0.6, Unit::None, 2),
    GrScan => lin("gr.scan", "Scan Speed", -1.0, 1.0, 0.0, Unit::None, 2),
    GrRev => lin("gr.reverse", "Reverse Probability", 0.0, 1.0, 0.0, Unit::None, 0),
    GrKey => lin("gr.keytrack", "Key Tracking", 0.0, 1.0, 1.0, Unit::None, 0),
    // ---- physical models ----
    PhyDecay => log("phy.decay", "Decay Time", 0.1, 60.0, 3.0, Unit::Sec, 0),
    PhyDamp => lin("phy.damp", "Damping", 0.0, 1.0, 0.4, Unit::None, 1),
    PhyBright => lin("phy.bright", "Brightness", 0.0, 1.0, 0.6, Unit::None, 1),
    PhyPos => lin("phy.pos", "Excite Position", 0.02, 0.5, 0.2, Unit::None, 1),
    PhyPressure => lin("phy.pressure", "Pressure", 0.0, 1.0, 0.5, Unit::None, 2),
    PhyNoise => lin("phy.noise", "Breath Noise", 0.0, 1.0, 0.1, Unit::None, 2),
    PhySpeed => lin("phy.speed", "Bow Speed / Breath", 0.0, 1.0, 0.6, Unit::None, 2),
    MdSet => choice("md.set", "Modal Set", MODAL_SETS, 0),
    MdModes => int("md.modes", "Modes", 1, 16, 12, Unit::None),
    MdStretch => lin("md.stretch", "Mode Stretch", -0.5, 0.5, 0.0, Unit::None, 1),
    MdStrike => lin("md.strike", "Strike Hardness", 0.0, 1.0, 0.7, Unit::None, 0),
    MdBow => lin("md.bow", "Continuous Excitation", 0.0, 1.0, 0.0, Unit::None, 2),
    // ---- cinematic generators ----
    CineKind => choice("cine.kind", "Generator", CINE_KINDS, 0),
    CineSync => choice("cine.sync", "Length Mode", SEC_BEATS, 0),
    CineLen => log("cine.len", "Length", 0.1, 30.0, 4.0, Unit::Sec, 0),
    CineBeats => lin("cine.beats", "Length (beats)", 0.25, 64.0, 4.0, Unit::Beats, 0),
    CineTone => lin("cine.tone", "Tone", 0.0, 1.0, 0.5, Unit::None, 2),
    CineNoise => lin("cine.noise", "Noise Mix", 0.0, 1.0, 0.5, Unit::None, 2),
    CineSpan => lin("cine.span", "Sweep Span", 0.0, 96.0, 48.0, Unit::Semi, 0),
    CineCurve => lin("cine.curve", "Curve", 0.0, 1.0, 0.5, Unit::None, 0),
    CineRate => int("cine.rate", "Glitch Rate", 1, 17, 3, Unit::None),
    CineDrive => lin("cine.drive", "Drive", 0.0, 1.0, 0.3, Unit::None, 2),
    CineWidth => lin("cine.width", "Width", 0.0, 1.0, 0.8, Unit::None, 2),
    CineOneshot => choice("cine.oneshot", "One Shot", OFF_ON, 1),
    // ---- filters ----
    F1Type => choice("f1.type", "Filter Type", FILTER_TYPES, 1),
    F1Cut => log("f1.cutoff", "Cutoff", 16.0, 20000.0, 18000.0, Unit::Hz, 1),
    F1Res => lin("f1.res", "Resonance", 0.0, 1.0, 0.1, Unit::None, 1),
    F1Drive => lin("f1.drive", "Drive", 0.0, 1.0, 0.0, Unit::None, 1),
    F1EnvAmt => lin("f1.env", "Env Amount", -8.0, 8.0, 0.0, Unit::None, 1),
    F1Key => lin("f1.keytrack", "Key Tracking", 0.0, 1.5, 0.0, Unit::None, 0),
    F1Vel => lin("f1.vel", "Velocity Amount", -4.0, 4.0, 0.0, Unit::None, 0),
    F1Vowel => lin("f1.vowel", "Vowel", 0.0, 4.0, 0.0, Unit::None, 2),
    F1Gender => lin("f1.gender", "Formant Shift", -1.0, 1.0, 0.0, Unit::None, 2),
    F2Type => choice("f2.type", "Filter 2 Type", FILTER2_TYPES, 0),
    F2Cut => log("f2.cutoff", "Filter 2 Cutoff", 16.0, 20000.0, 400.0, Unit::Hz, 1),
    F2Res => lin("f2.res", "Filter 2 Resonance", 0.0, 1.0, 0.1, Unit::None, 1),
    F2Key => lin("f2.keytrack", "Filter 2 Key Tracking", 0.0, 1.5, 0.0, Unit::None, 0),
    // ---- envelopes ----
    AmpA => log("amp.a", "Amp Attack", 0.001, 30.0, 0.005, Unit::Sec, 0),
    AmpD => log("amp.d", "Amp Decay", 0.001, 30.0, 0.3, Unit::Sec, 0),
    AmpS => lin("amp.s", "Amp Sustain", 0.0, 1.0, 0.8, Unit::None, 0),
    AmpR => log("amp.r", "Amp Release", 0.001, 30.0, 0.3, Unit::Sec, 0),
    AmpCurve => lin("amp.curve", "Amp Curve", -1.0, 1.0, 0.0, Unit::None, 0),
    E2A => log("e2.a", "Env2 Attack", 0.001, 30.0, 0.005, Unit::Sec, 0),
    E2D => log("e2.d", "Env2 Decay", 0.001, 30.0, 0.4, Unit::Sec, 0),
    E2S => lin("e2.s", "Env2 Sustain", 0.0, 1.0, 0.3, Unit::None, 0),
    E2R => log("e2.r", "Env2 Release", 0.001, 30.0, 0.4, Unit::Sec, 0),
    E3T1 => log("e3.t1", "Env3 Time 1", 0.001, 30.0, 0.2, Unit::Sec, 0),
    E3T2 => log("e3.t2", "Env3 Time 2", 0.001, 30.0, 0.2, Unit::Sec, 0),
    E3T3 => log("e3.t3", "Env3 Time 3", 0.001, 30.0, 0.2, Unit::Sec, 0),
    E3T4 => log("e3.t4", "Env3 Time 4", 0.001, 30.0, 0.2, Unit::Sec, 0),
    E3T5 => log("e3.t5", "Env3 Time 5", 0.001, 30.0, 0.2, Unit::Sec, 0),
    E3T6 => log("e3.t6", "Env3 Time 6", 0.001, 30.0, 0.2, Unit::Sec, 0),
    E3L1 => lin("e3.l1", "Env3 Level 1", 0.0, 1.0, 1.0, Unit::None, 0),
    E3L2 => lin("e3.l2", "Env3 Level 2", 0.0, 1.0, 0.5, Unit::None, 0),
    E3L3 => lin("e3.l3", "Env3 Level 3", 0.0, 1.0, 0.8, Unit::None, 0),
    E3L4 => lin("e3.l4", "Env3 Level 4", 0.0, 1.0, 0.3, Unit::None, 0),
    E3L5 => lin("e3.l5", "Env3 Level 5", 0.0, 1.0, 0.6, Unit::None, 0),
    E3L6 => lin("e3.l6", "Env3 Level 6", 0.0, 1.0, 0.2, Unit::None, 0),
    E3Sus => int("e3.sus", "Env3 Sustain Stage", 0, 6, 6, Unit::None),
    E3LoopStart => int("e3.loop_start", "Env3 Loop Start", 1, 6, 1, Unit::None),
    E3LoopEnd => int("e3.loop_end", "Env3 Loop End", 1, 6, 6, Unit::None),
    E3Loop => choice("e3.loop", "Env3 Loop", OFF_ON, 0),
    E3Rel => log("e3.r", "Env3 Release", 0.001, 30.0, 0.5, Unit::Sec, 0),
    // ---- LFOs ----
    Lfo1Shape => choice("lfo1.shape", "LFO1 Shape", LFO_SHAPES, 0),
    Lfo1Rate => log("lfo1.rate", "LFO1 Rate", 0.01, 50.0, 2.0, Unit::Hz, 2),
    Lfo1Sync => int("lfo1.sync", "LFO1 Sync", 0, 17, 0, Unit::None),
    Lfo1Phase => lin("lfo1.phase", "LFO1 Phase", 0.0, 1.0, 0.0, Unit::None, 0),
    Lfo1Fade => lin("lfo1.fade", "LFO1 Fade-in", 0.0, 10.0, 0.0, Unit::Sec, 0),
    Lfo1Key => choice("lfo1.key", "LFO1 Retrigger", FREE_KEY, 1),
    Lfo1Bi => choice("lfo1.polarity", "LFO1 Polarity", UNI_BI, 1),
    Lfo2Shape => choice("lfo2.shape", "LFO2 Shape", LFO_SHAPES, 0),
    Lfo2Rate => log("lfo2.rate", "LFO2 Rate", 0.01, 50.0, 0.5, Unit::Hz, 2),
    Lfo2Sync => int("lfo2.sync", "LFO2 Sync", 0, 17, 0, Unit::None),
    Lfo2Phase => lin("lfo2.phase", "LFO2 Phase", 0.0, 1.0, 0.0, Unit::None, 0),
    Lfo2Fade => lin("lfo2.fade", "LFO2 Fade-in", 0.0, 10.0, 0.0, Unit::Sec, 0),
    Lfo2Key => choice("lfo2.key", "LFO2 Retrigger", FREE_KEY, 1),
    Lfo2Bi => choice("lfo2.polarity", "LFO2 Polarity", UNI_BI, 1),
    Lfo3Shape => choice("lfo3.shape", "LFO3 Shape", LFO_SHAPES, 1),
    Lfo3Rate => log("lfo3.rate", "LFO3 Rate", 0.01, 50.0, 0.1, Unit::Hz, 2),
    Lfo3Sync => int("lfo3.sync", "LFO3 Sync", 0, 17, 0, Unit::None),
    Lfo3Phase => lin("lfo3.phase", "LFO3 Phase", 0.0, 1.0, 0.0, Unit::None, 0),
    Lfo3Fade => lin("lfo3.fade", "LFO3 Fade-in", 0.0, 10.0, 0.0, Unit::Sec, 0),
    Lfo3Key => choice("lfo3.key", "LFO3 Retrigger", FREE_KEY, 0),
    Lfo3Bi => choice("lfo3.polarity", "LFO3 Polarity", UNI_BI, 1),
}

param_table! { G, GLOBAL_PARAMS, NG;
    MasterGain => lin("master.gain", "Master Gain", 0.0, 2.0, 0.8, Unit::None, 2),
    Ceiling => lin("master.ceiling", "Limiter Ceiling", -12.0, 0.0, -0.3, Unit::Db, 0),
    A4 => lin("master.a4", "A4 Reference", 400.0, 480.0, 440.0, Unit::Hz, 0),
    Bpm => lin("master.bpm", "Tempo", 20.0, 300.0, 100.0, Unit::None, 0),
    Polyphony => int("master.polyphony", "Polyphony", 1, 128, 64, Unit::None),
    Steal => choice("master.steal", "Voice Steal", STEAL_MODES, 2),
    KsOn => choice("ks.enable", "Keyswitches", OFF_ON, 1),
    KsBase => int("ks.base", "Keyswitch Base Note", 0, 120, 24, Unit::None),
    Macro1 => lin("macro.tension", "Tension", 0.0, 1.0, 0.0, Unit::None, 3),
    Macro2 => lin("macro.intensity", "Intensity", 0.0, 1.0, 0.0, Unit::None, 3),
    Macro3 => lin("macro.darkness", "Darkness", 0.0, 1.0, 0.0, Unit::None, 3),
    Macro4 => lin("macro.space", "Space", 0.0, 1.0, 0.0, Unit::None, 3),
    Macro5 => lin("macro.motion", "Motion", 0.0, 1.0, 0.0, Unit::None, 3),
    Macro6 => lin("macro.weight", "Weight", 0.0, 1.0, 0.0, Unit::None, 3),
    Macro7 => lin("macro.grit", "Grit", 0.0, 1.0, 0.0, Unit::None, 3),
    Macro8 => lin("macro.evolve", "Evolve", 0.0, 1.0, 0.0, Unit::None, 3),
    // reverb
    RevReturn => lin("rev.return", "Reverb Return", 0.0, 2.0, 0.6, Unit::None, 2),
    RevPre => lin("rev.predelay", "Pre-delay", 0.0, 500.0, 25.0, Unit::Ms, 2),
    RevSize => lin("rev.size", "Size", 0.0, 1.0, 0.7, Unit::None, 4),
    RevDecay => log("rev.decay", "Decay (RT60)", 0.2, 60.0, 6.0, Unit::Sec, 4),
    RevDamp => lin("rev.damp", "HF Damping", 0.0, 1.0, 0.4, Unit::None, 3),
    RevLow => log("rev.lowcut", "Low Cut", 20.0, 1000.0, 60.0, Unit::Hz, 3),
    RevDiff => lin("rev.diffusion", "Diffusion", 0.0, 1.0, 0.7, Unit::None, 3),
    RevModDepth => lin("rev.mod_depth", "Modulation Depth", 0.0, 1.0, 0.3, Unit::None, 3),
    RevModRate => log("rev.mod_rate", "Modulation Rate", 0.05, 5.0, 0.4, Unit::Hz, 3),
    RevShimmer => lin("rev.shimmer", "Shimmer", 0.0, 1.0, 0.0, Unit::None, 3),
    RevFreeze => choice("rev.freeze", "Freeze", OFF_ON, 0),
    RevWidth => lin("rev.width", "Width", 0.0, 1.0, 1.0, Unit::None, 2),
    // delay
    DlyReturn => lin("dly.return", "Delay Return", 0.0, 2.0, 0.5, Unit::None, 2),
    DlyTime => log("dly.time", "Delay Time", 1.0, 2000.0, 375.0, Unit::Ms, 3),
    DlySync => int("dly.sync", "Delay Sync", 0, 17, 0, Unit::None),
    DlyFb => lin("dly.feedback", "Feedback", 0.0, 0.95, 0.4, Unit::None, 2),
    DlyMode => choice("dly.mode", "Delay Mode", DELAY_MODES, 1),
    DlyDamp => log("dly.damp", "Damping (LP)", 200.0, 20000.0, 6000.0, Unit::Hz, 2),
    DlyHp => log("dly.hp", "Low Cut (HP)", 20.0, 2000.0, 80.0, Unit::Hz, 2),
    DlyMod => lin("dly.mod", "Modulation", 0.0, 1.0, 0.1, Unit::None, 2),
    DlySat => lin("dly.sat", "Feedback Saturation", 0.0, 1.0, 0.2, Unit::None, 2),
    DlyToRev => lin("dly.to_rev", "Delay to Reverb", 0.0, 1.0, 0.3, Unit::None, 2),
    // chorus (send)
    ChReturn => lin("chorus.return", "Chorus Return", 0.0, 2.0, 0.0, Unit::None, 2),
    ChRate => log("chorus.rate", "Chorus Rate", 0.05, 8.0, 0.6, Unit::Hz, 2),
    ChDepth => lin("chorus.depth", "Chorus Depth", 0.0, 1.0, 0.5, Unit::None, 2),
    ChVoices => int("chorus.voices", "Chorus Voices", 2, 6, 4, Unit::None),
    ChDelay => lin("chorus.delay", "Chorus Delay", 5.0, 40.0, 15.0, Unit::Ms, 2),
    ChSpread => lin("chorus.spread", "Chorus Spread", 0.0, 1.0, 1.0, Unit::None, 2),
    // flanger / phaser inserts
    FlMix => lin("flanger.mix", "Flanger Mix", 0.0, 1.0, 0.0, Unit::None, 2),
    FlRate => log("flanger.rate", "Flanger Rate", 0.02, 10.0, 0.25, Unit::Hz, 2),
    FlDepth => lin("flanger.depth", "Flanger Depth", 0.0, 1.0, 0.6, Unit::None, 2),
    FlFb => lin("flanger.feedback", "Flanger Feedback", -0.95, 0.95, 0.5, Unit::None, 2),
    FlDelay => lin("flanger.delay", "Flanger Delay", 0.2, 10.0, 2.0, Unit::Ms, 2),
    PhMix => lin("phaser.mix", "Phaser Mix", 0.0, 1.0, 0.0, Unit::None, 2),
    PhRate => log("phaser.rate", "Phaser Rate", 0.02, 10.0, 0.3, Unit::Hz, 2),
    PhDepth => lin("phaser.depth", "Phaser Depth", 0.0, 1.0, 0.7, Unit::None, 2),
    PhFb => lin("phaser.feedback", "Phaser Feedback", 0.0, 0.95, 0.4, Unit::None, 2),
    PhCenter => log("phaser.center", "Phaser Centre", 100.0, 4000.0, 800.0, Unit::Hz, 2),
    PhStages => int("phaser.stages", "Phaser Stages", 2, 12, 6, Unit::None),
    // saturation / bitcrush
    SatDrive => lin("sat.drive", "Drive", 0.0, 1.0, 0.0, Unit::None, 2),
    SatMode => choice("sat.mode", "Saturation Mode", SAT_MODES, 0),
    SatTone => lin("sat.tone", "Tone", 0.0, 1.0, 0.5, Unit::None, 2),
    SatMix => lin("sat.mix", "Saturation Mix", 0.0, 1.0, 1.0, Unit::None, 2),
    SatOut => lin("sat.out", "Saturation Output", -12.0, 6.0, 0.0, Unit::Db, 2),
    BitBits => lin("bit.bits", "Bit Depth", 1.0, 16.0, 16.0, Unit::None, 2),
    BitRate => lin("bit.rate", "Rate Reduction", 1.0, 64.0, 1.0, Unit::None, 2),
    BitMix => lin("bit.mix", "Crusher Mix", 0.0, 1.0, 0.0, Unit::None, 2),
    // EQ
    Eq1Type => choice("eq1.type", "EQ1 Type", EQ_TYPES, 0),
    Eq1Freq => log("eq1.freq", "EQ1 Freq", 20.0, 20000.0, 100.0, Unit::Hz, 2),
    Eq1Gain => lin("eq1.gain", "EQ1 Gain", -18.0, 18.0, 0.0, Unit::Db, 2),
    Eq1Q => log("eq1.q", "EQ1 Q", 0.2, 10.0, 0.7, Unit::None, 2),
    Eq2Type => choice("eq2.type", "EQ2 Type", EQ_TYPES, 1),
    Eq2Freq => log("eq2.freq", "EQ2 Freq", 20.0, 20000.0, 400.0, Unit::Hz, 2),
    Eq2Gain => lin("eq2.gain", "EQ2 Gain", -18.0, 18.0, 0.0, Unit::Db, 2),
    Eq2Q => log("eq2.q", "EQ2 Q", 0.2, 10.0, 1.0, Unit::None, 2),
    Eq3Type => choice("eq3.type", "EQ3 Type", EQ_TYPES, 1),
    Eq3Freq => log("eq3.freq", "EQ3 Freq", 20.0, 20000.0, 2500.0, Unit::Hz, 2),
    Eq3Gain => lin("eq3.gain", "EQ3 Gain", -18.0, 18.0, 0.0, Unit::Db, 2),
    Eq3Q => log("eq3.q", "EQ3 Q", 0.2, 10.0, 1.0, Unit::None, 2),
    Eq4Type => choice("eq4.type", "EQ4 Type", EQ_TYPES, 2),
    Eq4Freq => log("eq4.freq", "EQ4 Freq", 20.0, 20000.0, 8000.0, Unit::Hz, 2),
    Eq4Gain => lin("eq4.gain", "EQ4 Gain", -18.0, 18.0, 0.0, Unit::Db, 2),
    Eq4Q => log("eq4.q", "EQ4 Q", 0.2, 10.0, 0.7, Unit::None, 2),
    // dynamics
    TrAttack => lin("trans.attack", "Transient Attack", -1.0, 1.0, 0.0, Unit::None, 2),
    TrSustain => lin("trans.sustain", "Transient Sustain", -1.0, 1.0, 0.0, Unit::None, 2),
    CompThresh => lin("comp.threshold", "Comp Threshold", -60.0, 0.0, 0.0, Unit::Db, 2),
    CompRatio => lin("comp.ratio", "Comp Ratio", 1.0, 20.0, 1.0, Unit::Ratio, 2),
    CompAttack => log("comp.attack", "Comp Attack", 0.1, 200.0, 10.0, Unit::Ms, 0),
    CompRelease => log("comp.release", "Comp Release", 10.0, 2000.0, 150.0, Unit::Ms, 0),
    CompMakeup => lin("comp.makeup", "Comp Makeup", 0.0, 24.0, 0.0, Unit::Db, 2),
    CompMix => lin("comp.mix", "Comp Mix", 0.0, 1.0, 1.0, Unit::None, 2),
    CompKnee => lin("comp.knee", "Comp Knee", 0.0, 24.0, 6.0, Unit::Db, 0),
    // auto-pan / tremolo
    PanDepth => lin("pan.depth", "Auto-pan Depth", 0.0, 1.0, 0.0, Unit::None, 2),
    PanRate => log("pan.rate", "Auto-pan Rate", 0.05, 20.0, 1.0, Unit::Hz, 2),
    PanSync => int("pan.sync", "Auto-pan Sync", 0, 17, 0, Unit::None),
    PanShape => choice("pan.shape", "Auto-pan Shape", PAN_SHAPES, 0),
    PanMode => choice("pan.mode", "Auto-pan Mode", PAN_MODES, 0),
    // stereo
    WidthAmt => lin("width.amount", "Stereo Width", 0.0, 2.0, 1.0, Unit::None, 2),
    WidthBass => lin("width.bass_mono", "Bass Mono Freq", 0.0, 400.0, 0.0, Unit::Hz, 0),
    // arpeggiator / pulse sequencer
    ArpOn => choice("arp.mode_on", "Sequencer", ARP_ONOFF, 0),
    ArpMode => choice("arp.pattern", "Arp Pattern", ARP_MODES, 0),
    ArpRate => int("arp.rate", "Arp Rate", 1, 17, 3, Unit::None),
    ArpOct => int("arp.octaves", "Arp Octaves", 1, 4, 1, Unit::None),
    ArpGate => lin("arp.gate", "Arp Gate", 0.05, 1.0, 0.6, Unit::None, 0),
    ArpSwing => lin("arp.swing", "Arp Swing", 0.0, 0.75, 0.0, Unit::None, 0),
    ArpSteps => int("arp.steps", "Arp Steps", 1, 16, 16, Unit::None),
    ArpLatch => choice("arp.latch", "Arp Latch", OFF_ON, 0),
    ArpHuman => lin("arp.humanize", "Arp Humanize", 0.0, 1.0, 0.0, Unit::None, 0),
    ArpVel => int("arp.velocity", "Arp Fixed Velocity", 0, 127, 0, Unit::None),
    // insert bypasses (on by default: a preset that sets an effect's amount hears it) and routing
    SatOn => choice("sat.on", "Drive On", OFF_ON, 1),
    BitOn => choice("bit.on", "Crusher On", OFF_ON, 1),
    EqOn => choice("eq.on", "EQ On", OFF_ON, 1),
    TrOn => choice("trans.on", "Transient Shaper On", OFF_ON, 1),
    FlOn => choice("flanger.on", "Flanger On", OFF_ON, 1),
    PhOn => choice("phaser.on", "Phaser On", OFF_ON, 1),
    PanOn => choice("pan.on", "Auto-pan On", OFF_ON, 1),
    CompOn => choice("comp.on", "Compressor On", OFF_ON, 1),
    CompPos => choice("comp.pos", "Compressor Position", COMP_POS, 0),
}

pub fn layer_param_index(id: &str) -> Option<usize> {
    LAYER_PARAMS.iter().position(|p| p.id == id)
}

pub fn global_param_index(id: &str) -> Option<usize> {
    GLOBAL_PARAMS.iter().position(|p| p.id == id)
}

pub fn layer_defaults() -> [f32; NL] {
    let mut a = [0.0; NL];
    for (i, p) in LAYER_PARAMS.iter().enumerate() {
        a[i] = p.def;
    }
    a
}

pub fn global_defaults() -> [f32; NG] {
    let mut a = [0.0; NG];
    for (i, p) in GLOBAL_PARAMS.iter().enumerate() {
        a[i] = p.def;
    }
    a
}

/// Modulation sources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Src {
    None = 0,
    AmpEnv,
    Env2,
    Env3,
    Lfo1,
    Lfo2,
    Lfo3,
    Velocity,
    Key,
    Aftertouch,
    ModWheel,
    Expression,
    PitchBend,
    Slide,
    Pressure,
    Random,
    Macro1,
    Macro2,
    Macro3,
    Macro4,
    Macro5,
    Macro6,
    Macro7,
    Macro8,
    Const,
}

pub const NSRC: usize = 25;

pub const SRC_NAMES: [&str; NSRC] = [
    "none",
    "amp_env",
    "env2",
    "env3",
    "lfo1",
    "lfo2",
    "lfo3",
    "velocity",
    "key",
    "aftertouch",
    "modwheel",
    "expression",
    "pitchbend",
    "slide",
    "pressure",
    "random",
    "macro1",
    "macro2",
    "macro3",
    "macro4",
    "macro5",
    "macro6",
    "macro7",
    "macro8",
    "const",
];

impl Src {
    pub fn from_index(i: usize) -> Src {
        const ALL: [Src; NSRC] = [
            Src::None,
            Src::AmpEnv,
            Src::Env2,
            Src::Env3,
            Src::Lfo1,
            Src::Lfo2,
            Src::Lfo3,
            Src::Velocity,
            Src::Key,
            Src::Aftertouch,
            Src::ModWheel,
            Src::Expression,
            Src::PitchBend,
            Src::Slide,
            Src::Pressure,
            Src::Random,
            Src::Macro1,
            Src::Macro2,
            Src::Macro3,
            Src::Macro4,
            Src::Macro5,
            Src::Macro6,
            Src::Macro7,
            Src::Macro8,
            Src::Const,
        ];
        ALL.get(i).copied().unwrap_or(Src::None)
    }
    pub fn from_name(n: &str) -> Option<Src> {
        SRC_NAMES
            .iter()
            .position(|s| s.eq_ignore_ascii_case(n))
            .map(Src::from_index)
    }
    pub fn name(self) -> &'static str {
        SRC_NAMES[self as usize]
    }
}

/// Curve applied to a source value before it is scaled by the slot amount.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Curve {
    Linear = 0,
    Exp,
    Log,
    SCurve,
    Invert,
    Abs,
}

pub const CURVE_NAMES: [&str; 6] = ["linear", "exp", "log", "scurve", "invert", "abs"];

impl Curve {
    pub fn from_index(i: usize) -> Curve {
        match i {
            1 => Curve::Exp,
            2 => Curve::Log,
            3 => Curve::SCurve,
            4 => Curve::Invert,
            5 => Curve::Abs,
            _ => Curve::Linear,
        }
    }
    pub fn from_name(n: &str) -> Option<Curve> {
        CURVE_NAMES
            .iter()
            .position(|s| s.eq_ignore_ascii_case(n))
            .map(Curve::from_index)
    }
    #[inline]
    pub fn apply(self, x: f32) -> f32 {
        match self {
            Curve::Linear => x,
            Curve::Exp => x * x.abs(),
            Curve::Log => x.signum() * x.abs().sqrt(),
            Curve::SCurve => {
                let a = x.clamp(-1.0, 1.0);
                a.signum() * crate::util::smoothstep(a.abs())
            }
            Curve::Invert => -x,
            Curve::Abs => x.abs(),
        }
    }
}

pub const NSLOTS: usize = 16;

/// Mod-matrix slots are evaluated per voice, so layer-bus parameters (level, pan, sends) and
/// note-selection parameters (key/velocity ranges, articulation mask, voice mode) cannot be
/// targets. (Per-voice loudness is available as `amp.gain`; CC11 scales every voice already.)
pub fn is_modulatable(layer_param: usize) -> bool {
    !matches!(
        layer_param,
        i if i == L::Level as usize
            || i == L::Pan as usize
            || i == L::SendRev as usize
            || i == L::SendDly as usize
            || i == L::SendCho as usize
            || i == L::KeyLo as usize
            || i == L::KeyHi as usize
            || i == L::VelLo as usize
            || i == L::VelHi as usize
            || i == L::ArtMask as usize
            || i == L::VoiceMode as usize
    )
}

/// One modulation matrix slot: any source to any layer parameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModSlot {
    pub src: Src,
    pub via: Src,
    pub dst: u16,
    pub amount: f32,
    pub curve: Curve,
}

impl Default for ModSlot {
    fn default() -> Self {
        ModSlot {
            src: Src::None,
            via: Src::None,
            dst: 0,
            amount: 0.0,
            curve: Curve::Linear,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_unique_and_defaults_in_range() {
        for table in [&LAYER_PARAMS[..], &GLOBAL_PARAMS[..]] {
            for (i, p) in table.iter().enumerate() {
                assert!(p.min < p.max, "{}", p.id);
                assert!(p.def >= p.min && p.def <= p.max, "default of {}", p.id);
                if p.scale == Scale::Log {
                    assert!(p.min > 0.0, "{}", p.id);
                }
                for (j, q) in table.iter().enumerate() {
                    if i != j {
                        assert_ne!(p.id, q.id);
                    }
                }
            }
        }
        const { assert!(NL > 150 && NG > 100) };
    }

    #[test]
    fn norm_roundtrip() {
        for p in LAYER_PARAMS.iter().chain(GLOBAL_PARAMS.iter()) {
            let v = p.def;
            let r = p.denorm(p.norm(v));
            let tol = (p.max - p.min).abs() * 1e-4 + 1e-5;
            assert!((r - v).abs() <= tol, "{} {} {}", p.id, v, r);
        }
    }

    #[test]
    fn src_names_roundtrip() {
        for i in 0..NSRC {
            let s = Src::from_index(i);
            assert_eq!(Src::from_name(s.name()), Some(s));
        }
    }

    #[test]
    fn div_tables_match() {
        assert_eq!(DIV_NAMES.len(), DIV_BEATS.len());
    }
}
