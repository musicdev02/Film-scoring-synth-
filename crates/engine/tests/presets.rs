use filmsynth_engine::preset::factory;
use filmsynth_engine::{Synth, SynthConfig};

fn render(p: &filmsynth_engine::Preset, secs: f32) -> (Vec<f32>, Vec<f32>) {
    let sr = 48000;
    let mut s = Synth::new(SynthConfig {
        sample_rate: sr as f32,
        ..Default::default()
    });
    s.load_preset(p);
    let notes: &[u8] = match p.category.as_str() {
        "Bass" | "Drone" => &[36, 43],
        "Bell" => &[72, 76, 79],
        _ => &[48, 55, 60, 63],
    };
    for (i, n) in notes.iter().enumerate() {
        s.schedule_at(
            (i as u64) * 2000,
            filmsynth_engine::Event::NoteOn {
                ch: 0,
                note: *n,
                vel: 100,
            },
        );
    }
    let off = (secs * 0.6 * sr as f32) as u64;
    for n in notes {
        s.schedule_at(off, filmsynth_engine::Event::NoteOff { ch: 0, note: *n });
    }
    let total = (secs * sr as f32) as usize;
    let (mut l, mut r) = (vec![0.0; total], vec![0.0; total]);
    for (cl, cr) in l.chunks_mut(512).zip(r.chunks_mut(512)) {
        s.process(cl, cr);
    }
    (l, r)
}

#[test]
fn every_factory_preset_renders_clean() {
    for p in factory::all() {
        let (l, r) = render(&p, 6.0);
        let mut peak = 0.0f32;
        let mut e = 0.0f64;
        for (a, b) in l.iter().zip(r.iter()) {
            assert!(
                a.is_finite() && b.is_finite(),
                "{}: non-finite sample",
                p.name
            );
            peak = peak.max(a.abs()).max(b.abs());
            e += (*a as f64).powi(2) + (*b as f64).powi(2);
        }
        let rms = (e / (2.0 * l.len() as f64)).sqrt();
        let ceil = 10f32.powf(p.global[filmsynth_engine::G::Ceiling as usize] / 20.0);
        println!(
            "{:28} peak {:.3} rms {:.4} ({:.1} dBFS)",
            p.name,
            peak,
            rms,
            20.0 * rms.log10()
        );
        assert!(
            peak <= ceil + 1e-3,
            "{}: peak {peak} above ceiling {ceil}",
            p.name
        );
        assert!(rms > 0.003, "{}: nearly silent (rms {rms})", p.name);
    }
}

/// Developer tool: `cargo test --release -p filmsynth-engine --test presets calibrate -- --ignored --nocapture`
/// prints the master.gain that brings each preset's audition render to its loudness target.
#[test]
#[ignore]
fn calibrate() {
    for mut p in factory::all() {
        let quiet = matches!(
            p.category.as_str(),
            "Percussion" | "Bell" | "Impact" | "Arp" | "Riser" | "Strings" | "Bass"
        );
        let target = if quiet { -22.0 } else { -18.0 };
        for _ in 0..4 {
            let (l, r) = render(&p, 6.0);
            let e: f64 = l
                .iter()
                .zip(r.iter())
                .map(|(a, b)| (*a as f64).powi(2) + (*b as f64).powi(2))
                .sum();
            let rms_db = 20.0 * (e / (2.0 * l.len() as f64)).sqrt().log10();
            let g = p.global[filmsynth_engine::G::MasterGain as usize];
            let ng = (g * 10f32.powf((target - rms_db as f32) / 20.0)).clamp(0.05, 2.0);
            p.global[filmsynth_engine::G::MasterGain as usize] = ng;
        }
        println!(
            "CAL|{}|{:.3}",
            p.name,
            p.global[filmsynth_engine::G::MasterGain as usize]
        );
    }
}
