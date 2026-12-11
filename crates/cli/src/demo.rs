//! Built-in film-style cues. Each cue is a small multitrack arrangement over factory presets.

use crate::render::Track;
use filmsynth_engine::preset::factory;
use filmsynth_engine::Event;

pub const DEMOS: &[(&str, &str)] = &[
    ("tension-rise", "Dread cluster + heartbeat + tempo-synced riser into an impact and sub drop (about 30 s)."),
    ("ostinato-chase", "Pulsing string ostinato, taiko hybrid hits, horns and a legato cello over a Cm-Ab-Bb-G loop."),
    ("ethereal-dawn", "Strings, choir, harp arpeggios and glass bells; a slow major-ish lift with shimmer."),
    ("trailer-hit", "Reverse swell into a braam hit, metal percussion and glitch stutters; trailer-style punctuation."),
];

struct Cue {
    bpm: f32,
    sr: f32,
    tracks: Vec<Track>,
}

impl Cue {
    fn new(bpm: f32, sr: f32) -> Cue {
        Cue {
            bpm,
            sr,
            tracks: Vec::new(),
        }
    }
    fn at(&self, beats: f32) -> u64 {
        (beats as f64 * 60.0 / self.bpm as f64 * self.sr as f64).round() as u64
    }
    fn track(&mut self, preset: &str, gain_db: f32) -> usize {
        let p =
            factory::get(preset).unwrap_or_else(|| panic!("demo uses unknown preset '{preset}'"));
        self.tracks.push(Track {
            preset: p,
            events: Vec::new(),
            gain: 10f32.powf(gain_db / 20.0),
            bpm: Some(self.bpm),
            grain: None,
        });
        self.tracks.len() - 1
    }
    fn note(&mut self, t: usize, beat: f32, len: f32, note: u8, vel: u8) {
        let (a, b) = (self.at(beat), self.at(beat + len));
        self.tracks[t]
            .events
            .push((a, Event::NoteOn { ch: 0, note, vel }));
        self.tracks[t]
            .events
            .push((b, Event::NoteOff { ch: 0, note }));
    }
    fn chord(&mut self, t: usize, beat: f32, len: f32, notes: &[u8], vel: u8) {
        for n in notes {
            self.note(t, beat, len, *n, vel);
        }
    }
    fn cc(&mut self, t: usize, beat: f32, cc: u8, val: u8) {
        let a = self.at(beat);
        self.tracks[t]
            .events
            .push((a, Event::Cc { ch: 0, cc, val }));
    }
    /// Linear CC ramp, one message every 1/4 beat.
    fn ramp(&mut self, t: usize, b0: f32, b1: f32, cc: u8, v0: f32, v1: f32) {
        let steps = ((b1 - b0) * 4.0).ceil().max(1.0) as usize;
        for i in 0..=steps {
            let f = i as f32 / steps as f32;
            self.cc(
                t,
                b0 + (b1 - b0) * f,
                cc,
                (v0 + (v1 - v0) * f).round().clamp(0.0, 127.0) as u8,
            );
        }
    }
    fn finish(mut self) -> Vec<Track> {
        for t in self.tracks.iter_mut() {
            t.events.sort_by_key(|e| e.0);
        }
        self.tracks
    }
}

pub fn build(name: &str, sr: f32) -> Option<Vec<Track>> {
    match name {
        "tension-rise" => Some(tension_rise(sr)),
        "ostinato-chase" => Some(ostinato_chase(sr)),
        "ethereal-dawn" => Some(ethereal_dawn(sr)),
        "trailer-hit" => Some(trailer_hit(sr)),
        _ => None,
    }
}

fn tension_rise(sr: f32) -> Vec<Track> {
    let mut c = Cue::new(80.0, sr);
    let fog = c.track("Dark Fog", -4.0);
    c.chord(fog, 0.0, 34.0, &[24, 31], 70);
    c.ramp(fog, 0.0, 32.0, 1, 30.0, 110.0);
    let dread = c.track("Dread Cluster", -4.0);
    c.chord(dread, 4.0, 30.0, &[36, 43, 51], 75);
    c.ramp(dread, 4.0, 32.0, 21, 0.0, 127.0); // Tension macro
    c.ramp(dread, 4.0, 32.0, 1, 20.0, 127.0);
    c.ramp(dread, 12.0, 32.0, 22, 0.0, 100.0); // Intensity macro
    let hb = c.track("Heartbeat", -3.0);
    c.note(hb, 8.0, 24.0, 36, 85);
    let riser = c.track("Riser Four Bars", -5.0);
    c.note(riser, 16.0, 16.0, 48, 100);
    let boom = c.track("Impact Boom", -2.0);
    c.note(boom, 32.0, 4.0, 36, 127);
    let drop = c.track("Sub Drop", -4.0);
    c.note(drop, 32.0, 3.0, 28, 127);
    c.finish()
}

fn ostinato_chase(sr: f32) -> Vec<Track> {
    let mut c = Cue::new(124.0, sr);
    let chords: [(&[u8], u8); 4] = [
        (&[48, 51, 55], 24),
        (&[44, 48, 51], 20),
        (&[46, 50, 53], 22),
        (&[43, 47, 50], 19),
    ];
    let osti = c.track("Ostinato Strings", -3.0);
    let horns = c.track("Low Horns", -5.0);
    let sub = c.track("Sub Cinema", -4.0);
    let taiko = c.track("Taiko Hybrid", -3.0);
    let cello = c.track("Cello Legato Solo", -4.0);
    let braam = c.track("Braam Classic", -3.0);
    c.note(braam, 0.0, 4.0, 24, 120);
    for bar in 0..16 {
        let (notes, root) = chords[(bar / 2) % 4];
        let b = bar as f32 * 4.0;
        if bar % 2 == 0 {
            c.chord(osti, b, 7.9, notes, 100);
            c.ramp(osti, b, b + 8.0, 1, 50.0, 110.0);
            c.note(sub, b, 7.5, root + 12, 100);
        }
        if bar >= 4 {
            c.note(taiko, b, 0.5, 36, 120);
            c.note(taiko, b + 2.5, 0.5, 36, 100);
            c.note(taiko, b + 3.0, 0.5, 43, 95);
        }
        if bar >= 8 && bar % 2 == 0 {
            c.note(horns, b, 7.5, root, 105);
        }
    }
    // cello melody over the second half
    let mel: [(f32, f32, u8); 8] = [
        (32.0, 3.0, 67),
        (35.0, 1.0, 63),
        (36.0, 3.0, 65),
        (39.0, 1.0, 60),
        (40.0, 3.0, 62),
        (43.0, 1.0, 58),
        (44.0, 4.0, 55),
        (48.0, 8.0, 67),
    ];
    for (b, l, n) in mel {
        c.note(cello, b, l, n, 95);
    }
    c.finish()
}

fn ethereal_dawn(sr: f32) -> Vec<Track> {
    let mut c = Cue::new(66.0, sr);
    let prog: [(&[u8], &[u8]); 4] = [
        (&[57, 60, 64], &[45, 52]),
        (&[53, 57, 60], &[41, 48]),
        (&[48, 52, 55], &[36, 43]),
        (&[55, 59, 62], &[43, 50]),
    ];
    let strings = c.track("Vast Strings", -4.0);
    let choir = c.track("Choir of Ghosts", -6.0);
    let harp = c.track("Harp Pluck", -3.0);
    let bells = c.track("Glass Bells", -5.0);
    let bass = c.track("Bowed Cello Drone", -6.0);
    for (i, (chord, lows)) in prog.iter().cycle().take(8).enumerate() {
        let b = i as f32 * 8.0;
        c.chord(strings, b, 7.9, chord, 85);
        c.ramp(
            strings,
            b,
            b + 8.0,
            1,
            40.0 + i as f32 * 8.0,
            70.0 + i as f32 * 8.0,
        );
        c.chord(bass, b, 8.0, lows, 70);
        if i >= 2 {
            let hi: Vec<u8> = chord.iter().map(|n| n + 12).collect();
            c.chord(choir, b, 7.9, &hi, 80);
        }
        // harp arpeggio in eighths
        for k in 0..16 {
            let n = chord[k % 3] + 12 * (1 + (k / 3) as u8 % 2);
            c.note(harp, b + k as f32 * 0.5, 0.45, n, 70 + (k as u8 % 4) * 8);
        }
    }
    let mel: [(f32, u8); 12] = [
        (8.0, 76),
        (10.0, 79),
        (12.0, 81),
        (16.0, 84),
        (18.0, 81),
        (20.0, 79),
        (24.0, 76),
        (26.0, 79),
        (32.0, 84),
        (36.0, 88),
        (40.0, 91),
        (48.0, 96),
    ];
    for (b, n) in mel {
        c.note(bells, b, 1.5, n, 85);
    }
    c.finish()
}

fn trailer_hit(sr: f32) -> Vec<Track> {
    let mut c = Cue::new(140.0, sr);
    let rev = c.track("Reverse Swell", -4.0);
    c.note(rev, 0.0, 8.0, 48, 100);
    let whoosh = c.track("Whoosh Pass", -6.0);
    c.note(whoosh, 5.0, 3.0, 60, 100);
    let braam = c.track("Braam Hybrid Brass", -3.0);
    c.note(braam, 8.0, 6.0, 24, 127);
    c.cc(braam, 8.0, 1, 127);
    let boom = c.track("Impact Boom", -2.0);
    c.note(boom, 8.0, 4.0, 36, 127);
    c.note(boom, 24.0, 4.0, 31, 127);
    let metal = c.track("Metal Percussion", -6.0);
    for i in 0..16 {
        let n = [48u8, 51, 55, 53][i % 4];
        c.note(
            metal,
            12.0 + i as f32 * 0.5,
            0.25,
            n,
            70 + (i as u8 % 4) * 14,
        );
    }
    let sub = c.track("Sub Cinema", -4.0);
    c.note(sub, 8.0, 3.5, 24, 120);
    c.note(sub, 12.0, 3.5, 27, 110);
    c.note(sub, 16.0, 3.5, 22, 110);
    c.note(sub, 20.0, 3.5, 19, 110);
    let glitch = c.track("Glitch Stutter", -8.0);
    c.note(glitch, 16.0, 7.5, 60, 100);
    let rev2 = c.track("Riser Four Bars", -6.0);
    c.note(rev2, 16.0, 8.0, 55, 100);
    let drop = c.track("Sub Drop", -3.0);
    c.note(drop, 24.0, 3.0, 24, 127);
    let taiko = c.track("Taiko Hybrid", -3.0);
    for b in [8.0, 10.0, 12.0, 14.0, 16.0, 17.0, 18.0, 19.0, 24.0] {
        c.note(taiko, b, 0.5, 36, 120);
    }
    c.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_demos_build_with_sorted_events() {
        for (name, _) in DEMOS {
            let t = build(name, 48000.0).unwrap_or_else(|| panic!("{name}"));
            assert!(t.len() >= 4);
            for tr in &t {
                assert!(tr.events.windows(2).all(|w| w[0].0 <= w[1].0));
                assert!(!tr.events.is_empty());
            }
        }
        assert!(build("nope", 48000.0).is_none());
    }
}
