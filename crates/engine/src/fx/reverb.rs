//! Large algorithmic reverb: 16-line feedback delay network with modulated lines, Hadamard
//! mixing, in-loop allpass diffusion, early reflections, input diffusion, pre-delay, damping,
//! low-cut, shimmer (octave-up feedback) and freeze.

use crate::util::{flush, sin_turns, DelayLine, TAU};

const N: usize = 16;
/// Line lengths (ms at size 0.5): mutually prime-ish, spread over ~2.5:1 for an even modal
/// density without audible periodicity.
const BASE_MS: [f32; N] = [
    29.3, 32.9, 36.1, 39.7, 43.3, 46.9, 50.3, 54.1, 57.7, 61.3, 65.9, 69.7, 74.3, 78.1, 83.9, 89.3,
];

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
    /// In-loop allpass diffusers, one per line: they multiply echo density so the tail is a
    /// smooth wash instead of a flutter of discrete repeats.
    loop_ap: Vec<Allpass>,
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

/// Early reflections: taps (ms, gain) read from the pre-delayed input, decorrelated per side.
const ER_L: [(f32, f32); 8] = [
    (7.3, 0.62),
    (13.9, -0.51),
    (21.1, 0.44),
    (29.7, 0.36),
    (37.9, -0.30),
    (48.1, 0.24),
    (59.3, -0.19),
    (71.9, 0.15),
];
const ER_R: [(f32, f32); 8] = [
    (9.1, 0.60),
    (16.7, 0.49),
    (23.9, -0.43),
    (31.3, 0.35),
    (41.9, 0.29),
    (52.7, -0.23),
    (63.1, 0.18),
    (77.3, -0.14),
];
/// Longest pre-delay (s) and early-reflection tap (ms, before stretching) and the largest ER
/// stretch (`er_scale` at size 1).
const PRE_MAX_S: f32 = 0.5;
const ER_MAX_MS: f32 = 77.3;
const ER_SCALE_MAX: f32 = 1.5;
/// Ceiling on the summed energy circulating in the 16 delay lines. Normal tails sit far below
/// it; it only stops runaway growth (frozen loop with near-unity gain plus shimmer feedback).
const FDN_ENERGY_MAX: f32 = 64.0;

/// In-loop allpass lengths (ms), one per line.
const LOOP_AP_MS: [f32; N] = [
    3.1, 3.7, 4.3, 4.9, 5.3, 5.9, 6.7, 7.1, 7.9, 8.3, 8.9, 9.7, 10.3, 11.3, 11.9, 12.7,
];

/// In-place normalised 16-point Hadamard transform (orthogonal, energy preserving).
#[inline(always)]
fn hadamard(x: &mut [f32; N]) {
    let mut h = 1;
    while h < N {
        let mut i = 0;
        while i < N {
            for j in i..i + h {
                let (a, b) = (x[j], x[j + h]);
                x[j] = a + b;
                x[j + h] = a - b;
            }
            i += h * 2;
        }
        h *= 2;
    }
    for v in x.iter_mut() {
        *v *= 0.25; // 1/sqrt(16)
    }
}

impl Reverb {
    pub fn new(sr: f32) -> Self {
        let cap = (sr * 0.36) as usize;
        // the pre-delay line is also read by the early-reflection taps behind the pre-delay:
        // it must hold the longest pre-delay plus the longest stretched ER tap (+ interpolation)
        let pre_cap = ((PRE_MAX_S + ER_MAX_MS * ER_SCALE_MAX * 0.001) * sr) as usize + 8;
        let sc = sr / 44100.0;
        let lens_l = [142.0f32, 107.0, 379.0, 277.0];
        let lens_r = [149.0f32, 113.0, 389.0, 283.0];
        Reverb {
            sr,
            lines: (0..N).map(|_| DelayLine::new(cap)).collect(),
            loop_ap: LOOP_AP_MS
                .iter()
                .map(|ms| Allpass::new((ms * 0.001 * sr) as usize))
                .collect(),
            damp_lp: [0.0; N],
            mod_ph: std::array::from_fn(|i| (i as f32 * 0.618_034).fract()),
            pre: [DelayLine::new(pre_cap), DelayLine::new(pre_cap)],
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
        let loop_g = 0.15 + 0.45 * p.diffusion;
        let pre_d = (p.pre_ms * 0.001 * sr).clamp(1.0, sr * PRE_MAX_S);
        let shim = p.shimmer.clamp(0.0, 1.0);
        // early reflections stretch with room size and fade as the room grows (big halls are
        // dominated by the late field)
        let er_scale = (0.5 + p.size).min(ER_SCALE_MAX);
        let er_gain = 0.55 * (1.1 - 0.6 * p.size);
        for i in 0..N {
            // the in-loop allpass adds its own delay to the recirculation time
            let loop_s = (lens[i] + LOOP_AP_MS[i] * 0.001 * sr) / sr;
            self.gains[i] = 10.0f32.powf(-3.0 * loop_s / p.decay.max(0.1));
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
            let (mut erl, mut err) = (0.0f32, 0.0f32);
            for k in 0..8 {
                erl += self.pre[0].read(pre_d + ER_L[k].0 * er_scale * 0.001 * sr) * ER_L[k].1;
                err += self.pre[1].read(pre_d + ER_R[k].0 * er_scale * 0.001 * sr) * ER_R[k].1;
            }
            for a in self.ap_l.iter_mut() {
                xl = a.tick(xl, ap_g);
            }
            for a in self.ap_r.iter_mut() {
                xr = a.tick(xr, ap_g);
            }
            let inj_gain = 1.0 - fz;
            xl *= inj_gain;
            xr *= inj_gain;
            // shimmer feedback injection; gated by freeze: a frozen (near-lossless) loop that
            // keeps receiving its own octave-up copy gains energy without bound
            let shim_in = self.shim_state * shim * 0.2 * (1.0 - fz);
            // read delay outputs
            let mut y = [0.0f32; N];
            for i in 0..N {
                self.mod_ph[i] += rate_inc * (0.6 + 0.053 * i as f32);
                if self.mod_ph[i] >= 1.0 {
                    self.mod_ph[i] -= 1.0;
                }
                let d = lens[i] + mod_amp * sin_turns(self.mod_ph[i]);
                y[i] = self.lines[i].read(d);
            }
            // outputs: two orthogonal sign patterns over all 16 lines (decorrelated L / R)
            let (mut ol, mut or) = (0.0f32, 0.0f32);
            for i in 0..N {
                ol += if (i & 1) == 0 { y[i] } else { -y[i] } * if i < 8 { 1.0 } else { 0.8 };
                or += if (i & 2) == 0 { y[i] } else { -y[i] } * if i < 8 { 0.8 } else { 1.0 };
            }
            ol *= 0.36;
            or *= 0.36;
            // damping + in-loop diffusion + gain
            let mut z = [0.0f32; N];
            let k = damp_k * (1.0 - fz);
            let lg = loop_g * (1.0 - fz);
            for i in 0..N {
                self.damp_lp[i] = flush(self.damp_lp[i] * k + y[i] * (1.0 - k));
                let g = self.gains[i] * (1.0 - fz) + 0.99995 * fz;
                z[i] = self.loop_ap[i].tick(self.damp_lp[i], lg) * g;
            }
            hadamard(&mut z);
            // the Hadamard mix is energy preserving, so the circulating energy is measured here
            let e: f32 = z.iter().map(|v| v * v).sum();
            if e > FDN_ENERGY_MAX {
                let k = (FDN_ENERGY_MAX / e).sqrt();
                z.iter_mut().for_each(|v| *v *= k);
            }
            for i in 0..N {
                let inj = if i % 2 == 0 { xl } else { xr } * if i % 4 < 2 { 1.0 } else { -1.0 };
                // shimmer enters on a sign pattern orthogonal to both output taps, so it only reaches
                // the output after being diffused by the matrix (no direct runaway loop)
                let v = z[i] + inj * 0.3 + shim_in * if i & 4 == 0 { 1.0 } else { -1.0 };
                self.lines[i].push(flush(v));
            }
            // shimmer source: octave-up of wet signal
            self.shim_state = if shim > 0.001 {
                self.shifter.tick((ol + or) * 0.5)
            } else {
                0.0
            };
            ol += erl * er_gain * inj_gain;
            or += err * er_gain * inj_gain;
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

    /// Regression: freeze plus full shimmer must not run away (shimmer used to keep feeding a
    /// near-lossless frozen loop) and every sample stays finite and bounded.
    #[test]
    fn frozen_shimmer_stays_bounded() {
        let sr = 48000.0;
        let mut p = params();
        p.shimmer = 1.0;
        p.decay = 60.0;
        let mut rv = Reverb::new(sr);
        let n = 48000 * 20;
        let mut inp = vec![0.0f32; n];
        for (i, v) in inp.iter_mut().enumerate().take(24000) {
            *v = ((i * 7919) % 2003) as f32 / 1000.0 - 1.0;
        }
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        for c in (0..n).step_by(64) {
            p.freeze = c >= 24000;
            let e = c + 64;
            rv.process(&p, &inp[c..e], &inp[c..e], &mut l[c..e], &mut r[c..e]);
        }
        assert!(l
            .iter()
            .chain(r.iter())
            .all(|v| v.is_finite() && v.abs() < 8.0));
        let a = rms(&l[96000..192000]);
        let b = rms(&l[n - 96000..]);
        assert!(b < a * 1.5, "frozen shimmer grows: {a} -> {b}");
    }

    /// Regression: the longest pre-delay plus the longest early reflection fits the pre-delay
    /// buffer at any sample rate (taps used to be clamped short at some rates).
    #[test]
    fn predelay_buffer_holds_longest_reflection() {
        for sr in [44100.0f32, 48000.0, 54000.0, 88200.0, 96000.0, 192000.0] {
            let rv = Reverb::new(sr);
            let need = (PRE_MAX_S + ER_MAX_MS * ER_SCALE_MAX * 0.001) * sr + 2.0;
            assert!(rv.pre[0].max_delay() as f32 >= need, "sr {sr}");
        }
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
        assert!(
            hf(&b[48000..]) > hf(&a[48000..]) * 1.05,
            "{} vs {}",
            hf(&b[48000..]),
            hf(&a[48000..])
        );
    }
}
