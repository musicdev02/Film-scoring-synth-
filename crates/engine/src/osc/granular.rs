//! Granular texture engine. Grains are read from a generated or user supplied mono buffer.

use crate::util::{cos_turns, sin_turns, Rng};
use std::sync::OnceLock;

// Iteration 131: 16 -> 64. At the old cap, extreme-but-legal settings
// (size 1000 ms x density 200 = 200 grains wanted) silently dropped spawns
// AND mis-normalized gain (overlap uncapped in the gain formula), landing
// ~5 dB quieter than density-64 at the same pool saturation.
pub const MAX_GRAINS: usize = 64;
pub const SOURCE_SR: f32 = 44100.0;

static SOURCES: OnceLock<Vec<Vec<f32>>> = OnceLock::new();

/// Built-in generated grain sources: 0 choir, 1 noise, 2 bell, 3 pad (4 s each at 44.1 kHz).
pub fn builtin_source(i: usize) -> &'static [f32] {
    &SOURCES.get_or_init(generate_sources)[i.min(3)]
}

fn normalize(v: &mut [f32]) {
    let pk = v.iter().fold(0.0f32, |a, b| a.max(b.abs())).max(1e-6);
    v.iter_mut().for_each(|x| *x *= 0.8 / pk);
}

fn generate_sources() -> Vec<Vec<f32>> {
    let n = (SOURCE_SR * 4.0) as usize;
    let sr = SOURCE_SR;
    let mut rng = Rng::new(4242);
    // 0: choir
    let mut choir = vec![0.0f32; n];
    let f0s = [130.8f32, 131.6, 196.0, 197.2, 261.6, 98.0];
    for (vi, f0) in f0s.iter().enumerate() {
        let vib_rate = 4.5 + vi as f32 * 0.37;
        let ph0 = rng.next_f32();
        for (i, o) in choir.iter_mut().enumerate() {
            let t = i as f32 / sr;
            let vib = 1.0 + 0.004 * sin_turns(vib_rate * t + ph0);
            let vowel = 0.5 + 0.5 * sin_turns(0.25 * t + vi as f32 * 0.17);
            let f1 = 350.0 + 450.0 * vowel;
            let f2 = 1900.0 - 1100.0 * vowel;
            let ph = f0 * vib * t;
            let mut s = 0.0;
            let mut h = 1;
            while (h as f32) * f0 < 4500.0 && h < 40 {
                let f = h as f32 * f0;
                let a = (-0.5 * ((f - f1) / 120.0).powi(2)).exp()
                    + 0.5 * (-0.5 * ((f - f2) / 200.0).powi(2)).exp()
                    + 0.03;
                s += a * sin_turns(ph * h as f32 + h as f32 * 0.11 * vi as f32) / (h as f32).sqrt();
                h += 1;
            }
            *o += s;
        }
    }
    normalize(&mut choir);
    // 1: wind / noise with moving band
    let mut noise = vec![0.0f32; n];
    let (mut lp, mut bp) = (0.0f32, 0.0f32);
    for (i, o) in noise.iter_mut().enumerate() {
        let t = i as f32 / sr;
        let fc = 400.0
            + 1800.0 * (0.5 + 0.5 * sin_turns(0.31 * t))
            + 700.0 * (0.5 + 0.5 * sin_turns(0.77 * t + 0.3));
        let f = 2.0 * sin_turns(fc / sr / 2.0);
        let x = rng.bipolar();
        lp += f * bp;
        let hp = x - lp - 0.12 * bp;
        bp += f * hp;
        *o = bp;
    }
    normalize(&mut noise);
    // 2: bells
    let mut bell = vec![0.0f32; n];
    let ratios = [1.0f32, 2.76, 5.40, 8.93, 13.34];
    let notes = [440.0f32, 554.4, 659.3, 523.3, 392.0, 587.3, 698.5, 349.2];
    for (k, f0) in notes.iter().enumerate() {
        let start = (k as f32 * 0.5 * sr) as usize;
        for (m, r) in ratios.iter().enumerate() {
            let tau = 1.6 / (1.0 + m as f32 * 0.7);
            let a = 1.0 / (1.0 + m as f32);
            for i in start..n.min(start + (sr * 2.5) as usize) {
                let t = (i - start) as f32 / sr;
                bell[i] += a * (-t / tau).exp() * sin_turns(f0 * r * t);
            }
        }
    }
    normalize(&mut bell);
    // 3: pad
    let mut pad = vec![0.0f32; n];
    for (vi, f0) in [65.4f32, 65.9, 98.2, 130.8].iter().enumerate() {
        let lfo = 0.2 + vi as f32 * 0.07;
        for (i, o) in pad.iter_mut().enumerate() {
            let t = i as f32 / sr;
            let bright = 0.3 + 0.7 * (0.5 + 0.5 * sin_turns(lfo * t));
            let mut s = 0.0;
            for h in 1..=24usize {
                let a = bright.powf(h as f32 * 0.25) / h as f32;
                s += a * sin_turns(f0 * h as f32 * t);
            }
            *o += s;
        }
    }
    normalize(&mut pad);
    // make all sources loop seamlessly by cross-fading the ends
    let mut out = vec![choir, noise, bell, pad];
    for v in out.iter_mut() {
        let xf = (sr * 0.25) as usize;
        let len = v.len();
        for i in 0..xf {
            let w = i as f32 / xf as f32;
            let a = v[len - xf + i];
            let b = v[i];
            v[len - xf + i] = a * (1.0 - w) + b * w;
        }
    }
    out
}

#[derive(Clone, Copy, Debug, Default)]
struct Grain {
    active: bool,
    pos: f32,
    inc: f32,
    age: f32,
    len: f32,
    gl: f32,
    gr: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct GrainParams {
    pub pos: f32,
    pub pos_jit: f32,
    pub size_ms: f32,
    pub density: f32,
    /// total pitch offset in semitones (including key tracking)
    pub semi: f32,
    pub semi_jit: f32,
    pub spread: f32,
    pub scan: f32,
    pub reverse: f32,
    pub sr: f32,
    pub src_sr: f32,
}

#[derive(Clone, Debug)]
pub struct GranularOsc {
    grains: [Grain; MAX_GRAINS],
    countdown: f32,
    scan_pos: f32,
    rng: Rng,
}

impl GranularOsc {
    pub fn new(seed: u64) -> Self {
        GranularOsc {
            grains: [Grain::default(); MAX_GRAINS],
            countdown: 0.0,
            scan_pos: 0.0,
            rng: Rng::new(seed),
        }
    }

    pub fn reset(&mut self, seed: u64) {
        self.grains = [Grain::default(); MAX_GRAINS];
        self.countdown = 0.0;
        self.scan_pos = 0.0;
        self.rng = Rng::new(seed);
    }

    pub fn render(&mut self, p: &GrainParams, src: &[f32], out_l: &mut [f32], out_r: &mut [f32]) {
        out_l.iter_mut().for_each(|x| *x = 0.0);
        out_r.iter_mut().for_each(|x| *x = 0.0);
        if src.len() < 64 {
            return;
        }
        let n = out_l.len();
        let slen = src.len() as f32;
        let interval = p.sr / p.density.max(0.1);
        let glen = (p.size_ms * 0.001 * p.sr).max(16.0);
        let overlap = (glen / interval).clamp(1.0, MAX_GRAINS as f32);
        let gain = 1.0 / overlap.sqrt();
        self.scan_pos += p.scan * 0.2 * n as f32 / p.sr;
        self.scan_pos -= self.scan_pos.floor();
        for i in 0..n {
            self.countdown -= 1.0;
            if self.countdown <= 0.0 {
                self.countdown += interval * (1.0 + 0.5 * self.rng.bipolar());
                if let Some(g) = self.grains.iter_mut().find(|g| !g.active) {
                    let mut c = p.pos + self.scan_pos + p.pos_jit * 0.5 * self.rng.bipolar();
                    c -= c.floor();
                    let semi = p.semi + p.semi_jit * self.rng.bipolar();
                    let mut rate = crate::util::semi_to_ratio(semi) * p.src_sr / p.sr;
                    let rev = self.rng.next_f32() < p.reverse;
                    if rev {
                        rate = -rate;
                    }
                    let pan = p.spread * self.rng.bipolar();
                    let a = (pan * 0.5 + 0.5) * std::f32::consts::FRAC_PI_2;
                    g.active = true;
                    g.pos = c * slen;
                    g.inc = rate;
                    g.age = 0.0;
                    g.len = glen;
                    g.gl = a.cos() * gain * std::f32::consts::SQRT_2;
                    g.gr = a.sin() * gain * std::f32::consts::SQRT_2;
                }
            }
            let (mut l, mut r) = (0.0f32, 0.0f32);
            for g in self.grains.iter_mut() {
                if !g.active {
                    continue;
                }
                let w = 0.5 - 0.5 * cos_turns(g.age / g.len);
                let mut x = g.pos;
                if x >= slen {
                    x -= slen;
                } else if x < 0.0 {
                    x += slen;
                }
                let i0 = x as usize;
                let f = x - i0 as f32;
                // Cubic Hermite read (same Catmull-Rom form as DelayLine::read):
                // linear interpolation droops and images when grains are pitched,
                // which dulls pitched-up textures; cubic keeps the top octave.
                let len = src.len();
                let ym = src[(i0 + len - 1) % len];
                let y0 = src[i0 % len];
                let y1 = src[(i0 + 1) % len];
                let y2 = src[(i0 + 2) % len];
                let c1 = 0.5 * (y1 - ym);
                let c2 = ym - 2.5 * y0 + 2.0 * y1 - 0.5 * y2;
                let c3 = 0.5 * (y2 - ym) + 1.5 * (y0 - y1);
                // Iteration 80: fade grains approaching either source boundary
                // (128 source samples) so mid-grain loop wraps of non-looping
                // user samples crossfade through zero instead of clicking
                // (measured worst step 0.387 vs 0.0002 typical slew).
                let edge = (x.min(slen - x) / 128.0).min(1.0);
                let s = (((c3 * f + c2) * f + c1) * f + y0) * w * edge;
                l += s * g.gl;
                r += s * g.gr;
                g.pos = x + g.inc;
                g.age += 1.0;
                if g.age >= g.len {
                    g.active = false;
                }
            }
            out_l[i] = l;
            out_r[i] = r;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sources_generate() {
        for i in 0..4 {
            let s = builtin_source(i);
            assert_eq!(s.len(), 176_400);
            let pk = s.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            assert!(pk > 0.5 && pk <= 1.0, "src {i} {pk}");
        }
    }

    #[test]
    fn grains_produce_sound_and_stay_bounded() {
        let mut g = GranularOsc::new(1);
        let p = GrainParams {
            pos: 0.3,
            pos_jit: 0.1,
            size_ms: 80.0,
            density: 40.0,
            semi: 0.0,
            semi_jit: 2.0,
            spread: 0.8,
            scan: 0.2,
            reverse: 0.3,
            sr: 48000.0,
            src_sr: SOURCE_SR,
        };
        let (mut l, mut r) = ([0.0f32; 32], [0.0f32; 32]);
        let mut energy = 0.0;
        for _ in 0..500 {
            g.render(&p, builtin_source(0), &mut l, &mut r);
            for i in 0..32 {
                assert!(l[i].is_finite() && l[i].abs() < 4.0);
                energy += l[i] * l[i] + r[i] * r[i];
            }
        }
        assert!(energy > 1.0);
    }
}
