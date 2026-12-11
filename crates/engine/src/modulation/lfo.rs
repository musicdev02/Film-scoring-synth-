//! Block-rate LFO with many shapes, tempo sync, random / smooth-random modes and fade-in.

use crate::util::{sin_turns, smoothstep, Rng};

#[derive(Clone, Debug)]
pub struct Lfo {
    phase: f32,
    rng: Rng,
    cur: f32,
    next: f32,
    fade: f32,
}

impl Lfo {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let cur = rng.bipolar();
        let next = rng.bipolar();
        Lfo {
            phase: 0.0,
            rng,
            cur,
            next,
            fade: 0.0,
        }
    }

    pub fn reset(&mut self, phase: f32, seed: u64) {
        self.phase = phase;
        self.rng = Rng::new(seed);
        self.cur = self.rng.bipolar();
        self.next = self.rng.bipolar();
        self.fade = 0.0;
    }

    /// Advance by `dt` seconds at `rate` Hz. Returns bipolar (-1..1) or unipolar (0..1) output.
    pub fn tick(&mut self, shape: usize, rate: f32, dt: f32, fade_time: f32, bipolar: bool) -> f32 {
        let old = self.phase;
        self.phase += rate * dt;
        let wrapped = self.phase >= 1.0;
        if wrapped {
            self.phase -= self.phase.floor();
            self.cur = self.next;
            self.next = self.rng.bipolar();
        }
        let _ = old;
        let p = self.phase;
        let v = match shape {
            0 => sin_turns(p),
            1 => 1.0 - 4.0 * (p - 0.5).abs(),
            2 => 2.0 * p - 1.0,
            3 => 1.0 - 2.0 * p,
            4 => {
                if p < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            5 => {
                if p < 0.25 {
                    1.0
                } else {
                    -1.0
                }
            }
            6 => self.cur,
            7 => self.cur + (self.next - self.cur) * smoothstep(p),
            8 => {
                let step = (p * 4.0) as usize;
                // deterministic stepped values derived from the two random anchors
                let a = self.cur;
                let b = self.next;
                [a, b, -a, -b][step.min(3)] * 0.9
            }
            9 => {
                if p < 0.5 {
                    4.0 * p - 1.0
                } else {
                    1.0
                }
            }
            10 => 2.0 * (-4.0 * p).exp() - 1.0,
            _ => {
                0.6 * sin_turns(p)
                    + 0.3 * sin_turns(3.0 * p + 0.2 * self.cur)
                    + 0.1 * sin_turns(7.0 * p)
            }
        };
        self.fade = if fade_time > 1.0e-3 {
            (self.fade + dt / fade_time).min(1.0)
        } else {
            1.0
        };
        let v = v * self.fade;
        if bipolar {
            v
        } else {
            0.5 * v + 0.5
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lfo_period_and_range() {
        for shape in 0..12 {
            let mut l = Lfo::new(1);
            l.reset(0.0, 1);
            let mut mn = 1.0f32;
            let mut mx = -1.0f32;
            for _ in 0..4000 {
                let v = l.tick(shape, 5.0, 0.001, 0.0, true);
                assert!(v.is_finite());
                mn = mn.min(v);
                mx = mx.max(v);
            }
            assert!(mn >= -1.01 && mx <= 1.01, "shape {shape}");
            assert!(mx - mn > 0.3, "shape {shape} too flat");
        }
    }

    #[test]
    fn sine_lfo_frequency() {
        let mut l = Lfo::new(1);
        l.reset(0.0, 1);
        let mut prev = 0.0;
        let mut up = 0;
        for _ in 0..10000 {
            let v = l.tick(0, 3.0, 0.001, 0.0, true);
            if prev < 0.0 && v >= 0.0 {
                up += 1;
            }
            prev = v;
        }
        assert_eq!(up, 30);
    }

    #[test]
    fn fade_in_ramps() {
        let mut l = Lfo::new(1);
        l.reset(0.25, 1);
        let a = l.tick(0, 1.0, 0.01, 1.0, true);
        for _ in 0..50 {
            l.tick(2, 0.0001, 0.01, 1.0, true);
        }
        assert!(a.abs() < 0.1);
    }
}
