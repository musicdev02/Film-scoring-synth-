//! Tiny Standard MIDI File (type 0/1) parser producing sample-timed synth events.

use filmsynth_engine::Event;

#[derive(Debug)]
pub struct MidiSong {
    /// (sample time, event), sorted by time (stable).
    pub events: Vec<(u64, Event)>,
    pub length_samples: u64,
    pub initial_bpm: f32,
    pub tracks: usize,
}

#[derive(Clone, Copy)]
enum Kind {
    Ev(Event),
    Tempo(u32), // microseconds per quarter
}

fn vlq(b: &[u8], p: &mut usize) -> Result<u32, String> {
    let mut v = 0u32;
    for _ in 0..4 {
        let c = *b.get(*p).ok_or("truncated variable-length quantity")?;
        *p += 1;
        v = (v << 7) | (c & 0x7F) as u32;
        if c & 0x80 == 0 {
            return Ok(v);
        }
    }
    Err("variable-length quantity too long".into())
}

pub fn parse(b: &[u8], sample_rate: f32) -> Result<MidiSong, String> {
    if b.len() < 14 || &b[0..4] != b"MThd" {
        return Err("not a MIDI file (missing MThd)".into());
    }
    let hlen = u32::from_be_bytes([b[4], b[5], b[6], b[7]]) as usize;
    let format = u16::from_be_bytes([b[8], b[9]]);
    let ntracks = u16::from_be_bytes([b[10], b[11]]) as usize;
    let div = u16::from_be_bytes([b[12], b[13]]);
    if format > 1 {
        return Err("MIDI format 2 is not supported".into());
    }
    if div & 0x8000 != 0 {
        return Err("SMPTE time division is not supported".into());
    }
    let ppq = div as u64;
    if ppq == 0 {
        return Err("invalid time division".into());
    }
    let mut pos = 8 + hlen;
    let mut raw: Vec<(u64, u32, Kind)> = Vec::new(); // tick, order, kind
    let mut order = 0u32;
    let mut parsed_tracks = 0;
    while pos + 8 <= b.len() && parsed_tracks < ntracks {
        let id = &b[pos..pos + 4];
        let len = u32::from_be_bytes([b[pos + 4], b[pos + 5], b[pos + 6], b[pos + 7]]) as usize;
        let body = pos + 8;
        let end = (body + len).min(b.len());
        pos = body + len;
        if id != b"MTrk" {
            continue;
        }
        parsed_tracks += 1;
        let t = &b[body..end];
        let mut p = 0usize;
        let mut tick = 0u64;
        let mut running = 0u8;
        while p < t.len() {
            tick += vlq(t, &mut p)? as u64;
            let mut status = *t.get(p).ok_or("truncated event")?;
            if status < 0x80 {
                if running == 0 {
                    return Err("data byte without running status".into());
                }
                status = running;
            } else {
                p += 1;
                if status < 0xF0 {
                    running = status;
                }
            }
            let ch = status & 0x0F;
            let mut need = |n: usize| -> Result<&[u8], String> {
                let s = t.get(p..p + n).ok_or("truncated event")?;
                p += n;
                Ok(s)
            };
            let kind = match status & 0xF0 {
                0x80 => {
                    let d = need(2)?;
                    Some(Kind::Ev(Event::NoteOff {
                        ch,
                        note: d[0] & 0x7F,
                    }))
                }
                0x90 => {
                    let d = need(2)?;
                    if d[1] == 0 {
                        Some(Kind::Ev(Event::NoteOff {
                            ch,
                            note: d[0] & 0x7F,
                        }))
                    } else {
                        Some(Kind::Ev(Event::NoteOn {
                            ch,
                            note: d[0] & 0x7F,
                            vel: d[1] & 0x7F,
                        }))
                    }
                }
                0xA0 => {
                    let d = need(2)?;
                    Some(Kind::Ev(Event::PolyPressure {
                        ch,
                        note: d[0] & 0x7F,
                        val: (d[1] & 0x7F) as f32 / 127.0,
                    }))
                }
                0xB0 => {
                    let d = need(2)?;
                    Some(Kind::Ev(Event::Cc {
                        ch,
                        cc: d[0] & 0x7F,
                        val: d[1] & 0x7F,
                    }))
                }
                0xC0 => {
                    need(1)?;
                    None
                }
                0xD0 => {
                    let d = need(1)?;
                    Some(Kind::Ev(Event::ChannelPressure {
                        ch,
                        val: (d[0] & 0x7F) as f32 / 127.0,
                    }))
                }
                0xE0 => {
                    let d = need(2)?;
                    let v = ((d[1] as i32 & 0x7F) << 7 | (d[0] as i32 & 0x7F)) - 8192;
                    Some(Kind::Ev(Event::PitchBend {
                        ch,
                        val: (v as f32 / 8192.0).clamp(-1.0, 1.0),
                    }))
                }
                _ => match status {
                    0xFF => {
                        let ty = *t.get(p).ok_or("truncated meta event")?;
                        p += 1;
                        let l = vlq(t, &mut p)? as usize;
                        let d = t.get(p..p + l).ok_or("truncated meta event")?;
                        p += l;
                        match ty {
                            0x51 if l == 3 => Some(Kind::Tempo(
                                ((d[0] as u32) << 16) | ((d[1] as u32) << 8) | d[2] as u32,
                            )),
                            0x2F => break,
                            _ => None,
                        }
                    }
                    0xF0 | 0xF7 => {
                        let l = vlq(t, &mut p)? as usize;
                        p += l;
                        None
                    }
                    _ => return Err(format!("unsupported status byte {status:#x}")),
                },
            };
            if let Some(k) = kind {
                raw.push((tick, order, k));
                order += 1;
            }
        }
    }
    if parsed_tracks == 0 {
        return Err("no tracks found".into());
    }
    raw.sort_by_key(|(t, o, _)| (*t, *o));
    // walk the tempo map
    let mut us_per_q = 500_000u64;
    let mut last_tick = 0u64;
    let mut secs = 0.0f64;
    let mut events = Vec::with_capacity(raw.len());
    let first_tempo = raw.iter().find_map(|(_, _, k)| {
        if let Kind::Tempo(t) = k {
            Some(*t as u64)
        } else {
            None
        }
    });
    let mut initial_bpm = 120.0;
    if let Some(t) = first_tempo {
        initial_bpm = 60_000_000.0 / t as f32;
    }
    let mut seen_tempo = false;
    for (tick, _, k) in raw {
        secs += (tick - last_tick) as f64 * us_per_q as f64 / (ppq as f64 * 1.0e6);
        last_tick = tick;
        let at = (secs * sample_rate as f64).round() as u64;
        match k {
            Kind::Tempo(t) => {
                us_per_q = t as u64;
                seen_tempo = true;
                events.push((at, Event::SetBpm(60_000_000.0 / t as f32)));
            }
            Kind::Ev(e) => events.push((at, e)),
        }
    }
    if !seen_tempo {
        events.insert(0, (0, Event::SetBpm(120.0)));
    }
    let length_samples = events.last().map(|e| e.0).unwrap_or(0);
    Ok(MidiSong {
        events,
        length_samples,
        initial_bpm,
        tracks: parsed_tracks,
    })
}

/// Build a type-1 SMF image (test helper).
#[cfg(test)]
pub fn write_smf(ppq: u16, bpm: f32, notes: &[(u32, u32, u8, u8)]) -> Vec<u8> {
    fn put_vlq(out: &mut Vec<u8>, mut v: u32) {
        let mut buf = [0u8; 5];
        let mut n = 0;
        loop {
            buf[n] = (v & 0x7F) as u8 | if n > 0 { 0x80 } else { 0 };
            n += 1;
            v >>= 7;
            if v == 0 {
                break;
            }
        }
        for i in (0..n).rev() {
            out.push(buf[i]);
        }
    }
    let mut evs: Vec<(u32, u8, u8, u8)> = Vec::new();
    for &(start, len, note, vel) in notes {
        evs.push((start, 0x90, note, vel));
        evs.push((start + len, 0x80, note, 0));
    }
    evs.sort_by_key(|e| (e.0, e.1 == 0x90));
    let mut trk = Vec::new();
    trk.extend_from_slice(&[0, 0xFF, 0x51, 3]);
    let us = (60_000_000.0 / bpm) as u32;
    trk.extend_from_slice(&us.to_be_bytes()[1..]);
    let mut last = 0;
    for (t, st, n, v) in evs {
        put_vlq(&mut trk, t - last);
        last = t;
        trk.extend_from_slice(&[st, n, v]);
    }
    trk.extend_from_slice(&[0, 0xFF, 0x2F, 0]);
    let mut out = Vec::new();
    out.extend_from_slice(b"MThd");
    out.extend_from_slice(&6u32.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&ppq.to_be_bytes());
    out.extend_from_slice(b"MTrk");
    out.extend_from_slice(&(trk.len() as u32).to_be_bytes());
    out.extend_from_slice(&trk);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_notes_with_tempo() {
        // 480 ppq at 120 bpm: a quarter note is 0.5 s
        let smf = write_smf(480, 120.0, &[(0, 480, 60, 100), (480, 960, 64, 80)]);
        let s = parse(&smf, 48000.0).unwrap();
        assert!((s.initial_bpm - 120.0).abs() < 0.01);
        let ons: Vec<_> = s
            .events
            .iter()
            .filter(|e| matches!(e.1, Event::NoteOn { .. }))
            .collect();
        assert_eq!(ons.len(), 2);
        assert_eq!(ons[0].0, 0);
        assert_eq!(ons[1].0, 24000);
        let offs: Vec<_> = s
            .events
            .iter()
            .filter(|e| matches!(e.1, Event::NoteOff { .. }))
            .collect();
        assert_eq!(offs[0].0, 24000);
        assert_eq!(offs[1].0, 72000);
        assert_eq!(s.length_samples, 72000);
    }

    #[test]
    fn running_status_tempo_change_and_pitch_bend() {
        let mut t: Vec<u8> = vec![];
        t.extend_from_slice(&[0, 0xFF, 0x51, 3, 0x07, 0xA1, 0x20]); // 500000 us
        t.extend_from_slice(&[0, 0x90, 60, 100]);
        t.extend_from_slice(&[0x60, 62, 90]); // running status, delta 96 ticks
        t.extend_from_slice(&[0x60, 0xFF, 0x51, 3, 0x03, 0xD0, 0x90]); // 250000 us (240 bpm)
        t.extend_from_slice(&[0x60, 0xE0, 0x00, 0x60]); // pitch bend up
        t.extend_from_slice(&[0, 0xB0, 1, 64]);
        t.extend_from_slice(&[0, 0xFF, 0x2F, 0]);
        let mut f = Vec::new();
        f.extend_from_slice(b"MThd");
        f.extend_from_slice(&6u32.to_be_bytes());
        f.extend_from_slice(&0u16.to_be_bytes());
        f.extend_from_slice(&1u16.to_be_bytes());
        f.extend_from_slice(&96u16.to_be_bytes());
        f.extend_from_slice(b"MTrk");
        f.extend_from_slice(&(t.len() as u32).to_be_bytes());
        f.extend_from_slice(&t);
        let s = parse(&f, 48000.0).unwrap();
        let times: Vec<u64> = s.events.iter().map(|e| e.0).collect();
        // note at 0, note at 0.5 s, tempo change at 1.0 s, bend 0.25 s later
        assert_eq!(times[0], 0);
        assert!(s
            .events
            .iter()
            .any(|e| e.0 == 24000 && matches!(e.1, Event::NoteOn { note: 62, .. })));
        assert!(s
            .events
            .iter()
            .any(|e| e.0 == 48000 && matches!(e.1, Event::SetBpm(b) if (b - 240.0).abs() < 0.1)));
        assert!(s
            .events
            .iter()
            .any(|e| e.0 == 60000 && matches!(e.1, Event::PitchBend { val, .. } if val > 0.4)));
        assert!(s
            .events
            .iter()
            .any(|e| matches!(e.1, Event::Cc { cc: 1, val: 64, .. })));
    }

    #[test]
    fn rejects_bad_files() {
        assert!(parse(b"nope", 48000.0).is_err());
        let mut smf = write_smf(480, 120.0, &[(0, 480, 60, 100)]);
        smf.truncate(smf.len() - 6);
        // truncated track still parses what it can or errors cleanly, never panics
        let _ = parse(&smf, 48000.0);
    }
}
