//! Parametric EQ, transient shaper, compressor, lookahead limiter and stereo width.

use crate::filter::{Biquad, BqType};
use crate::util::{db_to_lin, flush, lin_to_db, DcBlocker};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EqBand {
    pub ty: usize,
    pub freq: f32,
    pub gain_db: f32,
    pub q: f32,
}

#[derive(Clone, Debug)]
pub struct ParametricEq {
    sr: f32,
    bq: [[Biquad; 2]; 4],
    cache: [Option<EqBand>; 4],
}

fn bq_type(i: usize) -> BqType {
    match i {
        0 => BqType::LowShelf,
        1 => BqType::Peak,
        2 => BqType::HighShelf,
        3 => BqType::LowCut,
        _ => BqType::HighCut,
    }
}

impl ParametricEq {
    pub fn new(sr: f32) -> Self {
        ParametricEq {
            sr,
            bq: [[Biquad::default(); 2]; 4],
            cache: [None; 4],
        }
    }

    fn active(b: &EqBand) -> bool {
        b.ty >= 3 || b.gain_db.abs() > 0.01
    }

    pub fn process(&mut self, bands: &[EqBand; 4], l: &mut [f32], r: &mut [f32]) {
        for (i, b) in bands.iter().enumerate() {
            if Self::active(b) {
                if self.cache[i] != Some(*b) {
                    for c in 0..2 {
                        self.bq[i][c].set(bq_type(b.ty), b.freq, b.gain_db, b.q, self.sr);
                    }
                    self.cache[i] = Some(*b);
                }
                for s in 0..l.len() {
                    l[s] = self.bq[i][0].tick(l[s]);
                    r[s] = self.bq[i][1].tick(r[s]);
                }
            } else if self.cache[i].is_some() {
                self.cache[i] = None;
                self.bq[i][0].reset();
                self.bq[i][1].reset();
            }
        }
    }
}

/// Transient shaper using fast/slow envelope followers.
#[derive(Clone, Debug)]
pub struct TransientShaper {
    fast: f32,
    slow: f32,
    gain: f32,
    kf_a: f32,
    kf_r: f32,
    ks_a: f32,
    ks_r: f32,
    kg: f32,
}

impl TransientShaper {
    pub fn new(sr: f32) -> Self {
        let k = |ms: f32| 1.0 - (-1.0 / (ms * 0.001 * sr)).exp();
        TransientShaper {
            fast: 0.0,
            slow: 0.0,
            gain: 1.0,
            kf_a: k(1.0),
            kf_r: k(25.0),
            ks_a: k(30.0),
            ks_r: k(250.0),
            kg: k(3.0),
        }
    }

    pub fn process(&mut self, attack: f32, sustain: f32, l: &mut [f32], r: &mut [f32]) {
        if attack.abs() < 0.001 && sustain.abs() < 0.001 {
            self.gain = 1.0;
            return;
        }
        for i in 0..l.len() {
            let x = l[i].abs().max(r[i].abs());
            let kf = if x > self.fast { self.kf_a } else { self.kf_r };
            let ks = if x > self.slow { self.ks_a } else { self.ks_r };
            self.fast = flush(self.fast + kf * (x - self.fast));
            self.slow = flush(self.slow + ks * (x - self.slow));
            let d = lin_to_db(self.fast + 1e-6) - lin_to_db(self.slow + 1e-6);
            let db = if d > 0.0 {
                attack * d * 1.2
            } else {
                sustain * -d * 0.8
            };
            let g = db_to_lin(db.clamp(-18.0, 12.0));
            self.gain += self.kg * (g - self.gain);
            l[i] *= self.gain;
            r[i] *= self.gain;
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CompParams {
    pub threshold_db: f32,
    pub ratio: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
    pub makeup_db: f32,
    pub mix: f32,
    pub knee_db: f32,
}

#[derive(Clone, Debug)]
pub struct Compressor {
    sr: f32,
    env_db: f32,
    pub gain_reduction_db: f32,
}

impl Compressor {
    pub fn new(sr: f32) -> Self {
        Compressor {
            sr,
            env_db: -120.0,
            gain_reduction_db: 0.0,
        }
    }

    pub fn process(&mut self, p: &CompParams, l: &mut [f32], r: &mut [f32]) {
        if p.ratio <= 1.001 {
            self.gain_reduction_db = 0.0;
            return;
        }
        let ka = 1.0 - (-1.0 / (p.attack_ms * 0.001 * self.sr)).exp();
        let kr = 1.0 - (-1.0 / (p.release_ms * 0.001 * self.sr)).exp();
        let makeup = db_to_lin(p.makeup_db);
        let slope = 1.0 - 1.0 / p.ratio;
        for i in 0..l.len() {
            let lvl = lin_to_db(l[i].abs().max(r[i].abs()));
            let k = if lvl > self.env_db { ka } else { kr };
            self.env_db += k * (lvl - self.env_db);
            let over = self.env_db - p.threshold_db;
            let red = if 2.0 * over < -p.knee_db {
                0.0
            } else if 2.0 * over.abs() <= p.knee_db {
                slope * (over + p.knee_db * 0.5).powi(2) / (2.0 * p.knee_db.max(1e-3))
            } else {
                slope * over
            };
            self.gain_reduction_db = red;
            let g = db_to_lin(-red) * makeup;
            let (dl, dr) = (l[i], r[i]);
            l[i] = dl * (1.0 - p.mix) + dl * g * p.mix;
            r[i] = dr * (1.0 - p.mix) + dr * g * p.mix;
        }
    }
}

/// Lookahead brick-wall limiter with a final DC blocker.
///
/// Gain computer: for each input sample the gain `t` that would put it exactly at the ceiling;
/// a sliding minimum over `W` samples, then a `W`-sample moving average of that minimum, with the
/// audio delayed by `W - 1` samples. When a peak leaves the delay line every value in the
/// average's window already includes that peak's `t`, so the applied gain is at most `t`: the
/// envelope reaches the ceiling on its own and the final clamp is only a guard (`clipped` counts
/// how often it had to act). The running sum is kept in f64 and re-summed every window, so float
/// drift cannot let the average creep above the minimum over long runs, and `t` carries a
/// -0.0001 dB margin so rounding in the final gain product cannot poke over the ceiling.
#[derive(Clone, Debug)]
pub struct Limiter {
    win: usize,
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    pos: usize,
    // sliding-window minimum (monotonic deque in a ring buffer)
    dq_val: Vec<f32>,
    dq_idx: Vec<u64>,
    head: usize,
    len: usize,
    counter: u64,
    // moving average of the window minimum
    ring: Vec<f32>,
    ring_sum: f64,
    ring_pos: usize,
    cur: f32,
    rel_k: f32,
    dc: [DcBlocker; 2],
    /// Samples where the safety clamp changed the output (should stay 0).
    pub clipped: u64,
}

impl Limiter {
    pub fn new(sr: f32) -> Self {
        let win = ((sr * 0.0015) as usize).max(8);
        Limiter {
            win,
            buf_l: vec![0.0; win - 1],
            buf_r: vec![0.0; win - 1],
            pos: 0,
            dq_val: vec![1.0; win + 1],
            dq_idx: vec![0; win + 1],
            head: 0,
            len: 0,
            counter: 0,
            ring: vec![1.0; win],
            ring_sum: win as f64,
            ring_pos: 0,
            cur: 1.0,
            rel_k: 1.0 - (-1.0 / (0.12 * sr)).exp(),
            dc: [DcBlocker::new(sr), DcBlocker::new(sr)],
            clipped: 0,
        }
    }

    pub fn latency(&self) -> usize {
        self.win - 1
    }

    pub fn process(&mut self, ceiling_db: f32, l: &mut [f32], r: &mut [f32]) {
        let ceil = db_to_lin(ceiling_db);
        let cap = self.win + 1;
        let w = self.win as u64;
        for i in 0..l.len() {
            let (xl, xr) = (self.dc[0].tick(l[i]), self.dc[1].tick(r[i]));
            let peak = xl.abs().max(xr.abs());
            // a hair under the exact ratio so rounding in the gain product cannot poke over
            let t = if peak > ceil {
                ceil / peak * 0.999_99
            } else {
                1.0
            };
            // window minimum over the last `win` samples
            while self.len > 0 {
                let back = (self.head + self.len - 1) % cap;
                if self.dq_val[back] >= t {
                    self.len -= 1;
                } else {
                    break;
                }
            }
            let slot = (self.head + self.len) % cap;
            self.dq_val[slot] = t;
            self.dq_idx[slot] = self.counter;
            self.len += 1;
            while self.dq_idx[self.head] + w <= self.counter {
                self.head = (self.head + 1) % cap;
                self.len -= 1;
            }
            let m = self.dq_val[self.head];
            self.counter += 1;
            // moving average of the window minimum
            self.ring_sum += m as f64 - self.ring[self.ring_pos] as f64;
            self.ring[self.ring_pos] = m;
            self.ring_pos += 1;
            if self.ring_pos == self.win {
                self.ring_pos = 0;
                self.ring_sum = self.ring.iter().map(|&v| v as f64).sum();
            }
            let g_target = (self.ring_sum / self.win as f64) as f32;
            // instant attack (the average already ramps), smooth release, never above target
            self.cur = if g_target < self.cur {
                g_target
            } else {
                (self.cur + self.rel_k * (g_target - self.cur)).min(g_target)
            };
            // delayed audio (win - 1 samples)
            let dl = self.buf_l[self.pos];
            let dr = self.buf_r[self.pos];
            self.buf_l[self.pos] = xl;
            self.buf_r[self.pos] = xr;
            self.pos += 1;
            if self.pos == self.win - 1 {
                self.pos = 0;
            }
            let (ol, or) = (dl * self.cur, dr * self.cur);
            if ol.abs().max(or.abs()) > ceil {
                self.clipped += 1;
            }
            l[i] = ol.clamp(-ceil, ceil);
            r[i] = or.clamp(-ceil, ceil);
        }
    }
}

/// Mid/side width with optional bass-mono.
#[derive(Clone, Debug)]
pub struct Width {
    sr: f32,
    lp: f32,
}

impl Width {
    pub fn new(sr: f32) -> Self {
        Width { sr, lp: 0.0 }
    }
    pub fn process(&mut self, width: f32, bass_mono_hz: f32, l: &mut [f32], r: &mut [f32]) {
        let k = if bass_mono_hz >= 20.0 {
            1.0 - (-crate::util::TAU * bass_mono_hz / self.sr).exp()
        } else {
            0.0
        };
        for i in 0..l.len() {
            let m = 0.5 * (l[i] + r[i]);
            let mut s = 0.5 * (l[i] - r[i]) * width;
            if k > 0.0 {
                self.lp = flush(self.lp + k * (s - self.lp));
                s -= self.lp;
            }
            l[i] = m + s;
            r[i] = m - s;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(n: usize, f: f32, a: f32) -> Vec<f32> {
        (0..n)
            .map(|i| (i as f32 * f * std::f32::consts::TAU / 48000.0).sin() * a)
            .collect()
    }
    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn eq_boosts_band() {
        let mut eq = ParametricEq::new(48000.0);
        let bands = [
            EqBand {
                ty: 0,
                freq: 100.0,
                gain_db: 0.0,
                q: 0.7,
            },
            EqBand {
                ty: 1,
                freq: 1000.0,
                gain_db: 12.0,
                q: 1.0,
            },
            EqBand {
                ty: 1,
                freq: 2500.0,
                gain_db: 0.0,
                q: 1.0,
            },
            EqBand {
                ty: 2,
                freq: 8000.0,
                gain_db: 0.0,
                q: 0.7,
            },
        ];
        let mut l = sine(9600, 1000.0, 0.25);
        let mut r = l.clone();
        eq.process(&bands, &mut l, &mut r);
        let g = 20.0 * (rms(&l[4000..]) / (0.25 / 2f32.sqrt())).log10();
        assert!((g - 12.0).abs() < 0.6, "gain {g}");
    }

    #[test]
    fn compressor_reduces_loud_signal() {
        let mut c = Compressor::new(48000.0);
        let p = CompParams {
            threshold_db: -20.0,
            ratio: 4.0,
            attack_ms: 1.0,
            release_ms: 100.0,
            makeup_db: 0.0,
            mix: 1.0,
            knee_db: 0.0,
        };
        let mut l = sine(24000, 440.0, 0.8);
        let mut r = l.clone();
        c.process(&p, &mut l, &mut r);
        let out_db = 20.0 * rms(&l[12000..]).log10();
        let in_db = 20.0 * (0.8 / 2f32.sqrt()).log10();
        // expected output level approx: thr + (in-thr)/ratio  (peak based: loosely)
        assert!(out_db < in_db - 6.0, "in {in_db} out {out_db}");
    }

    #[test]
    fn limiter_never_exceeds_ceiling() {
        let mut lim = Limiter::new(48000.0);
        let mut l = sine(48000, 220.0, 3.0);
        let mut r = sine(48000, 330.0, 2.5);
        // add a hard transient burst
        for v in l.iter_mut().skip(20000).take(10) {
            *v = 8.0;
        }
        for c in (0..48000).step_by(128) {
            lim.process(-1.0, &mut l[c..c + 128], &mut r[c..c + 128]);
        }
        let ceil = db_to_lin(-1.0);
        let pk = l.iter().chain(r.iter()).fold(0.0f32, |a, b| a.max(b.abs()));
        assert!(pk <= ceil + 1e-6, "peak {pk} ceiling {ceil}");
        assert!(rms(&l[5000..15000]) > 0.3, "limiter should not mute signal");
    }

    /// Regression: the gain envelope alone must hold the ceiling (the hard clamp is a guard and
    /// must never act), over a long run of dense random transients in odd-sized blocks.
    #[test]
    fn limiter_gain_envelope_never_overshoots() {
        let mut lim = Limiter::new(48000.0);
        let mut rng = crate::util::Rng::new(7);
        let n = 48000 * 30;
        let mut l: Vec<f32> = (0..n)
            .map(|i| {
                let burst = if (i / 997) % 5 == 0 { 6.0 } else { 0.4 };
                rng.bipolar() * burst * (1.0 + (i as f32 * 0.0001).sin())
            })
            .collect();
        let mut r = l.clone();
        for c in (0..n).step_by(100) {
            let e = (c + 100).min(n);
            lim.process(-1.0, &mut l[c..e], &mut r[c..e]);
        }
        assert_eq!(lim.clipped, 0, "safety clip engaged {} times", lim.clipped);
    }

    #[test]
    fn limiter_is_transparent_below_ceiling() {
        let mut lim = Limiter::new(48000.0);
        let x = sine(24000, 440.0, 0.3);
        let mut l = x.clone();
        let mut r = x.clone();
        lim.process(-0.3, &mut l, &mut r);
        let d = lim.latency();
        let err = (4000..20000)
            .map(|i| (l[i] - x[i - d]).abs())
            .fold(0.0f32, f32::max);
        assert!(err < 0.01, "err {err}");
    }

    #[test]
    fn transient_shaper_boosts_attack() {
        let mut ts = TransientShaper::new(48000.0);
        let mut l: Vec<f32> = (0..24000)
            .map(|i| (-(i as f32) / 4000.0).exp() * (i as f32 * 0.1).sin() * 0.5)
            .collect();
        let mut r = l.clone();
        let orig = l.clone();
        ts.process(1.0, 0.0, &mut l, &mut r);
        let a = rms(&l[0..300]) / rms(&orig[0..300]);
        let b = rms(&l[20000..23000]) / rms(&orig[20000..23000]);
        assert!(a > b, "attack gain {a} vs tail {b}");
    }

    #[test]
    fn width_zero_is_mono() {
        let mut w = Width::new(48000.0);
        let mut l = sine(1000, 300.0, 0.5);
        let mut r = sine(1000, 500.0, 0.5);
        w.process(0.0, 0.0, &mut l, &mut r);
        for i in 0..1000 {
            assert!((l[i] - r[i]).abs() < 1e-6);
        }
    }
}
