//! Saturation (tape / tube / fold / hard / diode) with 2x oversampling, and a bit-crusher.

use crate::filter::Oversampler2x;
use crate::util::{db_to_lin, fast_tanh, flush, DelayLine};

#[derive(Clone, Copy, Debug)]
pub struct SatParams {
    pub drive: f32,
    pub mode: usize,
    pub tone: f32,
    pub mix: f32,
    pub out_db: f32,
}

#[derive(Clone, Debug)]
pub struct Saturator {
    os: [Oversampler2x; 2],
    dry: [DelayLine; 2],
    tone: [f32; 2],
    dc: [f32; 2],
    sr: f32,
}

#[inline(always)]
fn shape(mode: usize, x: f32) -> f32 {
    match mode {
        0 => fast_tanh(x + 0.12) - fast_tanh(0.12), // tape: slight bias for even harmonics
        1 => {
            let y = x + 0.25 * x * x;
            fast_tanh(y) * 0.9
        }
        2 => (x * 0.6).sin(),
        3 => x.clamp(-1.0, 1.0),
        _ => {
            if x >= 0.0 {
                fast_tanh(x)
            } else {
                (1.0 - (-0.6 * (-x)).exp()) * -1.6 * 0.8
            }
        }
    }
}

impl Saturator {
    pub fn new(sr: f32) -> Self {
        Saturator {
            os: [Oversampler2x::new(), Oversampler2x::new()],
            dry: [DelayLine::new(32), DelayLine::new(32)],
            tone: [0.0; 2],
            dc: [0.0; 2],
            sr,
        }
    }

    pub fn process(&mut self, p: &SatParams, l: &mut [f32], r: &mut [f32]) {
        if p.drive <= 0.0005 || p.mix <= 0.0 {
            // keep the dry delay line coherent for smooth engagement
            for i in 0..l.len() {
                self.dry[0].push(l[i]);
                self.dry[1].push(r[i]);
            }
            return;
        }
        let g = 1.0 + p.drive * 14.0;
        let comp = 1.0 / (g.sqrt());
        let out = db_to_lin(p.out_db);
        // tone: one-pole LP between 1.5k and 18k
        let fc = 1500.0 * (12.0f32).powf(p.tone);
        let k = 1.0 - (-crate::util::TAU * fc / self.sr).exp();
        let mode = p.mode;
        for i in 0..l.len() {
            for (c, buf) in [&mut *l, &mut *r].into_iter().enumerate() {
                let x = buf[i];
                self.dry[c].push(x);
                let dry = self.dry[c].read_int(Oversampler2x::LATENCY);
                let y = self.os[c].process(x, |s| shape(mode, s * g) * comp);
                self.tone[c] = flush(self.tone[c] + k * (y - self.tone[c]));
                // block asymmetric DC
                let t = self.tone[c];
                self.dc[c] = flush(self.dc[c] + 0.0005 * (t - self.dc[c]));
                let wet = (t - self.dc[c]) * out;
                buf[i] = dry * (1.0 - p.mix) + wet * p.mix;
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CrushParams {
    pub bits: f32,
    pub rate: f32,
    pub mix: f32,
}

#[derive(Clone, Debug, Default)]
pub struct BitCrusher {
    hold: [f32; 2],
    counter: f32,
}

impl BitCrusher {
    pub fn process(&mut self, p: &CrushParams, l: &mut [f32], r: &mut [f32]) {
        if p.mix <= 0.0 {
            return;
        }
        let q = (2.0f32).powf(p.bits.clamp(1.0, 16.0) - 1.0);
        for i in 0..l.len() {
            self.counter += 1.0;
            if self.counter >= p.rate.max(1.0) {
                self.counter -= p.rate.max(1.0);
                self.hold = [(l[i] * q).round() / q, (r[i] * q).round() / q];
            }
            l[i] = l[i] * (1.0 - p.mix) + self.hold[0] * p.mix;
            r[i] = r[i] * (1.0 - p.mix) + self.hold[1] * p.mix;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturator_compresses_peaks_and_adds_harmonics() {
        let mut s = Saturator::new(48000.0);
        let n = 8192;
        let x: Vec<f32> = (0..n).map(|i| (i as f32 * 0.05).sin() * 0.9).collect();
        let (mut l, mut r) = (x.clone(), x.clone());
        let p = SatParams {
            drive: 0.8,
            mode: 0,
            tone: 1.0,
            mix: 1.0,
            out_db: 0.0,
        };
        s.process(&p, &mut l, &mut r);
        let pk = l.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        assert!(pk < 1.3 && pk > 0.2, "peak {pk}");
        // THD proxy: more high-frequency content than the input
        let hf = |v: &[f32]| {
            v.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f32>()
                / v.iter().map(|a| a * a).sum::<f32>()
        };
        assert!(hf(&l[200..]) > hf(&x[200..]));
        assert!(l.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn all_modes_bounded() {
        for mode in 0..5 {
            let mut s = Saturator::new(48000.0);
            let mut l: Vec<f32> = (0..4096).map(|i| (i as f32 * 0.31).sin() * 1.5).collect();
            let mut r = l.clone();
            s.process(
                &SatParams {
                    drive: 1.0,
                    mode,
                    tone: 0.5,
                    mix: 1.0,
                    out_db: 0.0,
                },
                &mut l,
                &mut r,
            );
            assert!(
                l.iter().all(|v| v.is_finite() && v.abs() < 3.0),
                "mode {mode}"
            );
        }
    }

    #[test]
    fn crusher_quantises() {
        let mut c = BitCrusher::default();
        let mut l: Vec<f32> = (0..1000).map(|i| (i as f32 * 0.01).sin()).collect();
        let mut r = l.clone();
        c.process(
            &CrushParams {
                bits: 3.0,
                rate: 4.0,
                mix: 1.0,
            },
            &mut l,
            &mut r,
        );
        let mut levels: Vec<i32> = l.iter().map(|v| (v * 1000.0).round() as i32).collect();
        levels.sort();
        levels.dedup();
        assert!(levels.len() <= 9, "levels {}", levels.len());
    }
}
