//! Arpeggiator / pulse sequencer with swing and per-step controls (for ostinatos).

use crate::params::DIV_BEATS;
use crate::util::Rng;

pub const MAX_STEPS: usize = 16;
const MAX_HELD: usize = 32;
/// Room for a full step of the largest chord (a retrigger note-off, an eviction note-off and a
/// note-on per held note) on top of a full set of pending note-offs.
const MAX_ACTIONS: usize = 4 * MAX_HELD;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArpStep {
    pub on: bool,
    /// gate length multiplier (0.1..2)
    pub gate: f32,
    /// velocity multiplier (0..1.5)
    pub vel: f32,
    /// semitone transpose
    pub transpose: i8,
    pub prob: f32,
    pub tie: bool,
}

impl Default for ArpStep {
    fn default() -> Self {
        ArpStep {
            on: true,
            gate: 1.0,
            vel: 1.0,
            transpose: 0,
            prob: 1.0,
            tie: false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ArpParams {
    /// 0 off, 1 arp, 2 pulse (every step plays the whole chord)
    pub mode: usize,
    /// 0 up 1 down 2 updown 3 random 4 played 5 chord
    pub pattern: usize,
    pub rate: usize,
    pub octaves: usize,
    pub gate: f32,
    pub swing: f32,
    pub steps: usize,
    pub latch: bool,
    pub humanize: f32,
    pub fixed_vel: u8,
    pub bpm: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArpAction {
    On(u8, u8),
    Off(u8),
}

pub struct Actions {
    pub items: [ArpAction; MAX_ACTIONS],
    pub n: usize,
}

impl Default for Actions {
    fn default() -> Self {
        Actions {
            items: [ArpAction::Off(0); MAX_ACTIONS],
            n: 0,
        }
    }
}

impl Actions {
    fn push(&mut self, a: ArpAction) {
        if self.n < MAX_ACTIONS {
            self.items[self.n] = a;
            self.n += 1;
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = &ArpAction> {
        self.items[..self.n].iter()
    }
}

#[derive(Clone, Debug)]
pub struct Arp {
    held: [(u8, u8); MAX_HELD],
    nheld: usize,
    phys: usize,
    running: bool,
    grid: f64,
    step_count: u64,
    seq_idx: usize,
    pending_off: [(u8, f64); MAX_HELD],
    npend: usize,
    rng: Rng,
}

impl Arp {
    pub fn new(seed: u64) -> Self {
        Arp {
            held: [(0, 0); MAX_HELD],
            nheld: 0,
            phys: 0,
            running: false,
            grid: 0.0,
            step_count: 0,
            seq_idx: 0,
            pending_off: [(0, 0.0); MAX_HELD],
            npend: 0,
            rng: Rng::new(seed),
        }
    }

    pub fn reset(&mut self) {
        let seed = self.rng.next_u32() as u64;
        *self = Arp::new(seed);
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn note_on(&mut self, note: u8, vel: u8, latch: bool, now: u64) {
        if latch && self.phys == 0 {
            self.nheld = 0;
        }
        self.phys += 1;
        if let Some(h) = self.held[..self.nheld].iter_mut().find(|h| h.0 == note) {
            h.1 = vel;
        } else if self.nheld < MAX_HELD {
            self.held[self.nheld] = (note, vel);
            self.nheld += 1;
        }
        if !self.running {
            self.running = true;
            self.grid = now as f64;
            self.step_count = 0;
            self.seq_idx = 0;
        }
    }

    pub fn note_off(&mut self, note: u8, latch: bool) {
        self.phys = self.phys.saturating_sub(1);
        if latch {
            return;
        }
        if let Some(i) = self.held[..self.nheld].iter().position(|h| h.0 == note) {
            for k in i..self.nheld - 1 {
                self.held[k] = self.held[k + 1];
            }
            self.nheld -= 1;
        }
    }

    /// Release everything (arp switched off, all-notes-off).
    pub fn stop(&mut self, out: &mut Actions) {
        for i in 0..self.npend {
            out.push(ArpAction::Off(self.pending_off[i].0));
        }
        self.npend = 0;
        self.nheld = 0;
        self.phys = 0;
        self.running = false;
    }

    fn step_time(&self, p: &ArpParams, dur: f64) -> f64 {
        let swing = if self.step_count % 2 == 1 {
            p.swing as f64 * dur
        } else {
            0.0
        };
        self.grid + swing
    }

    fn step_duration(p: &ArpParams, sr: f32) -> f64 {
        DIV_BEATS[p.rate.clamp(1, 17)] as f64 * 60.0 / p.bpm.max(20.0) as f64 * sr as f64
    }

    /// Samples from `now` until something needs to happen (u64::MAX if nothing).
    pub fn next_event_in(&self, now: u64, p: &ArpParams, sr: f32) -> u64 {
        let mut t = f64::MAX;
        for i in 0..self.npend {
            t = t.min(self.pending_off[i].1);
        }
        if self.running {
            let dur = Self::step_duration(p, sr);
            t = t.min(self.step_time(p, dur));
        }
        if t == f64::MAX {
            u64::MAX
        } else {
            (t.ceil().max(now as f64) as u64).saturating_sub(now)
        }
    }

    /// Emit due actions at sample time `now`.
    pub fn tick(
        &mut self,
        now: u64,
        p: &ArpParams,
        steps: &[ArpStep; MAX_STEPS],
        sr: f32,
        out: &mut Actions,
    ) {
        let nowf = now as f64;
        // pending note-offs
        let mut i = 0;
        while i < self.npend {
            if self.pending_off[i].1 <= nowf {
                out.push(ArpAction::Off(self.pending_off[i].0));
                self.pending_off[i] = self.pending_off[self.npend - 1];
                self.npend -= 1;
            } else {
                i += 1;
            }
        }
        if !self.running {
            return;
        }
        let dur = Self::step_duration(p, sr);
        let mut guard = 0;
        // never start a step whose actions might not fit: it fires on the next call instead
        while self.step_time(p, dur) <= nowf && guard < 8 && MAX_ACTIONS - out.n >= 3 * MAX_HELD {
            guard += 1;
            if self.nheld == 0 {
                // nothing held: stop running once idle
                self.running = false;
                return;
            }
            let t_step = self.step_time(p, dur);
            self.fire_step(p, steps, dur, t_step, out);
            self.grid += dur;
            self.step_count += 1;
        }
    }

    fn fire_step(
        &mut self,
        p: &ArpParams,
        steps: &[ArpStep; MAX_STEPS],
        dur: f64,
        t: f64,
        out: &mut Actions,
    ) {
        let nsteps = p.steps.clamp(1, MAX_STEPS);
        let si = (self.step_count as usize) % nsteps;
        let step = steps[si];
        let advance = self.seq_idx;
        self.seq_idx += 1;
        if !step.on || self.rng.next_f32() > step.prob {
            return;
        }
        // build the note list
        let mut order = [(0u8, 0u8); MAX_HELD];
        order[..self.nheld].copy_from_slice(&self.held[..self.nheld]);
        let n = self.nheld;
        if p.pattern != 4 {
            order[..n].sort_unstable_by_key(|h| h.0);
        }
        let gate = (p.gate * step.gate + if step.tie { 0.1 } else { 0.0 }).clamp(0.05, 1.5);
        let off_t = t + dur * gate as f64;
        let vel_for = |base: u8, rng: &mut Rng| -> u8 {
            let v = if p.fixed_vel > 0 {
                p.fixed_vel as f32
            } else {
                base as f32
            };
            let v = v * step.vel + p.humanize * 12.0 * rng.bipolar();
            v.clamp(1.0, 127.0) as u8
        };
        let play = |this: &mut Arp, note: i32, vel: u8, out: &mut Actions| {
            let nn = (note + step.transpose as i32).clamp(0, 127) as u8;
            // retrigger: release any identical sounding note first
            if let Some(k) = this.pending_off[..this.npend]
                .iter()
                .position(|e| e.0 == nn)
            {
                out.push(ArpAction::Off(nn));
                this.pending_off[k] = this.pending_off[this.npend - 1];
                this.npend -= 1;
            }
            // table full: end the note due first rather than leave the new one hanging
            if this.npend == MAX_HELD {
                let k = (0..this.npend)
                    .min_by(|&a, &b| this.pending_off[a].1.total_cmp(&this.pending_off[b].1))
                    .unwrap_or(0);
                out.push(ArpAction::Off(this.pending_off[k].0));
                this.pending_off[k] = this.pending_off[this.npend - 1];
                this.npend -= 1;
            }
            out.push(ArpAction::On(nn, vel));
            this.pending_off[this.npend] = (nn, off_t);
            this.npend += 1;
        };
        if p.mode == 2 || p.pattern == 5 {
            for k in 0..n {
                let v = vel_for(order[k].1, &mut self.rng);
                play(self, order[k].0 as i32, v, out);
            }
            return;
        }
        let oct = p.octaves.clamp(1, 4);
        let len = n * oct;
        let idx = match p.pattern {
            1 => len - 1 - (advance % len),
            2 => {
                if len <= 1 {
                    0
                } else {
                    let per = 2 * len - 2;
                    let k = advance % per;
                    if k < len {
                        k
                    } else {
                        per - k
                    }
                }
            }
            3 => (self.rng.next_u32() as usize) % len,
            _ => advance % len,
        };
        let (note, vel) = order[idx % n];
        let octave = (idx / n) as i32;
        let v = vel_for(vel, &mut self.rng);
        play(self, note as i32 + 12 * octave, v, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params(rate: usize) -> ArpParams {
        ArpParams {
            mode: 1,
            pattern: 0,
            rate,
            octaves: 1,
            gate: 0.5,
            swing: 0.0,
            steps: 16,
            latch: false,
            humanize: 0.0,
            fixed_vel: 0,
            bpm: 120.0,
        }
    }

    fn run(p: &ArpParams, steps: &[ArpStep; 16], total: u64, held: &[u8]) -> Vec<(u64, ArpAction)> {
        let sr = 48000.0;
        let mut arp = Arp::new(1);
        let mut ev = Vec::new();
        let mut t = 0u64;
        for n in held {
            arp.note_on(*n, 100, p.latch, 0);
        }
        while t < total {
            let mut a = Actions::default();
            arp.tick(t, p, steps, sr, &mut a);
            for x in a.iter() {
                ev.push((t, *x));
            }
            let dt = arp.next_event_in(t, p, sr).min(total - t).max(1);
            t += dt;
        }
        ev
    }

    #[test]
    fn up_pattern_is_tempo_exact() {
        // 1/16 at 120 bpm = 0.125 s = 6000 samples
        let steps = [ArpStep::default(); 16];
        let ev = run(&params(3), &steps, 48000, &[60, 64, 67]);
        let ons: Vec<(u64, u8)> = ev
            .iter()
            .filter_map(|(t, a)| {
                if let ArpAction::On(n, _) = a {
                    Some((*t, *n))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(ons.len(), 8);
        for (i, (t, _)) in ons.iter().enumerate() {
            assert_eq!(*t, i as u64 * 6000);
        }
        let notes: Vec<u8> = ons.iter().map(|x| x.1).collect();
        assert_eq!(&notes[..6], &[60, 64, 67, 60, 64, 67]);
        // each note-off arrives at gate length
        let offs: Vec<u64> = ev
            .iter()
            .filter_map(|(t, a)| matches!(a, ArpAction::Off(_)).then_some(*t))
            .collect();
        assert_eq!(offs[0], 3000);
    }

    #[test]
    fn swing_delays_odd_steps() {
        let mut p = params(3);
        p.swing = 0.5;
        let steps = [ArpStep::default(); 16];
        let ev = run(&p, &steps, 24000, &[60]);
        let ons: Vec<u64> = ev
            .iter()
            .filter_map(|(t, a)| matches!(a, ArpAction::On(..)).then_some(*t))
            .collect();
        assert_eq!(ons[0], 0);
        assert_eq!(ons[1], 6000 + 3000);
        assert_eq!(ons[2], 12000);
    }

    #[test]
    fn step_controls_apply() {
        let mut steps = [ArpStep::default(); 16];
        steps[1].on = false;
        steps[2].transpose = 12;
        steps[3].vel = 0.5;
        let mut p = params(3);
        p.steps = 4;
        let ev = run(&p, &steps, 24000, &[60]);
        let ons: Vec<(u64, u8, u8)> = ev
            .iter()
            .filter_map(|(t, a)| {
                if let ArpAction::On(n, v) = a {
                    Some((*t, *n, *v))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(ons.len(), 3);
        assert_eq!(ons[1].1, 72);
        assert_eq!(ons[2].2, 50);
    }

    #[test]
    fn updown_octaves_and_pulse_chord() {
        let steps = [ArpStep::default(); 16];
        let mut p = params(3);
        p.pattern = 2;
        p.octaves = 2;
        let ev = run(&p, &steps, 6000 * 8, &[60, 64]);
        let notes: Vec<u8> = ev
            .iter()
            .filter_map(|(_, a)| {
                if let ArpAction::On(n, _) = a {
                    Some(*n)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(&notes[..6], &[60, 64, 72, 76, 72, 64]);
        let mut p = params(3);
        p.mode = 2;
        let ev = run(&p, &steps, 6001, &[60, 64, 67]);
        let ons = ev
            .iter()
            .filter(|(t, a)| *t == 0 && matches!(a, ArpAction::On(..)))
            .count();
        assert_eq!(ons, 3);
    }

    #[test]
    fn stops_when_keys_released() {
        let steps = [ArpStep::default(); 16];
        let p = params(3);
        let mut arp = Arp::new(1);
        arp.note_on(60, 100, false, 0);
        let mut a = Actions::default();
        arp.tick(0, &p, &steps, 48000.0, &mut a);
        arp.note_off(60, false);
        a = Actions::default();
        arp.tick(6000, &p, &steps, 48000.0, &mut a);
        assert!(!arp.is_running());
    }

    /// Big chords in pulse mode with overlapping gates: every note-on gets its note-off (no
    /// action is dropped) and stopping leaves nothing sounding.
    #[test]
    fn big_overlapping_chords_never_hang() {
        let sr = 48000.0;
        let mut p = params(6);
        p.mode = 2;
        p.gate = 1.5;
        let steps = [ArpStep::default(); MAX_STEPS];
        let mut a = Arp::new(3);
        for k in 0..MAX_HELD as u8 {
            a.note_on(30 + 2 * k, 100, false, 0);
        }
        // octave transposition on odd steps so retriggers and new notes mix
        let mut st = steps;
        for (i, s) in st.iter_mut().enumerate() {
            s.transpose = if i % 2 == 1 { 1 } else { 0 };
        }
        let mut sounding = [0i32; 128];
        let mut out = Actions::default();
        let mut now = 0u64;
        for _ in 0..400 {
            out.n = 0;
            a.tick(now, &p, &st, sr, &mut out);
            for act in out.iter() {
                match *act {
                    ArpAction::On(n, _) => sounding[n as usize] += 1,
                    ArpAction::Off(n) => sounding[n as usize] -= 1,
                }
            }
            assert!(sounding.iter().all(|c| (0..=1).contains(c)), "{sounding:?}");
            now += a.next_event_in(now, &p, sr).clamp(1, 4800);
        }
        out.n = 0;
        a.stop(&mut out);
        for act in out.iter() {
            if let ArpAction::Off(n) = *act {
                sounding[n as usize] -= 1;
            }
        }
        assert!(sounding.iter().all(|c| *c == 0), "{sounding:?}");
    }
}
