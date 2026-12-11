//! Filters: ZDF state-variable, ZDF ladder with drive, formant, comb, allpass chain, biquads and a
//! 2x half-band oversampler for saturating stages.

use crate::util::{fast_tanh, flush, PI};

/// Linear per-sample glide of a coefficient towards a target over a fixed number of samples.
/// Filters glide their *coefficients* (not the cutoff in Hz), so a block-rate modulation update
/// turns into a smooth per-sample sweep without a `tan()` per sample.
#[derive(Clone, Copy, Debug, Default)]
struct Glide {
    left: u32,
}

impl Glide {
    /// Start gliding `cur` towards `tgt` over `n` samples (`n == 0` jumps). Returns the step.
    #[inline]
    fn step(cur: f32, tgt: f32, n: usize) -> f32 {
        if n == 0 {
            0.0
        } else {
            (tgt - cur) / n as f32
        }
    }
}

/// Zero-delay-feedback (TPT) state variable filter after Simper / Zavalishin.
#[derive(Clone, Copy, Debug)]
pub struct Svf {
    ic1: f32,
    ic2: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
    g: f32,
    tg: f32,
    tk: f32,
    dg: f32,
    dk: f32,
    gl: Glide,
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
            g: 0.0,
            tg: 0.0,
            tk: 1.4,
            dg: 0.0,
            dk: 0.0,
            gl: Glide::default(),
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
        self.glide_to(fc, res, sr, 0);
    }
    /// Move to new settings over `n` samples (coefficients interpolated per sample).
    pub fn glide_to(&mut self, fc: f32, res: f32, sr: f32, n: usize) {
        let fc = fc.clamp(10.0, sr * 0.49);
        self.tg = (PI * fc / sr).tan();
        self.tk = 1.4 * (1.0 - res.clamp(0.0, 1.0)) + 0.03;
        if n == 0 {
            self.g = self.tg;
            self.k = self.tk;
            self.gl.left = 0;
            self.coefs();
        } else {
            self.dg = Glide::step(self.g, self.tg, n);
            self.dk = Glide::step(self.k, self.tk, n);
            self.gl.left = n as u32;
        }
    }
    #[inline(always)]
    fn coefs(&mut self) {
        self.a1 = 1.0 / (1.0 + self.g * (self.g + self.k));
        self.a2 = self.g * self.a1;
        self.a3 = self.g * self.a2;
    }
    #[inline(always)]
    fn advance(&mut self) {
        if self.gl.left > 0 {
            self.gl.left -= 1;
            if self.gl.left == 0 {
                self.g = self.tg;
                self.k = self.tk;
            } else {
                self.g += self.dg;
                self.k += self.dk;
            }
            self.coefs();
        }
    }
    pub fn reset(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }
    #[inline(always)]
    pub fn tick(&mut self, x: f32, mode: u8) -> f32 {
        self.advance();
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
    drive_norm: f32,
    // glide state: targets and per-sample steps for g, k, drive
    tgt: [f32; 3],
    step: [f32; 3],
    gl: Glide,
}

impl Ladder {
    pub fn set(&mut self, fc: f32, res: f32, drive: f32, sr: f32) {
        self.glide_to(fc, res, drive, sr, 0);
    }
    pub fn glide_to(&mut self, fc: f32, res: f32, drive: f32, sr: f32, n: usize) {
        let fc = fc.clamp(10.0, sr * 0.45);
        self.tgt = [
            (PI * fc / sr).tan(),
            res.clamp(0.0, 1.0) * 3.95,
            1.0 + drive * 5.0,
        ];
        if n == 0 || self.drive == 0.0 {
            [self.g, self.k, self.drive] = self.tgt;
            self.gl.left = 0;
            self.coefs();
        } else {
            let cur = [self.g, self.k, self.drive];
            for i in 0..3 {
                self.step[i] = Glide::step(cur[i], self.tgt[i], n);
            }
            self.gl.left = n as u32;
        }
    }
    #[inline(always)]
    fn coefs(&mut self) {
        self.big_g = self.g / (1.0 + self.g);
        self.g4 = self.big_g * self.big_g * self.big_g * self.big_g;
        self.drive_norm = 1.0 / self.drive.sqrt();
    }
    #[inline(always)]
    fn advance(&mut self) {
        if self.gl.left > 0 {
            self.gl.left -= 1;
            if self.gl.left == 0 {
                [self.g, self.k, self.drive] = self.tgt;
            } else {
                self.g += self.step[0];
                self.k += self.step[1];
                self.drive += self.step[2];
            }
            self.coefs();
        }
    }
    pub fn reset(&mut self) {
        self.s = [0.0; 4];
    }
    /// tap: 0 = 24 dB LP, 1 = 12 dB LP, 2 = band-pass
    #[inline(always)]
    pub fn tick(&mut self, x: f32, tap: u8) -> f32 {
        self.advance();
        let gg = self.big_g;
        let s = (1.0 - gg)
            * (gg * gg * gg * self.s[0] + gg * gg * self.s[1] + gg * self.s[2] + self.s[3]);
        let u = (x - self.k * s) / (1.0 + self.k * self.g4);
        let u = fast_tanh(u * self.drive) * self.drive_norm;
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
    tamp: [f32; 3],
    damp: [f32; 3],
    gl: Glide,
}

impl Formant {
    pub fn set(&mut self, vowel: f32, gender: f32, res: f32, sr: f32) {
        self.glide_to(vowel, gender, res, sr, 0);
    }
    pub fn glide_to(&mut self, vowel: f32, gender: f32, res: f32, sr: f32, n: usize) {
        let p = vowel.clamp(0.0, 3.999);
        let i = p as usize;
        let fr = p - i as f32;
        let shift = (gender * 0.5).exp2();
        for k in 0..3 {
            let (f1, a1, b1) = VOWELS[i][k];
            let (f2, a2, b2) = VOWELS[i + 1][k];
            let fc = (f1 + (f2 - f1) * fr) * shift;
            let bw = (b1 + (b2 - b1) * fr) * shift;
            let amp = a1 + (a2 - a1) * fr;
            if n == 0 {
                self.amp[k] = amp;
                self.damp[k] = 0.0;
            } else {
                self.damp[k] = Glide::step(self.amp[k], amp, n);
            }
            self.tamp[k] = amp;
            // map bandwidth -> resonance (higher res = narrower)
            let q = (fc / bw.max(10.0)) * (0.5 + res * 2.0);
            let r = (1.0 - 1.4 / q.max(0.8)).clamp(0.0, 0.98);
            self.f[k].glide_to(fc, r, sr, n);
        }
        self.gl.left = n as u32;
    }
    pub fn reset(&mut self) {
        self.f.iter_mut().for_each(|f| f.reset());
    }
    #[inline(always)]
    pub fn tick(&mut self, x: f32) -> f32 {
        if self.gl.left > 0 {
            self.gl.left -= 1;
            for k in 0..3 {
                self.amp[k] = if self.gl.left == 0 {
                    self.tamp[k]
                } else {
                    self.amp[k] + self.damp[k]
                };
            }
        }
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
    tgt: [f32; 2],
    step: [f32; 2],
    gl: Glide,
}

const COMB_MASK: usize = 4095;

impl Default for Comb {
    fn default() -> Self {
        Comb {
            buf: vec![0.0; 4096],
            w: 0,
            d: 100.0,
            fb: 0.5,
            damp: 0.15,
            lp: 0.0,
            tgt: [100.0, 0.5],
            step: [0.0; 2],
            gl: Glide::default(),
        }
    }
}

impl Comb {
    pub fn set(&mut self, fc: f32, res: f32, sr: f32) {
        self.glide_to(fc, res, sr, 0);
    }
    pub fn glide_to(&mut self, fc: f32, res: f32, sr: f32, n: usize) {
        self.tgt = [
            (sr / fc.max(20.0)).clamp(2.0, 4090.0),
            res.clamp(0.0, 1.0) * 0.97,
        ];
        if n == 0 {
            [self.d, self.fb] = self.tgt;
            self.gl.left = 0;
        } else {
            self.step = [
                Glide::step(self.d, self.tgt[0], n),
                Glide::step(self.fb, self.tgt[1], n),
            ];
            self.gl.left = n as u32;
        }
    }
    pub fn reset(&mut self) {
        self.buf.iter_mut().for_each(|x| *x = 0.0);
        self.lp = 0.0;
    }
    #[inline(always)]
    pub fn tick(&mut self, x: f32) -> f32 {
        if self.gl.left > 0 {
            self.gl.left -= 1;
            if self.gl.left == 0 {
                [self.d, self.fb] = self.tgt;
            } else {
                self.d += self.step[0];
                self.fb += self.step[1];
            }
        }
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
    tgt: [f32; 2],
    step: [f32; 2],
    gl: Glide,
}

impl AllpassChain {
    pub fn set(&mut self, fc: f32, res: f32, sr: f32) {
        self.glide_to(fc, res, sr, 0);
    }
    pub fn glide_to(&mut self, fc: f32, res: f32, sr: f32, n: usize) {
        let t = (PI * fc.clamp(20.0, sr * 0.45) / sr).tan();
        self.tgt = [(t - 1.0) / (t + 1.0), res.clamp(0.0, 1.0) * 0.9];
        if n == 0 {
            [self.a, self.fb] = self.tgt;
            self.gl.left = 0;
        } else {
            self.step = [
                Glide::step(self.a, self.tgt[0], n),
                Glide::step(self.fb, self.tgt[1], n),
            ];
            self.gl.left = n as u32;
        }
    }
    pub fn reset(&mut self) {
        self.z = [0.0; 8];
        self.last = 0.0;
    }
    #[inline(always)]
    pub fn tick(&mut self, x: f32) -> f32 {
        if self.gl.left > 0 {
            self.gl.left -= 1;
            if self.gl.left == 0 {
                [self.a, self.fb] = self.tgt;
            } else {
                self.a += self.step[0];
                self.fb += self.step[1];
            }
        }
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

const HB_C: usize = 10;
const HB_N: usize = 2 * HB_C + 1;

/// Blackman-windowed half-band sinc (21 taps), precomputed: every voice owns two oversamplers,
/// so computing this per instance cost a few hundred `sin`/`cos` calls at start-up.
static HB_TAPS: [f32; HB_N] = [
    0.0,
    0.000_325_138_6,
    0.0,
    -0.004_610_31,
    0.0,
    0.021_645_07,
    0.0,
    -0.073_123_33,
    0.0,
    0.305_656_93,
    0.5,
    0.305_656_93,
    0.0,
    -0.073_123_33,
    0.0,
    0.021_645_07,
    0.0,
    -0.004_610_31,
    0.0,
    0.000_325_138_6,
    0.0,
];

/// 2x oversampler built from a windowed-sinc half-band FIR (latency: 10 samples at base rate).
#[derive(Clone, Debug)]
pub struct Oversampler2x {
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
    pub const LATENCY: usize = 10;

    pub fn new() -> Self {
        Oversampler2x {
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
    fn fir(hist: &[f32; HB_N], pos: usize) -> f32 {
        // hist is a circular buffer; pos points at the newest sample; tap i has delay i
        let at = |d: usize| hist[(pos + HB_N - d) % HB_N];
        let taps = &HB_TAPS;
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
            let hi = Self::fir(&self.up, self.pu);
            let y = f(hi);
            self.pd = (self.pd + 1) % HB_N;
            self.down[self.pd] = y;
            if phase == 0 {
                out = Self::fir(&self.down, self.pd);
            }
        }
        out
    }
}

/// Per-voice multi-mode filter.
///
/// The ladder types always run 2x oversampled (with or without drive): switching the oversampler
/// in and out with the drive amount used to jump the ladder between two sample rates and two
/// latencies mid-note, which clicked.
#[derive(Clone, Debug)]
pub struct VoiceFilter {
    svf: Svf,
    ladder: Ladder,
    formant: Formant,
    comb: Comb,
    ap: AllpassChain,
    os: Oversampler2x,
    pub ty: u8,
    /// Type being faded out after a type change, and samples of fade left.
    prev: u8,
    fade: u32,
    drive: f32,
    drive_step: f32,
    drive_left: u32,
    /// Delays the input of the non-oversampled types by the oversampler's latency, so every type
    /// has the same latency and changing type never shifts the signal in time.
    delay: [f32; 16],
    dpos: usize,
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
            prev: 0,
            fade: 0,
            drive: 0.0,
            drive_step: 0.0,
            drive_left: 0,
            delay: [0.0; 16],
            dpos: 0,
        }
    }
}

impl VoiceFilter {
    /// Constant latency of every filter type (samples).
    pub const LATENCY: usize = Oversampler2x::LATENCY;
    /// Crossfade length when the filter type changes.
    const XFADE: u32 = 64;

    pub fn reset(&mut self) {
        self.svf.reset();
        self.ladder.reset();
        self.formant.reset();
        self.comb.reset();
        self.ap.reset();
        self.os.reset();
        self.delay = [0.0; 16];
        self.fade = 0;
    }

    fn reset_type(&mut self, ty: u8) {
        match ty {
            1..=5 => self.svf.reset(),
            6..=8 => {
                self.ladder.reset();
                self.os.reset();
            }
            9 => self.formant.reset(),
            10 => self.comb.reset(),
            11 => self.ap.reset(),
            _ => {}
        }
    }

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
        glide: usize,
    ) {
        let n = if ty != self.ty {
            // entering a different filter: start it clean and on target, and crossfade from
            // the old one (same latency, so the fade is seamless)
            self.reset_type(ty);
            self.prev = self.ty;
            self.fade = if glide == 0 { 0 } else { Self::XFADE };
            0
        } else {
            glide
        };
        self.ty = ty;
        if n == 0 {
            self.drive = drive;
            self.drive_left = 0;
        } else {
            self.drive_step = (drive - self.drive) / n as f32;
            self.drive_left = n as u32;
        }
        match ty {
            1..=5 => self.svf.glide_to(cutoff, res, sr, n),
            6..=8 => self.ladder.glide_to(cutoff, res, drive, sr * 2.0, n),
            9 => self.formant.glide_to(vowel, gender, res, sr, n),
            10 => self.comb.glide_to(cutoff, res, sr, n),
            11 => self.ap.glide_to(cutoff, res, sr, n),
            _ => {}
        }
    }

    /// One sample of filter type `ty`: `x` is the input, `xd` the latency-aligned input.
    #[inline]
    fn run(&mut self, ty: u8, x: f32, xd: f32) -> f32 {
        match ty {
            0 => xd,
            1..=5 => {
                // the shaper fades in over the first 5 % of drive, so sweeping drive through
                // zero is seamless instead of switching the clipper in abruptly
                let m = (self.drive * 20.0).clamp(0.0, 1.0);
                let v = if m > 0.0 {
                    let g = 1.0 + self.drive * 3.0;
                    xd + (fast_tanh(xd * g) / g.sqrt() - xd) * m
                } else {
                    xd
                };
                self.svf.tick(v, ty - 1)
            }
            6..=8 => {
                let (os, lad) = (&mut self.os, &mut self.ladder);
                os.process(x, |s| lad.tick(s, ty - 6))
            }
            9 => self.formant.tick(xd),
            10 => self.comb.tick(xd),
            _ => self.ap.tick(xd),
        }
    }

    pub fn process(&mut self, buf: &mut [f32]) {
        for x in buf.iter_mut() {
            self.delay[self.dpos] = *x;
            let xd = self.delay[(self.dpos + 16 - Self::LATENCY) & 15];
            self.dpos = (self.dpos + 1) & 15;
            if self.drive_left > 0 {
                self.drive_left -= 1;
                self.drive += self.drive_step;
            }
            let mut y = self.run(self.ty, *x, xd);
            if self.fade > 0 {
                let t = self.fade as f32 / Self::XFADE as f32;
                let old = self.run(self.prev, *x, xd);
                y += (old - y) * t;
                self.fade -= 1;
            }
            *x = y;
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
    pub fn set(&mut self, ty: u8, cutoff: f32, res: f32, sr: f32, glide: usize) {
        let n = if ty != self.ty {
            self.svf.reset();
            0
        } else {
            glide
        };
        self.ty = ty;
        if ty > 0 {
            self.svf.glide_to(cutoff, res, sr, n);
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
            vf.set(ty, 800.0, 0.5, 0.3, 1.5, 0.0, sr, 0);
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

    /// The precomputed table must equal the windowed-sinc design it replaces.
    #[test]
    fn halfband_table_matches_design() {
        for (i, t) in HB_TAPS.iter().enumerate() {
            let n = i as i32 - HB_C as i32;
            let x = 2.0 * PI * i as f32 / (HB_N - 1) as f32;
            let w = 0.42 - 0.5 * x.cos() + 0.08 * (2.0 * x).cos();
            let v = if n == 0 {
                0.5
            } else if n % 2 == 0 {
                0.0
            } else {
                (PI * n as f32 / 2.0).sin() / (PI * n as f32)
            };
            assert!((v * w - t).abs() < 1e-6, "tap {i}: {} vs {t}", v * w);
        }
    }

    /// A cutoff sweep delivered in 64-sample blocks must not produce block-rate steps. Zipper
    /// noise shows up as broadband energy in the second difference of the output; per-sample
    /// coefficient glide must cut it well below jumping to each block's coefficients.
    #[test]
    fn cutoff_sweep_has_no_zipper_steps() {
        let sr = 48000.0;
        let run = |ty: u8, glide: bool| -> f32 {
            let mut vf = VoiceFilter::default();
            let mut y = sine(55.0, sr, 48000);
            for (b, c) in y.chunks_mut(64).enumerate() {
                // fast 100 Hz <-> 6.4 kHz triangle sweep, as an envelope or LFO would make
                let t = (b as f32 * 64.0 / 4800.0).fract();
                let tri = 1.0 - (2.0 * t - 1.0).abs();
                let fc = 100.0 * 64f32.powf(tri);
                let n = if glide && b > 0 { 64 } else { 0 };
                vf.set(ty, fc, 0.7, 0.0, 0.0, 0.0, sr, n);
                vf.process(c);
            }
            y[4800..]
                .windows(3)
                .map(|w| (w[2] - 2.0 * w[1] + w[0]).powi(2))
                .sum::<f32>()
        };
        for ty in [1u8, 6, 11] {
            let (stepped, smooth) = (run(ty, false), run(ty, true));
            assert!(
                smooth < stepped * 0.5,
                "type {ty}: zipper energy {smooth} vs stepped {stepped}"
            );
        }
    }

    /// Changing the drive amount must not switch the ladder between sample rates: the output
    /// stays continuous across a drive sweep through the old 0.12 threshold.
    #[test]
    fn ladder_drive_sweep_is_continuous() {
        let sr = 48000.0;
        let mut vf = VoiceFilter::default();
        let mut y = sine(220.0, sr, 24000);
        for (b, c) in y.chunks_mut(64).enumerate() {
            let drive = (b as f32 / 374.0 * 0.3).min(0.3);
            vf.set(
                6,
                2000.0,
                0.2,
                drive,
                0.0,
                0.0,
                sr,
                if b == 0 { 0 } else { 64 },
            );
            vf.process(c);
        }
        let maxd = y[1000..]
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0f32, f32::max);
        assert!(maxd < 0.08, "largest step {maxd}");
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

    fn first_peak(f: &mut VoiceFilter) -> usize {
        let mut buf = vec![0.0f32; 64];
        buf[0] = 1.0;
        f.process(&mut buf);
        (0..buf.len())
            .max_by(|&a, &b| buf[a].abs().total_cmp(&buf[b].abs()))
            .unwrap()
    }

    /// Every filter type has the same latency, so switching types never shifts the signal.
    #[test]
    fn every_filter_type_has_the_same_latency() {
        let sr = 48000.0;
        for ty in [0u8, 1, 6, 7] {
            let mut f = VoiceFilter::default();
            f.set(ty, 18000.0, 0.0, 0.0, 0.0, 0.0, sr, 0);
            let pk = first_peak(&mut f);
            assert!(
                pk.abs_diff(VoiceFilter::LATENCY) <= 2,
                "type {ty}: impulse peak at {pk}"
            );
        }
    }

    /// Switching filter type mid-note (SVF <-> ladder, which runs oversampled) crossfades
    /// instead of jumping.
    #[test]
    fn filter_type_switch_is_continuous() {
        let sr = 48000.0;
        let x = sine(200.0, sr, 4096);
        for (a, b) in [(1u8, 6u8), (6, 1), (0, 7), (7, 0)] {
            let mut f = VoiceFilter::default();
            let mut out = Vec::new();
            for (k, chunk) in x.chunks(64).enumerate() {
                let ty = if k < 32 { a } else { b };
                f.set(
                    ty,
                    6000.0,
                    0.1,
                    0.0,
                    0.0,
                    0.0,
                    sr,
                    if k == 0 { 0 } else { 64 },
                );
                let mut c = chunk.to_vec();
                f.process(&mut c);
                out.extend(c);
            }
            // a 200 Hz sine moves at most ~0.03 per sample; allow for the filters' gain
            // differences but not a step
            let jump = out
                .windows(2)
                .skip(200)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0f32, f32::max);
            assert!(jump < 0.06, "{a}->{b}: jump {jump}");
        }
    }

    /// The ladder's latency does not depend on the drive (the oversampler is always in).
    #[test]
    fn ladder_latency_is_independent_of_drive() {
        let sr = 48000.0;
        for drive in [0.0, 0.05, 0.12, 0.13, 0.5, 1.0] {
            let mut f = VoiceFilter::default();
            f.set(6, 18000.0, 0.0, drive, 0.0, 0.0, sr, 0);
            let pk = first_peak(&mut f);
            assert!(
                pk.abs_diff(VoiceFilter::LATENCY) <= 2,
                "drive {drive}: impulse peak at {pk}"
            );
        }
    }

    /// Re-entering the ladder starts from clean ladder and oversampler state: whatever it held
    /// from an earlier loud passage must not burst out.
    #[test]
    fn ladder_reentry_has_no_stale_state() {
        let sr = 48000.0;
        let mut f = VoiceFilter::default();
        let set =
            |f: &mut VoiceFilter, ty: u8, n: usize| f.set(ty, 3000.0, 0.9, 0.8, 0.0, 0.0, sr, n);
        set(&mut f, 6, 0);
        let mut loud = sine(300.0, sr, 4096);
        loud.iter_mut().for_each(|v| *v *= 4.0);
        f.process(&mut loud[..64]);
        // leave the ladder mid-ring, run another type on silence, come back on silence
        set(&mut f, 1, 64);
        let mut silence = vec![0.0f32; 64 * 8];
        for c in silence.chunks_mut(64) {
            f.process(c);
        }
        set(&mut f, 6, 64);
        let mut out = vec![0.0f32; 64 * 4];
        for c in out.chunks_mut(64) {
            f.process(c);
        }
        let pk = out.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(pk < 1.0e-6, "stale ladder output {pk}");
    }
}
