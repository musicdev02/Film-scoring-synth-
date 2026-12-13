//! Mip-mapped wavetable oscillator with generated tables (no binary assets).

use super::analog::MAX_UNI;
use crate::params::WT_NAMES;
use crate::util::{fft, Rng};
use std::sync::OnceLock;

pub const SIZE: usize = 2048;
pub const FRAMES: usize = 16;
pub const MIPS: usize = 9;
const HMAX: usize = 512;

pub struct Table {
    /// mips[level] holds FRAMES * SIZE samples; level k is band-limited to HMAX >> k harmonics.
    pub mips: Vec<Vec<f32>>,
}

pub struct WtBank {
    pub tables: Vec<Table>,
}

static BANK: OnceLock<WtBank> = OnceLock::new();

pub fn bank() -> &'static WtBank {
    BANK.get_or_init(WtBank::generate)
}

type Spec = Vec<(f32, f32)>; // (amplitude, phase radians) for harmonics 1..=HMAX at index h-1

fn smooth_mix(a: &Spec, b: &Spec, t: f32) -> Spec {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| (x.0 + (y.0 - x.0) * t, x.1 + (y.1 - x.1) * t))
        .collect()
}

fn spec_from<F: FnMut(usize) -> f32>(mut f: F) -> Spec {
    (1..=HMAX).map(|h| (f(h), 0.0)).collect()
}

fn s_sine() -> Spec {
    spec_from(|h| if h == 1 { 1.0 } else { 0.0 })
}
fn s_tri() -> Spec {
    spec_from(|h| {
        if h % 2 == 1 {
            let sign = if (h / 2) % 2 == 0 { 1.0 } else { -1.0 };
            sign * 8.0 / (std::f32::consts::PI.powi(2) * (h * h) as f32)
        } else {
            0.0
        }
    })
}
fn s_saw() -> Spec {
    spec_from(|h| {
        let sign = if h % 2 == 1 { 1.0 } else { -1.0 };
        sign * 2.0 / (std::f32::consts::PI * h as f32)
    })
}
fn s_square() -> Spec {
    spec_from(|h| {
        if h % 2 == 1 {
            4.0 / (std::f32::consts::PI * h as f32)
        } else {
            0.0
        }
    })
}

const VOWELS: [[(f32, f32, f32); 3]; 5] = [
    [
        (800.0, 1.0, 90.0),
        (1150.0, 0.5, 110.0),
        (2900.0, 0.25, 150.0),
    ],
    [
        (400.0, 1.0, 70.0),
        (1600.0, 0.5, 100.0),
        (2700.0, 0.3, 150.0),
    ],
    [
        (350.0, 1.0, 60.0),
        (1700.0, 0.4, 100.0),
        (2700.0, 0.35, 150.0),
    ],
    [(450.0, 1.0, 70.0), (800.0, 0.5, 90.0), (2830.0, 0.2, 150.0)],
    [
        (325.0, 1.0, 60.0),
        (700.0, 0.4, 80.0),
        (2530.0, 0.15, 150.0),
    ],
];

fn vowel_spec(pos: f32, f0: f32, floor: f32, slope: f32) -> Spec {
    let p = pos.clamp(0.0, 3.999);
    let i = p as usize;
    let fr = p - i as f32;
    spec_from(|h| {
        let f = h as f32 * f0;
        let mut a = 0.0;
        for k in 0..3 {
            let (f1, a1, b1) = VOWELS[i][k];
            let (f2, a2, b2) = VOWELS[i + 1][k];
            let fc = f1 + (f2 - f1) * fr;
            let am = a1 + (a2 - a1) * fr;
            let bw = (b1 + (b2 - b1) * fr) * 1.5;
            a += am * (-0.5 * ((f - fc) / bw).powi(2)).exp();
        }
        (a + floor) / (h as f32).powf(slope)
    })
}

fn make_spec(table: usize, f: usize) -> Option<Spec> {
    let u = f as f32 / (FRAMES - 1) as f32;
    let mut rng = Rng::new(1000 + table as u64 * 77 + f as u64);
    Some(match table {
        0 => {
            let x = u * 3.0;
            let seg = (x as usize).min(2);
            let t = x - seg as f32;
            let (a, b) = match seg {
                0 => (s_sine(), s_tri()),
                1 => (s_tri(), s_saw()),
                _ => (s_saw(), s_square()),
            };
            smooth_mix(&a, &b, t)
        }
        1 => {
            let w = 0.5 - u * 0.45;
            (1..=HMAX)
                .map(|h| {
                    let hf = h as f32;
                    let a =
                        2.0 / (std::f32::consts::PI * hf) * (std::f32::consts::PI * hf * w).sin();
                    (
                        a,
                        std::f32::consts::FRAC_PI_2 - hf * std::f32::consts::PI * w,
                    )
                })
                .collect()
        }
        2 => vowel_spec(u * 3.999, 110.0, 0.02, 1.0),
        3 => {
            let bars = [1usize, 2, 3, 4, 6, 8, 10, 12, 16];
            let mut s = spec_from(|_| 0.0);
            for (i, b) in bars.iter().enumerate() {
                let lv = 0.5 + 0.5 * (u * 5.0 + i as f32 * 1.7).sin();
                s[b - 1].0 = lv * if i == 0 { 1.0 } else { 0.7 };
            }
            s
        }
        // Tables 4/9: phases come from a fixed per-table stream (same every
        // frame) so waveform morphing between frames cannot cancel energy at
        // midpoints (measured dips to -5.2 dB with per-frame random phases).
        4 => {
            let mut prng = Rng::new(7400);
            let phases: Vec<f32> = (0..HMAX)
                .map(|_| prng.next_f32() * std::f32::consts::TAU)
                .collect();
            (1..=HMAX)
                .map(|h| {
                    let keep = h <= 40 || rng.next_f32() < 0.03;
                    let a = if keep {
                        rng.next_f32() * (h as f32).powf(-0.7)
                    } else {
                        0.0
                    };
                    (a, phases[h - 1])
                })
                .collect()
        }
        5 => {
            let p = 1.5 + u * 4.5;
            spec_from(|h| {
                let hf = h as f32;
                hf.powf(-0.6)
                    * (std::f32::consts::PI * hf / p).sin().powi(2)
                    * if h < 60 { 1.0 } else { 0.0 }
            })
        }
        6 => vowel_spec(u * 3.999 * 0.6 + 0.4, 220.0, 0.05, 1.2),
        7 => {
            let r = 0.5 + u * 2.5;
            spec_from(|h| {
                let hf = h as f32;
                hf.powf(-0.7)
                    * (std::f32::consts::PI * hf * r).sin().abs()
                    * if h < 80 { 1.0 } else { 0.0 }
            })
        }
        8 => return None, // time-domain generated
        9 => {
            let mut prng = Rng::new(9400);
            let phases: Vec<f32> = (0..HMAX)
                .map(|_| prng.next_f32() * std::f32::consts::TAU)
                .collect();
            (1..=HMAX)
                .map(|h| {
                    let a = if h <= 128 {
                        (0.3 + 0.7 * rng.next_f32()) * (h as f32).powf(-0.4)
                    } else {
                        0.0
                    };
                    (a, phases[h - 1])
                })
                .collect()
        }
        10 => {
            let mut base = Rng::new(555);
            spec_from(|h| {
                let cyc = 1.0 + (base.next_u32() % 3) as f32;
                let ph = base.next_f32();
                let m = 0.5 + 0.5 * (std::f32::consts::TAU * (u * cyc + ph)).sin();
                if h <= 48 {
                    m / (h as f32).powf(0.9)
                } else {
                    0.0
                }
            })
        }
        _ => {
            let saw = s_saw();
            let warm = spec_from(|h| {
                if h <= 24 {
                    (-(h as f32) / (3.0 + 5.0 * u)).exp() * 1.4
                } else {
                    0.0
                }
            });
            smooth_mix(&warm, &saw, u * u * 0.6)
        }
    })
}

fn sync_frame(f: usize) -> Vec<f64> {
    let u = f as f64 / (FRAMES - 1) as f64;
    let ratio = 1.0 + u * 6.0;
    (0..SIZE)
        .map(|n| {
            let t = n as f64 / SIZE as f64;
            (t * ratio).fract() * 2.0 - 1.0
        })
        .collect()
}

impl WtBank {
    pub fn generate() -> WtBank {
        let mut tables = Vec::new();
        for t in 0..WT_NAMES.len() {
            // frame spectra as complex bins
            let mut frames_spec: Vec<(Vec<f64>, Vec<f64>)> = Vec::new();
            for f in 0..FRAMES {
                let mut re = vec![0.0f64; SIZE];
                let mut im = vec![0.0f64; SIZE];
                match make_spec(t, f) {
                    Some(spec) => {
                        for (hi, (a, ph)) in spec.iter().enumerate() {
                            let h = hi + 1;
                            let amp = *a as f64 * SIZE as f64 * 0.5;
                            let ph = *ph as f64;
                            re[h] = amp * ph.sin();
                            im[h] = -amp * ph.cos();
                            re[SIZE - h] = re[h];
                            im[SIZE - h] = -im[h];
                        }
                    }
                    None => {
                        re = sync_frame(f);
                        im = vec![0.0; SIZE];
                        fft(&mut re, &mut im, false);
                    }
                }
                frames_spec.push((re, im));
            }
            let mut mips = vec![vec![0.0f32; FRAMES * SIZE]; MIPS];
            for f in 0..FRAMES {
                let mut scale = 1.0f64;
                let mut target_rms = 0.0f64;
                for (lvl, mip) in mips.iter_mut().enumerate() {
                    let limit = (HMAX >> lvl).max(1);
                    let (sre, sim) = &frames_spec[f];
                    let mut re = vec![0.0f64; SIZE];
                    let mut im = vec![0.0f64; SIZE];
                    for h in 1..=limit.min(HMAX) {
                        // gentle taper over the top quarter to reduce Gibbs ringing
                        let edge = limit as f64 * 0.75;
                        let w = if (h as f64) > edge {
                            let x = (h as f64 - edge) / (limit as f64 - edge + 1.0);
                            0.5 + 0.5 * (std::f64::consts::PI * x).cos()
                        } else {
                            1.0
                        };
                        re[h] = sre[h] * w;
                        im[h] = sim[h] * w;
                        re[SIZE - h] = sre[SIZE - h] * w;
                        im[SIZE - h] = sim[SIZE - h] * w;
                    }
                    fft(&mut re, &mut im, true);
                    // Iteration 126: per-mip RMS normalization to the lvl0
                    // frame RMS. Truncating harmonics dropped bright frames
                    // by up to 1.36 dB at mip thresholds (formant @3 kHz),
                    // thumping on pitch glides across thresholds. Peak-capped
                    // at 0.98 so the compensation cannot clip.
                    let mut gain = 1.0f64;
                    if lvl == 0 {
                        let pk = re.iter().fold(0.0f64, |a, b| a.max(b.abs())).max(1e-9);
                        scale = 0.9 / pk;
                        target_rms = (re.iter().map(|v| (v * scale).powi(2)).sum::<f64>()
                            / SIZE as f64)
                            .sqrt();
                    } else {
                        let raw_rms = (re.iter().map(|v| v * v).sum::<f64>() / SIZE as f64).sqrt();
                        if raw_rms > 1e-12 {
                            gain = target_rms / (raw_rms * scale);
                        }
                        let pk = re.iter().fold(0.0f64, |a, b| a.max(b.abs())) * scale * gain;
                        if pk > 0.98 {
                            gain *= 0.98 / pk;
                        }
                    }
                    for n in 0..SIZE {
                        mip[f * SIZE + n] = (re[n] * scale * gain) as f32;
                    }
                }
            }
            tables.push(Table { mips });
        }
        WtBank { tables }
    }
}

/// Choose the mip level that avoids aliasing for a fundamental `f0` at sample rate `sr`.
#[inline]
pub fn mip_for(f0: f32, sr: f32) -> usize {
    let hmax = (0.5 * sr / f0.max(1.0)).max(1.0);
    let mut lvl = 0;
    while lvl < MIPS - 1 && (HMAX >> lvl) as f32 > hmax {
        lvl += 1;
    }
    lvl
}

/// Half-octave mip-mapped single-cycle saw, square and triangle tables used by the analog
/// oscillators. The triangle is in sine phase (0 at t = 0, rising).
pub struct ClassicBank {
    pub saw: Vec<Vec<f32>>,
    pub square: Vec<Vec<f32>>,
    pub tri: Vec<Vec<f32>>,
    /// Pulse-width square tables: [duty step][mip][samples], duty = 0.05 + step*0.05.
    /// PolyBLEP PWM measured -27.9 dB alias (Phase-01 W8) vs -109.9 dB for the 50%
    /// table; interpolating between adjacent band-limited duty tables keeps the
    /// mip limit at every duty, including while PW is modulated.
    pub pw_square: Vec<Vec<Vec<f32>>>,
}

/// Fourier spec of a zero-mean ±1 square wave with duty cycle `pw` (high on [0, pw)).
/// Cosine coeff a_h = (2/πh)·sin(2πh·pw), sine coeff b_h = (2/πh)·(1−cos(2πh·pw));
/// stored as (amplitude, phase) with amplitude·sin(θ+phase) = a_h·cosθ + b_h·sinθ.
pub fn pw_square_spec(pw: f32) -> Spec {
    (1..=HMAX)
        .map(|h| {
            let hf = h as f32;
            let a =
                (2.0 / (std::f32::consts::PI * hf)) * (2.0 * std::f32::consts::PI * hf * pw).sin();
            let b = (2.0 / (std::f32::consts::PI * hf))
                * (1.0 - (2.0 * std::f32::consts::PI * hf * pw).cos());
            ((a * a + b * b).sqrt(), a.atan2(b))
        })
        .collect()
}

pub const PW_STEPS: usize = 19;

pub const CLASSIC_MIPS: usize = 17;
static CLASSIC: OnceLock<ClassicBank> = OnceLock::new();

pub fn classic() -> &'static ClassicBank {
    CLASSIC.get_or_init(|| {
        let build = |spec: Spec| -> Vec<Vec<f32>> {
            let mut out = Vec::new();
            let mut scale = 1.0f64;
            let mut target_rms = 0.0f64;
            for lvl in 0..CLASSIC_MIPS {
                let limit = classic_limit(lvl);
                let mut re = vec![0.0f64; SIZE];
                let mut im = vec![0.0f64; SIZE];
                for h in 1..=limit {
                    let (amp, ph) = spec[h - 1];
                    let a = amp as f64 * SIZE as f64 * 0.5;
                    // light sigma taper on the top 10% of harmonics against Gibbs ringing
                    let edge = limit as f64 * 0.9;
                    let w = if (h as f64) > edge {
                        let x = (h as f64 - edge) / (limit as f64 - edge + 1.0);
                        0.5 + 0.5 * (std::f64::consts::PI * x).cos()
                    } else {
                        1.0
                    };
                    // amp·sin(θ+ph): re = a·sin(ph), im = −a·cos(ph) (ph=0 ⇒ pure sine)
                    re[h] = a * (ph as f64).sin() * w;
                    im[h] = -a * (ph as f64).cos() * w;
                    re[SIZE - h] = re[h];
                    im[SIZE - h] = -im[h];
                }
                fft(&mut re, &mut im, true);
                // Iteration 127: per-level RMS normalization to lvl0 (same
                // defect as Iter 126, smaller at half-octave steps: worst
                // measured -0.61 dB, saw @6 kHz threshold). Peak-capped 0.98.
                let mut gain = 1.0f64;
                if lvl == 0 {
                    scale = 0.98 / re.iter().fold(0.0f64, |a, b| a.max(b.abs())).max(1e-9);
                    target_rms =
                        (re.iter().map(|v| (v * scale).powi(2)).sum::<f64>() / SIZE as f64).sqrt();
                } else {
                    let raw_rms = (re.iter().map(|v| v * v).sum::<f64>() / SIZE as f64).sqrt();
                    if raw_rms > 1e-12 {
                        gain = target_rms / (raw_rms * scale);
                    }
                    let pk = re.iter().fold(0.0f64, |a, b| a.max(b.abs())) * scale * gain;
                    if pk > 0.98 {
                        gain *= 0.98 / pk;
                    }
                }
                out.push(re.iter().map(|v| (*v * scale * gain) as f32).collect());
            }
            out
        };
        ClassicBank {
            saw: build(s_saw()),
            square: build(s_square()),
            tri: build(s_tri()),
            pw_square: (0..PW_STEPS)
                .map(|i| build(pw_square_spec(0.05 + 0.05 * i as f32)))
                .collect(),
        }
    })
}

fn classic_limit(lvl: usize) -> usize {
    ((HMAX as f32) / (lvl as f32 * 0.5).exp2()).floor().max(1.0) as usize
}

/// Half-octave mip level for fundamental `f0` that stays below Nyquist.
#[inline]
pub fn classic_level(f0: f32, sr: f32) -> usize {
    let hmax = (0.5 * sr / f0.max(1.0)).max(1.0);
    let mut lvl = 0;
    while lvl < CLASSIC_MIPS - 1 && classic_limit(lvl) as f32 > hmax {
        lvl += 1;
    }
    lvl
}

#[inline(always)]
pub fn read(frame: &[f32], t: f32) -> f32 {
    let x = t * SIZE as f32;
    let i = x as usize;
    let f = x - i as f32;
    let a = frame[i & (SIZE - 1)];
    let b = frame[(i + 1) & (SIZE - 1)];
    a + (b - a) * f
}

#[derive(Clone, Debug)]
pub struct WtOsc {
    ph: [f32; MAX_UNI],
}

impl Default for WtOsc {
    fn default() -> Self {
        Self::new()
    }
}

impl WtOsc {
    pub fn new() -> Self {
        WtOsc { ph: [0.0; MAX_UNI] }
    }
    pub fn reset(&mut self, rng: &mut Rng, phase_rand: f32) {
        for p in self.ph.iter_mut() {
            *p = rng.next_f32() * phase_rand;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        table: usize,
        pos: f32,
        f0: f32,
        uni: usize,
        detune_cents: f32,
        spread: f32,
        sr: f32,
        out_l: &mut [f32],
        out_r: &mut [f32],
    ) {
        let n = out_l.len();
        out_l.iter_mut().for_each(|x| *x = 0.0);
        out_r.iter_mut().for_each(|x| *x = 0.0);
        let tab = &bank().tables[table.min(WT_NAMES.len() - 1)];
        let fpos = pos.clamp(0.0, 1.0) * (FRAMES - 1) as f32;
        let fa = (fpos as usize).min(FRAMES - 2);
        let fb = fa + 1;
        let w = fpos - fa as f32;
        let uni = uni.clamp(1, MAX_UNI);
        let norm = 1.0 / (uni as f32).sqrt();
        for i in 0..uni {
            let u = if uni == 1 {
                0.0
            } else {
                i as f32 / (uni - 1) as f32 * 2.0 - 1.0
            };
            let f = f0 * (u * detune_cents * (std::f32::consts::LN_2 / 1200.0)).exp();
            let lvl = mip_for(f, sr);
            let mip = &tab.mips[lvl];
            let a = &mip[fa * SIZE..(fa + 1) * SIZE];
            let b = &mip[fb * SIZE..(fb + 1) * SIZE];
            let pan = (u * spread).clamp(-1.0, 1.0);
            let ang = (pan * 0.5 + 0.5) * std::f32::consts::FRAC_PI_2;
            let (gl, gr) = (
                ang.cos() * norm * std::f32::consts::SQRT_2,
                ang.sin() * norm * std::f32::consts::SQRT_2,
            );
            let dt = (f / sr).min(0.49);
            let mut t = self.ph[i];
            for k in 0..n {
                let va = read(a, t);
                let vb = read(b, t);
                let y = va + (vb - va) * w;
                out_l[k] += y * gl;
                out_r[k] += y * gr;
                t += dt;
                if t >= 1.0 {
                    t -= 1.0;
                }
            }
            self.ph[i] = t;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bank_generates_bounded_tables() {
        let b = bank();
        assert_eq!(b.tables.len(), WT_NAMES.len());
        for (ti, t) in b.tables.iter().enumerate() {
            for (lvl, m) in t.mips.iter().enumerate() {
                let pk = m.iter().fold(0.0f32, |a, x| a.max(x.abs()));
                assert!(pk.is_finite() && pk < 3.0, "table {ti} lvl {lvl} peak {pk}");
            }
            let pk0 = t.mips[0].iter().fold(0.0f32, |a, x| a.max(x.abs()));
            assert!(pk0 > 0.3, "table {ti} too quiet {pk0}");
        }
    }

    #[test]
    fn mip_selection_monotonic() {
        assert_eq!(mip_for(20.0, 48000.0), 0);
        assert!(mip_for(2000.0, 48000.0) > mip_for(200.0, 48000.0));
        assert_eq!(mip_for(20000.0, 48000.0), MIPS - 1);
    }

    #[test]
    fn oscillator_runs_and_pitch_is_right() {
        let mut o = WtOsc::new();
        let (mut l, mut r) = (vec![0.0; 4800], vec![0.0; 4800]);
        o.render(0, 0.5, 480.0, 1, 0.0, 0.0, 48000.0, &mut l, &mut r);
        // 480 Hz at 48k: period 100 samples; count rising zero crossings in 4800 samples = 48
        let c = l.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        assert!((47..=49).contains(&c), "crossings {c}");
    }
}
