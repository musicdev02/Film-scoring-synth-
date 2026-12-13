//! Small DSP utilities: math helpers, RNG, FFT, DC blocker, one-pole filters.

pub const TAU: f32 = std::f32::consts::TAU;
pub const PI: f32 = std::f32::consts::PI;

/// Internal processing block size (control rate = sr / BLOCK).
pub const BLOCK: usize = 32;

#[inline(always)]
pub fn flush(x: f32) -> f32 {
    if x.abs() < 1.0e-20 {
        0.0
    } else {
        x
    }
}

#[inline(always)]
pub fn sanitize(x: f32) -> f32 {
    if x.is_finite() {
        x
    } else {
        0.0
    }
}

#[inline(always)]
pub fn db_to_lin(db: f32) -> f32 {
    10.0f32.powf(db * 0.05)
}

#[inline(always)]
pub fn lin_to_db(x: f32) -> f32 {
    20.0 * x.max(1.0e-9).log10()
}

#[inline(always)]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline(always)]
pub fn semi_to_ratio(s: f32) -> f32 {
    (s * (std::f32::consts::LN_2 / 12.0)).exp()
}

#[inline(always)]
pub fn smoothstep(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Tanh for saturation stages, bounded to [-1, 1].
///
/// Phase-01 measurement (W2): the previous rational approximation
/// `x(27+x²)/(27+9x²)` clamped at ±3 had a max error of 0.024 vs true tanh
/// (not the claimed ~2e-3) and a hard flat knee beyond ±3, so hot signals
/// were clipped into a fixed shape instead of a progressively softer asymptote.
/// Iterating with libm `tanh` was accurate but too slow in per-voice drive
/// paths (`bench`: ~+25-35% on the heavy patch), so this is a Padé [7/6]
/// approximant (coefficients derived exactly from the tanh series):
/// max error 4e-6 on [0, 3.5], ~1e-4 at the ±5 clamp where the true
/// derivative is already <2e-4, for a handful of multiplies and one divide.
#[inline(always)]
pub fn fast_tanh(x: f32) -> f32 {
    let x = x.clamp(-5.0, 5.0);
    let x2 = x * x;
    let x4 = x2 * x2;
    let x6 = x4 * x2;
    let num = x * (1.0 + (5.0 / 39.0) * x2 + (2.0 / 715.0) * x4 + (1.0 / 135135.0) * x6);
    let den = 1.0 + (6.0 / 13.0) * x2 + (10.0 / 429.0) * x4 + (4.0 / 19305.0) * x6;
    num / den
}

/// sin(2*pi*p) with a 9th order odd polynomial (error < 4e-6).
#[inline(always)]
pub fn sin_turns(p: f32) -> f32 {
    let p = p - p.floor();
    let x = if p > 0.75 {
        p - 1.0
    } else if p > 0.25 {
        0.5 - p
    } else {
        p
    };
    let u = x * TAU;
    let u2 = u * u;
    u * (1.0
        + u2 * (-1.0 / 6.0 + u2 * (1.0 / 120.0 + u2 * (-1.0 / 5040.0 + u2 * (1.0 / 362880.0)))))
}

#[inline(always)]
pub fn cos_turns(p: f32) -> f32 {
    sin_turns(p + 0.25)
}

/// xorshift64* RNG, deterministic and allocation free.
#[derive(Clone, Debug)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03);
        if r.0 == 0 {
            r.0 = 0x1234_5678_9ABC_DEF1;
        }
        r.next_u32();
        r
    }
    #[inline(always)]
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32
    }
    /// Uniform in [0, 1).
    #[inline(always)]
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 * (1.0 / 16_777_216.0)
    }
    /// Uniform in [-1, 1).
    #[inline(always)]
    pub fn bipolar(&mut self) -> f32 {
        self.next_f32() * 2.0 - 1.0
    }
}

/// One-pole low-pass (y += k*(x-y)).
#[derive(Clone, Copy, Debug, Default)]
pub struct OnePole {
    pub y: f32,
    pub k: f32,
}

impl OnePole {
    pub fn set_cutoff(&mut self, fc: f32, sr: f32) {
        self.k = 1.0 - (-TAU * (fc / sr).min(0.49)).exp();
    }
    pub fn set_time(&mut self, secs: f32, sr: f32) {
        self.k = 1.0 - (-1.0 / (secs.max(1.0e-5) * sr)).exp();
    }
    #[inline(always)]
    pub fn tick(&mut self, x: f32) -> f32 {
        self.y += self.k * (x - self.y);
        self.y = flush(self.y);
        self.y
    }
}

/// DC blocking high-pass (about 5 Hz).
#[derive(Clone, Copy, Debug, Default)]
pub struct DcBlocker {
    x1: f32,
    y1: f32,
    r: f32,
}

impl DcBlocker {
    pub fn new(sr: f32) -> Self {
        DcBlocker {
            x1: 0.0,
            y1: 0.0,
            r: 1.0 - (TAU * 5.0 / sr),
        }
    }
    #[inline(always)]
    pub fn tick(&mut self, x: f32) -> f32 {
        let y = x - self.x1 + self.r * self.y1;
        self.x1 = x;
        self.y1 = flush(y);
        self.y1
    }
}

/// Circular delay line with cubic Hermite interpolation. Fixed capacity.
#[derive(Clone, Debug)]
pub struct DelayLine {
    buf: Vec<f32>,
    mask: usize,
    pos: usize,
}

impl DelayLine {
    pub fn new(max_samples: usize) -> Self {
        let n = (max_samples + 4).next_power_of_two();
        DelayLine {
            buf: vec![0.0; n],
            mask: n - 1,
            pos: 0,
        }
    }
    pub fn clear(&mut self) {
        self.buf.iter_mut().for_each(|x| *x = 0.0);
    }
    #[inline(always)]
    pub fn push(&mut self, x: f32) {
        self.pos = (self.pos + 1) & self.mask;
        self.buf[self.pos] = x;
    }
    /// Read `d` samples back (d >= 0); d = 0 is the most recently pushed sample.
    ///
    /// 4-point cubic Hermite interpolation: unlike linear interpolation it keeps the top octave
    /// when a modulated read position sits between samples (chorus, flanger, reverb lines), so
    /// modulation does not dull the sound or add a fluttering low-pass. Falls back to linear for
    /// d < 1, where the sample after the read point has not been written yet.
    #[inline(always)]
    pub fn read(&self, d: f32) -> f32 {
        let d = d.clamp(0.0, (self.mask - 3) as f32);
        let di = d as usize;
        let f = d - di as f32;
        let at = |k: usize| self.buf[(self.pos.wrapping_sub(k)) & self.mask];
        let (y0, y1) = (at(di), at(di + 1));
        if di == 0 {
            return y0 + (y1 - y0) * f;
        }
        let (ym1, y2) = (at(di - 1), at(di + 2));
        let c1 = 0.5 * (y1 - ym1);
        let c2 = ym1 - 2.5 * y0 + 2.0 * y1 - 0.5 * y2;
        let c3 = 0.5 * (y2 - ym1) + 1.5 * (y0 - y1);
        ((c3 * f + c2) * f + c1) * f + y0
    }
    #[inline(always)]
    pub fn read_int(&self, d: usize) -> f32 {
        self.buf[(self.pos.wrapping_sub(d)) & self.mask]
    }
    pub fn capacity(&self) -> usize {
        self.mask + 1
    }
}

/// In-place radix-2 complex FFT (f64). `re.len()` must be a power of two.
pub fn fft(re: &mut [f64], im: &mut [f64], inverse: bool) {
    let n = re.len();
    assert!(n.is_power_of_two() && im.len() == n);
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = 2.0 * std::f64::consts::PI / len as f64 * if inverse { 1.0 } else { -1.0 };
        let (wr, wi) = (ang.cos(), ang.sin());
        let mut i = 0;
        while i < n {
            let (mut cr, mut ci) = (1.0f64, 0.0f64);
            for k in 0..len / 2 {
                let (a, b) = (i + k, i + k + len / 2);
                let tr = re[b] * cr - im[b] * ci;
                let ti = re[b] * ci + im[b] * cr;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let ncr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = ncr;
            }
            i += len;
        }
        len <<= 1;
    }
    if inverse {
        let s = 1.0 / n as f64;
        for i in 0..n {
            re[i] *= s;
            im[i] *= s;
        }
    }
}

/// Magnitude spectrum (first n/2+1 bins) of a real signal with a Hann window.
pub fn magnitude_spectrum(x: &[f32]) -> Vec<f64> {
    let n = x.len().next_power_of_two() / if x.len().is_power_of_two() { 1 } else { 2 };
    let n = n.max(2);
    let mut re: Vec<f64> = (0..n)
        .map(|i| {
            let w = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos();
            x[i] as f64 * w
        })
        .collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im, false);
    (0..=n / 2)
        .map(|i| (re[i] * re[i] + im[i] * im[i]).sqrt() / n as f64)
        .collect()
}

/// Magnitude spectrum with a rectangular window (use with coherent sampling). `x.len()` must be a
/// power of two.
pub fn magnitude_spectrum_rect(x: &[f32]) -> Vec<f64> {
    let n = x.len();
    let mut re: Vec<f64> = x.iter().map(|&v| v as f64).collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im, false);
    (0..=n / 2)
        .map(|i| (re[i] * re[i] + im[i] * im[i]).sqrt() / n as f64)
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn delay_read_is_exact_on_integers_and_keeps_highs_between() {
        let mut d = DelayLine::new(64);
        for i in 0..40 {
            d.push(i as f32);
        }
        assert_eq!(d.read(0.0), 39.0);
        assert_eq!(d.read(5.0), 34.0);
        assert!((d.read(5.5) - 33.5).abs() < 1e-5, "ramp is reproduced");
        // a sine at 0.4 * Nyquist read half way between samples: linear interpolation loses
        // 1.8 dB (cos(0.2 pi)), the cubic read must stay within 0.6 dB
        let w = 0.4 * PI;
        let mut d = DelayLine::new(64);
        let (mut e_in, mut e_out) = (0.0f32, 0.0f32);
        for i in 0..2000 {
            let x = (w * i as f32).sin();
            d.push(x);
            if i > 100 {
                e_in += x * x;
                e_out += d.read(10.5).powi(2);
            }
        }
        let db = 10.0 * (e_out / e_in).log10();
        assert!(db > -0.6, "cubic read level {db} dB");
    }

    use super::*;

    #[test]
    fn sin_accuracy() {
        let mut worst = 0.0f32;
        for i in 0..10000 {
            let p = i as f32 / 10000.0 * 3.0 - 1.0;
            let e = (sin_turns(p) - (p * TAU).sin()).abs();
            worst = worst.max(e);
        }
        assert!(worst < 1.0e-5, "worst {worst}");
    }

    #[test]
    fn fft_roundtrip() {
        let mut re: Vec<f64> = (0..64).map(|i| ((i * 7) % 13) as f64).collect();
        let orig = re.clone();
        let mut im = vec![0.0; 64];
        fft(&mut re, &mut im, false);
        fft(&mut re, &mut im, true);
        for i in 0..64 {
            assert!((re[i] - orig[i]).abs() < 1e-9);
        }
    }

    #[test]
    fn rng_deterministic() {
        let mut a = Rng::new(5);
        let mut b = Rng::new(5);
        for _ in 0..100 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
        let v = a.next_f32();
        assert!((0.0..1.0).contains(&v));
    }

    #[test]
    fn delay_line_reads_back() {
        let mut d = DelayLine::new(100);
        for i in 0..50 {
            d.push(i as f32);
        }
        assert_eq!(d.read(0.0), 49.0);
        assert_eq!(d.read(10.0), 39.0);
        assert!((d.read(10.5) - 38.5).abs() < 1e-6);
    }
}
