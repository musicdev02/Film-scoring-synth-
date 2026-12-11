//! Large algorithmic reverb: 16-line feedback delay network with modulated lines, Hadamard
//! mixing, in-loop allpass diffusion, early reflections, input diffusion, pre-delay, low-cut,
//! shimmer (octave-up feedback) and freeze.
//!
//! Decay is frequency dependent and consistent across the network (Jot's absorbent delay lines):
//! every line gets its own gain and one-pole damping computed from its length, so the mid-band
//! RT60 equals `decay`, the high-frequency RT60 is a fixed fraction of it (set by `damp`) and the
//! bass RT60 is `decay * bass`, whatever the room size.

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
    /// Low-frequency decay multiplier (below about 250 Hz).
    pub bass: f32,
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
    bass_lp: [f32; N],
    damp_p: [f32; N],
    bass_b: [f32; N],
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
            bass_lp: [0.0; N],
            damp_p: [0.0; N],
            bass_b: [1.0; N],
            mod_ph: std::array::from_fn(|i| (i as f32 * 0.618_034).fract()),
            pre: [
                DelayLine::new((sr * 0.6) as usize),
                DelayLine::new((sr * 0.6) as usize),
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
        // RT60 at 8 kHz as a fraction of the mid-band RT60
        let hf_ratio = (0.92 * (1.0 - 0.95 * p.damp.clamp(0.0, 1.0).powf(0.75))).max(0.04);
        let cos_w = (TAU * 8000.0f32.min(0.45 * sr) / sr).cos();
        let bass_k = 1.0 - (-TAU * 250.0 / sr).exp();
        let bass = p.bass.clamp(0.1, 4.0);
        let hp_k = 1.0 - (-TAU * p.lowcut / sr).exp();
        let mod_amp = p.mod_depth * 0.0018 * sr; // up to ~1.8 ms
        let ap_g = 0.25 + 0.5 * p.diffusion;
        let loop_g = 0.15 + 0.45 * p.diffusion;
        let pre_d = (p.pre_ms * 0.001 * sr).clamp(1.0, sr * 0.5);
        let shim = p.shimmer.clamp(0.0, 1.0);
        // early reflections stretch with room size and fade as the room grows (big halls are
        // dominated by the late field)
        let er_scale = 0.5 + p.size;
        let er_gain = 0.55 * (1.1 - 0.6 * p.size);
        for i in 0..N {
            // the in-loop allpass adds its own delay to the recirculation time
            let loop_s = (lens[i] + LOOP_AP_MS[i] * 0.001 * sr) / sr;
            let decay = p.decay.max(0.1);
            let g = 10.0f32.powf(-3.0 * loop_s / decay);
            self.gains[i] = g;
            // one-pole (1 - p) / (1 - p z^-1) whose loss at 8 kHz turns the line gain g into
            // g^(1 / hf_ratio): solve |H(w)|^2 = a for p
            let a = g.powf(2.0 * (1.0 / hf_ratio - 1.0));
            self.damp_p[i] = if a >= 0.9999 {
                0.0
            } else {
                let b = 1.0 - a * cos_w;
                let c = 1.0 - a;
                ((b - (b * b - c * c).max(0.0).sqrt()) / c).clamp(0.0, 0.995)
            };
            // low shelf: the bass band decays with gain g_lo instead of g
            let g_lo = 10.0f32.powf(-3.0 * loop_s / (decay * bass));
            self.bass_b[i] = g_lo / g - 1.0;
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
            // shimmer feedback injection
            let shim_in = self.shim_state * shim * 0.2 * (1.0 - fz * 0.5);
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
            // frequency-dependent absorption + in-loop diffusion + gain
            let mut z = [0.0f32; N];
            let lg = loop_g * (1.0 - fz);
            let thaw = 1.0 - fz;
            for i in 0..N {
                let k = self.damp_p[i] * thaw;
                self.damp_lp[i] = flush(self.damp_lp[i] * k + y[i] * (1.0 - k));
                self.bass_lp[i] = flush(self.bass_lp[i] + bass_k * (y[i] - self.bass_lp[i]));
                let shaped = self.damp_lp[i] + self.bass_b[i] * thaw * self.bass_lp[i];
                let g = self.gains[i] * thaw + 0.99995 * fz;
                z[i] = self.loop_ap[i].tick(shaped, lg) * g;
            }
            hadamard(&mut z);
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
            bass: 1.0,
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

    /// Octave-band T30 (Schroeder backward integration of a band-passed impulse response),
    /// extrapolated to 60 dB.
    fn band_rt(ir: &[f32], fc: f32) -> f32 {
        use crate::filter::{Biquad, BqType};
        let sr = 48000.0;
        let (mut hp, mut lp, mut hp2, mut lp2) = (
            Biquad::default(),
            Biquad::default(),
            Biquad::default(),
            Biquad::default(),
        );
        hp.set(BqType::LowCut, fc / 1.41, 0.0, 0.707, sr);
        hp2.set(BqType::LowCut, fc / 1.41, 0.0, 0.707, sr);
        lp.set(BqType::HighCut, fc * 1.41, 0.0, 0.707, sr);
        lp2.set(BqType::HighCut, fc * 1.41, 0.0, 0.707, sr);
        let e: Vec<f64> = ir
            .iter()
            .map(|&x| (lp2.tick(lp.tick(hp2.tick(hp.tick(x))))) as f64)
            .map(|y| y * y)
            .collect();
        let mut sch = vec![0.0f64; e.len()];
        let mut acc = 0.0;
        for i in (0..e.len()).rev() {
            acc += e[i];
            sch[i] = acc;
        }
        let db = |i: usize| 10.0 * (sch[i] / sch[0]).log10();
        let t5 = (0..e.len()).find(|&i| db(i) < -5.0).unwrap();
        let t35 = (0..e.len()).find(|&i| db(i) < -35.0).unwrap_or(e.len() - 1);
        ((t35 - t5) as f32 / sr) * 2.0
    }

    #[test]
    fn decay_is_consistent_across_bands_and_sizes() {
        let rts = |decay: f32, damp: f32, bass: f32| {
            let mut p = params();
            p.decay = decay;
            p.damp = damp;
            p.bass = bass;
            p.mod_depth = 0.0;
            let (l, _) = run(&p, decay * 1.6 + 1.0, true);
            [125.0, 500.0, 8000.0].map(|f| band_rt(&l, f))
        };
        let short = rts(3.0, 0.4, 1.0);
        let long = rts(12.0, 0.4, 1.0);
        for (r, decay) in [(short, 3.0), (long, 12.0)] {
            assert!(
                (r[1] / decay - 1.0).abs() < 0.12,
                "mid RT {} for {decay}",
                r[1]
            );
            assert!(
                (r[0] / decay - 1.0).abs() < 0.12,
                "bass RT {} for {decay}",
                r[0]
            );
        }
        // the HF decay is the same fraction of the decay time for short and long tails
        let (hs, hl) = (short[2] / short[1], long[2] / long[1]);
        assert!(
            hs < 0.7 && (hs - hl).abs() < 0.08,
            "HF ratio {hs:.2} vs {hl:.2}"
        );
        // heavy damping darkens the top without eating the mids
        let dark = rts(12.0, 0.8, 1.0);
        assert!(dark[2] / dark[1] < 0.4 && dark[1] > 10.0, "{dark:?}");
        // bass multiplier
        let warm = rts(4.0, 0.4, 2.0);
        let thin = rts(4.0, 0.4, 0.5);
        assert!(warm[0] > warm[1] * 1.3, "{warm:?}");
        assert!(thin[0] < thin[1] * 0.85, "{thin:?}");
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
        assert!(
            hf(&b[48000..]) > hf(&a[48000..]) * 1.05,
            "{} vs {}",
            hf(&b[48000..]),
            hf(&a[48000..])
        );
    }
}
