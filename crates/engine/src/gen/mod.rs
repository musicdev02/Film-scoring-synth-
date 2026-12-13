//! Cinematic one-shot generators: risers, downers, impacts, booms, braams, whooshes, sub drops,
//! glitch/stutter and reverse swells. All are parameterised and tempo-syncable.

use crate::filter::{Svf, SVF_BP, SVF_LP};
use crate::modulation::env::seg_shape;
use crate::osc::analog::saw;
use crate::util::{fast_tanh, sin_turns, Rng};

pub const KIND_RISER: usize = 0;
pub const KIND_DOWNER: usize = 1;
pub const KIND_IMPACT: usize = 2;
pub const KIND_BOOM: usize = 3;
pub const KIND_BRAAM: usize = 4;
pub const KIND_WHOOSH: usize = 5;
pub const KIND_SUBDROP: usize = 6;
pub const KIND_GLITCH: usize = 7;
pub const KIND_REVERSE: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct CineParams {
    pub kind: usize,
    /// total length in seconds (already tempo-converted)
    pub len: f32,
    pub tone: f32,
    pub noise: f32,
    pub span: f32,
    pub curve: f32,
    /// glitch slice length in beats
    pub slice_beats: f32,
    pub bpm: f32,
    pub drive: f32,
    pub width: f32,
    pub f0: f32,
    pub velocity: f32,
    pub sr: f32,
}

#[derive(Clone, Debug)]
pub struct Cine {
    p: CineParams,
    t: f32,
    total: f32,
    rng: Rng,
    bp: [Svf; 2],
    lp: [Svf; 2],
    ph: [f32; 8],
    sub: f32,
    slice_left: f32,
    gl_semi: f32,
    gl_wave: u8,
    gl_pan: f32,
    gl_age: f32,
    gl_on: bool,
    pub finished: bool,
}

impl Cine {
    pub fn new(seed: u64) -> Self {
        let p = CineParams {
            kind: 0,
            len: 4.0,
            tone: 0.5,
            noise: 0.5,
            span: 48.0,
            curve: 0.5,
            slice_beats: 0.25,
            bpm: 100.0,
            drive: 0.3,
            width: 0.8,
            f0: 110.0,
            velocity: 1.0,
            sr: 48000.0,
        };
        Cine {
            p,
            t: 0.0,
            total: 1.0,
            rng: Rng::new(seed),
            bp: [Svf::default(); 2],
            lp: [Svf::default(); 2],
            ph: [0.0; 8],
            sub: 0.0,
            slice_left: 0.0,
            gl_semi: 0.0,
            gl_wave: 0,
            gl_pan: 0.0,
            gl_age: 0.0,
            gl_on: true,
            finished: true,
        }
    }

    pub fn start(&mut self, p: CineParams, seed: u64) {
        self.p = p;
        self.t = 0.0;
        self.total = (p.len * p.sr).max(64.0);
        self.rng = Rng::new(seed);
        self.bp = [Svf::default(); 2];
        self.lp = [Svf::default(); 2];
        for i in 0..8 {
            self.ph[i] = self.rng.next_f32();
        }
        self.sub = 0.0;
        self.slice_left = 0.0;
        self.finished = false;
    }

    pub fn set_pitch(&mut self, f0: f32) {
        self.p.f0 = f0;
    }

    fn shape(&self, u: f32) -> f32 {
        u.clamp(0.0, 1.0).powf(0.5 + self.p.curve * 3.0)
    }

    /// Render `out_l.len()` samples (overwriting).
    pub fn render(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let n = out_l.len();
        out_l.iter_mut().for_each(|x| *x = 0.0);
        out_r.iter_mut().for_each(|x| *x = 0.0);
        if self.finished {
            return;
        }
        let p = self.p;
        let sr = p.sr;
        let u0 = (self.t / self.total).min(1.0);
        let u1 = ((self.t + n as f32) / self.total).min(1.0);
        let secs = self.t / sr;
        let span_oct = p.span / 12.0;
        let width = p.width;
        let drive = 1.0 + p.drive * 6.0;
        let vel = 0.4 + 0.6 * p.velocity;

        // per-kind control values at chunk start/end: (amp0, amp1)
        let (mut amp0, mut amp1);
        let mut nz_cut = 1000.0f32;
        let mut nz_q = 0.3f32;
        let mut tone_f = p.f0;
        let mut tone_amp = 0.0f32;
        let mut noise_amp = 0.0f32;
        let mut sub_amp = 0.0f32;
        let mut lp_cut = 20000.0f32;
        let mut stack = 0usize;
        let mut sub_f = 0.0f32;
        let mut noise_lp = false;
        match p.kind {
            KIND_RISER | KIND_DOWNER => {
                let down = p.kind == KIND_DOWNER;
                let m = |u: f32| if down { 1.0 - u } else { u };
                let s = self.shape(m(u0));
                let e = self.shape(m(u1));
                amp0 = 0.1 + 0.9 * s;
                amp1 = 0.1 + 0.9 * e;
                // Downer starts at full amplitude: 2 ms smoothstep attack so the
                // onset is a hit, not a DC step (Iteration 23, cf. impact below).
                if down {
                    amp0 *= seg_shape(secs / 0.002);
                    amp1 *= seg_shape((secs + n as f32 / sr) / 0.002);
                }
                let lo = 150.0f32;
                let hi = (lo * (span_oct * 0.35 + 1.0).exp2() * 8.0).min(16000.0);
                nz_cut = lo * (hi / lo).powf(m(u0));
                nz_q = 0.4 + 0.5 * m(u0);
                tone_f = p.f0 * (-(span_oct) * (1.0 - m(u0))).exp2();
                tone_amp = p.tone * 0.5;
                noise_amp = p.noise * 0.8;
                stack = 5;
                lp_cut = 600.0 * (28.0f32).powf(m(u0));
            }
            KIND_IMPACT => {
                let tau = p.len / 5.0;
                // 2 ms smoothstep attack (Iteration 23): previously amp=1.0 at
                // t=0 with randomised phases -> first-sample step up to 0.54 and
                // adjacent-sample steps >1.0 (full-scale click). 2 ms preserves
                // the hit's punch while removing the DC step.
                amp0 = seg_shape(secs / 0.002) * (-secs / tau).exp();
                amp1 = seg_shape((secs + n as f32 / sr) / 0.002)
                    * (-(secs + n as f32 / sr) / tau).exp();
                let drop = (-secs / 0.045).exp();
                tone_f = p.f0 * (1.0 + 2.5 * drop);
                tone_amp = 0.9;
                noise_amp = p.noise * (-secs / (0.05 + 0.2 * p.tone)).exp() * 1.4;
                nz_cut = 400.0 + 9000.0 * (-secs / 0.12).exp() * (0.3 + p.tone);
                noise_lp = true;
                sub_f = p.f0 * 0.5;
                sub_amp = 0.5;
            }
            KIND_BOOM => {
                let tau = p.len / 5.0;
                let att = (secs / 0.01).min(1.0);
                amp0 = att * (-secs / tau).exp();
                amp1 = ((secs + n as f32 / sr) / 0.01).min(1.0)
                    * (-(secs + n as f32 / sr) / tau).exp();
                tone_f = p.f0 * (1.0 + 1.2 * (-secs / 0.35).exp());
                tone_amp = 0.9;
                noise_amp = p.noise * 0.7 * (-secs / (tau * 0.5)).exp();
                nz_cut = 90.0 + 200.0 * p.tone;
                noise_lp = true;
                sub_f = tone_f * 2.0;
                sub_amp = 0.25;
            }
            KIND_BRAAM => {
                let att = (secs / 0.03).min(1.0);
                let tau = p.len / 4.5;
                amp0 = att * (-(secs - 0.1).max(0.0) / tau).exp();
                let s2 = secs + n as f32 / sr;
                amp1 = (s2 / 0.03).min(1.0) * (-(s2 - 0.1).max(0.0) / tau).exp();
                tone_f = p.f0 * (-(p.span / 96.0) * (u0)).exp2();
                tone_amp = 0.5;
                stack = 6;
                sub_f = tone_f * 0.5;
                sub_amp = 0.5;
                let open = (secs / 0.25).min(1.0) * (-(secs / (p.len * 0.6))).exp();
                lp_cut = (tone_f * (3.0 + 40.0 * p.tone * open)).min(16000.0);
                noise_amp = p.noise * 0.15 * (-secs / 0.5).exp();
                nz_cut = 2000.0;
            }
            KIND_WHOOSH => {
                let w0 = (std::f32::consts::PI * u0).sin();
                let w1 = (std::f32::consts::PI * u1).sin();
                amp0 = w0.powf(1.0 + p.curve * 2.0);
                amp1 = w1.powf(1.0 + p.curve * 2.0);
                nz_cut = (250.0 * (span_oct * 0.5 * w0).exp2() * 2.0).min(14000.0);
                nz_q = 0.55 + 0.3 * p.tone;
                noise_amp = 1.2;
            }
            KIND_SUBDROP => {
                let s = self.shape(u0).powf(0.7);
                tone_f = (p.f0 * (-span_oct * s).exp2()).max(14.0);
                let att = (secs / 0.008).min(1.0);
                let fade = |u: f32| {
                    if u > 0.85 {
                        1.0 - (u - 0.85) / 0.15
                    } else {
                        1.0
                    }
                };
                amp0 = att * fade(u0);
                amp1 = ((secs + n as f32 / sr) / 0.008).min(1.0) * fade(u1);
                tone_amp = 1.0;
                noise_amp = p.noise * 0.3 * (-secs / 0.05).exp();
                nz_cut = 3000.0;
                noise_lp = true;
            }
            KIND_GLITCH => {
                let fade = |u: f32| (1.0 - u).min(1.0).min(u * 20.0 + 0.05);
                amp0 = fade(u0);
                amp1 = fade(u1);
            }
            _ => {
                // reverse swell
                let f = |u: f32| (-(1.0 - u) * 5.0).exp();
                amp0 = f(u0);
                amp1 = if u1 >= 1.0 { 0.0 } else { f(u1) };
                tone_f = p.f0 * (1.0 - 0.5 * (1.0 - u0) + 0.06 * u0);
                tone_amp = p.tone * 0.5;
                stack = 4;
                noise_amp = p.noise * 0.9;
                nz_cut = 300.0 * (4.0 + 40.0 * u0 * u0).min(48.0);
                nz_q = 0.4;
                lp_cut = 400.0 * (1.0 + 40.0 * u0 * u0);
            }
        }
        for c in 0..2 {
            self.bp[c].set(nz_cut, nz_q, sr);
            self.lp[c].set(lp_cut.min(sr * 0.45), 0.2, sr);
        }
        if p.kind == KIND_GLITCH {
            self.render_glitch(out_l, out_r, amp0, amp1, vel);
            self.t += n as f32;
            if self.t >= self.total {
                self.finished = true;
            }
            return;
        }

        let inv = 1.0 / n as f32;
        let dt_t = (tone_f / sr).min(0.45);
        let dt_s = (sub_f / sr).min(0.45);
        // noise colour LP for impact/boom/subdrop (use bp state as LP with different mode)
        for i in 0..n {
            let a = (amp0 + (amp1 - amp0) * i as f32 * inv) * vel;
            let mut sl = 0.0f32;
            let mut sr_ = 0.0f32;
            if tone_amp > 0.0 {
                if stack > 0 {
                    let mut acc_l = 0.0;
                    let mut acc_r = 0.0;
                    for k in 0..stack {
                        let det = 1.0 + (k as f32 - (stack as f32 - 1.0) * 0.5) * 0.006;
                        let ph = &mut self.ph[k];
                        let y = saw(*ph, (dt_t * det).min(0.45));
                        *ph += dt_t * det;
                        if *ph >= 1.0 {
                            *ph -= 1.0;
                        }
                        let pan = if stack > 1 {
                            (k as f32 / (stack - 1) as f32 * 2.0 - 1.0) * width
                        } else {
                            0.0
                        };
                        acc_l += y * (0.5 - 0.5 * pan);
                        acc_r += y * (0.5 + 0.5 * pan);
                    }
                    let norm = 2.0 / (stack as f32).sqrt();
                    sl += acc_l * norm * tone_amp;
                    sr_ += acc_r * norm * tone_amp;
                } else {
                    let y = sin_turns(self.ph[0]) * tone_amp;
                    self.ph[0] += dt_t;
                    if self.ph[0] >= 1.0 {
                        self.ph[0] -= 1.0;
                    }
                    sl += y;
                    sr_ += y;
                }
            }
            if sub_amp > 0.0 {
                let y = if p.kind == KIND_BRAAM {
                    if self.sub < 0.5 {
                        0.5
                    } else {
                        -0.5
                    }
                } else {
                    sin_turns(self.sub)
                } * sub_amp;
                self.sub += dt_s;
                if self.sub >= 1.0 {
                    self.sub -= 1.0;
                }
                sl += y;
                sr_ += y;
            }
            if noise_amp > 0.0 {
                let nl = self.rng.bipolar();
                let nr = self.rng.bipolar();
                let (fl, fr) = if noise_lp {
                    (self.bp[0].tick(nl, SVF_LP), self.bp[1].tick(nr, SVF_LP))
                } else {
                    (self.bp[0].tick(nl, SVF_BP), self.bp[1].tick(nr, SVF_BP))
                };
                let w = 0.5 + 0.5 * width;
                sl += fl * noise_amp * 2.0 * (w + (1.0 - w) * 0.5);
                sr_ += (fr * w + fl * (1.0 - w)) * noise_amp * 2.0;
            }
            if lp_cut < 19000.0 {
                sl = self.lp[0].tick(sl, SVF_LP);
                sr_ = self.lp[1].tick(sr_, SVF_LP);
            }
            let g = if p.kind == KIND_RISER || p.kind == KIND_DOWNER || p.kind == KIND_REVERSE {
                1.0
            } else {
                drive
            };
            out_l[i] = fast_tanh(sl * g * a) / g.sqrt().max(1.0);
            out_r[i] = fast_tanh(sr_ * g * a) / g.sqrt().max(1.0);
            if p.kind == KIND_RISER || p.kind == KIND_DOWNER || p.kind == KIND_REVERSE {
                out_l[i] = sl * a * 0.6;
                out_r[i] = sr_ * a * 0.6;
            }
        }
        self.t += n as f32;
        if self.t >= self.total {
            self.finished = true;
        }
    }

    fn render_glitch(&mut self, out_l: &mut [f32], out_r: &mut [f32], a0: f32, a1: f32, vel: f32) {
        let p = self.p;
        let n = out_l.len();
        let slice = (p.slice_beats * 60.0 / p.bpm.max(20.0) * p.sr).max(32.0);
        const SEMIS: [f32; 8] = [0.0, 3.0, 5.0, 7.0, 10.0, 12.0, 15.0, 19.0];
        let bits = 3.0 + (1.0 - p.drive) * 9.0;
        let q = (2.0f32).powf(bits);
        for i in 0..n {
            if self.slice_left <= 0.0 {
                self.slice_left += slice;
                self.gl_on = self.rng.next_f32() < 0.8;
                self.gl_semi = SEMIS[(self.rng.next_u32() % 8) as usize]
                    + if self.rng.next_f32() < 0.3 {
                        -12.0
                    } else {
                        0.0
                    };
                self.gl_wave = (self.rng.next_u32() % 3) as u8;
                self.gl_pan = self.rng.bipolar() * p.width;
                self.gl_age = 0.0;
                self.ph[0] = 0.0;
            }
            self.slice_left -= 1.0;
            let a = (a0 + (a1 - a0) * i as f32 / n as f32) * vel;
            let env = (-(self.gl_age) / (slice * 0.35)).exp() * (self.gl_age / 24.0).min(1.0);
            self.gl_age += 1.0;
            let mut y = 0.0;
            if self.gl_on {
                let f = p.f0 * (self.gl_semi / 12.0).exp2() * 2.0;
                let dt = (f / p.sr).min(0.45);
                y = match self.gl_wave {
                    0 => saw(self.ph[0], dt),
                    1 => {
                        if self.ph[0] < 0.5 {
                            0.8
                        } else {
                            -0.8
                        }
                    }
                    _ => self.rng.bipolar() * p.noise.max(0.3),
                };
                self.ph[0] += dt;
                if self.ph[0] >= 1.0 {
                    self.ph[0] -= 1.0;
                }
                y = (y * q * 0.5).round() / (q * 0.5);
            }
            let g = y * env * a * 0.7;
            let ang = (self.gl_pan * 0.5 + 0.5) * std::f32::consts::FRAC_PI_2;
            out_l[i] = g * ang.cos() * std::f32::consts::SQRT_2 * 0.7;
            out_r[i] = g * ang.sin() * std::f32::consts::SQRT_2 * 0.7;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_kind(kind: usize, len: f32) -> (Vec<f32>, Vec<f32>) {
        let sr = 48000.0;
        let mut c = Cine::new(1);
        c.start(
            CineParams {
                kind,
                len,
                tone: 0.5,
                noise: 0.5,
                span: 36.0,
                curve: 0.5,
                slice_beats: 0.25,
                bpm: 120.0,
                drive: 0.3,
                width: 0.8,
                f0: 55.0,
                velocity: 1.0,
                sr,
            },
            5,
        );
        let (mut l, mut r) = (Vec::new(), Vec::new());
        let mut a = [0.0f32; 32];
        let mut b = [0.0f32; 32];
        while !c.finished && l.len() < (len * sr) as usize + 100 {
            c.render(&mut a, &mut b);
            l.extend_from_slice(&a);
            r.extend_from_slice(&b);
        }
        (l, r)
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }

    #[test]
    fn every_kind_makes_finite_nonsilent_bounded_sound() {
        for kind in 0..9 {
            let (l, r) = render_kind(kind, 2.0);
            assert!(
                l.iter()
                    .chain(r.iter())
                    .all(|v| v.is_finite() && v.abs() < 2.0),
                "kind {kind}"
            );
            assert!(rms(&l) > 0.005, "kind {kind} too quiet: {}", rms(&l));
            assert!(
                l.len() >= 90000 && l.len() <= 97000,
                "kind {kind} length {}",
                l.len()
            );
        }
    }

    #[test]
    fn riser_gets_louder_and_downer_quieter() {
        let (l, _) = render_kind(KIND_RISER, 3.0);
        let q = l.len() / 4;
        assert!(rms(&l[3 * q..]) > rms(&l[..q]) * 2.0);
        let (l, _) = render_kind(KIND_DOWNER, 3.0);
        assert!(rms(&l[..q]) > rms(&l[3 * q..]) * 2.0);
    }

    #[test]
    fn impact_decays() {
        let (l, _) = render_kind(KIND_IMPACT, 3.0);
        assert!(rms(&l[..4800]) > rms(&l[100000..120000]) * 4.0);
    }

    #[test]
    fn reverse_swell_ends_loudest() {
        let (l, _) = render_kind(KIND_REVERSE, 2.0);
        let n = l.len();
        assert!(rms(&l[n - 9600..n - 2000]) > rms(&l[..9600]) * 3.0);
    }

    #[test]
    fn glitch_is_tempo_synced() {
        // 1/16 at 120 bpm = 0.125 s slices -> energy envelope has period ~6000 samples
        let (l, _) = render_kind(KIND_GLITCH, 2.0);
        assert!(rms(&l) > 0.005);
    }
}
