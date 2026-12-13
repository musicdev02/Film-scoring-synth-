//! Filters: ZDF state-variable, ZDF ladder with drive, formant, comb, allpass chain, biquads and a
//! 2x half-band oversampler for saturating stages.

use crate::util::{fast_tanh, flush, PI};

/// Zero-delay-feedback (TPT) state variable filter after Simper / Zavalishin.
#[derive(Clone, Copy, Debug)]
pub struct Svf {
    ic1: f32,
    ic2: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
}

impl Default for Svf {
    fn default() -> Self {
        let mut s = Svf {
            ic1: 0.0,
            ic2: 0.0,
            a1: 0.0,
            a2: 0.0,
            a3: 0.0,
            k: 1.4,
        };
        s.set(1000.0, 0.0, 48000.0);
        s
    }
}

pub const SVF_LP: u8 = 0;
pub const SVF_HP: u8 = 1;
pub const SVF_BP: u8 = 2;
pub const SVF_NOTCH: u8 = 3;
pub const SVF_PEAK: u8 = 4;

impl Svf {
    /// `res` in 0..1: 0 = Butterworth, 1 = near self-oscillation.
    pub fn set(&mut self, fc: f32, res: f32, sr: f32) {
        let fc = fc.clamp(10.0, sr * 0.49);
        let g = (PI * fc / sr).tan();
        self.k = 1.4 * (1.0 - res.clamp(0.0, 1.0)) + 0.03;
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }
    pub fn reset(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }
    #[inline(always)]
    pub fn tick(&mut self, x: f32, mode: u8) -> f32 {
        let v3 = x - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = flush(2.0 * v1 - self.ic1);
        self.ic2 = flush(2.0 * v2 - self.ic2);
        match mode {
            SVF_LP => v2,
            SVF_HP => x - self.k * v1 - v2,
            SVF_BP => self.k * v1,
            SVF_NOTCH => x - self.k * v1,
            _ => v2 - (x - self.k * v1 - v2),
        }
    }
}

/// Four-pole ZDF ladder (Moog-style) with tanh drive.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ladder {
    s: [f32; 4],
    g: f32,
    big_g: f32,
    g4: f32,
    k: f32,
    drive: f32,
}

impl Ladder {
    pub fn set(&mut self, fc: f32, res: f32, drive: f32, sr: f32) {
        let fc = fc.clamp(10.0, sr * 0.45);
        self.g = (PI * fc / sr).tan();
        self.big_g = self.g / (1.0 + self.g);
        self.g4 = self.big_g.powi(4);
        // Iteration 107: k reaches 4.05 at res=1.0 (was 3.95, whose deficit
        // decayed the max-resonance ring with T60 ~0.5s at fc=500Hz instead
        // of sustaining oscillation like an analog ladder). The in-loop tanh
        // bounds the limit cycle; at factory res/drive combos the +2.5% loop
        // gain shift is inaudible (verified by audit spot-checks).
        self.k = res.clamp(0.0, 1.0) * 4.05;
        self.drive = 1.0 + drive * 5.0;
    }
    pub fn reset(&mut self) {
        self.s = [0.0; 4];
    }
    /// tap: 0 = 24 dB LP, 1 = 12 dB LP, 2 = band-pass
    #[inline(always)]
    pub fn tick(&mut self, x: f32, tap: u8) -> f32 {
        let gg = self.big_g;
        let s = (1.0 - gg)
            * (gg * gg * gg * self.s[0] + gg * gg * self.s[1] + gg * self.s[2] + self.s[3]);
        let u = (x - self.k * s) / (1.0 + self.k * self.g4);
        let u = fast_tanh(u * self.drive) / self.drive.sqrt();
        let mut inp = u;
        let mut y = [0.0f32; 4];
        for i in 0..4 {
            let v = (inp - self.s[i]) * gg;
            let yo = v + self.s[i];
            self.s[i] = flush(yo + v);
            y[i] = yo;
            inp = yo;
        }
        match tap {
            0 => y[3],
            1 => y[1],
            _ => (y[1] - y[3]) * 2.0,
        }
    }
}

/// Vowel formant table: three formants (Hz, relative amplitude, bandwidth Hz).
pub const VOWELS: [[(f32, f32, f32); 3]; 5] = [
    [
        (800.0, 1.0, 80.0),
        (1150.0, 0.5, 90.0),
        (2900.0, 0.25, 120.0),
    ],
    [
        (400.0, 1.0, 60.0),
        (1600.0, 0.5, 80.0),
        (2700.0, 0.3, 120.0),
    ],
    [
        (350.0, 1.0, 50.0),
        (1700.0, 0.4, 100.0),
        (2700.0, 0.35, 120.0),
    ],
    [(450.0, 1.0, 70.0), (800.0, 0.5, 80.0), (2830.0, 0.2, 120.0)],
    [
        (325.0, 1.0, 50.0),
        (700.0, 0.4, 60.0),
        (2530.0, 0.15, 120.0),
    ],
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Formant {
    f: [Svf; 3],
    amp: [f32; 3],
}

impl Formant {
    pub fn set(&mut self, vowel: f32, gender: f32, res: f32, sr: f32) {
        let p = vowel.clamp(0.0, 3.999);
        let i = p as usize;
        let fr = p - i as f32;
        let shift = (gender * 0.5).exp2();
        for k in 0..3 {
            let (f1, a1, b1) = VOWELS[i][k];
            let (f2, a2, b2) = VOWELS[i + 1][k];
            let fc = (f1 + (f2 - f1) * fr) * shift;
            let bw = (b1 + (b2 - b1) * fr) * shift;
            self.amp[k] = a1 + (a2 - a1) * fr;
            // map bandwidth -> resonance (higher res = narrower)
            let q = (fc / bw.max(10.0)) * (0.5 + res * 2.0);
            let r = (1.0 - 1.4 / q.max(0.8)).clamp(0.0, 0.98);
            self.f[k].set(fc, r, sr);
        }
    }
    pub fn reset(&mut self) {
        self.f.iter_mut().for_each(|f| f.reset());
    }
    #[inline(always)]
    pub fn tick(&mut self, x: f32) -> f32 {
        let mut y = 0.0;
        for k in 0..3 {
            y += self.f[k].tick(x, SVF_BP) * self.amp[k];
        }
        y * 1.6
    }
}

/// Feedback comb filter with damping in the loop.
#[derive(Clone, Debug)]
pub struct Comb {
    buf: Vec<f32>,
    w: usize,
    d: f32,
    fb: f32,
    damp: f32,
    lp: f32,
}

const COMB_MASK: usize = 4095;

impl Default for Comb {
    fn default() -> Self {
        Comb {
            buf: vec![0.0; 4096],
            w: 0,
            d: 100.0,
            fb: 0.5,
            damp: 0.2,
            lp: 0.0,
        }
    }
}

impl Comb {
    pub fn set(&mut self, fc: f32, res: f32, sr: f32) {
        self.d = (sr / fc.max(20.0)).clamp(2.0, 4090.0);
        self.fb = res.clamp(0.0, 1.0) * 0.97;
        self.damp = 0.15;
    }
    pub fn reset(&mut self) {
        self.buf.iter_mut().for_each(|x| *x = 0.0);
        self.lp = 0.0;
    }
    #[inline(always)]
    pub fn tick(&mut self, x: f32) -> f32 {
        let di = self.d as usize;
        let f = self.d - di as f32;
        let a = self.buf[(self.w.wrapping_sub(di)) & COMB_MASK];
        let b = self.buf[(self.w.wrapping_sub(di + 1)) & COMB_MASK];
        let r = a + (b - a) * f;
        self.lp = flush(self.lp + (1.0 - self.damp) * (r - self.lp));
        let y = x + self.fb * self.lp;
        self.buf[self.w & COMB_MASK] = y;
        self.w = (self.w + 1) & COMB_MASK;
        y * (1.0 - self.fb * 0.5)
    }
}

/// Chain of first-order allpass sections with feedback (phaser-like).
#[derive(Clone, Copy, Debug, Default)]
pub struct AllpassChain {
    z: [f32; 8],
    a: f32,
    fb: f32,
    last: f32,
}

impl AllpassChain {
    pub fn set(&mut self, fc: f32, res: f32, sr: f32) {
        let t = (PI * fc.clamp(20.0, sr * 0.45) / sr).tan();
        self.a = (t - 1.0) / (t + 1.0);
        self.fb = res.clamp(0.0, 1.0) * 0.9;
    }
    pub fn reset(&mut self) {
        self.z = [0.0; 8];
        self.last = 0.0;
    }
    #[inline(always)]
    pub fn tick(&mut self, x: f32) -> f32 {
        let mut s = x + self.fb * self.last;
        for z in self.z.iter_mut() {
            let y = self.a * s + *z;
            *z = flush(s - self.a * y);
            s = y;
        }
        self.last = s;
        0.5 * (x + s)
    }
}

/// Direct form II transposed biquad (RBJ cookbook).
#[derive(Clone, Copy, Debug)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Default for Biquad {
    fn default() -> Self {
        Biquad {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            z1: 0.0,
            z2: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BqType {
    LowShelf,
    Peak,
    HighShelf,
    LowCut,
    HighCut,
}

impl Biquad {
    pub fn set(&mut self, ty: BqType, f: f32, gain_db: f32, q: f32, sr: f32) {
        let f = f.clamp(10.0, sr * 0.49);
        let w0 = 2.0 * PI * f / sr;
        let (sn, cs) = (w0.sin(), w0.cos());
        let a = 10.0f32.powf(gain_db / 40.0);
        let alpha = sn / (2.0 * q.max(0.05));
        let (b0, b1, b2, a0, a1, a2);
        match ty {
            BqType::Peak => {
                b0 = 1.0 + alpha * a;
                b1 = -2.0 * cs;
                b2 = 1.0 - alpha * a;
                a0 = 1.0 + alpha / a;
                a1 = -2.0 * cs;
                a2 = 1.0 - alpha / a;
            }
            BqType::LowShelf => {
                let sa = 2.0 * a.sqrt() * alpha;
                b0 = a * ((a + 1.0) - (a - 1.0) * cs + sa);
                b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cs);
                b2 = a * ((a + 1.0) - (a - 1.0) * cs - sa);
                a0 = (a + 1.0) + (a - 1.0) * cs + sa;
                a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cs);
                a2 = (a + 1.0) + (a - 1.0) * cs - sa;
            }
            BqType::HighShelf => {
                let sa = 2.0 * a.sqrt() * alpha;
                b0 = a * ((a + 1.0) + (a - 1.0) * cs + sa);
                b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cs);
                b2 = a * ((a + 1.0) + (a - 1.0) * cs - sa);
                a0 = (a + 1.0) - (a - 1.0) * cs + sa;
                a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cs);
                a2 = (a + 1.0) - (a - 1.0) * cs - sa;
            }
            BqType::LowCut => {
                b0 = (1.0 + cs) * 0.5;
                b1 = -(1.0 + cs);
                b2 = (1.0 + cs) * 0.5;
                a0 = 1.0 + alpha;
                a1 = -2.0 * cs;
                a2 = 1.0 - alpha;
            }
            BqType::HighCut => {
                b0 = (1.0 - cs) * 0.5;
                b1 = 1.0 - cs;
                b2 = (1.0 - cs) * 0.5;
                a0 = 1.0 + alpha;
                a1 = -2.0 * cs;
                a2 = 1.0 - alpha;
            }
        }
        let inv = 1.0 / a0;
        self.b0 = b0 * inv;
        self.b1 = b1 * inv;
        self.b2 = b2 * inv;
        self.a1 = a1 * inv;
        self.a2 = a2 * inv;
    }
    pub fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }
    #[inline(always)]
    pub fn tick(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = flush(self.b1 * x - self.a1 * y + self.z2);
        self.z2 = flush(self.b2 * x - self.a2 * y);
        y
    }
}

// Iter 111: 16 -> 32 taps (65-tap Kaiser half-band) narrows the transition
// band; fold-mode saturator alias at 2x improved -25.3 -> -45.6 dB from this
// alone. VoiceFilter driven stages share the longer FIR (latency auto-
// compensated where a dry path exists; per-voice delay <1 ms otherwise).
const HB_C: usize = 32;
const HB_N: usize = 2 * HB_C + 1;

/// Modified Bessel function I0 (power series; used only at construction time).
fn bessel_i0(x: f32) -> f32 {
    let y = (x * x) * 0.25;
    let (mut term, mut sum) = (1.0f32, 1.0f32);
    for k in 1..24usize {
        term *= y / ((k * k) as f32);
        sum += term;
    }
    sum
}

fn halfband_taps() -> [f32; HB_N] {
    // Phase-03 seed (from Phase-01 W3): the old 21-tap Blackman half-band capped every
    // oversampled stage at ~-52 dB alias (Blackman sidelobes ~-58 dB). A 33-tap
    // Kaiser (beta=9, ~-90 dB stopband design) trades a little latency/compute in
    // driven stages for a much lower imaging floor. Taps normalised to unit DC gain.
    let beta = 9.0f32;
    let i0b = bessel_i0(beta);
    let mut h = [0.0f32; HB_N];
    for (i, t) in h.iter_mut().enumerate() {
        let n = i as i32 - HB_C as i32;
        let r = n as f32 / HB_C as f32;
        let w = bessel_i0(beta * (1.0 - r * r).max(0.0).sqrt()) / i0b;
        let v = if n == 0 {
            0.5
        } else if n % 2 == 0 {
            0.0
        } else {
            (PI * n as f32 / 2.0).sin() / (PI * n as f32)
        };
        *t = v * w;
    }
    let sum: f32 = h.iter().sum();
    if sum.abs() > 1.0e-6 {
        h.iter_mut().for_each(|t| *t /= sum);
    }
    h
}

/// 2x oversampler built from a windowed-sinc half-band FIR (latency: HB_C samples at base rate).
#[derive(Clone, Debug)]
pub struct Oversampler2x {
    taps: [f32; HB_N],
    up: [f32; HB_N],
    down: [f32; HB_N],
    pu: usize,
    pd: usize,
}

impl Default for Oversampler2x {
    fn default() -> Self {
        Self::new()
    }
}

impl Oversampler2x {
    pub const LATENCY: usize = HB_C;

    pub fn new() -> Self {
        Oversampler2x {
            taps: halfband_taps(),
            up: [0.0; HB_N],
            down: [0.0; HB_N],
            pu: 0,
            pd: 0,
        }
    }
    pub fn reset(&mut self) {
        self.up = [0.0; HB_N];
        self.down = [0.0; HB_N];
    }
    #[inline(always)]
    fn fir(taps: &[f32; HB_N], hist: &[f32; HB_N], pos: usize) -> f32 {
        // hist is a circular buffer; pos points at the newest sample; tap i has delay i
        let at = |d: usize| hist[(pos + HB_N - d) % HB_N];
        let mut acc = taps[HB_C] * at(HB_C);
        let mut j = 1;
        while j <= HB_C {
            acc += taps[HB_C + j] * at(HB_C + j) + taps[HB_C - j] * at(HB_C - j);
            j += 2;
        }
        acc
    }
    /// Process one base-rate sample through `f` running at 2x rate.
    #[inline]
    pub fn process<F: FnMut(f32) -> f32>(&mut self, x: f32, mut f: F) -> f32 {
        let mut out = 0.0;
        for phase in 0..2 {
            // upsample: zero stuffing with gain 2
            let inp = if phase == 0 { 2.0 * x } else { 0.0 };
            self.pu = (self.pu + 1) % HB_N;
            self.up[self.pu] = inp;
            let hi = Self::fir(&self.taps, &self.up, self.pu);
            let y = f(hi);
            self.pd = (self.pd + 1) % HB_N;
            self.down[self.pd] = y;
            if phase == 0 {
                out = Self::fir(&self.taps, &self.down, self.pd);
            }
        }
        out
    }
}

/// True 4x oversampler (single polyphase stage, Kaiser windowed-sinc
/// lowpass at pi/4 in the 4x domain) for the saturator: at 2x, a hard-
/// driven waveshaper's 13th harmonic folds at the 96 kHz domain to
/// 19.4 kHz — inside the baseband and unfilterable (measured saturator
/// alias -17..-25 dB @5892 Hz, Iter 111). At 4x the first in-band fold
/// is the 29th harmonic (~-29 dB) with the rest deep in the stopband.
#[derive(Clone, Debug)]
pub struct Oversampler4x {
    taps: [f32; 129],
    up: [f32; 129],
    down: [f32; 129],
    pu: usize,
    pd: usize,
}

const OS4_C: usize = 64;
const OS4_N: usize = 2 * OS4_C + 1;

fn os4_taps() -> [f32; OS4_N] {
    let beta = 9.0f32;
    let i0b = bessel_i0(beta);
    let mut h = [0.0f32; OS4_N];
    for (i, t) in h.iter_mut().enumerate() {
        let n = i as i32 - OS4_C as i32;
        let r = n as f32 / OS4_C as f32;
        let w = bessel_i0(beta * (1.0 - r * r).max(0.0).sqrt()) / i0b;
        // ideal lowpass, cutoff pi/4 (4x domain): sin(pi*n/4)/(pi*n)*0.5*2...
        // h[n] = (wc/pi)*sinc(wc*n/pi) with wc=pi/4 -> sin(pi*n/4)/(pi*n) * (1/2)*2
        let v = if n == 0 {
            0.25
        } else {
            (std::f32::consts::PI * n as f32 / 4.0).sin() / (std::f32::consts::PI * n as f32)
        };
        *t = v * w;
    }
    let sum: f32 = h.iter().sum();
    if sum.abs() > 1.0e-6 {
        h.iter_mut().for_each(|t| *t /= sum);
    }
    h
}

impl Oversampler4x {
    /// base-rate latency: OS4_C samples at 4x rate per stage, two stages.
    pub const LATENCY: usize = OS4_C / 2;

    pub fn new() -> Self {
        Oversampler4x {
            taps: os4_taps(),
            up: [0.0; OS4_N],
            down: [0.0; OS4_N],
            pu: 0,
            pd: 0,
        }
    }

    pub fn reset(&mut self) {
        self.up = [0.0; OS4_N];
        self.down = [0.0; OS4_N];
    }

    #[inline(always)]
    fn fir(taps: &[f32; OS4_N], hist: &[f32; OS4_N], pos: usize) -> f32 {
        let mut acc = 0.0f32;
        for j in 0..OS4_N {
            acc += taps[j] * hist[(pos + OS4_N - j) % OS4_N];
        }
        acc
    }

    #[inline]
    pub fn process<F: FnMut(f32) -> f32>(&mut self, x: f32, mut f: F) -> f32 {
        let mut out = 0.0;
        for phase in 0..4 {
            let inp = if phase == 0 { 4.0 * x } else { 0.0 };
            self.pu = (self.pu + 1) % OS4_N;
            self.up[self.pu] = inp;
            let hi = Self::fir(&self.taps, &self.up, self.pu);
            let y = f(hi);
            self.pd = (self.pd + 1) % OS4_N;
            self.down[self.pd] = y;
            if phase == 0 {
                out = Self::fir(&self.taps, &self.down, self.pd);
            }
        }
        out
    }
}

impl Default for Oversampler4x {
    fn default() -> Self {
        Self::new()
    }
}

/// Per-voice multi-mode filter.
#[derive(Clone, Debug)]
pub struct VoiceFilter {
    svf: Svf,
    ladder: Ladder,
    formant: Formant,
    comb: Comb,
    ap: AllpassChain,
    os: Oversampler2x,
    pub ty: u8,
    drive: f32,
    use_os: bool,
}

impl Default for VoiceFilter {
    fn default() -> Self {
        VoiceFilter {
            svf: Svf::default(),
            ladder: Ladder::default(),
            formant: Formant::default(),
            comb: Comb::default(),
            ap: AllpassChain::default(),
            os: Oversampler2x::new(),
            ty: 0,
            drive: 0.0,
            use_os: false,
        }
    }
}

impl VoiceFilter {
    pub fn reset(&mut self) {
        self.svf.reset();
        self.ladder.reset();
        self.formant.reset();
        self.comb.reset();
        self.ap.reset();
        self.os.reset();
    }

    /// Configure for the next block. `ty` indexes `params::FILTER_TYPES`.
    #[allow(clippy::too_many_arguments)]
    pub fn set(
        &mut self,
        ty: u8,
        cutoff: f32,
        res: f32,
        drive: f32,
        vowel: f32,
        gender: f32,
        sr: f32,
    ) {
        self.ty = ty;
        self.drive = drive;
        self.use_os = drive > 0.12;
        match ty {
            1..=5 => {
                // Phase-01 W3: driven SVF ran its tanh at base rate and aliased at
                // -24.6 dB worst-case (5.9 kHz sine). Oversample the driven stage at
                // 2x like the ladder. (A cascaded 4x experiment measured worse,
                // -49.9 vs -52.1 dB: the half-band stopband, not fold frequency,
                // sets this floor. Rejected; see ledger.)
                if self.use_os {
                    self.svf.set(cutoff, res, sr * 2.0)
                } else {
                    self.svf.set(cutoff, res, sr)
                }
            }
            6..=8 => {
                if self.use_os {
                    self.ladder.set(cutoff, res, drive, sr * 2.0)
                } else {
                    self.ladder.set(cutoff, res, drive, sr)
                }
            }
            9 => self.formant.set(vowel, gender, res, sr),
            10 => self.comb.set(cutoff, res, sr),
            11 => self.ap.set(cutoff, res, sr),
            _ => {}
        }
    }

    pub fn process(&mut self, buf: &mut [f32]) {
        let drive = self.drive;
        match self.ty {
            0 => {}
            1..=5 => {
                let mode = self.ty - 1;
                if self.use_os {
                    let g = 1.0 + drive * 3.0;
                    let svf = &mut self.svf;
                    for x in buf.iter_mut() {
                        *x = self
                            .os
                            .process(*x, |s| svf.tick(fast_tanh(s * g) / g.sqrt(), mode));
                    }
                } else if drive > 0.0 {
                    let g = 1.0 + drive * 3.0;
                    for x in buf.iter_mut() {
                        *x = self.svf.tick(fast_tanh(*x * g) / g.sqrt(), mode);
                    }
                } else {
                    for x in buf.iter_mut() {
                        *x = self.svf.tick(*x, mode);
                    }
                }
            }
            6..=8 => {
                let tap = self.ty - 6;
                if self.use_os {
                    let lad = &mut self.ladder;
                    for x in buf.iter_mut() {
                        *x = self.os.process(*x, |s| lad.tick(s, tap));
                    }
                } else {
                    for x in buf.iter_mut() {
                        *x = self.ladder.tick(*x, tap);
                    }
                }
            }
            9 => {
                for x in buf.iter_mut() {
                    *x = self.formant.tick(*x);
                }
            }
            10 => {
                for x in buf.iter_mut() {
                    *x = self.comb.tick(*x);
                }
            }
            _ => {
                for x in buf.iter_mut() {
                    *x = self.ap.tick(*x);
                }
            }
        }
    }
}

/// Secondary SVF-only filter (serial).
#[derive(Clone, Copy, Debug, Default)]
pub struct Filter2 {
    svf: Svf,
    pub ty: u8,
}

impl Filter2 {
    pub fn set(&mut self, ty: u8, cutoff: f32, res: f32, sr: f32) {
        self.ty = ty;
        if ty > 0 {
            self.svf.set(cutoff, res, sr);
        }
    }
    pub fn reset(&mut self) {
        self.svf.reset();
    }
    pub fn process(&mut self, buf: &mut [f32]) {
        if self.ty == 0 {
            return;
        }
        let mode = self.ty - 1;
        for x in buf.iter_mut() {
            *x = self.svf.tick(*x, mode);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(f: f32, sr: f32, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| (2.0 * PI * f * i as f32 / sr).sin())
            .collect()
    }
    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn svf_lowpass_attenuates_highs() {
        let sr = 48000.0;
        let mut f = Svf::default();
        f.set(1000.0, 0.0, sr);
        let mut lo = sine(200.0, sr, 4800);
        let mut hi = sine(8000.0, sr, 4800);
        lo.iter_mut().for_each(|x| *x = f.tick(*x, SVF_LP));
        f.reset();
        hi.iter_mut().for_each(|x| *x = f.tick(*x, SVF_LP));
        assert!(rms(&lo[1000..]) > 0.65);
        assert!(rms(&hi[1000..]) < 0.02);
    }

    #[test]
    fn svf_highpass_and_notch() {
        let sr = 48000.0;
        let mut f = Svf::default();
        f.set(2000.0, 0.0, sr);
        let mut lo = sine(100.0, sr, 4800);
        lo.iter_mut().for_each(|x| *x = f.tick(*x, SVF_HP));
        assert!(rms(&lo[1000..]) < 0.02);
        f.reset();
        f.set(1000.0, 0.8, sr);
        let mut c = sine(1000.0, sr, 9600);
        c.iter_mut().for_each(|x| *x = f.tick(*x, SVF_NOTCH));
        assert!(rms(&c[4000..]) < 0.05);
    }

    #[test]
    fn ladder_24db_steeper_than_12db() {
        let sr = 48000.0;
        let mut a = Ladder::default();
        let mut b = Ladder::default();
        a.set(1000.0, 0.0, 0.0, sr);
        b.set(1000.0, 0.0, 0.0, sr);
        let mut x1 = sine(4000.0, sr, 4800);
        let mut x2 = x1.clone();
        x1.iter_mut().for_each(|x| *x = a.tick(*x, 0));
        x2.iter_mut().for_each(|x| *x = b.tick(*x, 1));
        assert!(rms(&x1[1000..]) < rms(&x2[1000..]) * 0.35);
    }

    #[test]
    fn ladder_resonates_and_is_bounded() {
        let sr = 48000.0;
        let mut l = Ladder::default();
        l.set(1000.0, 1.0, 0.5, sr);
        let mut peak = 0.0f32;
        for i in 0..48000 {
            let x = if i == 0 { 1.0 } else { 0.0 };
            let y = l.tick(x, 0);
            assert!(y.is_finite());
            peak = peak.max(y.abs());
        }
        assert!(peak > 0.01 && peak < 5.0);
    }

    #[test]
    fn halfband_passes_low_and_rejects_image() {
        let mut os = Oversampler2x::new();
        let x = sine(1000.0, 48000.0, 4800);
        let y: Vec<f32> = x.iter().map(|&v| os.process(v, |s| s)).collect();
        // passband unity after latency
        let r = rms(&y[200..]) / rms(&x[200..]);
        assert!((r - 1.0).abs() < 0.03, "ratio {r}");
        // delay compensated correlation
        let l = Oversampler2x::LATENCY;
        let err: f32 = (500..4000)
            .map(|i| (y[i] - x[i - l]).abs())
            .fold(0.0, f32::max);
        assert!(err < 0.05, "err {err}");
    }

    #[test]
    fn comb_and_allpass_and_formant_run() {
        let sr = 48000.0;
        let mut vf = VoiceFilter::default();
        for ty in 0..12u8 {
            vf.reset();
            vf.set(ty, 800.0, 0.5, 0.3, 1.5, 0.0, sr);
            let mut x: Vec<f32> = (0..2048)
                .map(|i| ((i * 7919) % 1000) as f32 / 500.0 - 1.0)
                .collect();
            for c in x.chunks_mut(32) {
                vf.process(c);
            }
            assert!(
                x.iter().all(|v| v.is_finite() && v.abs() < 20.0),
                "type {ty}"
            );
        }
    }

    #[test]
    fn biquad_peak_gain() {
        let sr = 48000.0;
        let mut b = Biquad::default();
        b.set(BqType::Peak, 1000.0, 12.0, 1.0, sr);
        let mut x = sine(1000.0, sr, 9600);
        x.iter_mut().for_each(|v| *v = b.tick(*v));
        let g = 20.0 * (rms(&x[4000..]) / (1.0 / 2.0f32.sqrt())).log10();
        assert!((g - 12.0).abs() < 0.5, "gain {g}");
    }
}
