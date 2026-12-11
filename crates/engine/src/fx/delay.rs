//! Stereo / ping-pong delay with tempo sync, filtered saturating feedback and modulation.

use crate::filter::{Biquad, BqType};
use crate::util::{fast_tanh, flush, sin_turns, DelayLine};

#[derive(Clone, Copy, Debug)]
pub struct DelayParams {
    pub time_ms: f32,
    pub feedback: f32,
    /// 0 stereo, 1 ping-pong, 2 mono
    pub mode: usize,
    pub damp_hz: f32,
    pub hp_hz: f32,
    pub modulation: f32,
    pub sat: f32,
}

#[derive(Clone, Debug)]
pub struct StereoDelay {
    sr: f32,
    l: DelayLine,
    r: DelayLine,
    cur: f32,
    lfo: f32,
    lp: [f32; 2],
    hp: [Biquad; 2],
}

impl StereoDelay {
    pub fn new(sr: f32) -> Self {
        let cap = (sr * 2.2) as usize;
        StereoDelay {
            sr,
            l: DelayLine::new(cap),
            r: DelayLine::new(cap),
            cur: 375.0,
            lfo: 0.0,
            lp: [0.0; 2],
            hp: [Biquad::default(); 2],
        }
    }

    pub fn process(
        &mut self,
        p: &DelayParams,
        in_l: &[f32],
        in_r: &[f32],
        out_l: &mut [f32],
        out_r: &mut [f32],
    ) {
        let sr = self.sr;
        let slew = 1.0 - (-1.0 / (0.15 * sr)).exp();
        let lp_k = 1.0 - (-crate::util::TAU * p.damp_hz.min(sr * 0.45) / sr).exp();
        for h in self.hp.iter_mut() {
            h.set(BqType::LowCut, p.hp_hz, 0.0, 0.707, sr);
        }
        let sat_g = 1.0 + p.sat * 3.0;
        let fb = p.feedback.min(0.97);
        for i in 0..in_l.len() {
            self.cur += slew * (p.time_ms - self.cur);
            self.lfo += 0.7 / sr;
            if self.lfo >= 1.0 {
                self.lfo -= 1.0;
            }
            let md = p.modulation * 0.003 * sr * sin_turns(self.lfo);
            let d = (self.cur * 0.001 * sr + md).clamp(2.0, sr * 2.0);
            let (rl, rr) = (
                self.l.read(d),
                self.r.read(d * if p.mode == 1 { 1.0 } else { 1.002 }),
            );
            // feedback filtering
            let mut f = [rl, rr];
            for c in 0..2 {
                self.lp[c] = flush(self.lp[c] + lp_k * (f[c] - self.lp[c]));
                let hp = self.hp[c].tick(self.lp[c]);
                // normalised by the drive itself so the small-signal loop gain is exactly
                // `fb` (< 1): dividing by sqrt(drive) gave the loop a gain above one for high
                // feedback and the repeats never died away
                f[c] = fast_tanh(hp * sat_g) / sat_g * fb;
            }
            let (il, ir) = (in_l[i], in_r[i]);
            let (wl, wr) = match p.mode {
                1 => (0.5 * (il + ir) + f[1], f[0]),
                2 => {
                    let m = 0.5 * (il + ir) + 0.5 * (f[0] + f[1]);
                    (m, m)
                }
                _ => (il + f[0], ir + f[1]),
            };
            self.l.push(flush(wl));
            self.r.push(flush(wr));
            out_l[i] = rl;
            out_r[i] = rr;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echo_arrives_at_requested_time_and_decays() {
        let sr = 48000.0;
        let mut d = StereoDelay::new(sr);
        let p = DelayParams {
            time_ms: 250.0,
            feedback: 0.5,
            mode: 0,
            damp_hz: 18000.0,
            hp_hz: 20.0,
            modulation: 0.0,
            sat: 0.0,
        };
        d.cur = 250.0;
        let n = 48000;
        let mut inp = vec![0.0f32; n];
        inp[0] = 1.0;
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        for c in (0..n).step_by(100) {
            let e = (c + 100).min(n);
            d.process(&p, &inp[c..e], &inp[c..e], &mut l[c..e], &mut r[c..e]);
        }
        let first = l
            .iter()
            .enumerate()
            .skip(100)
            .max_by(|a, b| a.1.abs().partial_cmp(&b.1.abs()).unwrap())
            .unwrap();
        assert!((first.0 as i32 - 12000).abs() <= 2, "echo at {}", first.0);
        let e2 = l[23990..24010].iter().fold(0.0f32, |a, b| a.max(b.abs()));
        assert!(
            e2 > 0.3 && e2 < first.1.abs(),
            "second echo {e2} vs {}",
            first.1
        );
    }

    #[test]
    fn ping_pong_alternates() {
        let sr = 48000.0;
        let mut d = StereoDelay::new(sr);
        let p = DelayParams {
            time_ms: 100.0,
            feedback: 0.7,
            mode: 1,
            damp_hz: 18000.0,
            hp_hz: 20.0,
            modulation: 0.0,
            sat: 0.0,
        };
        d.cur = 100.0;
        let n = 48000;
        let mut inp = vec![0.0f32; n];
        inp[0] = 1.0;
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        for c in (0..n).step_by(100) {
            let e = (c + 100).min(n);
            d.process(&p, &inp[c..e], &inp[c..e], &mut l[c..e], &mut r[c..e]);
        }
        let pk =
            |x: &[f32], at: usize| x[at - 5..at + 5].iter().fold(0.0f32, |a, b| a.max(b.abs()));
        // first echo (4800) on the left line output, second (9600) on right
        assert!(pk(&l, 4800) > 0.3);
        assert!(pk(&r, 9600) > 0.1);
        assert!(pk(&l, 9600) < pk(&r, 9600));
    }
}
