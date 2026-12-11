//! Large algorithmic reverb: 8-line feedback delay network with modulated lines, Householder
//! mixing, input diffusion, pre-delay, damping, low-cut, shimmer (octave-up feedback) and freeze.

use crate::util::{flush, sin_turns, DelayLine, TAU};

const N: usize = 8;
const BASE_MS: [f32; N] = [31.7, 37.3, 43.1, 47.9, 53.3, 59.9, 67.7, 73.1];

#[derive(Clone, Copy, Debug)]
pub struct ReverbParams {
    pub pre_ms: f32,
    pub size: f32,
    pub decay: f32,
    pub damp: f32,
    pub lowcut: f32,
    pub diffusion: f32,
    pub mod_depth: f32,
    pub mod_rate: f32,
    pub shimmer: f32,
    pub freeze: bool,
    pub width: f32,
}

#[derive(Clone, Debug)]
struct Allpass {
    buf: Vec<f32>,
    pos: usize,
}

impl Allpass {
    fn new(len: usize) -> Self {
        Allpass {
            buf: vec![0.0; len.max(2)],
            pos: 0,
        }
    }
    #[inline(always)]
    fn tick(&mut self, x: f32, g: f32) -> f32 {
        let d = self.buf[self.pos];
        let v = x - g * d;
        self.buf[self.pos] = flush(v);
        self.pos += 1;
        if self.pos >= self.buf.len() {
            self.pos = 0;
        }
        d + g * v
    }
}

/// Granular two-tap pitch shifter (octave up) used in the shimmer feedback path.
#[derive(Clone, Debug)]
struct Shifter {
    dl: DelayLine,
    phase: f32,
    win: f32,
}

impl Shifter {
    fn new(sr: f32) -> Self {
        let win = 0.06 * sr;
        Shifter {
            dl: DelayLine::new((win * 2.0) as usize + 8),
            phase: 0.0,
            win,
        }
    }
    #[inline(always)]
    fn tick(&mut self, x: f32) -> f32 {
        self.dl.push(x);
        // ratio 2: delay shrinks by 1 sample/sample
        self.phase += 1.0 / self.win;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        let p1 = self.phase;
        let p2 = if p1 >= 0.5 { p1 - 0.5 } else { p1 + 0.5 };
        let d1 = (1.0 - p1) * self.win;
        let d2 = (1.0 - p2) * self.win;
        let w1 = (sin_turns(p1 * 0.5)).powi(2);
        let w2 = (sin_turns(p2 * 0.5)).powi(2);
        self.dl.read(d1) * w1 + self.dl.read(d2) * w2
    }
}

#[derive(Clone, Debug)]
pub struct Reverb {
    sr: f32,
    lines: Vec<DelayLine>,
    damp_lp: [f32; N],
    mod_ph: [f32; N],
    pre: [DelayLine; 2],
    ap_l: Vec<Allpass>,
    ap_r: Vec<Allpass>,
    hp: [f32; 2],
    shifter: Shifter,
    shim_state: f32,
    freeze_amt: f32,
    gains: [f32; N],
}

impl Reverb {
    pub fn new(sr: f32) -> Self {
        let cap = (sr * 0.35) as usize;
        let sc = sr / 44100.0;
        let lens_l = [142.0f32, 107.0, 379.0, 277.0];
        let lens_r = [149.0f32, 113.0, 389.0, 283.0];
        Reverb {
            sr,
            lines: (0..N).map(|_| DelayLine::new(cap)).collect(),
            damp_lp: [0.0; N],
            mod_ph: [0.0, 0.13, 0.31, 0.47, 0.59, 0.71, 0.83, 0.97],
            pre: [
                DelayLine::new((sr * 0.55) as usize),
                DelayLine::new((sr * 0.55) as usize),
            ],
            ap_l: lens_l
                .iter()
                .map(|l| Allpass::new((l * sc) as usize))
                .collect(),
            ap_r: lens_r
                .iter()
                .map(|l| Allpass::new((l * sc) as usize))
                .collect(),
            hp: [0.0; 2],
            shifter: Shifter::new(sr),
            shim_state: 0.0,
            freeze_amt: 0.0,
            gains: [0.0; N],
        }
    }

    pub fn reset(&mut self) {
        let sr = self.sr;
        *self = Reverb::new(sr);
    }

    /// Process: reads dry send `in_l/in_r`, writes wet signal to `out_l/out_r`.
    pub fn process(
        &mut self,
        p: &ReverbParams,
        in_l: &[f32],
        in_r: &[f32],
        out_l: &mut [f32],
        out_r: &mut [f32],
    ) {
        let n = in_l.len();
        let sr = self.sr;
        let scale = 0.4 + p.size * 1.2;
        let mut lens = [0.0f32; N];
        for i in 0..N {
            lens[i] = BASE_MS[i] * scale * sr * 0.001;
        }
        let target_freeze = if p.freeze { 1.0 } else { 0.0 };
        let fk = 1.0 - (-1.0 / (0.05 * sr)).exp();
        let damp_k = (0.04 + 0.9 * p.damp * p.damp).clamp(0.0, 0.97); // one-pole: higher = darker
        let hp_k = 1.0 - (-TAU * p.lowcut / sr).exp();
        let mod_amp = p.mod_depth * 0.0018 * sr; // up to ~1.8 ms
        let ap_g = 0.25 + 0.5 * p.diffusion;
        let pre_d = (p.pre_ms * 0.001 * sr).clamp(1.0, sr * 0.5);
        let shim = p.shimmer.clamp(0.0, 1.0);
        for i in 0..N {
            let len_s = lens[i] / sr;
            self.gains[i] = 10.0f32.powf(-3.0 * len_s / p.decay.max(0.1));
        }
        let rate_inc = p.mod_rate / sr;
        for s in 0..n {
            self.freeze_amt += fk * (target_freeze - self.freeze_amt);
            let fz = self.freeze_amt;
            // input path
            self.pre[0].push(in_l[s]);
            self.pre[1].push(in_r[s]);
            let mut xl = self.pre[0].read(pre_d);
            let mut xr = self.pre[1].read(pre_d);
            for a in self.ap_l.iter_mut() {
                xl = a.tick(xl, ap_g);
            }
            for a in self.ap_r.iter_mut() {
                xr = a.tick(xr, ap_g);
            }
            let inj_gain = 1.0 - fz;
            xl *= inj_gain;
            xr *= inj_gain;
            // shimmer feedback injection
            let shim_in = self.shim_state * shim * 0.5 * (1.0 - fz * 0.5);
            // read delay outputs
            let mut y = [0.0f32; N];
            for i in 0..N {
                self.mod_ph[i] += rate_inc * (0.7 + 0.11 * i as f32);
                if self.mod_ph[i] >= 1.0 {
                    self.mod_ph[i] -= 1.0;
                }
                let d = lens[i] + mod_amp * sin_turns(self.mod_ph[i]);
                y[i] = self.lines[i].read(d);
            }
            // outputs (decorrelated sums)
            let (mut ol, mut or) = (0.0f32, 0.0f32);
            for i in 0..N {
                if i % 2 == 0 {
                    ol += if i % 4 == 0 { y[i] } else { -y[i] };
                } else {
                    or += if i % 4 == 1 { y[i] } else { -y[i] };
                }
            }
            ol *= 0.5;
            or *= 0.5;
            // damping + gain
            let mut z = [0.0f32; N];
            for i in 0..N {
                let k = damp_k * (1.0 - fz);
                self.damp_lp[i] = flush(self.damp_lp[i] * k + y[i] * (1.0 - k));
                let g = self.gains[i] * (1.0 - fz) + 0.99995 * fz;
                z[i] = self.damp_lp[i] * g;
            }
            // Householder mixing
            let sum: f32 = z.iter().sum::<f32>() * (2.0 / N as f32);
            for i in 0..N {
                let inj = if i % 2 == 0 { xl } else { xr } * if i % 4 < 2 { 1.0 } else { -1.0 };
                let v = z[i] - sum + inj * 0.35 + shim_in * if i % 2 == 0 { 1.0 } else { -1.0 };
                self.lines[i].push(flush(v));
            }
            // shimmer source: octave-up of wet signal
            self.shim_state = if shim > 0.001 {
                self.shifter.tick((ol + or) * 0.5)
            } else {
                0.0
            };
            // output low-cut and width
            self.hp[0] += hp_k * (ol - self.hp[0]);
            self.hp[1] += hp_k * (or - self.hp[1]);
            self.hp[0] = flush(self.hp[0]);
            self.hp[1] = flush(self.hp[1]);
            let (l, r) = (ol - self.hp[0], or - self.hp[1]);
            let m = 0.5 * (l + r);
            let sd = 0.5 * (l - r) * p.width;
            out_l[s] = m + sd;
            out_r[s] = m - sd;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> ReverbParams {
        ReverbParams {
            pre_ms: 10.0,
            size: 0.7,
            decay: 3.0,
            damp: 0.3,
            lowcut: 60.0,
            diffusion: 0.7,
            mod_depth: 0.3,
            mod_rate: 0.4,
            shimmer: 0.0,
            freeze: false,
            width: 1.0,
        }
    }

    fn run(p: &ReverbParams, secs: f32, impulse_only: bool) -> (Vec<f32>, Vec<f32>) {
        let sr = 48000.0;
        let mut r = Reverb::new(sr);
        let n = (secs * sr) as usize;
        let (mut l, mut rr) = (vec![0.0f32; n], vec![0.0f32; n]);
        let mut inl = vec![0.0f32; n];
        inl[0] = 1.0;
        if !impulse_only {
            for (i, v) in inl.iter_mut().enumerate().take(4800) {
                *v = ((i * 31) % 17) as f32 / 8.0 - 1.0;
            }
        }
        let inr = inl.clone();
        for c in (0..n).step_by(64) {
            let e = (c + 64).min(n);
            let (a, b) = (&mut l[c..e], &mut rr[c..e]);
            r.process(p, &inl[c..e], &inr[c..e], a, b);
        }
        (l, rr)
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn rt60_is_roughly_right() {
        let mut p = params();
        p.decay = 2.0;
        p.damp = 0.0;
        let (l, _) = run(&p, 6.0, true);
        // energy between 0.5-1.0 s vs 2.5-3.0 s: 2 s apart with RT60 = 2 s => about -60 dB
        let a = rms(&l[24000..48000]);
        let b = rms(&l[120000..144000]);
        let db = 20.0 * (b / a).log10();
        assert!(
            db < -50.0 && db > -75.0,
            "decay over 2 s should be about -60 dB: {db}"
        );
    }

    #[test]
    fn tail_is_stable_and_finite() {
        let (l, r) = run(&params(), 10.0, false);
        assert!(l
            .iter()
            .chain(r.iter())
            .all(|v| v.is_finite() && v.abs() < 5.0));
        assert!(rms(&l[400000..]) < rms(&l[10000..40000]) * 0.2);
    }

    #[test]
    fn freeze_sustains() {
        let sr = 48000.0;
        let mut p = params();
        p.decay = 3.0;
        let mut rv = Reverb::new(sr);
        let n = 48000 * 8;
        let mut inp = vec![0.0f32; n];
        for (i, v) in inp.iter_mut().enumerate().take(9600) {
            *v = ((i * 7919) % 2003) as f32 / 1000.0 - 1.0;
        }
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        for c in (0..n).step_by(64) {
            if c == 14400 {
                p.freeze = true;
            }
            let e = c + 64;
            rv.process(&p, &inp[c..e], &inp[c..e], &mut l[c..e], &mut r[c..e]);
        }
        let a = rms(&l[96000..144000]);
        let b = rms(&l[336000..384000]);
        assert!(a > 1e-3, "frozen tail audible {a}");
        assert!(b > a * 0.5, "frozen tail holds: {a} -> {b}");
    }

    #[test]
    fn shimmer_adds_upper_energy() {
        let mut p = params();
        p.decay = 6.0;
        p.shimmer = 0.0;
        let (a, _) = run(&p, 3.0, false);
        p.shimmer = 0.8;
        let (b, _) = run(&p, 3.0, false);
        let hf = |x: &[f32]| {
            x.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f32>()
                / x.iter().map(|v| v * v).sum::<f32>().max(1e-9)
        };
        assert!(b.iter().all(|v| v.is_finite()));
        assert!(hf(&b[48000..]) > hf(&a[48000..]) * 1.05);
    }
}
