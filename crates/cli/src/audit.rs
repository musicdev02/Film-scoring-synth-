//! `filmsynth audit`: render every factory preset through ONE standardised,
//! deterministic musical phrase and report comparable metrics as CSV.
//!
//! This is the Phase-01 evaluation backbone: every later sonic iteration can be
//! re-audited and diffed against the committed baseline
//! (`docs/baselines/phase01-audit.csv`) instead of relying on taste.
//!
//! The phrase is category-independent on purpose:
//!   0.3 s  low root (36) + held chord (48/52/55/59), 5 s   — pads, drones, braams, bass
//!   5.5 s  melodic 72/76/79, 0.8 s each                    — bells, plucks, high register
//!   8.0 s  sub root (31), 2 s                              — impacts, sub drops, booms
//!   tail   4 s minimum                                     — reverb/delay tails
//! RMS over the full render therefore reflects musical duty cycle as well as level;
//! per-category loudness calibration uses the engine's `calibrate` test tool.

use crate::analyze::{analyze, db};
use crate::render;
use crate::Args;
use filmsynth_engine::preset::factory;
use filmsynth_engine::Event;

pub fn audit_events(sr: f32) -> Vec<(u64, Event)> {
    let t = |secs: f32| (secs * sr) as u64;
    let mut ev = Vec::new();
    let on = |ev: &mut Vec<(u64, Event)>, at: f32, len: f32, note: u8, vel: u8| {
        ev.push((t(at), Event::NoteOn { ch: 0, note, vel }));
        ev.push((t(at + len), Event::NoteOff { ch: 0, note }));
    };
    on(&mut ev, 0.3, 5.0, 36, 110);
    for n in [48u8, 52, 55, 59] {
        on(&mut ev, 0.3, 5.0, n, 95);
    }
    for (i, n) in [72u8, 76, 79].iter().enumerate() {
        on(&mut ev, 5.5 + i as f32 * 0.8, 0.8, *n, 80);
    }
    on(&mut ev, 8.0, 2.0, 31, 115);
    ev.sort_by_key(|e| e.0);
    ev
}

fn csv_field(s: &str) -> String {
    if s.contains(',') || s.contains('"') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn main(args: &Args) -> Result<(), String> {
    let sr = args.num("sr", 48000.0)?;
    let seed = args.num("seed", 0.0)? as u64 ^ 0xF11A_5EED;
    let presets = match args.get("preset") {
        Some(name) => vec![factory::get(name).ok_or_else(|| format!("unknown preset '{name}'"))?],
        None => factory::all(),
    };
    let opt = render::Options {
        sample_rate: sr,
        seed,
        tail: 4.0,
        max_tail: 10.0,
    };
    let mut csv = String::from(
        "name,category,seconds,peak_db,rms_db,crest_db,centroid_hz,dc,corr,mono_loss_db,silent_pct,band_sub,band_low,band_mid,band_high,clipped,problems\n",
    );
    let mut rows: Vec<(String, f32, f32, usize)> = Vec::new(); // name, rms_db, crest_db, problems
    for p in &presets {
        let track = render::Track {
            preset: p.clone(),
            events: audit_events(sr),
            gain: 1.0,
            bpm: None,
            grain: None,
        };
        let (l, r) = render::render(&[track], &opt);
        let s = analyze(&l, &r, sr);
        let problems = s.problems();
        csv.push_str(&format!(
            "{},{},{:.2},{:.2},{:.2},{:.2},{:.0},{:+.5},{:+.3},{:+.2},{:.1},{:.3},{:.3},{:.3},{:.3},{},{}\n",
            csv_field(&p.name),
            csv_field(&p.category),
            s.seconds,
            db(s.peak),
            db(s.rms),
            s.crest_db,
            s.centroid_hz,
            s.dc,
            s.stereo_correlation,
            s.mono_loss_db,
            s.silent_fraction * 100.0,
            s.band_sub,
            s.band_low,
            s.band_mid,
            s.band_high,
            s.clipped,
            problems.len(),
        ));
        rows.push((p.name.clone(), db(s.rms), s.crest_db, problems.len()));
        eprintln!(
            "{:<28} rms {:6.1} dBFS  crest {:5.1} dB  centroid {:5.0} Hz  corr {:+.2}  {}",
            p.name,
            db(s.rms),
            s.crest_db,
            s.centroid_hz,
            s.stereo_correlation,
            if problems.is_empty() {
                "ok".to_string()
            } else {
                problems.join("; ")
            }
        );
    }
    match args.get("out") {
        Some(path) => std::fs::write(path, &csv).map_err(|e| format!("{path}: {e}"))?,
        None => print!("{csv}"),
    }
    // Summary: loudness spread across the library (musical duty cycle included,
    // so read this with the category targets in mind — see module docs).
    let mut by_rms: Vec<&(String, f32, f32, usize)> = rows.iter().collect();
    by_rms.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    let n_bad: usize = rows.iter().map(|r| r.3).sum();
    if let (Some(lo), Some(hi)) = (by_rms.first(), by_rms.last()) {
        eprintln!(
            "audit: {} presets, RMS spread {:.1} dBFS ({}) .. {:.1} dBFS ({}) = {:.1} dB, {} total problems",
            rows.len(),
            lo.1,
            lo.0,
            hi.1,
            hi.0,
            hi.1 - lo.1,
            n_bad
        );
    }
    if args.flag("check") && n_bad > 0 {
        return Err(format!("audit found {n_bad} problems"));
    }
    Ok(())
}
