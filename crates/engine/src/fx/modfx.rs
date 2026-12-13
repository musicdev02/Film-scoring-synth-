//! Modulation effects: ensemble chorus, flanger, phaser, auto-pan / tremolo.

use crate::util::{flush, sin_turns, DelayLine, PI};

#[derive(Clone, Copy, Debug)]
pub struct ChorusParams {
    pub rate: f32,
    pub depth: f32,
    pub voices: usize,
    pub delay_ms: f32,
    pub spread: f32,
}

#[derive(Clone, Debug)]
pub struct Chorus {
    sr: f32,
    l: DelayLine,
    r: DelayLine,
    phase: f32,
}

impl Chorus {
    pub fn new(sr: f32) -> Self {
        let cap = (sr * 0.1) as usize;
        Chorus {
            sr,
            l: DelayLine::new(cap),
            r: DelayLine::new(cap),
            phase: 0.0,
        }
    }

    /// Wet-only ensemble output.
    pub fn process(
        &mut self,
        p: &ChorusParams,
        in_l: &[f32],
        in_r: &[f32],
        out_l: &mut [f32],
        out_r: &mut [f32],
    ) {
        let nv = p.voices.clamp(2, 6);
        let norm = 1.0 / (nv as f32).sqrt();
        let base = p.delay_ms * 0.001 * self.sr;
        let depth = p.depth * base * 0.6;
        for i in 0..in_l.len() {
            self.l.push(in_l[i]);
            self.r.push(in_r[i]);
            self.phase += p.rate / self.sr;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
            }
            let (mut ol, mut or) = (0.0, 0.0);
            for v in 0..nv {
                let ph = self.phase + v as f32 / nv as f32;
                let d = base * (1.0 + 0.06 * v as f32) + depth * sin_turns(ph);
                let pan = if nv > 1 {
                    (v as f32 / (nv - 1) as f32 * 2.0 - 1.0) * p.spread
                } else {
                    0.0
                };
                let (sl, sr_) = (self.l.read(d), self.r.read(d));
                let ang = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
                ol += sl * ang.cos() * std::f32::consts::SQRT_2;
                or += sr_ * ang.sin() * std::f32::consts::SQRT_2;
            }
            out_l[i] = ol * norm;
            out_r[i] = or * norm;
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FlangerParams {
    pub mix: f32,
    pub rate: f32,
    pub depth: f32,
    pub feedback: f32,
    pub delay_ms: f32,
}

#[derive(Clone, Debug)]
pub struct Flanger {
    sr: f32,
    l: DelayLine,
    r: DelayLine,
    phase: f32,
    fb: [f32; 2],
}

impl Flanger {
    pub fn new(sr: f32) -> Self {
        let cap = (sr * 0.03) as usize;
        Flanger {
            sr,
            l: DelayLine::new(cap),
            r: DelayLine::new(cap),
            phase: 0.0,
            fb: [0.0; 2],
        }
    }
    /// In-place insert effect.
    pub fn process(&mut self, p: &FlangerParams, l: &mut [f32], r: &mut [f32]) {
        let base = p.delay_ms * 0.001 * self.sr;
        let dep = p.depth * base * 0.9;
        for i in 0..l.len() {
            self.phase += p.rate / self.sr;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
            }
            let dl = (base + dep * sin_turns(self.phase)).max(1.0);
            let dr = (base + dep * sin_turns(self.phase + 0.25)).max(1.0);
            let (xl, xr) = (l[i], r[i]);
            self.l.push(flush(xl + self.fb[0] * p.feedback));
            self.r.push(flush(xr + self.fb[1] * p.feedback));
            let (wl, wr) = (self.l.read(dl), self.r.read(dr));
            self.fb = [wl, wr];
            l[i] = xl * (1.0 - 0.5 * p.mix) + wl * p.mix * 0.7;
            r[i] = xr * (1.0 - 0.5 * p.mix) + wr * p.mix * 0.7;
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PhaserParams {
    pub mix: f32,
    pub rate: f32,
    pub depth: f32,
    pub feedback: f32,
    pub center: f32,
    pub stages: usize,
}

#[derive(Clone, Debug)]
pub struct Phaser {
    sr: f32,
    z: [[f32; 12]; 2],
    fb: [f32; 2],
    phase: f32,
}

impl Phaser {
    pub fn new(sr: f32) -> Self {
        Phaser {
            sr,
            z: [[0.0; 12]; 2],
            fb: [0.0; 2],
            phase: 0.0,
        }
    }
    pub fn process(&mut self, p: &PhaserParams, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        let stages = p.stages.clamp(2, 12);
        // Coefficients update per sample (as in chorus/flanger). Holding them
        // per block while the LFO sweeps up to +-2.5 octaves produced up to
        // 7% fc steps per 32-sample block at 10 Hz — measured -24 dB RMS
        // deviation from the continuous-coefficient output (Iter 90).
        for i in 0..n {
            self.phase += p.rate / self.sr;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
            }
            let mut a = [0.0f32; 2];
            for c in 0..2 {
                let lfo = sin_turns(self.phase + c as f32 * 0.25);
                let fc = (p.center * (p.depth * 2.5 * lfo).exp2()).clamp(30.0, self.sr * 0.4);
                let t = (PI * fc / self.sr).tan();
                a[c] = (t - 1.0) / (t + 1.0);
            }
            let x = [l[i], r[i]];
            let mut y = [0.0f32; 2];
            for c in 0..2 {
                let mut s = x[c] + self.fb[c] * p.feedback;
                for st in 0..stages {
                    let o = a[c] * s + self.z[c][st];
                    self.z[c][st] = flush(s - a[c] * o);
                    s = o;
                }
                self.fb[c] = flush(s);
                y[c] = s;
            }
            l[i] = x[0] * (1.0 - 0.5 * p.mix) + y[0] * 0.5 * p.mix;
            r[i] = x[1] * (1.0 - 0.5 * p.mix) + y[1] * 0.5 * p.mix;
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AutoPanParams {
    pub depth: f32,
    pub rate: f32,
    /// 0 sine, 1 triangle, 2 smoothed square
    pub shape: usize,
    /// true = amplitude tremolo (stereo-offset), false = pan
    pub tremolo: bool,
}

#[derive(Clone, Debug)]
pub struct AutoPan {
    sr: f32,
    phase: f32,
}

impl AutoPan {
    pub fn new(sr: f32) -> Self {
        AutoPan { sr, phase: 0.0 }
    }

    fn lfo(shape: usize, ph: f32) -> f32 {
        let p = ph - ph.floor();
        match shape {
            1 => 1.0 - 4.0 * (p - 0.5).abs(),
            2 => (sin_turns(p) * 6.0).clamp(-1.0, 1.0),
            _ => sin_turns(p),
        }
    }

    pub fn process(&mut self, p: &AutoPanParams, l: &mut [f32], r: &mut [f32]) {
        if p.depth <= 0.0 {
            return;
        }
        for i in 0..l.len() {
            self.phase += p.rate / self.sr;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
            }
            if p.tremolo {
                let gl = 1.0 - p.depth * (0.5 - 0.5 * Self::lfo(p.shape, self.phase));
                let gr = 1.0 - p.depth * (0.5 - 0.5 * Self::lfo(p.shape, self.phase + 0.25));
                l[i] *= gl;
                r[i] *= gr;
            } else {
                let pan = p.depth * Self::lfo(p.shape, self.phase);
                let a = (pan * 0.5 + 0.5) * std::f32::consts::FRAC_PI_2;
                l[i] *= a.cos() * std::f32::consts::SQRT_2;
                r[i] *= a.sin() * std::f32::consts::SQRT_2;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(n: usize) -> Vec<f32> {
        (0..n).map(|i| (i as f32 * 0.07).sin() * 0.5).collect()
    }
    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn chorus_widens_and_is_bounded() {
        let mut c = Chorus::new(48000.0);
        let x = tone(9600);
        let (mut l, mut r) = (vec![0.0; 9600], vec![0.0; 9600]);
        c.process(
            &ChorusParams {
                rate: 0.6,
                depth: 0.5,
                voices: 4,
                delay_ms: 15.0,
                spread: 1.0,
            },
            &x,
            &x,
            &mut l,
            &mut r,
        );
        assert!(l
            .iter()
            .chain(r.iter())
            .all(|v| v.is_finite() && v.abs() < 2.0));
        let diff: f32 = l.iter().zip(r.iter()).map(|(a, b)| (a - b).abs()).sum();
        assert!(diff > 1.0, "channels should decorrelate");
        assert!(rms(&l[2000..]) > 0.05);
    }

    #[test]
    fn flanger_phaser_stable_with_feedback() {
        let mut f = Flanger::new(48000.0);
        let mut ph = Phaser::new(48000.0);
        let mut l = tone(48000);
        let mut r = l.clone();
        for c in (0..48000).step_by(64) {
            f.process(
                &FlangerParams {
                    mix: 1.0,
                    rate: 0.3,
                    depth: 0.7,
                    feedback: 0.9,
                    delay_ms: 2.0,
                },
                &mut l[c..c + 64],
                &mut r[c..c + 64],
            );
            ph.process(
                &PhaserParams {
                    mix: 1.0,
                    rate: 0.3,
                    depth: 0.7,
                    feedback: 0.9,
                    center: 800.0,
                    stages: 8,
                },
                &mut l[c..c + 64],
                &mut r[c..c + 64],
            );
        }
        assert!(l
            .iter()
            .chain(r.iter())
            .all(|v| v.is_finite() && v.abs() < 20.0));
    }

    #[test]
    fn autopan_modulates_channels_oppositely() {
        let mut ap = AutoPan::new(48000.0);
        let mut l = vec![1.0f32; 48000];
        let mut r = vec![1.0f32; 48000];
        ap.process(
            &AutoPanParams {
                depth: 1.0,
                rate: 2.0,
                shape: 0,
                tremolo: false,
            },
            &mut l,
            &mut r,
        );
        let mut opposite = 0;
        for i in 0..48000 {
            if (l[i] - 1.0) * (r[i] - 1.0) < 0.0 {
                opposite += 1;
            }
        }
        assert!(opposite > 40000);
    }
}
