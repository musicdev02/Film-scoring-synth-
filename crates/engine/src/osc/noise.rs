//! White, pink and brown noise.

use crate::util::Rng;

#[derive(Clone, Debug)]
pub struct Noise {
    rng: Rng,
    b0: f32,
    b1: f32,
    b2: f32,
    brown: f32,
}

impl Noise {
    pub fn new(seed: u64) -> Self {
        Noise {
            rng: Rng::new(seed),
            b0: 0.0,
            b1: 0.0,
            b2: 0.0,
            brown: 0.0,
        }
    }
    pub fn reseed(&mut self, seed: u64) {
        self.rng = Rng::new(seed);
        self.b0 = 0.0;
        self.b1 = 0.0;
        self.b2 = 0.0;
        self.brown = 0.0;
    }
    #[inline(always)]
    pub fn white(&mut self) -> f32 {
        self.rng.bipolar()
    }
    #[inline(always)]
    pub fn pink(&mut self) -> f32 {
        let w = self.rng.bipolar();
        self.b0 = 0.99765 * self.b0 + w * 0.099_046;
        self.b1 = 0.963 * self.b1 + w * 0.296_516_4;
        self.b2 = 0.57 * self.b2 + w * 1.052_691_3;
        (self.b0 + self.b1 + self.b2 + w * 0.1848) * 0.25
    }
    #[inline(always)]
    pub fn brown(&mut self) -> f32 {
        let w = self.rng.bipolar();
        self.brown = (self.brown + 0.02 * w) / 1.02;
        self.brown * 3.5
    }
    /// kind: 0 white, 1 pink, 2 brown
    #[inline(always)]
    pub fn tick(&mut self, kind: u8) -> f32 {
        match kind {
            0 => self.white(),
            1 => self.pink(),
            _ => self.brown(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_bounded_and_zero_mean() {
        for kind in 0..3u8 {
            let mut n = Noise::new(7);
            let (mut sum, mut peak) = (0.0f64, 0.0f32);
            for _ in 0..100_000 {
                let x = n.tick(kind);
                sum += x as f64;
                peak = peak.max(x.abs());
            }
            assert!(peak < 2.0, "kind {kind} peak {peak}");
            assert!((sum / 100_000.0).abs() < 0.05, "kind {kind}");
        }
    }
}
