//! Physical models: Karplus-Strong plucked string, waveguide bowed string, blown tube and a
//! modal resonator bank (bells, bars, plates, bowls, glass, tubes, gongs).

use crate::util::{fast_tanh, flush, Rng, TAU};

/// Phase delay (in samples) of the one-pole low-pass y = (1-k)x + k*y1 at angular frequency w.
fn lp_phase_delay(k: f32, w: f32) -> f32 {
    if w <= 1.0e-6 {
        return k / (1.0 - k);
    }
    (k * w.sin()).atan2(1.0 - k * w.cos()) / w
}

#[derive(Clone, Copy, Debug)]
pub struct StringParams {
    pub f0: f32,
    pub decay: f32,
    pub damp: f32,
    pub bright: f32,
    pub pos: f32,
    pub velocity: f32,
    pub sr: f32,
}

/// Karplus-Strong string with allpass fractional delay and loop-filter phase compensation.
#[derive(Clone, Debug)]
pub struct KarplusStrong {
    buf: Vec<f32>,
    mask: usize,
    w: usize,
    dint: usize,
    ap_c: f32,
    ap_x1: f32,
    ap_y1: f32,
    lp: f32,
    k: f32,
    g: f32,
    /// Loop length now and the length the next `render` glides to, one step per sample.
    total: f32,
    target: f32,
}

impl KarplusStrong {
    pub fn new() -> Self {
        let n = 8192;
        KarplusStrong {
            buf: vec![0.0; n],
            mask: n - 1,
            w: 0,
            dint: 100,
            ap_c: 0.0,
            ap_x1: 0.0,
            ap_y1: 0.0,
            lp: 0.0,
            k: 0.3,
            g: 0.99,
            total: 100.0,
            target: 100.0,
        }
    }

    fn tune(&mut self, p: &StringParams) {
        self.k = (0.02 + 0.55 * p.damp).clamp(0.0, 0.9);
        let w = TAU * p.f0 / p.sr;
        self.target = (p.sr / p.f0 - lp_phase_delay(self.k, w)).clamp(4.0, 8000.0);
        let period = 1.0 / p.f0;
        self.g = 10.0f32.powf(-3.0 * period / p.decay.max(0.05)).min(0.99995);
    }

    fn set_delay(&mut self, total: f32) {
        self.total = total;
        let mut di = total.floor() as usize;
        let mut d = total - di as f32;
        if d < 0.5 {
            di -= 1;
            d += 1.0;
        }
        self.dint = di.max(2);
        self.ap_c = (1.0 - d) / (1.0 + d);
    }

    /// Update the tuning while sounding (pitch bend, glide): the next `render` glides to it.
    pub fn set_pitch(&mut self, p: &StringParams) {
        self.tune(p);
    }

    pub fn pluck(&mut self, p: &StringParams, rng: &mut Rng) {
        self.tune(p);
        self.set_delay(self.target);
        let n = self.dint + 1;
        self.buf.iter_mut().for_each(|x| *x = 0.0);
        let kk = 0.03 + 0.97 * p.bright.clamp(0.0, 1.0);
        let mut lp = 0.0;
        for i in 0..n {
            lp += kk * (rng.bipolar() - lp);
            self.buf[i] = lp;
        }
        // pick position comb
        let pd = ((p.pos * n as f32) as usize).clamp(1, n - 1);
        for i in (pd..n).rev() {
            self.buf[i] -= self.buf[i - pd];
        }
        let mean: f32 = self.buf[..n].iter().sum::<f32>() / n as f32;
        let mut pk = 1.0e-6f32;
        for i in 0..n {
            self.buf[i] -= mean;
            pk = pk.max(self.buf[i].abs());
        }
        let s = p.velocity.clamp(0.05, 1.0) * 0.9 / pk;
        for i in 0..n {
            self.buf[i] *= s;
        }
        self.w = n & self.mask;
        self.ap_x1 = 0.0;
        self.ap_y1 = 0.0;
        self.lp = 0.0;
    }

    pub fn render(&mut self, out: &mut [f32]) {
        let mask = self.mask;
        let step = (self.target - self.total) / out.len().max(1) as f32;
        for o in out.iter_mut() {
            if step != 0.0 {
                self.set_delay(self.total + step);
            }
            let x = self.buf[(self.w.wrapping_sub(self.dint)) & mask];
            // allpass fractional delay
            let y = self.ap_c * x + self.ap_x1 - self.ap_c * self.ap_y1;
            self.ap_x1 = x;
            self.ap_y1 = flush(y);
            // loop filter
            self.lp = flush((1.0 - self.k) * y + self.k * self.lp);
            self.buf[self.w & mask] = self.lp * self.g;
            self.w = (self.w + 1) & mask;
            *o = y;
        }
        if step != 0.0 {
            self.set_delay(self.target);
        }
    }
}

impl Default for KarplusStrong {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BowParams {
    pub f0: f32,
    pub pressure: f32,
    pub speed: f32,
    pub pos: f32,
    pub bright: f32,
    pub noise: f32,
    pub gate: bool,
    pub sr: f32,
}

/// Bowed string waveguide (bridge + neck delay lines with bow friction table).
#[derive(Clone, Debug)]
pub struct Bowed {
    neck: Vec<f32>,
    bridge: Vec<f32>,
    nw: usize,
    bw: usize,
    nlen: f32,
    blen: f32,
    bridge_lp: f32,
    body_lp: f32,
    vel: f32,
    rng: Rng,
}

const BOW_MASK: usize = 4095;
const BRIDGE_GAIN: f32 = 0.6;
const SLOPE_A: f32 = 4.0;
const SLOPE_B: f32 = 3.0;
const VEL_A: f32 = 0.1;
const VEL_B: f32 = 0.15;

impl Bowed {
    pub fn new(seed: u64) -> Self {
        Bowed {
            neck: vec![0.0; 4096],
            bridge: vec![0.0; 4096],
            nw: 0,
            bw: 0,
            nlen: 100.0,
            blen: 20.0,
            bridge_lp: 0.0,
            body_lp: 0.0,
            vel: 0.0,
            rng: Rng::new(seed),
        }
    }

    pub fn reset(&mut self, seed: u64) {
        self.neck.iter_mut().for_each(|x| *x = 0.0);
        self.bridge.iter_mut().for_each(|x| *x = 0.0);
        self.bridge_lp = 0.0;
        self.body_lp = 0.0;
        self.vel = 0.0;
        self.blen = 0.0;
        self.nlen = 0.0;
        self.rng = Rng::new(seed);
    }

    #[inline(always)]
    fn rd(buf: &[f32], w: usize, d: f32) -> f32 {
        let di = d as usize;
        let f = d - di as f32;
        let a = buf[(w.wrapping_sub(di + 1)) & BOW_MASK];
        let b = buf[(w.wrapping_sub(di + 2)) & BOW_MASK];
        a + (b - a) * f
    }

    pub fn render(&mut self, p: &BowParams, out: &mut [f32]) {
        let k_bridge = (0.55 - 0.35 * p.bright).clamp(0.05, 0.9);
        // total delay: bridge + neck + filter delay compensation ~ one sample
        let w = TAU * p.f0 / p.sr;
        let comp = lp_phase_delay(k_bridge, w);
        let base = (p.sr / p.f0 - comp).clamp(8.0, 8000.0);
        let beta = p.pos.clamp(0.05, 0.5);
        let blen = (base * beta).clamp(2.0, 4000.0);
        let nlen = (base * (1.0 - beta)).clamp(2.0, 4000.0);
        if self.blen == 0.0 {
            (self.blen, self.nlen) = (blen, nlen);
        }
        let inv = 1.0 / out.len().max(1) as f32;
        let (db, dn) = ((blen - self.blen) * inv, (nlen - self.nlen) * inv);
        let slope = SLOPE_A - SLOPE_B * p.pressure.clamp(0.0, 1.0);
        let target_vel = if p.gate { VEL_A + VEL_B * p.speed } else { 0.0 };
        let vk = 1.0 - (-1.0 / (0.03 * p.sr)).exp();
        for o in out.iter_mut() {
            self.vel += vk * (target_vel - self.vel);
            self.blen += db;
            self.nlen += dn;
            let bridge_out = Self::rd(&self.bridge, self.bw, self.blen - 1.0);
            let neck_out = Self::rd(&self.neck, self.nw, self.nlen - 1.0);
            self.bridge_lp = flush((1.0 - k_bridge) * bridge_out + k_bridge * self.bridge_lp);
            let bridge_refl = -self.bridge_lp * BRIDGE_GAIN;
            let nut_refl = -neck_out;
            let string_vel = bridge_refl + nut_refl;
            let bow_v = self.vel * (1.0 + p.noise * 0.3 * self.rng.bipolar());
            let diff = bow_v - string_vel;
            let s = (diff * slope).abs() + 0.75;
            let s2 = s * s;
            let table = (1.0 / (s2 * s2)).clamp(0.01, 1.0);
            let new_vel = diff * table;
            self.neck[self.nw & BOW_MASK] = bridge_refl + new_vel;
            self.bridge[self.bw & BOW_MASK] = nut_refl + new_vel;
            self.nw = (self.nw + 1) & BOW_MASK;
            self.bw = (self.bw + 1) & BOW_MASK;
            self.body_lp = flush(self.body_lp + 0.3 * (bridge_out - self.body_lp));
            *o = fast_tanh(self.body_lp * 3.0) * 0.8;
        }
        (self.blen, self.nlen) = (blen, nlen);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BlownParams {
    pub f0: f32,
    pub pressure: f32,
    pub noise: f32,
    pub bright: f32,
    pub gate: bool,
    pub sr: f32,
}

/// Single-reed blown tube (clarinet-like waveguide).
#[derive(Clone, Debug)]
pub struct Blown {
    buf: Vec<f32>,
    w: usize,
    /// Loop length reached at the end of the previous block (0 = none yet).
    total: f32,
    lp: f32,
    breath: f32,
    rng: Rng,
}

const BLOW_MASK: usize = 4095;

impl Blown {
    pub fn new(seed: u64) -> Self {
        Blown {
            buf: vec![0.0; 4096],
            w: 0,
            total: 0.0,
            lp: 0.0,
            breath: 0.0,
            rng: Rng::new(seed),
        }
    }

    pub fn reset(&mut self, seed: u64) {
        self.buf.iter_mut().for_each(|x| *x = 0.0);
        self.total = 0.0;
        self.lp = 0.0;
        self.breath = 0.0;
        self.rng = Rng::new(seed);
    }

    pub fn render(&mut self, p: &BlownParams, out: &mut [f32]) {
        let pole = (0.7 - 0.25 * p.bright).clamp(0.05, 0.9);
        let w0 = TAU * p.f0 / p.sr;
        // effective loop delay = integer part + 1 (read-before-write) + fraction + filter delay
        let total = ((p.sr / p.f0) * 0.5 - lp_phase_delay(pole, w0)).clamp(3.0, 4000.0);
        let mut len = if self.total > 0.0 { self.total } else { total };
        let step = (total - len) / out.len().max(1) as f32;
        self.total = total;
        let slope = -0.3 - 0.3 * p.bright;
        let target = if p.gate { 0.45 + 0.4 * p.pressure } else { 0.0 };
        let bk = 1.0 - (-1.0 / (0.05 * p.sr)).exp();
        for o in out.iter_mut() {
            self.breath += bk * (target - self.breath);
            let bp = self.breath * (1.0 + p.noise * 0.5 * self.rng.bipolar());
            len += step;
            let dm1 = len - 1.0;
            let di = dm1 as usize;
            let fr = dm1 - di as f32;
            let a = self.buf[(self.w.wrapping_sub(di + 1)) & BLOW_MASK];
            let b = self.buf[(self.w.wrapping_sub(di + 2)) & BLOW_MASK];
            let last = a + (b - a) * fr;
            self.lp = flush((1.0 - pole) * last + pole * self.lp);
            let diff = -0.95 * self.lp - bp;
            let reed = (0.7 + slope * diff).clamp(-1.0, 1.0);
            let x = bp + diff * reed;
            self.buf[self.w & BLOW_MASK] = fast_tanh(x);
            self.w = (self.w + 1) & BLOW_MASK;
            *o = last * 0.6;
        }
    }
}

const BELL: [f32; 16] = [
    0.5, 1.0, 1.19, 1.56, 2.0, 2.51, 2.66, 3.01, 4.07, 4.17, 5.43, 6.8, 8.21, 9.46, 10.7, 12.2,
];
const BAR: [f32; 16] = [
    1.0, 2.76, 5.40, 8.93, 13.34, 18.64, 24.8, 32.0, 40.0, 49.0, 59.0, 70.0, 82.0, 95.0, 109.0,
    124.0,
];
const PLATE: [f32; 16] = [
    1.0, 1.59, 2.14, 2.30, 2.65, 2.92, 3.16, 3.5, 4.06, 4.39, 4.84, 5.3, 5.7, 6.2, 6.8, 7.4,
];
const BOWL: [f32; 16] = [
    1.0, 2.71, 5.15, 8.4, 12.3, 16.9, 22.1, 27.9, 34.2, 41.1, 48.6, 56.7, 65.3, 74.4, 84.0, 94.2,
];
const GLASS: [f32; 16] = [
    1.0, 2.32, 4.25, 6.63, 9.38, 12.5, 16.1, 20.1, 24.6, 29.5, 34.9, 40.7, 47.0, 53.8, 61.1, 68.8,
];
const TUBE: [f32; 16] = [
    1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
];
const GONG: [f32; 16] = [
    0.7, 1.0, 1.04, 1.4, 1.73, 2.1, 2.36, 2.38, 2.78, 3.2, 3.9, 4.5, 5.2, 6.0, 7.1, 8.3,
];

pub fn modal_ratios(set: usize) -> &'static [f32; 16] {
    match set {
        0 => &BELL,
        1 => &BAR,
        2 => &PLATE,
        3 => &BOWL,
        4 => &GLASS,
        5 => &TUBE,
        _ => &GONG,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ModalParams {
    pub f0: f32,
    pub set: usize,
    pub modes: usize,
    pub decay: f32,
    pub damp: f32,
    pub stretch: f32,
    pub hardness: f32,
    pub pos: f32,
    pub bow: f32,
    pub velocity: f32,
    pub sr: f32,
}

#[derive(Clone, Debug)]
pub struct Modal {
    y1: [f32; 16],
    y2: [f32; 16],
    c1: [f32; 16],
    c2: [f32; 16],
    gain: [f32; 16],
    /// Coefficients the next `render` glides to, one step per sample (set by `set_pitch`).
    t_c1: [f32; 16],
    t_c2: [f32; 16],
    t_gain: [f32; 16],
    pan: [f32; 16],
    nmodes: usize,
    exc: f32,
    exc_decay: f32,
    exc_lp: f32,
    exc_k: f32,
    bow_lp: f32,
    bow_gain: f32,
    rng: Rng,
}

impl Modal {
    pub fn new(seed: u64) -> Self {
        Modal {
            y1: [0.0; 16],
            y2: [0.0; 16],
            c1: [0.0; 16],
            c2: [0.0; 16],
            gain: [0.0; 16],
            t_c1: [0.0; 16],
            t_c2: [0.0; 16],
            t_gain: [0.0; 16],
            pan: [0.5; 16],
            nmodes: 0,
            exc: 0.0,
            exc_decay: 0.0,
            exc_lp: 0.0,
            exc_k: 1.0,
            bow_lp: 0.0,
            bow_gain: 0.0,
            rng: Rng::new(seed),
        }
    }

    fn configure(&mut self, p: &ModalParams) {
        let ratios = modal_ratios(p.set);
        let n = p.modes.clamp(1, 16);
        self.nmodes = self.nmodes.max(n);
        for i in 0..16 {
            let ratio = ratios[i] * (1.0 + p.stretch * i as f32 * 0.05);
            let f = p.f0 * ratio;
            if i >= n || f >= p.sr * 0.45 {
                self.t_gain[i] = 0.0;
                self.t_c1[i] = 0.0;
                self.t_c2[i] = 0.0;
                continue;
            }
            let t60 = (p.decay / (1.0 + p.damp * 3.0 * (ratio - 1.0).max(0.0) * 0.15)).max(0.02);
            let r = 10.0f32.powf(-3.0 / (t60 * p.sr));
            let w = TAU * f / p.sr;
            self.t_c1[i] = 2.0 * r * w.cos();
            self.t_c2[i] = -r * r;
            let strike = 0.25 + 0.75 * (std::f32::consts::PI * (i + 1) as f32 * p.pos).sin().abs();
            let tilt = ratio.max(0.1).powf(-(1.0 - p.hardness) * 1.5);
            let base = 1.0 / (1.0 + i as f32 * 0.35);
            self.t_gain[i] = base * strike * tilt * w.sin();
            self.pan[i] =
                0.5 + 0.35 * if i % 2 == 0 { -1.0 } else { 1.0 } * ((i as f32 * 0.37).sin());
        }
    }

    pub fn set_pitch(&mut self, p: &ModalParams) {
        self.configure(p);
    }

    pub fn strike(&mut self, p: &ModalParams) {
        self.nmodes = 0;
        self.configure(p);
        (self.c1, self.c2, self.gain) = (self.t_c1, self.t_c2, self.t_gain);
        self.y1 = [0.0; 16];
        self.y2 = [0.0; 16];
        self.exc = p.velocity.clamp(0.05, 1.0);
        // hard strikes: short, bright; soft strikes: longer, low-passed
        self.exc_decay = (-1.0 / ((0.0003 + (1.0 - p.hardness) * 0.01) * p.sr)).exp();
        self.exc_k = (0.05 + 0.95 * p.hardness).clamp(0.02, 1.0);
        self.exc_lp = 0.0;
        self.bow_gain = p.bow * (1.0 / p.decay.max(0.5)).sqrt();
        self.bow_lp = 0.0;
    }

    pub fn render(&mut self, bow_gate: bool, out_l: &mut [f32], out_r: &mut [f32]) {
        let n = self.nmodes;
        let inv = 1.0 / out_l.len().max(1) as f32;
        let (mut d1, mut d2, mut dg) = ([0.0f32; 16], [0.0f32; 16], [0.0f32; 16]);
        for i in 0..n {
            d1[i] = (self.t_c1[i] - self.c1[i]) * inv;
            d2[i] = (self.t_c2[i] - self.c2[i]) * inv;
            dg[i] = (self.t_gain[i] - self.gain[i]) * inv;
        }
        for (ol, or) in out_l.iter_mut().zip(out_r.iter_mut()) {
            let mut x = self.exc * self.rng.bipolar();
            self.exc *= self.exc_decay;
            self.exc = flush(self.exc);
            if self.bow_gain > 0.0 && bow_gate {
                self.bow_lp += 0.2 * (self.rng.bipolar() - self.bow_lp);
                x += self.bow_lp * self.bow_gain * 0.25;
            }
            self.exc_lp += self.exc_k * (x - self.exc_lp);
            let x = self.exc_lp;
            let (mut l, mut r) = (0.0, 0.0);
            for i in 0..n {
                self.c1[i] += d1[i];
                self.c2[i] += d2[i];
                self.gain[i] += dg[i];
                let y = self.c1[i] * self.y1[i] + self.c2[i] * self.y2[i] + x * self.gain[i];
                self.y2[i] = self.y1[i];
                self.y1[i] = flush(y);
                l += y * (1.0 - self.pan[i]);
                r += y * self.pan[i];
            }
            *ol = l * 0.3;
            *or = r * 0.3;
        }
        (self.c1, self.c2, self.gain) = (self.t_c1, self.t_c2, self.t_gain);
    }

    pub fn energy(&self) -> f32 {
        self.y1.iter().map(|x| x * x).sum::<f32>() + self.exc * self.exc
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Estimate fundamental via normalised autocorrelation with parabolic interpolation.
    pub(super) fn estimate_f0(x: &[f32], sr: f32, fmin: f32, fmax: f32) -> f32 {
        let lo = (sr / fmax) as usize;
        let hi = (sr / fmin) as usize;
        let n = x.len() - hi - 1;
        let mut r = vec![0.0f64; hi + 2];
        for (lag, rv) in r
            .iter_mut()
            .enumerate()
            .take(hi + 2)
            .skip(lo.saturating_sub(1))
        {
            let mut s = 0.0f64;
            for i in 0..n {
                s += x[i] as f64 * x[i + lag] as f64;
            }
            *rv = s;
        }
        let mut best = lo;
        for lag in lo..=hi {
            if r[lag] > r[best] {
                best = lag;
            }
        }
        // prefer the earliest local maximum that is almost as strong (avoids sub-harmonic picks)
        for lag in lo.max(2)..=hi {
            if r[lag] > 0.97 * r[best] && r[lag] >= r[lag - 1] && r[lag] >= r[lag + 1] {
                best = lag;
                break;
            }
        }
        let (a, b, c) = (r[best - 1], r[best], r[best + 1]);
        let d = a - 2.0 * b + c;
        let off = if d.abs() > 1e-12 {
            0.5 * (a - c) / d
        } else {
            0.0
        };
        sr / (best as f64 + off) as f32
    }

    fn cents(a: f32, b: f32) -> f32 {
        1200.0 * (a / b).log2()
    }

    #[test]
    fn karplus_strong_tuning() {
        let sr = 48000.0;
        for f0 in [110.0f32, 220.0, 440.0, 880.0] {
            let mut ks = KarplusStrong::new();
            let mut rng = Rng::new(1);
            let p = StringParams {
                f0,
                decay: 4.0,
                damp: 0.3,
                bright: 0.5,
                pos: 0.2,
                velocity: 1.0,
                sr,
            };
            ks.pluck(&p, &mut rng);
            let mut x = vec![0.0f32; 12000];
            ks.render(&mut x);
            let est = estimate_f0(&x[1000..], sr, f0 * 0.7, f0 * 1.4);
            assert!(cents(est, f0).abs() < 5.0, "f0 {f0} est {est}");
        }
    }

    #[test]
    fn karplus_strong_decays() {
        let sr = 48000.0;
        let mut ks = KarplusStrong::new();
        let mut rng = Rng::new(1);
        let p = StringParams {
            f0: 220.0,
            decay: 1.0,
            damp: 0.3,
            bright: 0.5,
            pos: 0.2,
            velocity: 1.0,
            sr,
        };
        ks.pluck(&p, &mut rng);
        let mut x = vec![0.0f32; 96000];
        ks.render(&mut x);
        let rms = |s: &[f32]| (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
        let a = rms(&x[2000..6000]);
        let b = rms(&x[90000..94000]);
        assert!(a > 0.02, "a {a}");
        assert!(b < a * 0.1, "a {a} b {b}");
    }

    #[test]
    fn bowed_string_sustains_and_is_in_tune() {
        let sr = 48000.0;
        for f0 in [110.0f32, 220.0, 440.0, 880.0] {
            let mut b = Bowed::new(1);
            let p = BowParams {
                f0,
                pressure: 0.6,
                speed: 0.6,
                pos: 0.13,
                bright: 0.5,
                noise: 0.05,
                gate: true,
                sr,
            };
            let mut x = vec![0.0f32; 48000];
            for ch in x.chunks_mut(32) {
                b.render(&p, ch);
            }
            let rms = (x[24000..].iter().map(|v| v * v).sum::<f32>() / 24000.0).sqrt();
            assert!(rms > 0.02, "rms {rms}");
            assert!(x.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
            // strongest partial must sit on a harmonic of f0
            let sp = crate::util::magnitude_spectrum(&x[16384..32768]);
            let k = (1..sp.len() - 1)
                .max_by(|&a, &b| sp[a].partial_cmp(&sp[b]).unwrap())
                .unwrap();
            let d = sp[k - 1] - 2.0 * sp[k] + sp[k + 1];
            let off = if d.abs() > 1e-12 {
                0.5 * (sp[k - 1] - sp[k + 1]) / d
            } else {
                0.0
            };
            let f = (k as f64 + off) * sr as f64 / 32768.0 * 2.0;
            let h = (f / f0 as f64).round().max(1.0);
            assert!(
                cents((f / h) as f32, f0).abs() < 15.0,
                "f0 {f0} partial {f} (harmonic {h})"
            );
        }
    }

    #[test]
    fn blown_tube_sustains_and_is_in_tune() {
        let sr = 48000.0;
        for f0 in [110.0f32, 220.0, 440.0, 880.0] {
            let mut b = Blown::new(1);
            let p = BlownParams {
                f0,
                pressure: 0.6,
                noise: 0.05,
                bright: 0.5,
                gate: true,
                sr,
            };
            let mut x = vec![0.0f32; 48000];
            for ch in x.chunks_mut(32) {
                b.render(&p, ch);
            }
            let rms = (x[24000..].iter().map(|v| v * v).sum::<f32>() / 24000.0).sqrt();
            assert!(rms > 0.02, "rms {rms}");
            let est = estimate_f0(&x[24000..], sr, f0 * 0.7, f0 * 1.4);
            assert!(cents(est, f0).abs() < 15.0, "f0 {f0} est {est}");
        }
    }

    #[test]
    fn modal_bell_rings_and_decays() {
        let sr = 48000.0;
        let mut m = Modal::new(1);
        let p = ModalParams {
            f0: 440.0,
            set: 0,
            modes: 12,
            decay: 1.5,
            damp: 0.5,
            stretch: 0.0,
            hardness: 0.7,
            pos: 0.2,
            bow: 0.0,
            velocity: 1.0,
            sr,
        };
        m.strike(&p);
        let (mut l, mut r) = (vec![0.0f32; 96000], vec![0.0f32; 96000]);
        m.render(false, &mut l, &mut r);
        let rms = |s: &[f32]| (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
        assert!(rms(&l[100..4000]) > 0.01);
        assert!(rms(&l[90000..]) < rms(&l[100..4000]) * 0.2);
        assert!(l.iter().all(|v| v.is_finite()));
    }

    /// Largest sample-to-sample step in `x[from..]` relative to the largest before `from`.
    fn step_ratio(x: &[f32], from: usize) -> f32 {
        let d = |s: &[f32]| {
            s.windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0f32, f32::max)
        };
        d(&x[from - 1..]) / d(&x[from - 2048..from])
    }

    /// A pitch jump between blocks glides the waveguide lengths / resonator coefficients over
    /// the next block instead of snapping them, so the output does not jump.
    #[test]
    fn pitch_changes_glide_within_the_block() {
        let sr = 48000.0;
        let blk = 64;
        let at = 28800; // block boundary where the pitch jumps 220 -> 247 Hz (2 semitones)
        let render = |f: &mut dyn FnMut(f32, &mut [f32])| {
            let mut x = vec![0.0f32; at + 1024];
            for (b, c) in x.chunks_mut(blk).enumerate() {
                f(if b * blk < at { 220.0 } else { 247.0 }, c);
            }
            x
        };
        let mut ks = KarplusStrong::new();
        let sp = |f0| StringParams {
            f0,
            decay: 20.0,
            damp: 0.9,
            bright: 0.1,
            pos: 0.2,
            velocity: 1.0,
            sr,
        };
        ks.pluck(&sp(220.0), &mut Rng::new(1));
        let x = render(&mut |f0, c| {
            ks.set_pitch(&sp(f0));
            ks.render(c)
        });
        let r = step_ratio(&x, at);
        // snapping the loop length measures ~3.3 here
        assert!(r < 2.5, "string: step ratio {r}");

        let mut bl = Blown::new(1);
        let x = render(&mut |f0, c| {
            let p = BlownParams {
                f0,
                pressure: 0.6,
                noise: 0.0,
                bright: 0.3,
                gate: true,
                sr,
            };
            bl.render(&p, c)
        });
        let r = step_ratio(&x, at);
        assert!(r < 1.5, "blown: step ratio {r}");

        let mut m = Modal::new(1);
        let mp = |f0| ModalParams {
            f0,
            set: 5,
            modes: 1,
            decay: 30.0,
            damp: 0.0,
            stretch: 0.0,
            hardness: 0.7,
            pos: 0.2,
            bow: 0.0,
            velocity: 1.0,
            sr,
        };
        m.strike(&mp(220.0));
        let mut r_buf = vec![0.0f32; blk];
        let x = render(&mut |f0, c| {
            m.set_pitch(&mp(f0));
            m.render(false, c, &mut r_buf[..c.len()])
        });
        let r = step_ratio(&x, at);
        assert!(r < 1.3, "modal: step ratio {r}");
    }
}
