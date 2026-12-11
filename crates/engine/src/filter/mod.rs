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
    g: f32,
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
        let (g, k) = Self::gk(fc, res, sr);
        self.coefs(g, k);
    }
    /// Pre-warped integrator gain and damping for a cutoff / resonance.
    #[inline]
    pub fn gk(fc: f32, res: f32, sr: f32) -> (f32, f32) {
        let fc = fc.clamp(10.0, sr * 0.49);
        (
            (PI * fc / sr).tan(),
            1.4 * (1.0 - res.clamp(0.0, 1.0)) + 0.03,
        )
    }
    /// Set the coefficients directly (cheap enough to call every sample for audio-rate sweeps).
    #[inline(always)]
    pub fn coefs(&mut self, g: f32, k: f32) {
        self.g = g;
        self.k = k;
        self.a1 = 1.0 / (1.0 + g * (g + k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }
    pub fn g(&self) -> f32 {
        self.g
    }
    pub fn k(&self) -> f32 {
        self.k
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
    big_g: f32,
    g4: f32,
    k: f32,
    inv_den: f32,
    pub(crate) drive: f32,
}

impl Ladder {
    pub fn set(&mut self, fc: f32, res: f32, drive: f32, sr: f32) {
        let (gg, k) = Self::gk(fc, res, sr);
        self.coefs(gg, k);
        self.drive = 1.0 + drive * 5.0;
    }
    /// One-pole gain `G = g / (1 + g)` (pre-warped) and feedback for a cutoff / resonance.
    #[inline]
    pub fn gk(fc: f32, res: f32, sr: f32) -> (f32, f32) {
        let g = (PI * fc.clamp(10.0, sr * 0.45) / sr).tan();
        (g / (1.0 + g), res.clamp(0.0, 1.0) * 3.95)
    }
    #[inline(always)]
    pub fn coefs(&mut self, big_g: f32, k: f32) {
        self.big_g = big_g;
        self.g4 = big_g * big_g * big_g * big_g;
        self.k = k;
        self.inv_den = 1.0 / (1.0 + k * self.g4);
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
        let u = (x - self.k * s) * self.inv_den;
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
    pub(crate) d: f32,
    pub(crate) fb: f32,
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
    pub(crate) a: f32,
    pub(crate) fb: f32,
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

/// Half-band design: Kaiser-windowed sinc (beta 7) with `2 * HB_C + 1` taps. Flat to 20 kHz
/// (-0.05 dB at 48 kHz) with more than 73 dB rejection above 30 kHz.
const HB_C: usize = 22;

fn halfband_taps() -> [f32; 2 * HB_C + 1] {
    // Kaiser window via the zeroth-order modified Bessel function.
    fn i0(x: f64) -> f64 {
        let (mut sum, mut term, mut k) = (1.0f64, 1.0f64, 1.0f64);
        while term > 1e-12 * sum {
            term *= (x / (2.0 * k)).powi(2);
            sum += term;
            k += 1.0;
        }
        sum
    }
    let n_taps = 2 * HB_C + 1;
    let beta = 7.0f64;
    let mut h = [0.0f32; 2 * HB_C + 1];
    for (i, t) in h.iter_mut().enumerate() {
        let n = i as i64 - HB_C as i64;
        let r = 2.0 * i as f64 / (n_taps - 1) as f64 - 1.0;
        let w = i0(beta * (1.0 - r * r).max(0.0).sqrt()) / i0(beta);
        let v = if n == 0 {
            0.5
        } else if n % 2 == 0 {
            0.0
        } else {
            (std::f64::consts::PI * n as f64 / 2.0).sin() / (std::f64::consts::PI * n as f64)
        };
        *t = (v * w) as f32;
    }
    h
}

/// Polyphase 2x oversampler built from a half-band FIR. Only the non-zero (odd) taps are
/// evaluated and histories are double-written so every dot product reads a contiguous slice.
/// Latency: `LATENCY` samples at the base rate.
#[derive(Clone, Debug)]
pub struct Oversampler2x {
    /// odd taps, scaled by 2 for the zero-stuffed upsampler
    c_up: [f32; HB_C],
    c_dn: [f32; HB_C],
    xh: [f32; 2 * HB_C],
    xp: usize,
    eh: [f32; 2 * HB_C],
    ep: usize,
    oh: [f32; 2 * HB_C],
    op: usize,
}

impl Default for Oversampler2x {
    fn default() -> Self {
        Self::new()
    }
}

#[inline(always)]
fn hist_push(h: &mut [f32; 2 * HB_C], p: &mut usize, x: f32) {
    *p = if *p == 0 { HB_C - 1 } else { *p - 1 };
    h[*p] = x;
    h[*p + HB_C] = x;
}

#[inline(always)]
fn dot(c: &[f32; HB_C], h: &[f32]) -> f32 {
    let mut acc = 0.0;
    for i in 0..HB_C {
        acc += c[i] * h[i];
    }
    acc
}

impl Oversampler2x {
    pub const LATENCY: usize = HB_C;

    pub fn new() -> Self {
        let h = halfband_taps();
        Oversampler2x {
            c_up: std::array::from_fn(|i| 2.0 * h[2 * i + 1]),
            c_dn: std::array::from_fn(|i| h[2 * i + 1]),
            xh: [0.0; 2 * HB_C],
            xp: 0,
            eh: [0.0; 2 * HB_C],
            ep: 0,
            oh: [0.0; 2 * HB_C],
            op: 0,
        }
    }
    pub fn reset(&mut self) {
        self.xh = [0.0; 2 * HB_C];
        self.eh = [0.0; 2 * HB_C];
        self.oh = [0.0; 2 * HB_C];
    }
    /// Process one base-rate sample through `f` running at 2x rate.
    #[inline]
    pub fn process<F: FnMut(f32) -> f32>(&mut self, x: f32, mut f: F) -> f32 {
        // upsample: the even phase is a pure delay (centre tap), the odd phase the odd taps
        hist_push(&mut self.xh, &mut self.xp, x);
        let up_e = self.xh[self.xp + HB_C / 2];
        let up_o = dot(&self.c_up, &self.xh[self.xp..self.xp + HB_C]);
        let de = f(up_e);
        let d_o = f(up_o);
        // downsample at the even phase: centre tap on the even history, odd taps on the odd one
        hist_push(&mut self.eh, &mut self.ep, de);
        let y =
            0.5 * self.eh[self.ep + HB_C / 2] + dot(&self.c_dn, &self.oh[self.op..self.op + HB_C]);
        hist_push(&mut self.oh, &mut self.op, d_o);
        y
    }
}

/// First-order antiderivative anti-aliasing for `tanh` (ADAA1): the input drive of the
/// state-variable filter sits outside its feedback loop, so this removes most of the aliasing of
/// the saturation at the cost of half a sample of delay.
#[derive(Clone, Copy, Debug, Default)]
struct TanhAdaa {
    x1: f32,
    f1: f32,
}

impl TanhAdaa {
    #[inline(always)]
    fn ln_cosh(x: f32) -> f32 {
        let a = x.abs();
        // ln(cosh x) = |x| + ln(1 + e^-2|x|) - ln 2, accurate and overflow free
        a + (-2.0 * a).exp().ln_1p() - std::f32::consts::LN_2
    }
    #[inline(always)]
    fn tick(&mut self, x: f32) -> f32 {
        let fx = Self::ln_cosh(x);
        let dx = x - self.x1;
        let y = if dx.abs() < 1.0e-4 {
            fast_tanh(0.5 * (x + self.x1))
        } else {
            (fx - self.f1) / dx
        };
        self.x1 = x;
        self.f1 = fx;
        y
    }
}

/// Per-voice multi-mode filter.
///
/// Coefficients are given once per control block by `set` and ramped per sample inside
/// `process`, so fast envelope or LFO sweeps are smooth instead of stepping at the block rate.
/// A driven ladder runs 2x oversampled (its `tanh` sits inside the feedback loop). Whether it
/// does is decided when the note starts (`os_ladder`), never mid-note, so drive can be
/// modulated without switching paths and clicking.
#[derive(Clone, Debug)]
pub struct VoiceFilter {
    svf: Svf,
    ladder: Ladder,
    formant: Formant,
    comb: Comb,
    ap: AllpassChain,
    os: Oversampler2x,
    adaa: TanhAdaa,
    pub ty: u8,
    /// Run the ladder 2x oversampled (set by the voice at note start).
    pub os_ladder: bool,
    drive: f32,
    primed: bool,
    /// coefficient ramp: (g, k) for SVF / ladder, (delay, -) for comb, (a, -) for allpass
    from: (f32, f32),
    to: (f32, f32),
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
            adaa: TanhAdaa::default(),
            ty: 0,
            os_ladder: true,
            drive: 0.0,
            primed: false,
            from: (0.0, 0.0),
            to: (0.0, 0.0),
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
        self.adaa = TanhAdaa::default();
        self.primed = false;
    }

    /// Configure the target for the next block. `ty` indexes `params::FILTER_TYPES`.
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
        if ty != self.ty {
            self.primed = false;
        }
        self.ty = ty;
        self.drive = drive;
        self.to = match ty {
            1..=5 => Svf::gk(cutoff, res, sr),
            6..=8 => {
                self.ladder.drive = 1.0 + drive * 5.0;
                Ladder::gk(cutoff, res, if self.os_ladder { sr * 2.0 } else { sr })
            }
            9 => {
                self.formant.set(vowel, gender, res, sr);
                (0.0, 0.0)
            }
            10 => {
                self.comb.fb = res.clamp(0.0, 1.0) * 0.97;
                self.comb.damp = 0.15;
                ((sr / cutoff.max(20.0)).clamp(2.0, 4090.0), 0.0)
            }
            11 => {
                let t = (PI * cutoff.clamp(20.0, sr * 0.45) / sr).tan();
                self.ap.fb = res.clamp(0.0, 1.0) * 0.9;
                ((t - 1.0) / (t + 1.0), 0.0)
            }
            _ => (0.0, 0.0),
        };
        if !self.primed {
            self.from = self.to;
            self.primed = true;
        }
    }

    pub fn process(&mut self, buf: &mut [f32]) {
        let n = buf.len();
        if n == 0 {
            return;
        }
        let (g0, k0) = self.from;
        let (g1, k1) = self.to;
        let ramp = g0 != g1 || k0 != k1;
        let inv = 1.0 / n as f32;
        let lerp = |i: usize| {
            let t = (i + 1) as f32 * inv;
            (g0 + (g1 - g0) * t, k0 + (k1 - k0) * t)
        };
        match self.ty {
            0 => {}
            1..=5 => {
                let mode = self.ty - 1;
                let drive = self.drive;
                if !ramp {
                    self.svf.coefs(g1, k1);
                }
                let g = 1.0 + drive * 3.0;
                let comp = 1.0 / g.sqrt();
                for (i, x) in buf.iter_mut().enumerate() {
                    if ramp {
                        let (g, k) = lerp(i);
                        self.svf.coefs(g, k);
                    }
                    let v = if drive > 0.0 {
                        self.adaa.tick(*x * g) * comp
                    } else {
                        *x
                    };
                    *x = self.svf.tick(v, mode);
                }
            }
            6..=8 => {
                let tap = self.ty - 6;
                if !ramp {
                    self.ladder.coefs(g1, k1);
                }
                for (i, x) in buf.iter_mut().enumerate() {
                    if ramp {
                        let (g, k) = lerp(i);
                        self.ladder.coefs(g, k);
                    }
                    *x = if self.os_ladder {
                        let lad = &mut self.ladder;
                        self.os.process(*x, |s| lad.tick(s, tap))
                    } else {
                        self.ladder.tick(*x, tap)
                    };
                }
            }
            9 => {
                for x in buf.iter_mut() {
                    *x = self.formant.tick(*x);
                }
            }
            10 => {
                for (i, x) in buf.iter_mut().enumerate() {
                    self.comb.d = lerp(i).0;
                    *x = self.comb.tick(*x);
                }
            }
            _ => {
                for (i, x) in buf.iter_mut().enumerate() {
                    self.ap.a = lerp(i).0;
                    *x = self.ap.tick(*x);
                }
            }
        }
        self.from = self.to;
    }
}

/// Secondary SVF-only filter (serial), with the same per-sample coefficient ramp.
#[derive(Clone, Copy, Debug, Default)]
pub struct Filter2 {
    svf: Svf,
    pub ty: u8,
    primed: bool,
    from: (f32, f32),
    to: (f32, f32),
}

impl Filter2 {
    pub fn set(&mut self, ty: u8, cutoff: f32, res: f32, sr: f32) {
        if ty != self.ty {
            self.primed = false;
        }
        self.ty = ty;
        if ty > 0 {
            self.to = Svf::gk(cutoff, res, sr);
            if !self.primed {
                self.from = self.to;
                self.primed = true;
            }
        }
    }
    pub fn reset(&mut self) {
        self.svf.reset();
        self.primed = false;
    }
    pub fn process(&mut self, buf: &mut [f32]) {
        if self.ty == 0 || buf.is_empty() {
            return;
        }
        let mode = self.ty - 1;
        let ((g0, k0), (g1, k1)) = (self.from, self.to);
        if g0 == g1 && k0 == k1 {
            self.svf.coefs(g1, k1);
            for x in buf.iter_mut() {
                *x = self.svf.tick(*x, mode);
            }
        } else {
            let inv = 1.0 / buf.len() as f32;
            for (i, x) in buf.iter_mut().enumerate() {
                let t = (i + 1) as f32 * inv;
                self.svf.coefs(g0 + (g1 - g0) * t, k0 + (k1 - k0) * t);
                *x = self.svf.tick(*x, mode);
            }
        }
        self.from = self.to;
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

    /// Error (dB relative to the reference) of a resonant sweep driven by 32-sample control blocks
    /// against the same filter recomputed every sample.
    fn sweep_error_db(stepped: bool, ty: u8) -> f32 {
        let sr = 48000.0;
        let n = 24000;
        let mut rng = crate::util::Rng::new(7);
        let x: Vec<f32> = (0..n).map(|_| rng.bipolar() * 0.5).collect();
        let cut = |i: usize| 80.0 * 128f32.powf(i as f32 / n as f32);
        let mut r = VoiceFilter::default();
        let mut yr = vec![0.0f32; n];
        for i in 0..n {
            r.set(ty, cut(i), 0.85, 0.0, 0.0, 0.0, sr);
            let mut s = [x[i]];
            r.process(&mut s);
            yr[i] = s[0];
        }
        let mut b = VoiceFilter::default();
        let mut yb = x.clone();
        for (k, blk) in yb.chunks_mut(32).enumerate() {
            let c = cut(k * 32 + blk.len() - 1);
            if stepped {
                // emulate block-rate stepping: snap the ramp start to the new target
                b.set(ty, c, 0.85, 0.0, 0.0, 0.0, sr);
                b.from = b.to;
            } else {
                b.set(ty, c, 0.85, 0.0, 0.0, 0.0, sr);
            }
            b.process(blk);
        }
        let err: f32 = (2000..n).map(|i| (yb[i] - yr[i]).powi(2)).sum();
        let sig: f32 = (2000..n).map(|i| yr[i].powi(2)).sum();
        10.0 * (err / sig).log10()
    }

    #[test]
    fn block_rate_sweeps_follow_per_sample_sweeps() {
        for ty in [1u8, 6, 10, 11] {
            let ramp = sweep_error_db(false, ty);
            let step = sweep_error_db(true, ty);
            assert!(ramp < -50.0, "type {ty}: ramped sweep error {ramp:.1} dB");
            assert!(
                ramp < step - 15.0,
                "type {ty}: ramp {ramp:.1} dB vs step {step:.1} dB"
            );
        }
    }

    #[test]
    fn oversampler_rejects_images() {
        // a 15 kHz sine through a squarer at 2x: the 30 kHz product must not fold back to 18 kHz
        let sr = 48000.0;
        let n = 1 << 14;
        let f = sr * 5120.0 / n as f32; // bin-centred, 15 kHz
        let x = sine(f, sr, n);
        let mut os = Oversampler2x::new();
        let y: Vec<f64> = x.iter().map(|&v| os.process(v, |s| s * s) as f64).collect();
        let (mut re, mut im) = (y.clone(), vec![0.0f64; n]);
        crate::util::fft(&mut re, &mut im, false);
        let mag = |k: usize| (re[k] * re[k] + im[k] * im[k]).sqrt();
        let alias = mag(n - 2 * 5120); // 48k - 30k = 18k
        let dc = mag(0);
        assert!(
            20.0 * (alias / dc).log10() < -60.0,
            "alias {:.1} dB",
            20.0 * (alias / dc).log10()
        );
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
