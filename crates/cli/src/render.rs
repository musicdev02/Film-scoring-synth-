//! Offline rendering of one or more tracks (each its own synth) to stereo buffers.

use filmsynth_engine::{Event, Preset, Synth, SynthConfig};

pub struct Track {
    pub preset: Preset,
    pub events: Vec<(u64, Event)>,
    /// linear gain applied when mixing
    pub gain: f32,
    pub bpm: Option<f32>,
    /// optional granular source: (layer, samples, sample rate)
    pub grain: Option<(usize, Vec<f32>, f32)>,
}

pub struct Options {
    pub sample_rate: f32,
    pub seed: u64,
    /// minimum time rendered after the last event
    pub tail: f32,
    /// the render is extended up to this long while the signal is still audible
    pub max_tail: f32,
}

const BLOCK: usize = 512;

pub fn render(tracks: &[Track], opt: &Options) -> (Vec<f32>, Vec<f32>) {
    let last = tracks
        .iter()
        .flat_map(|t| t.events.iter().map(|e| e.0))
        .max()
        .unwrap_or(0);
    let min_len = last as usize + (opt.tail * opt.sample_rate) as usize;
    let max_len = last as usize + (opt.max_tail.max(opt.tail) * opt.sample_rate) as usize;
    let mut synths: Vec<Synth> = tracks
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let mut s = Synth::new(SynthConfig {
                sample_rate: opt.sample_rate,
                seed: opt.seed.wrapping_add(i as u64 * 7919),
                ..Default::default()
            });
            s.load_preset(&t.preset);
            if let Some((layer, data, sr)) = &t.grain {
                s.load_grain_source(*layer, data.clone(), *sr);
            }
            if let Some(b) = t.bpm {
                s.set_bpm(b);
            }
            s
        })
        .collect();
    let mut cursors = vec![0usize; tracks.len()];
    let (mut out_l, mut out_r) = (
        Vec::with_capacity(min_len + BLOCK),
        Vec::with_capacity(min_len + BLOCK),
    );
    let (mut bl, mut br) = (vec![0.0f32; BLOCK], vec![0.0f32; BLOCK]);
    let (mut tl, mut tr) = (vec![0.0f32; BLOCK], vec![0.0f32; BLOCK]);
    let mut pos = 0usize;
    let quiet_window = (0.4 * opt.sample_rate) as usize;
    let mut quiet_run = 0usize;
    while pos < max_len {
        for (i, s) in synths.iter_mut().enumerate() {
            let ev = &tracks[i].events;
            while cursors[i] < ev.len() && ev[cursors[i]].0 < (pos + BLOCK) as u64 {
                s.schedule_at(ev[cursors[i]].0, ev[cursors[i]].1);
                cursors[i] += 1;
            }
        }
        bl.iter_mut().for_each(|x| *x = 0.0);
        br.iter_mut().for_each(|x| *x = 0.0);
        for (i, s) in synths.iter_mut().enumerate() {
            s.process(&mut tl, &mut tr);
            let g = tracks[i].gain;
            for k in 0..BLOCK {
                bl[k] += tl[k] * g;
                br[k] += tr[k] * g;
            }
        }
        let peak = bl
            .iter()
            .chain(br.iter())
            .fold(0.0f32, |m, v| m.max(v.abs()));
        out_l.extend_from_slice(&bl);
        out_r.extend_from_slice(&br);
        pos += BLOCK;
        if peak < 1.0e-4 {
            quiet_run += BLOCK;
        } else {
            quiet_run = 0;
        }
        if pos >= min_len && quiet_run >= quiet_window {
            break;
        }
    }
    (out_l, out_r)
}

/// Scale so the peak sits at `target_db` dBFS (only ever attenuates unless `boost`).
pub fn normalize(l: &mut [f32], r: &mut [f32], target_db: f32, boost: bool) {
    let peak = l.iter().chain(r.iter()).fold(0.0f32, |m, v| m.max(v.abs()));
    if peak < 1.0e-9 {
        return;
    }
    let g = 10f32.powf(target_db / 20.0) / peak;
    if g < 1.0 || boost {
        l.iter_mut().chain(r.iter_mut()).for_each(|x| *x *= g);
    }
}

/// A short phrase that shows off a preset, chosen by category.
pub fn audition(p: &Preset, sr: f32) -> Vec<(u64, Event)> {
    let t = |secs: f32| (secs * sr) as u64;
    let on = |ev: &mut Vec<(u64, Event)>, at: f32, len: f32, note: u8, vel: u8| {
        ev.push((t(at), Event::NoteOn { ch: 0, note, vel }));
        ev.push((t(at + len), Event::NoteOff { ch: 0, note }));
    };
    let mut ev = Vec::new();
    match p.category.as_str() {
        "Bass" => {
            for (i, n) in [36u8, 36, 43, 39, 36, 41].iter().enumerate() {
                on(&mut ev, i as f32 * 0.7, 0.6, *n, 105);
            }
        }
        "Drone" => {
            on(&mut ev, 0.0, 8.0, 36, 90);
            on(&mut ev, 1.0, 7.0, 43, 80);
        }
        "Bell" => {
            for (i, n) in [72u8, 76, 79, 84, 79, 76, 72, 67].iter().enumerate() {
                on(&mut ev, i as f32 * 0.5, 0.4, *n, 85 + (i as u8 % 3) * 10);
            }
        }
        "Percussion" | "Impact" | "Braam" => {
            on(&mut ev, 0.0, 2.5, 36, 120);
            on(&mut ev, 4.0, 2.5, 31, 105);
            on(&mut ev, 6.0, 3.0, 36, 127);
        }
        "Riser" => {
            on(&mut ev, 0.0, 6.0, 48, 100);
        }
        "Strings" => {
            // bowed (slow attack) presets get a legato line, plucked ones a short-note phrase
            let slow = p
                .layers
                .first()
                .is_some_and(|l| l.p[filmsynth_engine::L::AmpA as usize] >= 0.1);
            for (i, n) in [60u8, 63, 67, 70, 67, 63, 60, 58].iter().enumerate() {
                if slow {
                    on(&mut ev, i as f32 * 1.2, 1.4, *n, 90 + (i as u8 % 2) * 20);
                } else {
                    on(&mut ev, i as f32 * 0.6, 0.55, *n, 90 + (i as u8 % 2) * 20);
                }
            }
        }
        "Arp" => {
            for n in [48u8, 55, 60, 63] {
                ev.push((
                    0,
                    Event::NoteOn {
                        ch: 0,
                        note: n,
                        vel: 100,
                    },
                ));
                ev.push((t(7.0), Event::NoteOff { ch: 0, note: n }));
            }
        }
        _ => {
            for (i, n) in [48u8, 55, 60, 63].iter().enumerate() {
                on(&mut ev, i as f32 * 0.05, 5.0, *n, 100);
            }
            on(&mut ev, 6.0, 3.0, 46, 100);
            on(&mut ev, 6.0, 3.0, 53, 100);
            on(&mut ev, 6.0, 3.0, 58, 100);
            on(&mut ev, 6.0, 3.0, 62, 100);
        }
    }
    ev.sort_by_key(|e| e.0);
    ev
}
