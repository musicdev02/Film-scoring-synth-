//! End-to-end behavioural tests through the public `Synth` API.
use filmsynth_engine::params::*;
use filmsynth_engine::preset::factory;
use filmsynth_engine::{Event, Preset, Synth, SynthConfig, G};

const SR: usize = 48000;

fn synth(p: &Preset) -> Synth {
    let mut s = Synth::new(SynthConfig {
        sample_rate: SR as f32,
        ..Default::default()
    });
    s.load_preset(p);
    s
}

fn run(s: &mut Synth, n: usize) -> Vec<f32> {
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        s.process(a, b);
    }
    l.iter().zip(r.iter()).map(|(a, b)| 0.5 * (a + b)).collect()
}

/// A clean, dry, single-layer test patch: sine, no filter, no FX.
fn dry() -> Preset {
    let mut p = Preset::new("t", "Test");
    p.set("master.gain", 1.0)
        .set("rev.return", 0.0)
        .set("master.ceiling", 0.0);
    let l = p.add_layer("L");
    l.set("a.wave1", 3.0)
        .choose("f1.type", "off")
        .set("layer.send_rev", 0.0)
        .set("layer.level", 1.0)
        .set("layer.vel_sens", 0.0);
    l.set("amp.a", 0.001).set("amp.s", 1.0).set("amp.r", 0.05);
    p
}

fn goertzel(x: &[f32], f: f32) -> f32 {
    let w = 2.0 * std::f64::consts::PI * f as f64 / SR as f64;
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (i, v) in x.iter().enumerate() {
        let win = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / x.len() as f64).cos();
        re += *v as f64 * win * (w * i as f64).cos();
        im += *v as f64 * win * (w * i as f64).sin();
    }
    (2.0 * (re * re + im * im).sqrt() / x.len() as f64) as f32
}

fn freq_of(note: f32, a4: f32) -> f32 {
    a4 * 2f32.powf((note - 69.0) / 12.0)
}

/// Normalised autocorrelation f0 estimate with parabolic interpolation.
fn estimate_f0(x: &[f32], fmin: f32, fmax: f32) -> f32 {
    let lo = (SR as f32 / fmax) as usize;
    let hi = (SR as f32 / fmin) as usize;
    let n = x.len() - hi - 2;
    let mut r = vec![0.0f64; hi + 2];
    let e0: f64 = x[..n].iter().map(|v| (*v as f64).powi(2)).sum();
    for lag in lo.saturating_sub(1)..hi + 2 {
        let mut s = 0.0f64;
        for i in 0..n {
            s += x[i] as f64 * x[i + lag] as f64;
        }
        r[lag] = s / e0;
    }
    let mut best = lo;
    for lag in lo..=hi {
        if r[lag] > r[best] {
            best = lag;
        }
    }
    // prefer the first strong peak (avoid sub-octave errors)
    for lag in lo..=hi {
        if r[lag] > 0.95 * r[best] && r[lag] >= r[lag - 1] && r[lag] >= r[lag + 1] {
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
    SR as f32 / (best as f32 + off as f32)
}

fn cents(a: f32, b: f32) -> f32 {
    1200.0 * (a / b).log2()
}

fn envelope(x: &[f32], win: usize) -> Vec<f32> {
    x.chunks(win)
        .map(|c| c.iter().fold(0.0f32, |m, v| m.max(v.abs())))
        .collect()
}

#[test]
fn a4_is_440_within_one_cent_across_the_keyboard() {
    for (wave, notes) in [
        (0.0, vec![33u8, 45, 57, 69, 81]),
        (3.0, vec![33, 45, 57, 69, 81, 93]),
    ] {
        for note in notes {
            let mut p = dry();
            p.layers[0].set("a.wave1", wave);
            let mut s = synth(&p);
            s.note_on(note, 100);
            let x = run(&mut s, SR);
            let f = estimate_f0(
                &x[SR / 4..SR / 4 + 16384],
                freq_of(note as f32, 440.0) * 0.8,
                freq_of(note as f32, 440.0) * 1.2,
            );
            let err = cents(f, freq_of(note as f32, 440.0));
            assert!(
                err.abs() < 1.0,
                "wave {wave} note {note}: {f} Hz, {err} cents"
            );
        }
    }
}

#[test]
fn a4_reference_param_retunes() {
    let mut p = dry();
    p.set("master.a4", 432.0);
    let mut s = synth(&p);
    s.note_on(69, 100);
    let x = run(&mut s, SR);
    let f = estimate_f0(&x[SR / 4..SR / 4 + 16384], 380.0, 480.0);
    assert!(cents(f, 432.0).abs() < 1.0, "{f}");
}

#[test]
fn scala_quarter_tones_via_synth() {
    let mut s = synth(&dry());
    let mut scl = String::from("24edo\n24\n");
    for i in 1..=24 {
        scl.push_str(&if i == 24 {
            "2/1\n".to_string()
        } else {
            format!("{:.4}\n", 50.0 * i as f32)
        });
    }
    s.set_scala(&scl, Some("0\n0\n127\n60\n60\n261.6256\n24\n"))
        .unwrap();
    s.note_on(60 + 24, 100); // one octave up in 24edo is 24 keys -> 2x middle C
    let x = run(&mut s, SR);
    let c4 = freq_of(60.0, 440.0);
    let f = estimate_f0(&x[SR / 4..SR / 4 + 16384], c4 * 1.5, c4 * 2.6);
    assert!(cents(f, c4 * 2.0).abs() < 1.5, "{f} vs {}", c4 * 2.0);
    // one key up is a quarter tone (50 cents)
    let mut s = synth(&dry());
    s.set_scala(&scl, Some("0\n0\n127\n60\n60\n261.6256\n24\n"))
        .unwrap();
    s.note_on(61, 100);
    let x = run(&mut s, SR);
    let f = estimate_f0(&x[SR / 4..SR / 4 + 16384], c4 * 0.9, c4 * 1.2);
    assert!((cents(f, c4) - 50.0).abs() < 1.5, "{}", cents(f, c4));
}

#[test]
fn attack_and_release_timing() {
    let mut p = dry();
    p.layers[0]
        .set("amp.a", 0.5)
        .set("amp.r", 0.4)
        .set("amp.s", 1.0)
        .set("amp.d", 0.1);
    let mut s = synth(&p);
    let lat = s.latency_samples();
    s.note_on(69, 127);
    let x = run(&mut s, SR * 2);
    let env = envelope(&x, 48);
    let peak = env.iter().cloned().fold(0.0, f32::max);
    let t = |frac: f32| {
        env.iter().position(|v| *v >= frac * peak).unwrap() as f32 * 48.0 / SR as f32
            - lat as f32 / SR as f32
    };
    let t10 = t(0.1);
    let t90 = t(0.9);
    assert!(
        (t90 - 0.5 * 0.9).abs() < 0.08 || (t90 > 0.3 && t90 < 0.55),
        "t90 {t90}"
    );
    assert!(t10 < t90 && t10 > 0.0, "t10 {t10}");
    // release: after note off, level reaches < 1% (-40 dB) within about the release time (+25%)
    s.note_off(69);
    let y = run(&mut s, SR);
    let env = envelope(&y, 48);
    let p0 = env[0];
    let i40 = env.iter().position(|v| *v < 0.01 * p0).unwrap();
    let t_rel = i40 as f32 * 48.0 / SR as f32;
    assert!(
        t_rel > 0.2 && t_rel < 0.4 * 1.5 + lat as f32 / SR as f32,
        "release to -40 dB took {t_rel}"
    );
    assert!(
        env[(0.4 * SR as f32 / 48.0 * 0.1) as usize] > 0.1 * p0,
        "release too abrupt"
    );
    assert_eq!(s.active_voices(), 0, "voice must free itself after release");
}

#[test]
fn events_are_sample_accurate() {
    let mut s = synth(&dry());
    let lat = s.latency_samples();
    s.schedule_at(
        1000,
        Event::NoteOn {
            ch: 0,
            note: 69,
            vel: 127,
        },
    );
    let x = run(&mut s, 4000);
    let first = x.iter().position(|v| v.abs() > 1e-3).unwrap();
    assert!(
        first >= 1000 + lat,
        "sound before the scheduled time: {first}"
    );
    assert!(
        first <= 1000 + lat + 96,
        "note started late: {first} (latency {lat})"
    );
    assert!(x[..1000 + lat].iter().all(|v| v.abs() < 1e-6));
}

#[test]
fn velocity_scales_amplitude() {
    let mut p = dry();
    p.layers[0].set("layer.vel_sens", 1.0);
    let rms = |v: u8| {
        let mut s = synth(&p);
        s.note_on(60, v);
        let x = run(&mut s, SR / 2);
        (x[SR / 8..].iter().map(|a| a * a).sum::<f32>() / (x.len() - SR / 8) as f32).sqrt()
    };
    assert!(rms(120) > 2.0 * rms(30));
}

#[test]
fn voice_stealing_oldest_quietest_released_first() {
    let mk = |mode: &str| {
        let mut p = dry();
        p.set("master.polyphony", 3.0).choose("master.steal", mode);
        p.layers[0].set("amp.r", 8.0).set("layer.vel_sens", 1.0);
        p
    };
    let f = |n: u8| freq_of(n as f32, 440.0);
    let amp = |x: &[f32], n: u8| goertzel(x, f(n));
    // oldest: first note goes
    let mut s = synth(&mk("oldest"));
    for n in [60u8, 64, 67] {
        s.note_on(n, 100);
        run(&mut s, 2000);
    }
    s.note_on(72, 100);
    let x = run(&mut s, 12000);
    let x = &x[4000..];
    assert!(
        amp(x, 60) < 0.05 * amp(x, 64),
        "oldest not stolen: {} vs {}",
        amp(x, 60),
        amp(x, 64)
    );
    assert!(amp(x, 64) > 0.1 && amp(x, 67) > 0.1 && amp(x, 72) > 0.1);
    assert!(s.active_voices() <= 3);
    // quietest: the soft note goes even if it is not the oldest
    let mut s = synth(&mk("quietest"));
    s.note_on(60, 100);
    run(&mut s, 2000);
    s.note_on(64, 20);
    run(&mut s, 2000);
    s.note_on(67, 100);
    run(&mut s, 2000);
    s.note_on(72, 100);
    let x = run(&mut s, 12000);
    let x = &x[4000..];
    assert!(
        amp(x, 64) < 0.05 * amp(x, 60),
        "quietest not stolen: {} vs {}",
        amp(x, 64),
        amp(x, 60)
    );
    assert!(amp(x, 60) > 0.1);
    // released first: the released (still ringing) voice is taken before held ones
    let mut s = synth(&mk("released_first"));
    s.note_on(60, 100);
    run(&mut s, 2000);
    s.note_on(64, 100);
    run(&mut s, 2000);
    s.note_on(67, 100);
    run(&mut s, 2000);
    s.note_off(64);
    run(&mut s, 500);
    s.note_on(72, 100);
    let x = run(&mut s, 12000);
    let x = &x[4000..];
    assert!(
        amp(x, 64) < 0.05 * amp(x, 60),
        "released not stolen first: {} vs {}",
        amp(x, 64),
        amp(x, 60)
    );
    assert!(amp(x, 60) > 0.1 && amp(x, 67) > 0.1);
}

#[test]
fn sixty_four_note_polyphony() {
    let mut p = dry();
    p.layers[0].set("amp.r", 0.5);
    let mut s = synth(&p);
    for n in 0..64u8 {
        s.note_on(30 + n, 90);
    }
    run(&mut s, 4096);
    assert_eq!(s.active_voices(), 64);
    s.all_notes_off();
    run(&mut s, SR);
    assert_eq!(s.active_voices(), 0);
}

#[test]
fn legato_glide_moves_pitch_without_retriggering() {
    let mut p = dry();
    p.layers[0]
        .choose("layer.voice_mode", "legato")
        .set("layer.glide", 0.4)
        .set("amp.a", 1.0)
        .set("a.wave1", 0.0);
    let mut s = synth(&p);
    s.note_on(60, 100);
    run(&mut s, 2 * SR);
    s.note_on(67, 100);
    let x = run(&mut s, 2 * SR);
    // no retrigger: envelope stays high right after the second note
    let env = envelope(&x[..4800], 480);
    assert!(
        env.iter().all(|v| *v > 0.5 * env[0]),
        "envelope restarted: {env:?}"
    );
    // pitch mid-glide is between the two notes, final pitch is the target
    let mid = estimate_f0(&x[4800..4800 + 8192], 200.0, 450.0);
    assert!(
        mid > freq_of(60.0, 440.0) * 1.005 && mid < freq_of(67.0, 440.0) * 1.1,
        "mid {mid}"
    );
    let fin = estimate_f0(&x[SR + SR / 2..SR + SR / 2 + 16384], 300.0, 500.0);
    assert!(cents(fin, freq_of(67.0, 440.0)).abs() < 2.0, "final {fin}");
    assert_eq!(s.active_voices(), 1);
}

#[test]
fn mono_mode_returns_to_held_note() {
    let mut p = dry();
    p.layers[0].choose("layer.voice_mode", "mono");
    let mut s = synth(&p);
    s.note_on(60, 100);
    run(&mut s, 4800);
    s.note_on(67, 100);
    run(&mut s, 4800);
    assert_eq!(s.active_voices(), 1);
    s.note_off(67);
    let x = run(&mut s, SR / 2);
    let f = estimate_f0(&x[SR / 4..SR / 4 + 8192], 200.0, 400.0);
    assert!(cents(f, freq_of(60.0, 440.0)).abs() < 2.0, "{f}");
}

#[test]
fn keyswitches_select_articulations() {
    let mut p = dry();
    p.layers[0].set("amp.a", 0.005).set("amp.s", 1.0);
    let mut s = synth(&p);
    assert_eq!(s.articulation(), 0);
    s.note_on(25, 100); // staccato keyswitch (base 24 + 1)
    s.note_off(25);
    run(&mut s, 2000);
    assert_eq!(s.articulation(), 1);
    assert_eq!(s.active_voices(), 0, "keyswitch must not sound");
    s.note_on(60, 100);
    let x = run(&mut s, SR);
    let env = envelope(&x, 480);
    assert!(env[2] > 0.3, "staccato attack missing");
    assert!(
        *env.last().unwrap() < 0.01,
        "staccato should decay to silence while key is held"
    );
    // back to sustain
    s.note_off(60);
    run(&mut s, SR / 2);
    s.note_on(24, 100);
    s.note_off(24);
    run(&mut s, 1000);
    assert_eq!(s.articulation(), 0);
    s.note_on(60, 100);
    let x = run(&mut s, SR);
    assert!(*envelope(&x, 480).last().unwrap() > 0.5);
}

#[test]
fn cc1_crossfades_dynamic_layers() {
    let mut p = dry();
    p.layers[0]
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.0)
        .set("layer.dyn_hi", 0.3)
        .set("layer.dyn_fade", 0.1);
    let b = p.add_layer("B");
    b.set("a.wave1", 3.0)
        .choose("f1.type", "off")
        .set("layer.send_rev", 0.0)
        .set("layer.transpose", 12.0)
        .set("layer.vel_sens", 0.0);
    b.set("amp.a", 0.001)
        .set("amp.s", 1.0)
        .choose("layer.dyn_src", "cc1")
        .set("layer.dyn_lo", 0.7)
        .set("layer.dyn_hi", 1.0)
        .set("layer.dyn_fade", 0.1);
    let f = freq_of(57.0, 440.0);
    let mut results = Vec::new();
    for cc in [0u8, 127] {
        let mut s = synth(&p);
        s.cc(1, cc);
        run(&mut s, 2000);
        s.note_on(57, 100);
        let x = run(&mut s, SR);
        let x = &x[SR / 2..];
        results.push((goertzel(x, f), goertzel(x, 2.0 * f)));
    }
    assert!(
        results[0].0 > 0.2 && results[0].1 < 0.02,
        "pp: {:?}",
        results[0]
    );
    assert!(
        results[1].1 > 0.2 && results[1].0 < 0.02,
        "ff: {:?}",
        results[1]
    );
    // mid position: both layers are partially audible (crossfade region)
    let mut p2 = p.clone();
    p2.layers[0].set("layer.dyn_hi", 0.6);
    p2.layers[1].set("layer.dyn_lo", 0.4);
    let mut s = synth(&p2);
    s.cc(1, 64);
    run(&mut s, 2000);
    s.note_on(57, 100);
    let x = run(&mut s, SR);
    let x = &x[SR / 2..];
    assert!(goertzel(x, f) > 0.05 && goertzel(x, 2.0 * f) > 0.05);
}

#[test]
fn pitch_bend_range_is_respected() {
    let mut s = synth(&dry());
    s.note_on(69, 100);
    run(&mut s, 4800);
    s.pitch_bend(1.0);
    let x = run(&mut s, SR);
    let f = estimate_f0(&x[SR / 2..SR / 2 + 16384], 400.0, 600.0);
    assert!((cents(f, 440.0) - 200.0).abs() < 2.0, "{}", cents(f, 440.0));
}

#[test]
fn mod_matrix_modwheel_scales_level() {
    let mut p = dry();
    p.layers[0]
        .set("amp.gain", 0.8)
        .modulate("modwheel", "amp.gain", -0.4);
    let rms = |cc: u8| {
        let mut s = synth(&p);
        s.cc(1, cc);
        run(&mut s, 4000);
        s.note_on(60, 100);
        let x = run(&mut s, SR);
        let x = &x[SR / 2..];
        (x.iter().map(|a| a * a).sum::<f32>() / x.len() as f32).sqrt()
    };
    let ratio = rms(127) / rms(0);
    assert!((ratio - 0.5).abs() < 0.08, "ratio {ratio}");
}

#[test]
fn darkness_macro_reduces_brightness() {
    let mut p = dry();
    p.layers[0]
        .set("a.wave1", 0.0)
        .choose("f1.type", "svf_lp")
        .set("f1.cutoff", 8000.0);
    p.map_layer("darkness", None, "f1.cutoff", -0.5);
    let hf = |m: f32| {
        let mut s = synth(&p);
        s.set_macro(2, m);
        run(&mut s, SR / 2);
        s.note_on(48, 100);
        let x = run(&mut s, SR);
        let x = &x[SR / 2..];
        let d: f32 = x.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
        let e: f32 = x.iter().map(|a| a * a).sum();
        d / e
    };
    assert!(hf(1.0) < 0.3 * hf(0.0), "{} vs {}", hf(1.0), hf(0.0));
}

#[test]
fn arpeggiator_is_tempo_exact() {
    let mut p = dry();
    p.choose("arp.mode_on", "arp")
        .set("arp.rate", 3.0)
        .set("arp.gate", 0.5)
        .set("master.bpm", 120.0)
        .choose("arp.pattern", "up");
    p.layers[0].set("amp.a", 0.001).set("amp.r", 0.01);
    let mut s = synth(&p);
    s.note_on(60, 100);
    s.note_on(64, 100);
    s.note_on(67, 100);
    let x = run(&mut s, SR * 3);
    // onsets: envelope crossing from < 0.02 to > 0.1
    let env = envelope(&x, 16);
    let mut onsets = Vec::new();
    let mut low = true;
    for (i, v) in env.iter().enumerate() {
        if low && *v > 0.1 {
            onsets.push(i * 16);
            low = false;
        } else if *v < 0.02 {
            low = true;
        }
    }
    assert!(
        onsets.len() >= 22 && onsets.len() <= 25,
        "{} onsets",
        onsets.len()
    );
    let step = 60.0 / 120.0 / 4.0 * SR as f32; // 1/16 at 120 bpm
    for w in onsets.windows(2) {
        let d = (w[1] - w[0]) as f32;
        assert!((d - step).abs() < 40.0, "interval {d} vs {step}");
    }
    // pattern is up: the three chord notes cycle in ascending order
    let seg = |k: usize| &x[onsets[k] + 200..onsets[k] + 2400];
    let notes = [60.0, 64.0, 67.0];
    for k in 0..6 {
        let want = notes[k % 3];
        let g = goertzel(seg(k), freq_of(want, 440.0));
        let other = notes
            .iter()
            .filter(|n| **n != want)
            .map(|n| goertzel(seg(k), freq_of(*n, 440.0)))
            .fold(0.0, f32::max);
        assert!(g > 5.0 * other, "step {k}: expected {want}");
    }
}

#[test]
fn pulse_mode_retriggers_whole_chord() {
    let mut p = dry();
    p.choose("arp.mode_on", "pulse")
        .set("arp.rate", 6.0)
        .set("arp.gate", 0.4)
        .set("master.bpm", 120.0);
    p.layers[0].set("amp.r", 0.01);
    let mut s = synth(&p);
    s.note_on(60, 100);
    s.note_on(67, 100);
    let x = run(&mut s, SR);
    let seg = &x[12000 + 600..12000 + 4000];
    assert!(
        goertzel(seg, freq_of(60.0, 440.0)) > 0.05 && goertzel(seg, freq_of(67.0, 440.0)) > 0.05
    );
}

#[test]
fn render_is_deterministic_and_seed_dependent() {
    let p = factory::get("Cavern Whispers").unwrap();
    let render = |seed: u64| {
        let mut s = Synth::new(SynthConfig {
            sample_rate: 48000.0,
            seed,
            ..Default::default()
        });
        s.load_preset(&p);
        s.note_on(48, 100);
        s.note_on(55, 90);
        run(&mut s, SR)
    };
    let a = render(1);
    let b = render(1);
    let c = render(2);
    assert_eq!(a, b, "same seed must give bit-identical output");
    assert_ne!(a, c, "different seed should change noise-based output");
}

#[test]
fn limiter_holds_ceiling_and_output_has_no_dc() {
    let mut p = Preset::new("loud", "Test");
    p.set("master.gain", 2.0)
        .set("master.ceiling", -6.0)
        .set("rev.return", 0.0);
    let l = p.add_layer("L");
    l.set("osc.uni", 8.0)
        .set("a.level2", 1.0)
        .set("layer.level", 2.0)
        .set("amp.a", 0.001)
        .choose("f1.type", "off")
        .set("layer.send_rev", 0.0);
    let mut s = synth(&p);
    for n in [36u8, 40, 43, 48, 52, 55, 60, 64] {
        s.note_on(n, 127);
    }
    let x = run(&mut s, SR * 2);
    let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let ceil = 10f32.powf(-6.0 / 20.0);
    assert!(peak <= ceil + 1e-3, "peak {peak} > ceiling {ceil}");
    assert!(
        peak > 0.4,
        "limiter should be working near the ceiling, peak {peak}"
    );
    // brown-noise patch: DC blocked
    let mut p = dry();
    p.layers[0]
        .set("a.level1", 0.0)
        .set("a.noise", 1.0)
        .choose("a.noise_type", "brown");
    let mut s = synth(&p);
    s.note_on(60, 100);
    let x = run(&mut s, SR * 4);
    let mean = x[SR..].iter().sum::<f32>() / (x.len() - SR) as f32;
    let rms = (x[SR..].iter().map(|a| a * a).sum::<f32>() / (x.len() - SR) as f32).sqrt();
    assert!(mean.abs() < 0.1 * rms.max(1e-3), "dc {mean} rms {rms}");
}

/// Hammer every factory preset with random events and extreme parameter writes; output must
/// stay finite and below the hard ceiling.
#[test]
fn fuzz_all_presets_stay_finite() {
    let mut seed = 0x1234_5678_9abc_def1u64;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    for p in factory::all() {
        let mut s = synth(&p);
        let mut peak = 0.0f32;
        for step in 0..60 {
            match (rnd() * 8.0) as u32 {
                0..=2 => s.note_on((24.0 + rnd() * 80.0) as u8, (1.0 + rnd() * 126.0) as u8),
                3 => s.note_off((24.0 + rnd() * 80.0) as u8),
                4 => s.cc((rnd() * 127.0) as u8, (rnd() * 127.0) as u8),
                5 => s.pitch_bend((rnd() * 2.0 - 1.0) as f32),
                6 => {
                    let i = (rnd() * NL as f64) as usize;
                    let d = &LAYER_PARAMS[i];
                    let v = if rnd() < 0.5 { d.min } else { d.max };
                    s.set_layer_param((rnd() * p.layers.len() as f64) as usize, d.id, v);
                }
                _ => {
                    let i = (rnd() * NG as f64) as usize;
                    let d = &GLOBAL_PARAMS[i];
                    // keep limiter ceiling and polyphony sane; everything else gets extremes
                    if d.id != "master.ceiling" {
                        s.set_global_param(d.id, if rnd() < 0.5 { d.min } else { d.max });
                    }
                }
            }
            let x = run(&mut s, 2400);
            for v in x {
                assert!(v.is_finite(), "{} step {step}: non-finite", p.name);
                peak = peak.max(v.abs());
            }
        }
        assert!(peak <= 1.0, "{}: peak {peak}", p.name);
        let _ = G::MasterGain;
    }
}

/// Regression: a held note that is silent for a while (CC11 at zero) must still be sounding
/// when the controller comes back up. Voices used to be killed after 0.3 s of silence even
/// with the key down.
#[test]
fn held_quiet_voice_survives_silence() {
    let mut s = synth(&dry());
    s.cc(11, 0);
    s.note_on(60, 100);
    let quiet = run(&mut s, SR);
    let qmax = quiet[SR / 2..].iter().fold(0.0f32, |a, v| a.max(v.abs()));
    assert!(qmax < 1e-6, "should be silent: {qmax}");
    assert_eq!(s.active_voices(), 1, "held voice was killed while silent");
    s.cc(11, 127);
    let back = run(&mut s, SR / 4);
    assert!(goertzel(&back[SR / 8..], freq_of(60.0, 440.0)) > 0.1);
    // once released, a silent voice is retired
    s.cc(11, 0);
    s.note_off(60);
    run(&mut s, SR);
    assert_eq!(s.active_voices(), 0);
}

/// Regression: in MPE mode two notes with the same pitch on different channels are distinct:
/// releasing one must not release the other, also on a mono / legato layer.
#[test]
fn mpe_same_note_on_two_channels_mono() {
    for mode in [0.0, 2.0] {
        let mut p = dry();
        p.layers[0].set("layer.voice_mode", mode);
        let mut s = synth(&p);
        s.set_mpe(true);
        s.note_on_ch(1, 60, 100);
        s.note_on_ch(2, 60, 100);
        run(&mut s, SR / 10);
        s.note_off_ch(1, 60);
        let x = run(&mut s, SR / 2);
        assert!(
            goertzel(&x[SR / 4..], freq_of(60.0, 440.0)) > 0.1,
            "mode {mode}: note on channel 2 was released with channel 1"
        );
    }
}

/// More than 16 held notes on a mono layer: the newest note keeps sounding and releasing
/// notes falls back through the most recent ones.
#[test]
fn mono_with_more_than_sixteen_held_notes() {
    let mut p = dry();
    p.layers[0].set("layer.voice_mode", 1.0);
    let mut s = synth(&p);
    for k in 0..20u8 {
        s.note_on(40 + k, 100);
        run(&mut s, 256);
    }
    let x = run(&mut s, SR / 4);
    assert!(
        goertzel(&x, freq_of(59.0, 440.0)) > 0.1,
        "newest note sounds"
    );
    s.note_off(59);
    let x = run(&mut s, SR / 2);
    assert!(
        goertzel(&x[SR / 4..], freq_of(58.0, 440.0)) > 0.1,
        "falls back to the previous held note"
    );
    for k in 0..20u8 {
        s.note_off(40 + k);
    }
    run(&mut s, SR);
    assert_eq!(s.active_voices(), 0);
}

/// A4 changes during a note (automation / modulation) retune by ratio, also with a Scala
/// scale loaded (no table rebuild on the audio thread).
#[test]
fn a4_change_retunes_scala_scale_by_ratio() {
    let mut s = synth(&dry());
    let scl = "! 12-tet\n12-tet\n12\n100.\n200.\n300.\n400.\n500.\n600.\n700.\n800.\n900.\n1000.\n1100.\n2/1\n";
    s.set_scala(scl, None).unwrap();
    s.note_on(69, 100);
    run(&mut s, SR / 4);
    s.set_global_param("master.a4", 432.0);
    let x = run(&mut s, SR / 2);
    let f = estimate_f0(&x[SR / 4..], 300.0, 600.0);
    assert!(cents(f, 432.0).abs() < 2.0, "{f}");
}

/// Mod-matrix slots, macro routing and sequencer steps can be edited live through events.
#[test]
fn live_edit_events_apply() {
    use filmsynth_engine::preset::MacroMap;
    let mut s = synth(&dry());
    s.note_on(60, 100);
    let a = run(&mut s, SR / 4);
    // route macro 1 to amp.gain (layer 0) at -100 %
    let gain = layer_param_index("amp.gain").unwrap() as u16;
    s.schedule(
        0,
        Event::SetMacroMap {
            idx: 0,
            map: Some(MacroMap {
                macro_idx: 0,
                layer: 0,
                param: gain,
                amount: -1.0,
            }),
        },
    );
    s.set_macro(0, 1.0);
    let b = run(&mut s, SR);
    let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
    assert!(rms(&b[SR / 2..]) < rms(&a) * 0.05, "macro routing applied");
    // removing the route restores the level
    s.schedule(0, Event::SetMacroMap { idx: 0, map: None });
    let c = run(&mut s, SR / 2);
    assert!(rms(&c[SR / 4..]) > rms(&a) * 0.8);
    // a mod slot: modwheel -> amp.gain at -1
    s.cc(1, 127);
    s.schedule(
        0,
        Event::SetSlot {
            layer: 0,
            slot: 0,
            value: ModSlot {
                src: Src::ModWheel,
                via: Src::None,
                dst: gain,
                amount: -1.0,
                curve: Curve::Linear,
            },
        },
    );
    let d = run(&mut s, SR / 2);
    assert!(rms(&d[SR / 4..]) < rms(&a) * 0.05, "mod slot applied");
    assert_eq!(s.preset().layers[0].slots[0].src, Src::ModWheel);
}

/// LFO and envelope modulation of the filter is applied sample by sample: a fast, deep LFO on
/// the cutoff of a sine must not add the step "zipper" a once-per-block update produces.
#[test]
fn filter_modulation_is_smooth_per_sample() {
    let mut p = dry();
    p.layers[0]
        .choose("f1.type", "svf_lp")
        .set("f1.cutoff", 500.0)
        .set("f1.res", 0.6)
        .set("f1.env", 0.5)
        .set("e2.a", 0.05)
        .set("e2.d", 0.3)
        .set("e2.s", 0.2)
        .set("lfo1.rate", 9.0)
        .modulate("lfo1", "f1.cutoff", 0.35);
    let mut s = synth(&p);
    s.note_on(81, 110);
    let x = run(&mut s, SR);
    let x = &x[SR / 10..];
    // a once-per-block (64 samples = 750 Hz) update modulates the tone at the block rate,
    // which shows up as sidebands at k * 750 Hz +- 880 Hz
    let f0 = goertzel(x, 880.0);
    let side: f32 = (3..12)
        .flat_map(|k| [k as f32 * 750.0 - 880.0, k as f32 * 750.0 + 880.0])
        .map(|f| goertzel(x, f))
        .sum();
    let ratio = side / f0;
    println!("block-rate sidebands {ratio:e}");
    assert!(ratio < 3.0e-4, "block-rate sidebands {ratio:e}");
}

/// Block-rate (64 samples = 750 Hz) sidebands of a 440 Hz harmonic tone, relative to the
/// fundamental: energy at k * 750 + j * 440 Hz, skipping bins near a harmonic.
fn block_sidebands(x: &[f32]) -> f32 {
    let mut side = 0.0;
    for k in 1..14 {
        for j in -6i32..=6 {
            let f = k as f32 * 750.0 + j as f32 * 440.0;
            let off = (f / 440.0 - (f / 440.0).round()).abs() * 440.0;
            if f > 50.0 && f < 20000.0 && off > 60.0 {
                side += goertzel(x, f);
            }
        }
    }
    side / goertzel(x, 440.0)
}

#[test]
fn oscillator_modulation_is_smooth_per_sample() {
    // LFO vibrato on every pitched engine (sine sources) and LFO sweeping the wavetable
    // position between the sine and triangle frames
    // limits sit between the smooth result and the once-per-block stepped one (which
    // measures ~8.7e-5 for vibrato, ~2.3e-6 for the position sweep)
    for (mode, dst, depth, max) in [
        ("analog", "osc.pitch", 0.004, 3.0e-5),
        ("fm", "osc.pitch", 0.004, 3.0e-5),
        ("additive", "osc.pitch", 0.004, 3.0e-5),
        ("wavetable", "osc.pitch", 0.004, 3.0e-5),
        ("wavetable", "wt.pos", 0.15, 1.0e-6),
    ] {
        let mut p = dry();
        p.layers[0]
            .choose("osc.mode", mode)
            .set("osc.uni", 1.0)
            .set("fm.level2", 0.0)
            .set("fm.level3", 0.0)
            .set("fm.level4", 0.0)
            .set("add.partials", 1.0)
            .set("wt.pos", if dst == "wt.pos" { 0.17 } else { 0.0 })
            .set("lfo1.rate", 7.0)
            .modulate("lfo1", dst, depth);
        let mut s = synth(&p);
        s.note_on(69, 110);
        let x = run(&mut s, SR);
        let ratio = block_sidebands(&x[SR / 10..]);
        println!("{mode} {dst}: block-rate sidebands {ratio:e}");
        assert!(ratio < max, "{mode} {dst}: block-rate sidebands {ratio:e}");
    }
}
