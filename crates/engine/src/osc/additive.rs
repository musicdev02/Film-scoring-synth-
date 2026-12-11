//! Additive / spectral oscillator: up to 64 partials with per-partial decay, tilt and ripple.

use crate::util::{cos_turns, sin_turns};

pub const MAX_PARTIALS: usize = 64;

#[derive(Clone, Copy, Debug)]
pub struct AddParams {
    pub f0: f32,
    pub partials: usize,
    pub spectrum: usize,
    pub tilt: f32,
    pub odd: f32,
    pub stretch: f32,
    pub decay: f32,
    pub time: f32,
    pub ripple: f32,
    pub ripple_rate: f32,
    pub ripple_size: f32,
    pub sr: f32,
}

#[derive(Clone, Debug)]
pub struct AddOsc {
    c: [f32; MAX_PARTIALS],
    s: [f32; MAX_PARTIALS],
    a: [f32; MAX_PARTIALS],
    dec: [f32; MAX_PARTIALS],
    /// Per-partial phase increments at the end of the previous block (0 = none yet): each block
    /// glides from them sample by sample, so pitch modulation never steps.
    w: [f32; MAX_PARTIALS],
    ripple_phase: f32,
    first: bool,
}

impl Default for AddOsc {
    fn default() -> Self {
        let mut o = AddOsc {
            c: [1.0; MAX_PARTIALS],
            s: [0.0; MAX_PARTIALS],
            a: [0.0; MAX_PARTIALS],
            dec: [1.0; MAX_PARTIALS],
            w: [0.0; MAX_PARTIALS],
            ripple_phase: 0.0,
            first: true,
        };
        o.reset();
        o
    }
}

fn base_amp(spectrum: usize, h: usize) -> f32 {
    let hf = h as f32;
    match spectrum {
        0 => 1.0 / hf,
        1 => {
            if h % 2 == 1 {
                1.0 / hf
            } else {
                0.0
            }
        }
        2 => match h {
            1 => 1.0,
            2 => 0.8,
            3 => 0.6,
            4 => 0.5,
            6 => 0.45,
            8 => 0.4,
            10 => 0.3,
            12 => 0.25,
            16 => 0.2,
            _ => 0.0,
        },
        3 => {
            let g = |c: f32, w: f32| (-0.5 * ((hf - c) / w).powi(2)).exp();
            (g(4.0, 1.5) + 0.7 * g(9.0, 2.5) + 0.35 * g(15.0, 3.0) + 0.04) / hf.powf(0.5)
        }
        4 => (-hf / 7.0).exp() * if h.is_multiple_of(3) { 0.6 } else { 1.0 },
        _ => {
            if h % 2 == 1 || h.is_multiple_of(5) {
                hf.powf(-0.7)
            } else {
                0.0
            }
        }
    }
}

impl AddOsc {
    pub fn reset(&mut self) {
        self.c = [1.0; MAX_PARTIALS];
        self.s = [0.0; MAX_PARTIALS];
        self.a = [0.0; MAX_PARTIALS];
        self.dec = [1.0; MAX_PARTIALS];
        self.w = [0.0; MAX_PARTIALS];
        self.ripple_phase = 0.0;
        self.first = true;
    }

    pub fn render(&mut self, p: &AddParams, out: &mut [f32]) {
        let n = out.len();
        let np = p.partials.clamp(1, MAX_PARTIALS);
        let blk_secs = n as f32 / p.sr;
        let m1 = (-(p.decay * 4.0) / p.time.max(0.05) * blk_secs).exp();
        self.ripple_phase += p.ripple_rate * blk_secs;
        self.ripple_phase -= self.ripple_phase.floor();

        let mut cd = [1.0f32; MAX_PARTIALS];
        let mut sd = [0.0f32; MAX_PARTIALS];
        // per-sample rotation of the step rotor (cd, sd): the increment glides linearly
        let mut cdd = [1.0f32; MAX_PARTIALS];
        let mut sdd = [0.0f32; MAX_PARTIALS];
        let mut tgt = [0.0f32; MAX_PARTIALS];
        let mut acc = 1.0f32;
        let nyq = 0.47;
        for h in 0..np {
            let h1 = (h + 1) as f32;
            acc *= m1;
            self.dec[h] = crate::util::flush(self.dec[h] * acc);
            let ratio = h1 * (1.0 + p.stretch * h1 * h1).sqrt();
            let w = p.f0 * ratio / p.sr;
            let last = std::mem::take(&mut self.w[h]);
            if w < nyq {
                let w0 = if last > 0.0 { last } else { w };
                let dw = (w - w0) / n.max(1) as f32;
                self.w[h] = w;
                // unit-length rotors: the polynomial sine is ~1e-5 off, which would otherwise
                // swell the amplitude within each block (a ripple at the block rate)
                (cd[h], sd[h]) = unit(cos_turns(w0 + dw), sin_turns(w0 + dw));
                (cdd[h], sdd[h]) = unit(cos_turns(dw), sin_turns(dw));
                let oe = if (h + 1) % 2 == 0 {
                    (1.0 - p.odd).clamp(0.0, 1.0)
                } else if h > 0 {
                    (1.0 + p.odd).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let rip = 1.0 - p.ripple
                    + p.ripple
                        * (0.5 + 0.5 * cos_turns(h1 / p.ripple_size.max(1.0) - self.ripple_phase));
                tgt[h] =
                    base_amp(p.spectrum, h + 1) * h1.powf(-p.tilt) * oe * rip * self.dec[h] * 0.35;
            }
        }
        if self.first {
            self.a = tgt;
            self.first = false;
        }
        let mut da = [0.0f32; MAX_PARTIALS];
        let inv = 1.0 / n as f32;
        for h in 0..MAX_PARTIALS {
            da[h] = (tgt[h] - self.a[h]) * inv;
        }
        let lanes = np.div_ceil(8) * 8;
        for o in out.iter_mut() {
            let mut tmp = [0.0f32; MAX_PARTIALS];
            for h in 0..lanes {
                let c = self.c[h] * cd[h] - self.s[h] * sd[h];
                let s = self.s[h] * cd[h] + self.c[h] * sd[h];
                self.c[h] = c;
                self.s[h] = s;
                let c2 = cd[h] * cdd[h] - sd[h] * sdd[h];
                sd[h] = sd[h] * cdd[h] + cd[h] * sdd[h];
                cd[h] = c2;
                self.a[h] += da[h];
                tmp[h] = self.a[h] * s;
            }
            let mut acc8 = [0.0f32; 8];
            for chunk in tmp[..lanes].as_chunks::<8>().0 {
                for k in 0..8 {
                    acc8[k] += chunk[k];
                }
            }
            *o = acc8.iter().sum();
        }
        for h in 0..MAX_PARTIALS {
            let m = self.c[h] * self.c[h] + self.s[h] * self.s[h];
            let k = 1.5 - 0.5 * m;
            self.c[h] *= k;
            self.s[h] *= k;
        }
        self.a[..MAX_PARTIALS].copy_from_slice(&tgt[..MAX_PARTIALS]);
    }
}

#[inline]
fn unit(c: f32, s: f32) -> (f32, f32) {
    let k = 1.0 / (c * c + s * s).sqrt();
    (c * k, s * k)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> AddParams {
        AddParams {
            f0: 200.0,
            partials: 32,
            spectrum: 0,
            tilt: 0.0,
            odd: 0.0,
            stretch: 0.0,
            decay: 0.0,
            time: 3.0,
            ripple: 0.0,
            ripple_rate: 0.3,
            ripple_size: 8.0,
            sr: 48000.0,
        }
    }

    #[test]
    fn additive_has_correct_pitch_and_is_stable() {
        let mut o = AddOsc::default();
        let mut x = Vec::new();
        for _ in 0..300 {
            let mut b = [0.0f32; 32];
            o.render(&params(), &mut b);
            x.extend_from_slice(&b);
        }
        let pk = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(pk > 0.1 && pk < 3.0, "peak {pk}");
        let c = x.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        // 200 Hz over 0.2 s = 40 cycles
        assert!((38..=42).contains(&c), "cycles {c}");
    }

    #[test]
    fn decay_tilt_removes_high_partials_over_time() {
        let mut p = params();
        p.decay = 1.0;
        p.time = 0.5;
        let mut o = AddOsc::default();
        let mut first = 0.0f32;
        let mut last = 0.0f32;
        for i in 0..600 {
            let mut b = [0.0f32; 32];
            o.render(&p, &mut b);
            let hf: f32 = b.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
            if i == 1 {
                first = hf;
            }
            last = hf;
        }
        assert!(last < first * 0.6, "first {first} last {last}");
    }
}
