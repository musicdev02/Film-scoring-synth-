//! Four operator FM with an algorithm matrix.

use crate::util::sin_turns;

/// MODS[algo][op] = bitmask of operators that modulate `op`. Operator 3 is the top modulator.
const MODS: [[u8; 4]; 8] = [
    [0b0010, 0b0100, 0b1000, 0], // stack: 3->2->1->0
    [0b0110, 0, 0b1000, 0],      // y-split: 1,2 -> 0 ; 3 -> 2
    [0b0010, 0b0100, 0, 0],      // dual: 2->1->0, 3 free
    [0b0010, 0, 0b1000, 0],      // twin: 1->0, 3->2
    [0b1000, 0b1000, 0b1000, 0], // fan: 3 -> 0,1,2
    [0b0010, 0b1000, 0b1000, 0], // mixed: 3->1->0, 3->2
    [0b0010, 0b0100, 0b1000, 0], // stack with extra carrier
    [0, 0, 0, 0],                // parallel
];
const CARRIERS: [u8; 8] = [
    0b0001, 0b0001, 0b1001, 0b0101, 0b0111, 0b0101, 0b1001, 0b1111,
];

#[derive(Clone, Copy, Debug)]
pub struct FmParams {
    pub f0: f32,
    pub ratios: [f32; 4],
    pub levels: [f32; 4],
    pub dec: [f32; 4],
    pub sus: [f32; 4],
    pub algo: usize,
    pub fb: f32,
    pub sr: f32,
}

#[derive(Clone, Debug, Default)]
pub struct FmOsc {
    ph: [f32; 4],
    dec: [f32; 4],
    /// Operator increments at the end of the previous block (0 = none yet), ramped per sample.
    inc: [f32; 4],
    fb1: f32,
    fb2: f32,
}

impl FmOsc {
    pub fn reset(&mut self) {
        self.ph = [0.0; 4];
        self.dec = [1.0; 4];
        self.inc = [0.0; 4];
        self.fb1 = 0.0;
        self.fb2 = 0.0;
    }

    pub fn render(&mut self, p: &FmParams, out: &mut [f32]) {
        let algo = p.algo.min(7);
        let mods = MODS[algo];
        let carr = CARRIERS[algo];
        let ncar = carr.count_ones() as f32;
        let norm = 1.0 / ncar.sqrt();
        let mut inc = [0.0f32; 4];
        let mut dinc = [0.0f32; 4];
        let mut dmul = [0.0f32; 4];
        let steps = out.len().max(1) as f32;
        for i in 0..4 {
            let (a, b) =
                super::analog::ramp(&mut self.inc[i], (p.f0 * p.ratios[i] / p.sr).min(0.45));
            inc[i] = a;
            dinc[i] = (b - a) / steps;
            dmul[i] = (-1.0 / (p.dec[i].max(0.01) * p.sr)).exp();
        }
        let mut y = [0.0f32; 4];
        for o in out.iter_mut() {
            for (i, d) in inc.iter_mut().zip(dinc) {
                *i += d;
            }
            let mut sum = 0.0;
            for i in (0..4).rev() {
                let mut m = 0.0;
                let mask = mods[i];
                for (j, yj) in y.iter().enumerate() {
                    if mask & (1 << j) != 0 {
                        m += yj;
                    }
                }
                if i == 3 {
                    m += p.fb * 0.5 * (self.fb1 + self.fb2);
                }
                let e = p.sus[i] + (1.0 - p.sus[i]) * self.dec[i];
                let s = sin_turns(self.ph[i] + m) * p.levels[i] * e;
                // modulators scale up: 1.0 level -> 2 turns of modulation
                y[i] = s;
                if carr & (1 << i) != 0 {
                    sum += s;
                }
                if mods_any(&mods, i) {
                    y[i] = s * 2.0;
                }
                self.ph[i] += inc[i];
                if self.ph[i] >= 1.0 {
                    self.ph[i] -= 1.0;
                }
                self.dec[i] *= dmul[i];
            }
            self.fb2 = self.fb1;
            self.fb1 = y[3] * 0.5;
            *o = sum * norm;
        }
        for d in self.dec.iter_mut() {
            *d = crate::util::flush(*d);
        }
    }
}

/// true if op `i` modulates any other operator in this algorithm
#[inline(always)]
fn mods_any(mods: &[u8; 4], i: usize) -> bool {
    mods.iter().any(|m| m & (1 << i) != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(algo: usize) -> FmParams {
        FmParams {
            f0: 220.0,
            ratios: [1.0, 2.0, 3.0, 1.0],
            levels: [1.0, 0.5, 0.3, 0.2],
            dec: [2.0; 4],
            sus: [1.0; 4],
            algo,
            fb: 0.2,
            sr: 48000.0,
        }
    }

    #[test]
    fn all_algorithms_bounded() {
        for a in 0..8 {
            let mut o = FmOsc::default();
            o.reset();
            let mut buf = vec![0.0f32; 4800];
            o.render(&params(a), &mut buf);
            let pk = buf.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(
                pk.is_finite() && pk > 0.05 && pk < 4.0,
                "algo {a} peak {pk}"
            );
        }
    }

    #[test]
    fn modulation_adds_sidebands() {
        let mut o = FmOsc::default();
        o.reset();
        let mut p = params(0);
        p.fb = 0.0;
        p.levels = [1.0, 0.0, 0.0, 0.0];
        let mut a = vec![0.0f32; 8192];
        o.render(&p, &mut a);
        let mut o2 = FmOsc::default();
        o2.reset();
        p.levels = [1.0, 0.6, 0.0, 0.0];
        let mut b = vec![0.0f32; 8192];
        o2.render(&p, &mut b);
        // pure sine vs FM: FM has a lot more high harmonic energy
        let hf = |x: &[f32]| -> f32 { x.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f32>() };
        assert!(hf(&b) > hf(&a) * 1.2);
    }
}
