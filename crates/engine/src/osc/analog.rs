//! Band-limited analog-style oscillators with unison: mip-mapped saw / square / triangle tables,
//! PolyBLEP for pulse-width modulation.

use super::noise::Noise;
use super::wavetable::{classic, classic_level, read};
use super::{blamp_corner, blep_step, wrap01};
use crate::util::{sin_turns, Rng};

pub const MAX_UNI: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct AnalogParams {
    /// Base frequencies in Hz.
    pub f1: f32,
    pub f2: f32,
    pub wave1: u8,
    pub wave2: u8,
    pub pw: f32,
    pub level1: f32,
    pub level2: f32,
    pub sub: f32,
    pub sub_square: bool,
    pub sub_oct: u8,
    pub noise: f32,
    pub noise_kind: u8,
    pub uni: usize,
    pub detune_cents: f32,
    pub spread: f32,
    pub sr: f32,
}

#[derive(Clone, Debug)]
pub struct AnalogOsc {
    ph1: [f32; MAX_UNI],
    ph2: [f32; MAX_UNI],
    sub_ph: f32,
    /// One noise generator per channel: pink/brown are stateful filters, so a single
    /// shared instance ticked alternately for L/R interleaves the two channels through
    /// the same poles (wrong slope, L/R correlation ~+0.8 measured in Phase 01).
    noise: [Noise; 2],
}

#[inline(always)]
pub fn saw(t: f32, dt: f32) -> f32 {
    2.0 * t - 1.0 + blep_step(t, dt, -2.0)
}

#[inline(always)]
pub fn square(t: f32, dt: f32, pw: f32) -> f32 {
    let naive = if t < pw { 1.0 } else { -1.0 };
    naive + blep_step(t, dt, 2.0) + blep_step(wrap01(t - pw + 1.0), dt, -2.0)
}

#[inline(always)]
pub fn tri(t: f32, dt: f32) -> f32 {
    let naive = if t < 0.5 {
        4.0 * t - 1.0
    } else {
        3.0 - 4.0 * t
    };
    naive + blamp_corner(t, dt, 8.0 * dt) + blamp_corner(wrap01(t + 0.5), dt, -8.0 * dt)
}

#[inline(always)]
pub fn wave_sample(wave: u8, t: f32, dt: f32, pw: f32) -> f32 {
    match wave {
        0 => saw(t, dt),
        1 => square(t, dt, pw),
        2 => tri(t, dt),
        _ => sin_turns(t),
    }
}

impl AnalogOsc {
    pub fn new(seed: u64) -> Self {
        AnalogOsc {
            ph1: [0.0; MAX_UNI],
            ph2: [0.0; MAX_UNI],
            sub_ph: 0.0,
            noise: [Noise::new(seed), Noise::new(seed ^ 0x9E37_79B9_7F4A_7C15)],
        }
    }

    pub fn reset(&mut self, rng: &mut Rng, phase_rand: f32) {
        for i in 0..MAX_UNI {
            self.ph1[i] = rng.next_f32() * phase_rand;
            self.ph2[i] = rng.next_f32() * phase_rand;
        }
        self.sub_ph = 0.0;
        self.noise[0].reseed(rng.next_u32() as u64);
        self.noise[1].reseed(rng.next_u32() as u64);
    }

    /// Render `n` samples into `out_l`/`out_r` (overwriting).
    pub fn render(&mut self, p: &AnalogParams, out_l: &mut [f32], out_r: &mut [f32]) {
        let n = out_l.len();
        out_l.iter_mut().for_each(|x| *x = 0.0);
        out_r.iter_mut().for_each(|x| *x = 0.0);
        let uni = p.uni.clamp(1, MAX_UNI);
        let norm = 1.0 / (uni as f32).sqrt();
        for i in 0..uni {
            let u = if uni == 1 {
                0.0
            } else {
                i as f32 / (uni - 1) as f32 * 2.0 - 1.0
            };
            let ratio = (u * p.detune_cents * (std::f32::consts::LN_2 / 1200.0)).exp();
            let pan = (u * p.spread).clamp(-1.0, 1.0);
            let a = (pan * 0.5 + 0.5) * std::f32::consts::FRAC_PI_2;
            let (gl, gr) = (
                a.cos() * norm * std::f32::consts::SQRT_2,
                a.sin() * norm * std::f32::consts::SQRT_2,
            );
            if p.level1 > 0.0 {
                let dt = (p.f1 * ratio / p.sr).min(0.49);
                Self::run(
                    &mut self.ph1[i],
                    p.wave1,
                    dt,
                    p.pw,
                    p.level1 * gl,
                    p.level1 * gr,
                    p.sr,
                    out_l,
                    out_r,
                    n,
                );
            }
            if p.level2 > 0.0 {
                let dt = (p.f2 * ratio / p.sr).min(0.49);
                Self::run(
                    &mut self.ph2[i],
                    p.wave2,
                    dt,
                    p.pw,
                    p.level2 * gl,
                    p.level2 * gr,
                    p.sr,
                    out_l,
                    out_r,
                    n,
                );
            }
        }
        if p.sub > 0.0 {
            let f = p.f1 * if p.sub_oct == 0 { 0.5 } else { 0.25 };
            let dt = (f / p.sr).min(0.49);
            let w = if p.sub_square { 1 } else { 3 };
            let g = p.sub * 0.7;
            Self::run(&mut self.sub_ph, w, dt, 0.5, g, g, p.sr, out_l, out_r, n);
        }
        if p.noise > 0.0 {
            let g = p.noise * 0.5;
            for i in 0..n {
                out_l[i] += self.noise[0].tick(p.noise_kind) * g;
                out_r[i] += self.noise[1].tick(p.noise_kind) * g;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    fn run(
        ph: &mut f32,
        wave: u8,
        dt: f32,
        pw: f32,
        gl: f32,
        gr: f32,
        sr: f32,
        out_l: &mut [f32],
        out_r: &mut [f32],
        n: usize,
    ) {
        let mut t = *ph;
        macro_rules! lp {
            ($f:expr) => {
                for i in 0..n {
                    let y: f32 = $f(t);
                    out_l[i] += y * gl;
                    out_r[i] += y * gr;
                    t += dt;
                    if t >= 1.0 {
                        t -= 1.0;
                    }
                }
            };
        }
        let bank = classic();
        let lvl = classic_level(dt * sr, sr);
        match wave {
            0 => {
                let tab = &bank.saw[lvl];
                lp!(|t| read(tab, t))
            }
            1 => {
                // Mip-mapped PW tables (Phase-01 W8): PolyBLEP PWM aliased at
                // -27.9 dB measured; duty-interpolated band-limited tables keep
                // the mip harmonic limit at every pulse width.
                let pos = ((pw.clamp(0.05, 0.95) - 0.05) / 0.05).min(17.999);
                let i0 = pos as usize;
                let frac = pos - i0 as f32;
                let ta = &bank.pw_square[i0][lvl];
                let tb = &bank.pw_square[i0 + 1][lvl];
                for i in 0..n {
                    let y = (1.0 - frac) * read(ta, t) + frac * read(tb, t);
                    out_l[i] += y * gl;
                    out_r[i] += y * gr;
                    t += dt;
                    if t >= 1.0 {
                        t -= 1.0;
                    }
                }
            }
            2 => {
                // table triangle is in sine phase; offset by 3/4 cycle to match `tri()`
                let tab = &bank.tri[lvl];
                lp!(|t: f32| read(tab, wrap01(t + 0.75)))
            }
            _ => lp!(sin_turns),
        }
        *ph = t;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_wave(wave: u8, f: f32, sr: f32, n: usize) -> Vec<f32> {
        let mut o = AnalogOsc::new(1);
        let mut rng = Rng::new(3);
        o.reset(&mut rng, 0.0);
        let mut out = Vec::new();
        let p = AnalogParams {
            f1: f,
            f2: f,
            wave1: wave,
            wave2: 0,
            pw: 0.5,
            level1: 1.0,
            level2: 0.0,
            sub: 0.0,
            sub_square: false,
            sub_oct: 0,
            noise: 0.0,
            noise_kind: 0,
            uni: 1,
            detune_cents: 0.0,
            spread: 0.0,
            sr,
        };
        let mut l = [0.0f32; 64];
        let mut r = [0.0f32; 64];
        while out.len() < n {
            o.render(&p, &mut l, &mut r);
            out.extend_from_slice(&l);
        }
        out.truncate(n);
        out
    }

    /// Fraction of spectral energy that is not at harmonic bins of f0 = k * sr / n (rectangular
    /// window, coherent sampling, k odd so aliased partials land on non-harmonic bins).
    fn alias_ratio(x: &[f32], k: usize) -> f64 {
        let spec = crate::util::magnitude_spectrum_rect(x);
        let (mut harm, mut other) = (0.0, 0.0);
        for (b, m) in spec.iter().enumerate().skip(1) {
            let e = m * m;
            if b % k == 0 {
                harm += e;
            } else {
                other += e;
            }
        }
        other / (harm + other)
    }

    #[test]
    fn bandlimited_waves_have_low_alias_energy() {
        let sr = 48000.0;
        let n = 16384usize;
        for k in [331usize, 1013, 1301] {
            let f0 = k as f32 * sr / n as f32;
            for (wave, name) in [(0u8, "saw"), (1, "square"), (2, "tri")] {
                let x = render_wave(wave, f0, sr, n);
                let db = 10.0 * alias_ratio(&x, k).log10();
                println!("{name} {f0:.0} Hz alias {db:.1} dB");
                let limit = -90.0;
                assert!(db < limit, "{name} at {f0:.0} Hz: alias energy {db} dB");
            }
        }
    }

    #[test]
    fn naive_saw_would_alias_badly() {
        let sr = 48000.0;
        let n = 16384usize;
        let k = 1013usize;
        let f0 = k as f32 * sr / n as f32;
        let mut t = 0.0f64;
        let x: Vec<f32> = (0..n)
            .map(|_| {
                let y = 2.0 * t - 1.0;
                t = (t + f0 as f64 / sr as f64).fract();
                y as f32
            })
            .collect();
        let naive = 10.0 * alias_ratio(&x, k).log10();
        let good = 10.0 * alias_ratio(&render_wave(0, f0, sr, n), k).log10();
        assert!(good < naive - 12.0, "naive {naive} vs blep {good}");
    }

    #[test]
    fn waves_are_bounded_and_centered() {
        for wave in 0..4u8 {
            let x = render_wave(wave, 220.0, 48000.0, 9600);
            let peak = x.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            let mean: f32 = x.iter().sum::<f32>() / x.len() as f32;
            assert!(peak < 1.2 && peak > 0.8, "wave {wave} peak {peak}");
            assert!(mean.abs() < 0.05, "wave {wave} mean {mean}");
        }
    }
}
