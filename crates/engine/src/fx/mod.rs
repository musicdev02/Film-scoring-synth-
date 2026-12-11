//! Global effects chain.
//!
//! Signal flow: layer buses -> DRY (insert chain: saturator, bit-crusher, EQ, transient shaper,
//! flanger, phaser, auto-pan, compressor) + sends (chorus, delay, reverb) -> sum -> [compressor
//! when `comp.pos` = master] -> width -> master gain -> lookahead limiter. Every insert has an
//! on/off switch (`*.on`).

pub mod delay;
pub mod dist;
pub mod dynamics;
pub mod modfx;
pub mod reverb;

use crate::params::{DIV_BEATS, G, NG};
use crate::util::{sanitize, BLOCK};
use delay::{DelayParams, StereoDelay};
use dist::{BitCrusher, CrushParams, SatParams, Saturator};
use dynamics::{CompParams, Compressor, EqBand, Limiter, ParametricEq, TransientShaper, Width};
use modfx::{
    AutoPan, AutoPanParams, Chorus, ChorusParams, Flanger, FlangerParams, Phaser, PhaserParams,
};
use reverb::{Reverb, ReverbParams};

type Bus = [[f32; BLOCK]; 2];

pub struct FxChain {
    pub dry: Bus,
    pub rev_send: Bus,
    pub dly_send: Bus,
    pub cho_send: Bus,
    wet_a: Bus,
    wet_b: Bus,
    sat: Saturator,
    crush: BitCrusher,
    eq: ParametricEq,
    trans: TransientShaper,
    flanger: Flanger,
    phaser: Phaser,
    autopan: AutoPan,
    comp: Compressor,
    reverb: Reverb,
    delay: StereoDelay,
    chorus: Chorus,
    width: Width,
    limiter: Limiter,
    last_gain: f32,
    /// Samples since the delay last had input or audible output. It keeps running until its
    /// whole buffer has played out, so a ringing tail is never frozen and replayed later.
    dly_idle: usize,
    dly_hold: usize,
}

fn sync_ms(idx: f32, bpm: f32, free_ms: f32) -> f32 {
    let i = idx.round() as usize;
    if i == 0 {
        free_ms
    } else {
        DIV_BEATS[i.min(17)] * 60000.0 / bpm.max(20.0)
    }
}

impl FxChain {
    pub fn new(sr: f32) -> Self {
        FxChain {
            dry: [[0.0; BLOCK]; 2],
            rev_send: [[0.0; BLOCK]; 2],
            dly_send: [[0.0; BLOCK]; 2],
            cho_send: [[0.0; BLOCK]; 2],
            wet_a: [[0.0; BLOCK]; 2],
            wet_b: [[0.0; BLOCK]; 2],
            sat: Saturator::new(sr),
            crush: BitCrusher::default(),
            eq: ParametricEq::new(sr),
            trans: TransientShaper::new(sr),
            flanger: Flanger::new(sr),
            phaser: Phaser::new(sr),
            autopan: AutoPan::new(sr),
            comp: Compressor::new(sr),
            reverb: Reverb::new(sr),
            delay: StereoDelay::new(sr),
            chorus: Chorus::new(sr),
            width: Width::new(sr),
            limiter: Limiter::new(sr),
            last_gain: 0.8,
            dly_idle: usize::MAX,
            // longest delay time (2 s) plus margin
            dly_hold: (sr * 2.1) as usize,
        }
    }

    pub fn limiter_latency(&self) -> usize {
        self.limiter.latency()
    }

    pub fn clear(&mut self, n: usize) {
        for bus in [
            &mut self.dry,
            &mut self.rev_send,
            &mut self.dly_send,
            &mut self.cho_send,
        ] {
            for ch in bus.iter_mut() {
                ch[..n].iter_mut().for_each(|x| *x = 0.0);
            }
        }
    }

    pub fn process(
        &mut self,
        g: &[f32; NG],
        bpm: f32,
        n: usize,
        out_l: &mut [f32],
        out_r: &mut [f32],
    ) {
        let gi = |p: G| g[p as usize];
        let on = |p: G| g[p as usize] > 0.5;
        let [dl, dr] = &mut self.dry;
        let (dl, dr) = (&mut dl[..n], &mut dr[..n]);

        // ---- inserts ----
        if on(G::SatOn) {
            self.sat.process(
                &SatParams {
                    drive: gi(G::SatDrive),
                    mode: gi(G::SatMode) as usize,
                    tone: gi(G::SatTone),
                    mix: gi(G::SatMix),
                    out_db: gi(G::SatOut),
                },
                dl,
                dr,
            );
        }
        if on(G::BitOn) {
            self.crush.process(
                &CrushParams {
                    bits: gi(G::BitBits),
                    rate: gi(G::BitRate),
                    mix: gi(G::BitMix),
                },
                dl,
                dr,
            );
        }
        let bands = [
            EqBand {
                ty: gi(G::Eq1Type) as usize,
                freq: gi(G::Eq1Freq),
                gain_db: gi(G::Eq1Gain),
                q: gi(G::Eq1Q),
            },
            EqBand {
                ty: gi(G::Eq2Type) as usize,
                freq: gi(G::Eq2Freq),
                gain_db: gi(G::Eq2Gain),
                q: gi(G::Eq2Q),
            },
            EqBand {
                ty: gi(G::Eq3Type) as usize,
                freq: gi(G::Eq3Freq),
                gain_db: gi(G::Eq3Gain),
                q: gi(G::Eq3Q),
            },
            EqBand {
                ty: gi(G::Eq4Type) as usize,
                freq: gi(G::Eq4Freq),
                gain_db: gi(G::Eq4Gain),
                q: gi(G::Eq4Q),
            },
        ];
        if on(G::EqOn) {
            self.eq.process(&bands, dl, dr);
        }
        if on(G::TrOn) {
            self.trans
                .process(gi(G::TrAttack), gi(G::TrSustain), dl, dr);
        }
        if on(G::FlOn) && gi(G::FlMix) > 0.001 {
            self.flanger.process(
                &FlangerParams {
                    mix: gi(G::FlMix),
                    rate: gi(G::FlRate),
                    depth: gi(G::FlDepth),
                    feedback: gi(G::FlFb),
                    delay_ms: gi(G::FlDelay),
                },
                dl,
                dr,
            );
        }
        if on(G::PhOn) && gi(G::PhMix) > 0.001 {
            self.phaser.process(
                &PhaserParams {
                    mix: gi(G::PhMix),
                    rate: gi(G::PhRate),
                    depth: gi(G::PhDepth),
                    feedback: gi(G::PhFb),
                    center: gi(G::PhCenter),
                    stages: gi(G::PhStages) as usize,
                },
                dl,
                dr,
            );
        }
        let pan_rate = {
            let i = gi(G::PanSync).round() as usize;
            if i == 0 {
                gi(G::PanRate)
            } else {
                bpm / 60.0 / DIV_BEATS[i.min(17)]
            }
        };
        if on(G::PanOn) {
            self.autopan.process(
                &AutoPanParams {
                    depth: gi(G::PanDepth),
                    rate: pan_rate,
                    shape: gi(G::PanShape) as usize,
                    tremolo: gi(G::PanMode) as usize == 1,
                },
                dl,
                dr,
            );
        }
        let comp = CompParams {
            threshold_db: gi(G::CompThresh),
            ratio: gi(G::CompRatio),
            attack_ms: gi(G::CompAttack),
            release_ms: gi(G::CompRelease),
            makeup_db: gi(G::CompMakeup),
            mix: gi(G::CompMix),
            knee_db: gi(G::CompKnee),
        };
        let comp_master = gi(G::CompPos) > 0.5;
        if on(G::CompOn) && !comp_master {
            self.comp.process(&comp, dl, dr);
        }

        // ---- sends ----
        let [wa_l, wa_r] = &mut self.wet_a;
        let [wb_l, wb_r] = &mut self.wet_b;
        wa_l[..n].iter_mut().for_each(|x| *x = 0.0);
        wa_r[..n].iter_mut().for_each(|x| *x = 0.0);
        let cho_ret = gi(G::ChReturn);
        if cho_ret > 0.001 {
            self.chorus.process(
                &ChorusParams {
                    rate: gi(G::ChRate),
                    depth: gi(G::ChDepth),
                    voices: gi(G::ChVoices) as usize,
                    delay_ms: gi(G::ChDelay),
                    spread: gi(G::ChSpread),
                },
                &self.cho_send[0][..n],
                &self.cho_send[1][..n],
                &mut wa_l[..n],
                &mut wa_r[..n],
            );
            for i in 0..n {
                dl[i] += wa_l[i] * cho_ret;
                dr[i] += wa_r[i] * cho_ret;
            }
        }
        // delay
        let dly_ret = gi(G::DlyReturn);
        let to_rev = gi(G::DlyToRev);
        let mut rin_l = [0.0f32; BLOCK];
        let mut rin_r = [0.0f32; BLOCK];
        rin_l[..n].copy_from_slice(&self.rev_send[0][..n]);
        rin_r[..n].copy_from_slice(&self.rev_send[1][..n]);
        // run while anything feeds it (either channel) or its buffer may still hold sound
        let sending = self.dly_send[0][..n]
            .iter()
            .chain(&self.dly_send[1][..n])
            .any(|v| v.abs() > 1.0e-9);
        let delay_active = dly_ret > 0.001 || sending || self.dly_idle < self.dly_hold;
        if delay_active {
            self.delay.process(
                &DelayParams {
                    time_ms: sync_ms(gi(G::DlySync), bpm, gi(G::DlyTime)),
                    feedback: gi(G::DlyFb),
                    mode: gi(G::DlyMode) as usize,
                    damp_hz: gi(G::DlyDamp),
                    hp_hz: gi(G::DlyHp),
                    modulation: gi(G::DlyMod),
                    sat: gi(G::DlySat),
                },
                &self.dly_send[0][..n],
                &self.dly_send[1][..n],
                &mut wb_l[..n],
                &mut wb_r[..n],
            );
            let mut tail = 0.0f32;
            for i in 0..n {
                dl[i] += wb_l[i] * dly_ret;
                dr[i] += wb_r[i] * dly_ret;
                rin_l[i] += wb_l[i] * to_rev;
                rin_r[i] += wb_r[i] * to_rev;
                tail = tail.max(wb_l[i].abs()).max(wb_r[i].abs());
            }
            self.dly_idle = if sending || tail > 1.0e-7 {
                0
            } else {
                self.dly_idle.saturating_add(n)
            };
        }
        // reverb
        let rev_ret = gi(G::RevReturn);
        self.reverb.process(
            &ReverbParams {
                pre_ms: gi(G::RevPre),
                size: gi(G::RevSize),
                decay: gi(G::RevDecay),
                damp: gi(G::RevDamp),
                lowcut: gi(G::RevLow),
                diffusion: gi(G::RevDiff),
                mod_depth: gi(G::RevModDepth),
                mod_rate: gi(G::RevModRate),
                shimmer: gi(G::RevShimmer),
                freeze: gi(G::RevFreeze) > 0.5,
                width: gi(G::RevWidth),
            },
            &rin_l[..n],
            &rin_r[..n],
            &mut wb_l[..n],
            &mut wb_r[..n],
        );
        for i in 0..n {
            dl[i] += wb_l[i] * rev_ret;
            dr[i] += wb_r[i] * rev_ret;
        }

        // ---- master ----
        if on(G::CompOn) && comp_master {
            self.comp.process(&comp, dl, dr);
        }
        self.width
            .process(gi(G::WidthAmt), gi(G::WidthBass), dl, dr);
        let target = gi(G::MasterGain);
        let step = (target - self.last_gain) / n as f32;
        let mut gain = self.last_gain;
        for i in 0..n {
            gain += step;
            dl[i] = sanitize(dl[i]) * gain;
            dr[i] = sanitize(dr[i]) * gain;
        }
        self.last_gain = target;
        self.limiter.process(gi(G::Ceiling), dl, dr);
        out_l[..n].copy_from_slice(dl);
        out_r[..n].copy_from_slice(dr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::global_defaults;

    /// Run the chain with only the delay feeding the reverb (delay return 0), sending a burst
    /// into `ch` only. Returns the output energy.
    fn delay_to_reverb_energy(ch: usize) -> f32 {
        let mut g = global_defaults();
        g[G::DlyReturn as usize] = 0.0;
        g[G::DlyToRev as usize] = 1.0;
        g[G::RevReturn as usize] = 1.0;
        let mut fx = FxChain::new(48000.0);
        let (mut l, mut r) = ([0.0f32; BLOCK], [0.0f32; BLOCK]);
        let mut e = 0.0;
        for b in 0..1500 {
            fx.clear(BLOCK);
            if b < 4 {
                fx.dly_send[ch].iter_mut().for_each(|v| *v = 0.5);
            }
            fx.process(&g, 100.0, BLOCK, &mut l, &mut r);
            e += l.iter().chain(r.iter()).map(|v| v * v).sum::<f32>();
        }
        e
    }

    /// Regression: the delay used to run only when its left send was non-zero, so a right-only
    /// send (hard-panned layer, ping-pong input) never reached the delay -> reverb path.
    #[test]
    fn delay_runs_for_right_only_send() {
        let (el, er) = (delay_to_reverb_energy(0), delay_to_reverb_energy(1));
        assert!(el > 1e-3, "left send energy {el}");
        assert!(
            er > el * 0.3,
            "right-only send barely reached the delay: {er} vs {el}"
        );
    }

    /// The delay keeps running while its tail rings, even with return and sends at zero, so a
    /// stale tail is never frozen in the buffer and replayed later.
    #[test]
    fn delay_tail_is_not_frozen() {
        let mut g = global_defaults();
        g[G::DlyReturn as usize] = 0.0;
        g[G::DlyToRev as usize] = 0.0;
        g[G::DlyFb as usize] = 0.9;
        let mut fx = FxChain::new(48000.0);
        let (mut l, mut r) = ([0.0f32; BLOCK], [0.0f32; BLOCK]);
        fx.clear(BLOCK);
        fx.dly_send[0].iter_mut().for_each(|v| *v = 0.5);
        fx.process(&g, 100.0, BLOCK, &mut l, &mut r);
        // silence for 60 s: the tail must decay away inside the delay
        for _ in 0..(48000 * 60 / BLOCK) {
            fx.clear(BLOCK);
            fx.process(&g, 100.0, BLOCK, &mut l, &mut r);
        }
        // bring the return back up: nothing old may come out
        g[G::DlyReturn as usize] = 1.0;
        g[G::RevReturn as usize] = 0.0;
        let mut pk = 0.0f32;
        for _ in 0..200 {
            fx.clear(BLOCK);
            fx.process(&g, 100.0, BLOCK, &mut l, &mut r);
            pk = l.iter().chain(r.iter()).fold(pk, |a, v| a.max(v.abs()));
        }
        assert!(pk < 1e-4, "stale delay tail replayed at {pk}");
    }
}
