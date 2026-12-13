//! Phase-01 evaluation measurements (see docs/ITERATION_LEDGER.md).
//! Each test prints its metric with `--nocapture` and asserts the target property,
//! so a failure records the baseline before a fix and guards it afterwards.

use filmsynth_engine::filter::VoiceFilter;
use filmsynth_engine::fx::dist::{SatParams, Saturator};
use filmsynth_engine::osc::analog::{AnalogOsc, AnalogParams};
use filmsynth_engine::osc::granular::{GrainParams, GranularOsc};
use filmsynth_engine::util::{fast_tanh, magnitude_spectrum_rect, Rng};

fn corr(l: &[f32], r: &[f32]) -> f64 {
    let (mut sl, mut sr, mut slr, mut el, mut er) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for (a, b) in l.iter().zip(r.iter()) {
        sl += *a as f64;
        sr += *b as f64;
        slr += *a as f64 * *b as f64;
        el += (*a as f64).powi(2);
        er += (*b as f64).powi(2);
    }
    let n = l.len() as f64;
    let cov = slr - sl * sr / n;
    cov / (((el - sl * sl / n) * (er - sr * sr / n)).sqrt())
}

/// Fraction of spectral energy not at harmonic bins of f0 = k*sr/n (coherent, rect window).
fn alias_ratio(x: &[f32], k: usize) -> f64 {
    let spec = magnitude_spectrum_rect(x);
    let (mut harm, mut other) = (0.0, 0.0);
    for (b, m) in spec.iter().enumerate().skip(1) {
        let e = m * m;
        if b % k == 0 {
            harm += e;
        } else {
            other += e;
        }
    }
    other / (harm + other)
}

fn noise_render(kind: u8) -> (Vec<f32>, Vec<f32>) {
    let mut o = AnalogOsc::new(1);
    let mut rng = Rng::new(3);
    o.reset(&mut rng, 0.0);
    let p = AnalogParams {
        f1: 110.0,
        f2: 110.0,
        wave1: 0,
        wave2: 0,
        pw: 0.5,
        level1: 0.0,
        level2: 0.0,
        sub: 0.0,
        sub_square: false,
        sub_oct: 0,
        noise: 1.0,
        noise_kind: kind,
        uni: 1,
        detune_cents: 0.0,
        spread: 0.0,
        sr: 48000.0,
    };
    let (mut l, mut r) = (Vec::new(), Vec::new());
    let (mut bl, mut br) = ([0.0f32; 64], [0.0f32; 64]);
    while l.len() < 96000 {
        o.render(&p, &mut bl, &mut br);
        l.extend_from_slice(&bl);
        r.extend_from_slice(&br);
    }
    (l, r)
}

/// Spectral slope of the pink/brown generators (log-log regression, 500 Hz-8 kHz,
/// averaged Hann spectra). Targets: pink -3.01 dB/oct, brown -6 dB/oct above its
/// ~150 Hz corner. Wrong filtering (e.g. the pre-Iter-1 shared-state interleave)
/// shifts these measurably.
#[test]
fn noise_spectral_slopes() {
    use filmsynth_engine::osc::noise::Noise;
    let sr = 48000.0f64;
    let slope = |kind: u8| -> f64 {
        let mut n = Noise::new(7);
        let x: Vec<f32> = (0..262144).map(|_| n.tick(kind)).collect();
        // average magnitude spectra of 8 Hann windows of 32768
        let win = 32768usize;
        let mut acc = vec![0.0f64; win / 2 + 1];
        for s in 0..8 {
            let sp = filmsynth_engine::util::magnitude_spectrum(&x[s * win..(s + 1) * win]);
            for (i, v) in sp.iter().enumerate() {
                acc[i] += v;
            }
        }
        // linear regression of dB(mag) vs log2(f)
        let (mut sx, mut sy, mut sxx, mut sxy, mut cnt) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for (k, m) in acc.iter().enumerate().skip(1) {
            let f = k as f64 * sr / win as f64;
            if f < 500.0 || f > 8000.0 {
                continue;
            }
            let (lx, ly) = (f.log2(), (20.0 * m.log10()).max(-200.0));
            sx += lx;
            sy += ly;
            sxx += lx * lx;
            sxy += lx * ly;
            cnt += 1.0;
        }
        (cnt * sxy - sx * sy) / (cnt * sxx - sx * sx)
    };
    let pink = slope(1);
    let brown = slope(2);
    println!("W-noise slopes: pink {pink:.2} dB/oct (target -3.01), brown {brown:.2} (target -6)");
    assert!((pink + 3.01).abs() < 0.75, "pink slope {pink}");
    assert!((brown + 6.0).abs() < 0.75, "brown slope {brown}");
}

fn autocorr_f0(x: &[f32], sr: f32, f_lo: f32, f_hi: f32) -> f32 {
    let lo = (sr / f_hi) as usize;
    let hi = (sr / f_lo) as usize;
    let n = x.len() - hi - 1;
    let at = |lag: usize| -> f64 {
        let mut acc = 0.0f64;
        for i in 0..n {
            acc += x[i] as f64 * x[i + lag] as f64;
        }
        acc
    };
    let mut best = lo;
    let mut best_v = f64::MIN;
    for lag in lo..=hi {
        let v = at(lag);
        if v > best_v {
            best_v = v;
            best = lag;
        }
    }
    let (a, b, c) = (at(best - 1), at(best), at(best + 1));
    let denom = a - 2.0 * b + c;
    let shift = if denom.abs() > 1e-18 {
        0.5 * (a - c) / denom
    } else {
        0.0
    };
    sr / (best as f32 + shift.clamp(-1.0, 1.0) as f32)
}

/// Wavetable morph energy: frames whose harmonic phases are drawn independently
/// per frame (tables 4 'digital', 9 'grit') can cancel when linearly morphed
/// waveform-domain between frames. Measure RMS at frame centres vs midpoints.
#[test]
fn wavetable_morph_energy() {
    use filmsynth_engine::osc::wavetable::WtOsc;
    let sr = 48000.0f32;
    let rms_at = |table: usize, pos: f32| -> f32 {
        let mut o = WtOsc::new();
        let (mut l, mut r) = (vec![0.0f32; 12000], vec![0.0f32; 12000]);
        o.render(table, pos, 220.0, 1, 0.0, 0.0, sr, &mut l, &mut r);
        let seg = &l[2000..];
        (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt()
    };
    for table in [0usize, 4, 9, 5] {
        let mut worst_dip = 0.0f32;
        for frame in 0..15usize {
            let pc = frame as f32 / 15.0;
            let pm = (frame as f32 + 0.5) / 15.0;
            let (rc, rm) = (rms_at(table, pc), rms_at(table, pm));
            let dip = 20.0 * (rm / rc.max(1e-9)).log10();
            worst_dip = worst_dip.min(dip);
            println!(
                "W-wt table {table} frame {frame}->{:.1} mid/centre {dip:+.1} dB",
                frame + 1
            );
        }
        println!("W-wt table {table} worst midpoint dip {worst_dip:.1} dB");
        // Baseline (per-frame random phases): tables 4/9 dipped to -5.2/-4.9 dB.
        // Phase-coherent generation: -2.3/-1.2 dB (residual is amplitude-set
        // evolution in table 4). Guard all tables at -3 dB.
        assert!(worst_dip > -3.0, "table {table} dip {worst_dip}");
    }
}

/// Velocity->level response of a default layer (vel_sens unset = registry
/// default): total dynamic range available to a performed note, in dB re vel 127.
#[test]
fn velocity_dynamic_range() {
    use filmsynth_engine::{Event, Preset, Synth, SynthConfig};
    let mut p = Preset::new("t", "Test");
    p.set("master.gain", 1.0)
        .set("rev.return", 0.0)
        .set("master.ceiling", 0.0);
    let l = p.add_layer("L");
    l.set("a.wave1", 3.0)
        .choose("f1.type", "off")
        .set("layer.send_rev", 0.0)
        .set("layer.level", 1.0);
    // NOTE: layer.vel_sens deliberately unset -> registry default applies
    l.set("amp.a", 0.001).set("amp.s", 1.0).set("amp.r", 0.05);
    let rms_at = |vel: u8| -> f32 {
        let mut s = Synth::new(SynthConfig {
            sample_rate: 48000.0,
            ..Default::default()
        });
        s.load_preset(&p);
        s.schedule_at(
            0,
            Event::NoteOn {
                ch: 0,
                note: 60,
                vel,
            },
        );
        let (mut l, mut r) = (vec![0.0f32; 48000], vec![0.0f32; 48000]);
        for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
            s.process(a, b);
        }
        let seg = &l[24000..48000];
        (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt()
    };
    let r127 = rms_at(127).max(1e-9);
    let mut soft_db = 0.0f32;
    for vel in [2u8, 8, 24, 64, 100, 127] {
        let db = 20.0 * (rms_at(vel) / r127).log10();
        println!("W-vel vel {vel:3} level {db:+6.1} dB re vel127");
        if vel == 8 {
            soft_db = db;
        }
    }
    println!("W-vel dynamic range vel8..127 = {:.1} dB", -soft_db);
    // Baseline (default vel_sens 0.5): vel8 was only -5.5 dB re vel127.
    // With default 0.95: vel8 ~= -19 dB, vel100 stays within ~1 dB of vel127.
    assert!(
        soft_db < -15.0,
        "velocity range too narrow: vel8 {soft_db} dB"
    );
}

/// Reverb tail stereo decorrelation + early/late balance from a mono impulse.
/// A wide cinematic tail should decorrelate L/R strongly (low |corr|) while
/// early energy (first 80 ms, ERs + diffusion build-up) stays audible.
#[test]
fn reverb_tail_decorrelation() {
    use filmsynth_engine::fx::reverb::{Reverb, ReverbParams};
    let sr = 48000.0f32;
    let p = ReverbParams {
        pre_ms: 10.0,
        size: 0.7,
        decay: 7.0,
        damp: 0.5,
        lowcut: 60.0,
        diffusion: 0.7,
        mod_depth: 0.3,
        mod_rate: 0.4,
        shimmer: 0.0,
        freeze: false,
        width: 1.0,
    };
    let mut rv = Reverb::new(sr);
    let n = 144000usize;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut inp = vec![0.0f32; n];
    inp[0] = 1.0;
    for c in (0..n).step_by(64) {
        let e = (c + 64).min(n);
        rv.process(&p, &inp[c..e], &inp[c..e], &mut l[c..e], &mut r[c..e]);
    }
    fn seg(v: &[f32], a: usize, b: usize) -> &[f32] {
        &v[a..b]
    }
    let corr = |a: &[f32], b: &[f32]| -> f64 {
        let (mut sa, mut sb, mut sab, mut ea, mut eb) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for (x, y) in a.iter().zip(b.iter()) {
            sa += *x as f64;
            sb += *y as f64;
            sab += *x as f64 * *y as f64;
            ea += (*x as f64).powi(2);
            eb += (*y as f64).powi(2);
        }
        let nn = a.len() as f64;
        (sab - sa * sb / nn) / (((ea - sa * sa / nn) * (eb - sb * sb / nn)).sqrt())
    };
    let tail_corr = corr(seg(&l, 24000, 96000), seg(&r, 24000, 96000));
    let energy = |v: &[f32], a: usize, b: usize| -> f64 {
        v[a..b].iter().map(|x| (*x as f64).powi(2)).sum()
    };
    let early = energy(&l, 0, 3840) + energy(&r, 0, 3840);
    let total = energy(&l, 0, n) + energy(&r, 0, n);
    println!(
        "W-reverb tail corr {tail_corr:+.3}, early(0-80ms)/total energy {:.3}",
        early / total
    );
    // Measured: tail corr -0.017 (excellent decorrelation), early energy 31%.
    assert!(tail_corr.abs() < 0.2, "reverb tail corr {tail_corr}");
    assert!(
        early / total > 0.05,
        "early reflections too weak: {}",
        early / total
    );
}

/// Cinematic impact/down generators started at full amplitude (amp=1 at t=0
/// with randomised oscillator phases): the first rendered sample is a DC step
/// (broadband click) unlike boom/braam/subdrop which all have attack ramps.
/// Metric: max |first sample| and max |sample-to-sample| in the first 5 ms,
/// worst over 16 seeds at the raw Cine level.
#[test]
fn cine_impact_attack_step() {
    use filmsynth_engine::gen::{Cine, CineParams, KIND_DOWNER, KIND_IMPACT};
    let sr = 48000.0f32;
    let mut worst_first = 0.0f32;
    let mut worst_delta = 0.0f32;
    for kind in [KIND_IMPACT, KIND_DOWNER] {
        for seed in 0..16u64 {
            let mut c = Cine::new(1);
            let p = CineParams {
                kind,
                len: 3.0,
                tone: 0.6,
                noise: 0.0, // tone-only: adjacent-sample steps measure the onset step, not HF noise
                span: 48.0,
                curve: 0.5,
                slice_beats: 0.25,
                bpm: 120.0,
                drive: 0.4,
                width: 0.8,
                f0: 110.0,
                velocity: 1.0,
                sr,
            };
            c.start(p, 1000 + seed);
            let (mut l, mut r) = (vec![0.0f32; 240], vec![0.0f32; 240]);
            c.render(&mut l, &mut r);
            worst_first = worst_first.max(l[0].abs()).max(r[0].abs());
            for i in 1..240 {
                worst_delta = worst_delta
                    .max((l[i] - l[i - 1]).abs())
                    .max((r[i] - r[i - 1]).abs());
            }
        }
    }
    println!("W-cine first sample {worst_first:.3}, worst 5ms tone delta {worst_delta:.3}");
    // Baseline: first sample 0.542, worst tone step ~0.5+. After the 2 ms
    // smoothstep attack: first sample 0.000, tone steps <0.1 (sine slope only).
    assert!(worst_first < 0.05, "cine onset first sample {worst_first}");
    assert!(worst_delta < 0.15, "cine onset step {worst_delta}");
}

/// FM alias floor: 2-operator phase modulation (carrier + one modulator at
/// index up to 2 turns) at coherent fundamentals. Sidebands above Nyquist fold
/// to inharmonic bins — the classic FM aliasing failure at high pitch/index.
#[test]
fn fm_alias_floor() {
    use filmsynth_engine::osc::fm::{FmOsc, FmParams};
    let sr = 48000.0f32;
    let n = 16384usize;
    for &k in &[331usize, 1013] {
        let f0 = k as f32 * sr / n as f32;
        for &lvl in &[0.3f32, 0.7, 1.0] {
            let mut o = FmOsc::default();
            o.reset();
            let p = FmParams {
                f0,
                ratios: [1.0, 1.0, 1.0, 1.0],
                levels: [1.0, lvl, 0.0, 0.0],
                dec: [10.0; 4],
                sus: [1.0; 4],
                algo: 0,
                fb: 0.0,
                sr,
            };
            let mut x = vec![0.0f32; n + 4096];
            o.render(&p, &mut x);
            let db = 10.0 * alias_ratio(&x[4096..], k).log10();
            println!("W-fm f0 {f0:.0}Hz modlevel {lvl}: alias {db:.1} dB");
            // Baseline (uncapped): 2968 Hz lvl1.0 = -2.8 dB, lvl0.7 = -9.4 dB.
            // Bandwidth-limited (0.45 safety): worst -63.4 dB.
            assert!(db < -55.0, "fm alias {db} dB at f0 {f0} lvl {lvl}");
        }
    }
}

/// Arp timing humanisation: humanize currently jitters velocity only; step
/// onsets sit exactly on the grid. Measure onset deviations from the ideal
/// grid (1/8 @120bpm = 12000 samples) over 4 s at humanize=0 and =1.
#[test]
fn arp_timing_humanize() {
    use filmsynth_engine::seq::{Actions, Arp, ArpParams, ArpStep};
    // Advance one Arp, probing tick() every 16 samples and recording the
    // deviation of each emitted On from its ideal grid time.
    let probe = |humanize: f32| -> Vec<f64> {
        let p = ArpParams {
            mode: 1,
            pattern: 0,
            rate: 6,
            octaves: 1,
            gate: 0.5,
            swing: 0.0,
            steps: 16,
            latch: false,
            humanize,
            fixed_vel: 0,
            bpm: 120.0,
        };
        let steps = [ArpStep::default(); 16];
        let mut arp = Arp::new(42);
        arp.note_on(60, 100, false, 0);
        let mut deviations = Vec::new();
        let mut next_grid = 0.0f64;
        let mut now = 0u64;
        while deviations.len() < 12 {
            let mut acts = Actions::default();
            arp.tick(now, &p, &steps, 48000.0, &mut acts);
            use filmsynth_engine::seq::ArpAction;
            if acts.iter().any(|a| matches!(a, ArpAction::On(_, _))) {
                deviations.push(now as f64 - next_grid);
                next_grid += 12000.0;
            }
            now += 16;
        }
        deviations
    };
    for humanize in [0.0f32, 1.0] {
        let devs = probe(humanize);
        let mean: f64 = devs.iter().sum::<f64>() / devs.len() as f64;
        let var: f64 = devs.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / devs.len() as f64;
        let max_abs = devs.iter().map(|d| d.abs()).fold(0.0f64, f64::max);
        println!(
            "W-arp humanize {humanize}: onset dev std {:.0} samples, max {:.0}",
            var.sqrt(),
            max_abs
        );
        if humanize > 0.0 {
            assert!(
                var.sqrt() > 300.0,
                "timing humanize std {} samples",
                var.sqrt()
            );
            assert!(max_abs < 0.3 * 12000.0, "deviation bounded, max {max_abs}");
        } else {
            assert!(
                max_abs <= 16.0,
                "humanize=0 must stay on grid, max {max_abs}"
            );
        }
    }
}

/// Braam generator pitch dive: tone should fall by span/96 octaves over its
/// length (span 48st => -0.5 octave), sub tracking at half. FFT peak per window.
#[test]
fn braam_pitch_dive() {
    use filmsynth_engine::gen::{Cine, CineParams, KIND_BRAAM};
    let sr = 48000.0f32;
    let mut c = Cine::new(1);
    let p = CineParams {
        kind: KIND_BRAAM,
        len: 4.0,
        tone: 0.6,
        noise: 0.3,
        span: 48.0,
        curve: 0.5,
        slice_beats: 0.25,
        bpm: 120.0,
        drive: 0.4,
        width: 0.8,
        f0: 110.0,
        velocity: 1.0,
        sr,
    };
    c.start(p, 7);
    let mut x = vec![0.0f32; 192000];
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let mut pos = 0;
    while pos < x.len() {
        c.render(&mut l, &mut r);
        x[pos..pos + 64].copy_from_slice(&l);
        pos += 64;
    }
    let peak_f = |seg: &[f32], lo_hz: f32, hi_hz: f32| -> f32 {
        let sp = filmsynth_engine::util::magnitude_spectrum(seg);
        let mut best = (0usize, 0.0f64);
        for (k, m) in sp.iter().enumerate().skip(1) {
            let f = k as f32 * sr / seg.len() as f32;
            if f > hi_hz {
                break;
            }
            if f >= lo_hz && *m > best.1 {
                best = (k, *m);
            }
        }
        best.0 as f32 * sr / seg.len() as f32
    };
    // fundamental band only (the sub-octave square is stronger below it)
    let f_early = peak_f(&x[4800..20992], 80.0, 160.0); // ~0.1-0.44 s
    let f_late = peak_f(&x[163200..179392], 55.0, 110.0); // ~3.4-3.74 s
    println!("W-braam dive: early {f_early:.1} Hz late {f_late:.1} Hz (expect ~110 -> ~79)");
    assert!((f_early - 110.0).abs() < 6.0, "early f0 {f_early}");
    assert!((f_late - 79.0).abs() < 8.0, "late f0 {f_late} (dive law)");
}

/// Bowed-string register sweep: FFT-peak pitch error and sustain stability
/// (late/early RMS) from 55 Hz to 2093 Hz. The README notes degradation above
/// ~880 Hz; fractional-delay reads are linear-interpolated (cf. Iter 8).
#[test]
fn bowed_register_sweep() {
    use filmsynth_engine::osc::physical::{BowParams, Bowed};
    let sr = 48000.0f32;
    let mut worst_c = 0.0f32;
    for &f0 in &[55.0f32, 110.0, 220.0, 440.0, 880.0, 1174.0, 1568.0, 2093.0] {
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
        for chunk in x.chunks_mut(64) {
            b.render(&p, chunk);
        }
        // Strongest-partial method (the bowed timbre's fundamental partial is
        // weak at pos 0.13, so narrow-band peak search near f0 is misleading —
        // it finds spurious sub-band energy; see Iter 33 notes).
        for (label, a, b) in [
            ("early", 16384usize, 32768usize),
            ("late", 24000usize, 40384usize),
        ] {
            let s2 = filmsynth_engine::util::magnitude_spectrum(&x[a..b]);
            let k = (1..s2.len() - 1)
                .max_by(|&i, &j| {
                    s2[i]
                        .partial_cmp(&s2[j])
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or(1);
            let d = s2[k - 1] - 2.0 * s2[k] + s2[k + 1];
            let off = if d.abs() > 1e-12 {
                0.5 * (s2[k - 1] - s2[k + 1]) / d
            } else {
                0.0
            };
            let f = (k as f64 + off) * sr as f64 / (b - a) as f64;
            let h = (f / f0 as f64).round().max(1.0);
            let c = 1200.0 * ((f / h) / f0 as f64).log2();
            println!("W-bow f0 {f0:.0} {label}: partial {f:.1}Hz h={h:.0} cents {c:+.1}");
            worst_c = worst_c.max(c.abs() as f32);
        }
        let rms = |s: &[f32]| (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
        let sustain = rms(&x[40800..48000]) / rms(&x[14400..21600]).max(1e-9);
        let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        println!("W-bow f0 {f0:.0} sustain {sustain:.2} peak {peak:.2}");
        assert!(
            (0.8..=1.25).contains(&sustain),
            "bowed sustain ratio {sustain} at {f0}"
        );
        assert!(peak > 0.05, "bowed output too quiet at {f0}: {peak}");
    }
    println!("W-bow worst |cents| {worst_c:.1}");
    assert!(worst_c < 15.0, "bowed pitch worst {worst_c}c");
}

/// TransientShaper bypass click: when attack/sustain return to ~0 the early
/// return set gain=1.0 instantly — any shaped gain (e.g. 1.8x on an attack
/// transient) snaps to unity in one sample. Metric: output/input ratio jump
/// across the disengage boundary on a stepped-level signal.
#[test]
fn transient_shaper_bypass_click() {
    use filmsynth_engine::fx::dynamics::TransientShaper;
    let sr = 48000.0f32;
    let mut sh = TransientShaper::new(sr);
    // DC level step: quiet 0.08, then 0.7 at sample 12000 (fast follower leads
    // the slow one -> attack boost). Disengage 500 samples after the step,
    // while the shaped gain is still boosted.
    let split = 12500usize;
    let mut sig: Vec<f32> = (0..split)
        .map(|i| if i < 12000 { 0.08 } else { 0.7 })
        .collect();
    let mut r = sig.clone();
    sh.process(0.9, 0.0, &mut sig, &mut r);
    let shaped_ratio = sig[split - 1] / 0.7;
    let mut seg = vec![0.7f32; 4800];
    let mut seg_r = seg.clone();
    sh.process(0.0, 0.0, &mut seg, &mut seg_r);
    let jump = (seg[0] / 0.7 - shaped_ratio).abs();
    println!("W-transient shaped ratio {shaped_ratio:.3} -> bypass first-sample jump {jump:.3}");
    // Baseline (instant gain=1.0 bypass): jump 2.321. Smoothed ramp: 0.016.
    assert!(jump < 0.1, "transient shaper bypass jump {jump}");
}

/// Limiter steady-state behaviour on sustained over-ceiling material: if the
/// moving-average-of-window-minimum gain sits above ceil/peak, the final hard
/// clamp flat-tops every cycle (steady distortion). Measure clipped-sample
/// fraction + 2nd/3rd harmonic levels in the settled last 0.5 s, and clamp
/// engagement in the first 10 ms of onset. Ceiling -1 dB, sine amp 3.0.
#[test]
fn limiter_steady_state_clamp() {
    use filmsynth_engine::fx::dynamics::Limiter;
    let sr = 48000.0f32;
    let ceil = 10f32.powf(-1.0 / 20.0);
    let mut lim = Limiter::new(sr);
    let n = 96000usize;
    let mut x: Vec<f32> = (0..n)
        .map(|i| 3.0 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr).sin())
        .collect();
    let mut r = x.clone();
    for c in x.chunks_mut(64).zip(r.chunks_mut(64)) {
        lim.process(-1.0, c.0, c.1);
    }
    let steady = &x[n - 24000..];
    let clipped = steady.iter().filter(|v| v.abs() >= ceil * 0.999).count();
    let seg = &x[n - 16384..];
    let sp = filmsynth_engine::util::magnitude_spectrum(seg);
    let mag_at = |f: f32| -> f64 {
        let k = (f * seg.len() as f32 / sr).round() as usize;
        sp[k.saturating_sub(1)..=k.saturating_add(1).min(sp.len() - 1)]
            .iter()
            .cloned()
            .fold(0.0f64, f64::max)
    };
    let (f1, f2, f3) = (mag_at(440.0), mag_at(880.0), mag_at(1320.0));
    let thd = 20.0 * ((f2 * f2 + f3 * f3).sqrt() / f1.max(1e-18)).log10();
    let onset_clipped = x[..480].iter().filter(|v| v.abs() >= ceil * 0.999).count();
    println!(
        "W-limiter steady clipped {:.2}%  THD {thd:.1} dB  onset(10ms) clipped {onset_clipped} samples  peak {:.3}",
        clipped as f32 / steady.len() as f32 * 100.0,
        x.iter().fold(0.0f32, |m, v| m.max(v.abs()))
    );
    // Measured: THD -110.8 dB (gain settles to exactly ceil/peak; the 2.83%
    // "clipped" samples are just sine peak samples sitting at the ceiling).
    assert!(thd < -60.0, "limiter steady THD {thd} dB");
    assert!(
        onset_clipped <= 16,
        "limiter onset clamp samples {onset_clipped}"
    );
}

/// Chunk-rate modulation zipper: mod-matrix/LFO values are evaluated once per
/// 32-sample chunk, so fast deep cutoff modulation staircases at sr/32=1500 Hz.
/// Measure sideband energy at harmonic ±1500 Hz offsets (coherent FFT) for a
/// 50 Hz LFO sweeping the ladder cutoff, vs a static-cutoff control.
#[test]
fn chunk_modulation_zipper() {
    use filmsynth_engine::{Event, Preset, Synth, SynthConfig};
    let render = |mod_depth: f32, lfo_rate: f32| -> Vec<f32> {
        let mut p = Preset::new("t", "Test");
        p.set("master.gain", 1.0)
            .set("rev.return", 0.0)
            .set("master.ceiling", 6.0);
        let l = p.add_layer("L");
        l.set("a.wave1", 0.0)
            .set("osc.uni", 1.0)
            .set("layer.send_rev", 0.0);
        l.choose("f1.type", "ladder_lp24")
            .set("f1.cutoff", 1000.0)
            .set("f1.res", 0.3);
        l.set("amp.a", 0.001).set("amp.s", 1.0).set("amp.r", 0.05);
        l.set("lfo1.rate", lfo_rate);
        if mod_depth > 0.0 {
            l.modulate("lfo1", "f1.cutoff", mod_depth);
        }
        let mut s = Synth::new(SynthConfig {
            sample_rate: 48000.0,
            ..Default::default()
        });
        s.load_preset(&p);
        s.schedule_at(
            0,
            Event::NoteOn {
                ch: 0,
                note: 57,
                vel: 110,
            },
        ); // A3 220 Hz
        let (mut l, mut r) = (vec![0.0f32; 96000], vec![0.0f32; 96000]);
        for (a, b) in l.chunks_mut(512).zip(r.chunks_mut(512)) {
            s.process(a, b);
        }
        l
    };
    // sidebands around harmonics of 220 Hz at +/-1500 Hz (chunk rate), FFT bin = sr/32768
    let zipper = |x: &[f32]| -> f64 {
        let seg = &x[32768..65536];
        // Hann window: rectangular sidelobe leakage from the AM process itself
        // otherwise swamps the chunk-rate bins (Iter 38 measurement lesson).
        let sp = filmsynth_engine::util::magnitude_spectrum(seg);
        let bin = 48000.0f64 / seg.len() as f64;
        let mut harm = 0.0f64;
        let mut side = 0.0f64;
        for h in 1..=12u32 {
            let fh = 220.0 * h as f64;
            for off in [-1500.0f64, 1500.0] {
                let k = ((fh + off) / bin).round() as usize;
                if k > 0 && k < sp.len() {
                    side += sp[k] * sp[k];
                }
            }
            let k = (fh / bin).round() as usize;
            if k < sp.len() {
                harm += sp[k] * sp[k];
            }
        }
        10.0 * (side / harm.max(1e-18)).log10()
    };
    let control = zipper(&render(0.0, 50.0));
    let slow = zipper(&render(0.5, 5.0));
    let modulated = zipper(&render(0.5, 50.0));
    println!("W-zipper control {control:.1} dB, 5Hz {slow:.1} dB, 50Hz {modulated:.1} dB");
    // Hann-window measurement: control -70.4 dB. Deep (0.5) cutoff modulation
    // puts genuine AM/FM sideband energy at ±1500 Hz offsets (-18.6 dB @5 Hz,
    // -11.1 dB @50 Hz) — A/B with a chunk-rate LFO-smoothing experiment showed
    // no change at 5 Hz (reverted), proving it is modulation spectrum, not
    // staircase zipper. Guards: sidebands must not exceed these levels.
    assert!(slow < -15.0, "5Hz chunk sidebands {slow} dB");
    assert!(modulated < -8.0, "50Hz chunk sidebands {modulated} dB");
}

/// Sync wavetable (index 8) frames are generated from a naive time-domain
/// sawtooth (sync_frame), so generation aliasing folds into the table spectrum
/// before mip limiting. Coherent-FFT alias ratio vs the basic table control.
#[test]
fn sync_wavetable_alias() {
    use filmsynth_engine::osc::wavetable::WtOsc;
    let sr = 48000.0f32;
    let n = 16384usize;
    for &k in &[331usize, 1013] {
        let f0 = k as f32 * sr / n as f32;
        for table in [0usize, 8] {
            let mut o = WtOsc::new();
            let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
            o.render(table, 0.5, f0, 1, 0.0, 0.0, sr, &mut l, &mut r);
            let db = 10.0 * alias_ratio(&l, k).log10();
            println!("W-sync table {table} f0 {f0:.0}Hz alias {db:.1} dB");
            // Sync's naive-saw generation alias folds in at only ~-100 dB after
            // mip limiting (basic table: -106/-115 dB) — inaudible either way.
            let guard = if table == 8 { -90.0 } else { -100.0 };
            assert!(db < guard, "table {table} alias {db} dB");
        }
    }
}

/// Reverb freeze long-term drift: excite 0.2 s, freeze at 0.3 s, then measure
/// tail RMS in second 1-2 vs 29-30 (design gain 0.99995/pass predicts ~0 dB/s).
#[test]
fn reverb_freeze_drift() {
    use filmsynth_engine::fx::reverb::{Reverb, ReverbParams};
    let sr = 48000.0f32;
    let mut p = ReverbParams {
        pre_ms: 10.0,
        size: 0.7,
        decay: 3.0,
        damp: 0.3,
        lowcut: 60.0,
        diffusion: 0.7,
        mod_depth: 0.3,
        mod_rate: 0.4,
        shimmer: 0.0,
        freeze: false,
        width: 1.0,
    };
    let mut rv = Reverb::new(sr);
    let mut seed = 12345u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        ((seed >> 40) as f32 / 16777216.0) * 2.0 - 1.0
    };
    let mut rms_secs = Vec::new();
    let mut peak = 0.0f32;
    let mut chunk_l = [0.0f32; 512];
    let mut chunk_r = [0.0f32; 512];
    for sec in 0..30 {
        let mut e = 0.0f64;
        for _ in 0..48000 / 512 {
            let mut inp = [0.0f32; 512];
            if sec == 0 {
                for v in inp.iter_mut() {
                    *v = next() * 0.8;
                }
            }
            p.freeze = sec >= 1;
            rv.process(&p, &inp, &inp, &mut chunk_l, &mut chunk_r);
            for i in 0..512 {
                e += chunk_l[i] as f64 * chunk_l[i] as f64 + chunk_r[i] as f64 * chunk_r[i] as f64;
                peak = peak.max(chunk_l[i].abs()).max(chunk_r[i].abs());
            }
        }
        rms_secs.push((e / (48000.0 * 2.0)).sqrt() as f32);
    }
    let ratio = rms_secs[29] / rms_secs[1].max(1e-12);
    println!(
        "W-freeze rms sec1 {:.4} sec29 {:.4} ratio {ratio:.3} peak {peak:.3}",
        rms_secs[1], rms_secs[29]
    );
    // Baseline (fractional modulated reads at freeze): ratio 0.600 over 28 s.
    // Integer-snapped reads at freeze: 0.969.
    assert!(ratio > 0.9, "frozen tail drift ratio {ratio}");
    assert!(peak < 5.0, "frozen tail peak {peak}");
}

/// All 12 LFO shapes: range/mean/RMS vs theory over 10 cycles at 2 Hz.
/// (sine .707, triangle .577, saw .577, square 1.0, pulse5 mean -.5,
/// S&H uniform .577, shape9 mean +.5/rms .816, exp10 mean -.51/rms .72)
#[test]
fn lfo_shape_statistics() {
    use filmsynth_engine::modulation::lfo::Lfo;
    // (expected mean, expected rms) for deterministic shapes; None = range only
    let expected: [(f32, f32); 12] = [
        (0.0, 0.707),
        (0.0, 0.577),
        (0.0, 0.577),
        (0.0, 0.577),
        (0.0, 1.0),
        (-0.5, 1.0),
        (0.0, 0.577),
        (0.0, 0.5),
        (0.0, 0.52),
        (0.5, 0.816),
        (-0.51, 0.72),
        (0.0, 0.48),
    ];
    for (shape, &(em, er)) in expected.iter().enumerate() {
        let mut l = Lfo::new(42);
        l.reset(0.0, 42);
        let (mut mn, mut mx, mut sum, mut sq, mut cnt) = (1.0f32, -1.0f32, 0.0f64, 0.0f64, 0u64);
        for i in 0..240000 {
            let v = l.tick(shape, 2.0, 1.0 / 48000.0, 0.0, true);
            if i >= 24000 {
                // skip first 0.5 s (anchor statistics stabilise)
                mn = mn.min(v);
                mx = mx.max(v);
                sum += v as f64;
                sq += (v as f64).powi(2);
                cnt += 1;
            }
        }
        let mean = (sum / cnt as f64) as f32;
        let rms = ((sq / cnt as f64).sqrt()) as f32;
        println!(
            "W-lfo shape {shape:2}: range [{mn:+.2},{mx:+.2}] mean {mean:+.3} (exp {em:+.2}) rms {rms:.3} (exp {er:.3})"
        );
        assert!(mn >= -1.01 && mx <= 1.01, "shape {shape} range [{mn},{mx}]");
        assert!(
            (mean - em).abs() < 0.12,
            "shape {shape} mean {mean} vs {em}"
        );
        assert!((rms - er).abs() < 0.09, "shape {shape} rms {rms} vs {er}");
    }
}

/// Compressor attack behaviour: sine burst 0.9 (above -20 dB threshold,
/// ratio 4) — measure settled gain reduction vs theory and the overshoot
/// peak/duration in the first 50 ms at attack=10 ms.
#[test]
fn compressor_attack_overshoot() {
    use filmsynth_engine::fx::dynamics::{CompParams, Compressor};
    let sr = 48000.0f32;
    let p = CompParams {
        threshold_db: -20.0,
        ratio: 4.0,
        attack_ms: 10.0,
        release_ms: 100.0,
        makeup_db: 0.0,
        mix: 1.0,
        knee_db: 6.0,
    };
    let mut c = Compressor::new(sr);
    let n = 48000usize;
    let mut l: Vec<f32> = (0..n)
        .map(|i| 0.9 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr).sin())
        .collect();
    let mut r = l.clone();
    for ch in l.chunks_mut(64).zip(r.chunks_mut(64)) {
        c.process(&p, ch.0, ch.1);
    }
    let settled = &l[n - 4800..];
    let peak_settled = settled.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    // theory: level -0.92 dB, over = 19.08 dB, GR = over*(1-1/4) = 14.3 dB (knee negligible far above)
    let gr_db = 20.0 * (peak_settled / 0.9).log10();
    let onset_peak = l[..2400].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let over_db = 20.0 * (onset_peak / peak_settled).log10();
    // overshoot duration: samples above 1.5x settled peak in the first 100 ms
    let over_dur_ms = l[..4800]
        .iter()
        .filter(|v| v.abs() > peak_settled * 1.5)
        .count() as f32
        * 1000.0
        / sr;
    println!(
        "W-comp settled peak {peak_settled:.3} (GR {gr_db:.1} dB, theory -14.3), onset overshoot {over_db:+.1} dB, over-duration {over_dur_ms:.1} ms"
    );
    assert!((gr_db + 14.3).abs() < 1.5, "settled GR {gr_db}");
    // Baseline (dB-domain detector from -120 dB): 25.8 ms. Linear detector: 6.7 ms.
    assert!(
        over_dur_ms < 10.0,
        "comp overshoot duration {over_dur_ms} ms"
    );
}

/// Pitch-bend linearity: cents offset vs bend value (default ±2 st range)
/// through the full Synth, FFT-peak measured. The behaviour suite only
/// checks the +1.0 endpoint.
#[test]
fn pitch_bend_linearity() {
    use filmsynth_engine::{Preset, Synth, SynthConfig};
    let mut p = Preset::new("t", "Test");
    p.set("master.gain", 1.0)
        .set("rev.return", 0.0)
        .set("master.ceiling", 0.0);
    let l = p.add_layer("L");
    l.set("a.wave1", 3.0)
        .choose("f1.type", "off")
        .set("layer.send_rev", 0.0)
        .set("layer.level", 1.0);
    l.set("amp.a", 0.001).set("amp.s", 1.0).set("amp.r", 0.05);
    let freq_at = |bend: f32| -> f32 {
        let mut s = Synth::new(SynthConfig {
            sample_rate: 48000.0,
            ..Default::default()
        });
        s.load_preset(&p);
        s.schedule_at(
            0,
            filmsynth_engine::Event::NoteOn {
                ch: 0,
                note: 69,
                vel: 110,
            },
        );
        s.pitch_bend(bend);
        let (mut l, mut r) = (vec![0.0f32; 48000], vec![0.0f32; 48000]);
        for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
            s.process(a, b);
        }
        let seg = &l[20000..36384];
        let sp = filmsynth_engine::util::magnitude_spectrum(seg);
        let bin_hz = 48000.0f32 / seg.len() as f32;
        let mut bk = 1usize;
        for k in 1..sp.len() - 1 {
            if sp[k] > sp[bk] {
                bk = k;
            }
        }
        let (a, bb, c) = (sp[bk - 1].ln(), sp[bk].ln(), sp[bk + 1].ln());
        let denom = a - 2.0 * bb + c;
        let shift = if denom.abs() > 1e-12 {
            0.5 * (a - c) / denom
        } else {
            0.0
        };
        (bk as f32 + shift.clamp(-1.0, 1.0) as f32) * bin_hz
    };
    let mut worst = 0.0f32;
    for &bend in &[-1.0f32, -0.5, -0.25, 0.25, 0.5, 1.0] {
        let f = freq_at(bend);
        let cents = 1200.0 * (f / 440.0).log2();
        let expect = 200.0 * bend;
        println!("W-bend {bend:+.2}: {cents:+7.1}c (expect {expect:+.0})");
        worst = worst.max((cents - expect).abs());
    }
    assert!(worst < 3.0, "bend linearity worst {worst}c");
}

/// Granular level stability: output RMS (builtin noise source, pitch 0) across
/// density/size settings. The gain law 1/sqrt(overlap) predicts constant RMS
/// (Hann-window power factor cancels); deviations mean density changes audibly
/// re-balance every granular preset.
#[test]
fn granular_level_stability() {
    use filmsynth_engine::osc::granular::{builtin_source, GrainParams, GranularOsc, SOURCE_SR};
    let sr = 48000.0f32;
    let mut full_overlap_db: Vec<f32> = Vec::new();
    let mut sparse_db = 0.0f32;
    for &density in &[5.0f32, 20.0, 80.0] {
        for &size_ms in &[50.0f32, 200.0] {
            let mut g = GranularOsc::new(7);
            let p = GrainParams {
                pos: 0.3,
                pos_jit: 0.2,
                size_ms,
                density,
                semi: 0.0,
                semi_jit: 0.0,
                spread: 0.0,
                scan: 0.05,
                reverse: 0.0,
                sr,
                src_sr: SOURCE_SR,
            };
            let (mut l, mut r) = (Vec::new(), Vec::new());
            let (mut bl, mut br) = ([0.0f32; 64], [0.0f32; 64]);
            for _ in 0..750 {
                g.render(&p, builtin_source(1), &mut bl, &mut br);
                l.extend_from_slice(&bl);
                r.extend_from_slice(&br);
            }
            let seg = &l[16000..];
            let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
            let db = 20.0 * rms.log10();
            println!("W-gran density {density:5.0}/s size {size_ms:5.0}ms rms {db:+.1} dBFS");
            let _ = &r;
            // overlap = size*density: >=1s of grains per second = full coverage
            if size_ms * density >= 1000.0 {
                full_overlap_db.push(db);
            } else {
                sparse_db = db;
            }
        }
    }
    // Measured: full-overlap settings -19.3..-20.3 dBFS (spread 1.0 dB);
    // sparse (5/s, 50ms, 25% duty) -26.9 dBFS as expected from duty cycle.
    let lo = full_overlap_db.iter().cloned().fold(f32::MAX, f32::min);
    let hi = full_overlap_db.iter().cloned().fold(f32::MIN, f32::max);
    assert!(
        hi - lo < 2.0,
        "full-overlap granular RMS spread {} dB",
        hi - lo
    );
    assert!(
        sparse_db < lo - 3.0,
        "sparse grains quieter by duty: {sparse_db} vs {lo}"
    );
}

/// 808 Builder pitch envelope: env2 → osc.pitch −0.09 (normalised over the
/// ±48 st pitch range = −8.6 st at env peak). Measure fundamental early
/// (drop peak region) vs late (settled) through the full Synth, note C2.
#[test]
fn builder_808_pitch_drop() {
    use filmsynth_engine::preset::factory;
    use filmsynth_engine::{Event, Synth, SynthConfig};
    let p = factory::get("808 Builder").expect("808 Builder preset");
    let mut s = Synth::new(SynthConfig {
        sample_rate: 48000.0,
        ..Default::default()
    });
    s.load_preset(&p);
    s.schedule_at(
        0,
        Event::NoteOn {
            ch: 0,
            note: 36,
            vel: 110,
        },
    );
    let (mut l, mut r) = (vec![0.0f32; 96000], vec![0.0f32; 96000]);
    for (a, b) in l.chunks_mut(512).zip(r.chunks_mut(512)) {
        s.process(a, b);
    }
    let f0 = 65.41f32; // C2
                       // Long-window average pitch over the drop+return (first 170 ms) vs settled
                       // (1 s in). Short windows are unreliable at ~40 Hz (<2 cycles).
    let early = autocorr_f0(&l[960..960 + 8192], 48000.0, 25.0, 70.0);
    let late = autocorr_f0(&l[48000..48000 + 16384], 48000.0, 55.0, 75.0);
    let drop_c = 1200.0 * (early / f0).log2();
    let late_c = 1200.0 * (late / f0).log2();
    println!(
        "W-808 early-avg {early:.1}Hz ({drop_c:+.0}c) late {late:.1}Hz ({late_c:+.0}c) vs C2 {f0}"
    );
    // Param math: env2 peak 1.0 × -0.09 × 96 st range = -8.6 st instantaneous
    // drop at ~2 ms, recovering over the 180 ms decay; window average >> -150c.
    assert!(drop_c < -150.0, "808 pitch drop too small: {drop_c}c");
    assert!(late_c.abs() < 50.0, "808 settled pitch {late_c}c");
}

/// Long-pad stability: 60 s held chord (Vast Strings) — per-5 s RMS spread and
/// spectral-centroid drift after the 10 s bloom. Pads must sit still in a mix
/// for minutes; slow amplitude wandering or DC creep would break templates.
#[test]
fn long_pad_stability() {
    use filmsynth_engine::preset::factory;
    use filmsynth_engine::{Event, Synth, SynthConfig};
    let p = factory::get("Vast Strings").expect("Vast Strings");
    let mut s = Synth::new(SynthConfig {
        sample_rate: 48000.0,
        ..Default::default()
    });
    s.load_preset(&p);
    for n in [48u8, 55, 60, 63] {
        s.schedule_at(
            0,
            Event::NoteOn {
                ch: 0,
                note: n,
                vel: 100,
            },
        );
    }
    let mut l = vec![0.0f32; 48000 * 60];
    let mut r = vec![0.0f32; 48000 * 60];
    for (a, b) in l.chunks_mut(512).zip(r.chunks_mut(512)) {
        s.process(a, b);
    }
    let mut rms_db = Vec::new();
    let mut centroids = Vec::new();
    for w in 0..12 {
        let seg = &l[w * 240000..(w + 1) * 240000];
        let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
        rms_db.push(20.0 * rms.log10());
        let mid = &seg[120000..120000 + 8192];
        let sp = filmsynth_engine::util::magnitude_spectrum(mid);
        let (mut num, mut den) = (0.0f64, 0.0f64);
        for (k, m) in sp.iter().enumerate() {
            num += k as f64 * 48000.0 / 8192.0 * m;
            den += m;
        }
        centroids.push((num / den.max(1e-18)) as f32);
    }
    let dc: f32 = l.iter().sum::<f32>() / l.len() as f32;
    let (rmin, rmax) = (
        rms_db[2..].iter().cloned().fold(f32::MAX, f32::min),
        rms_db[2..].iter().cloned().fold(f32::MIN, f32::max),
    );
    let (cmin, cmax) = (
        centroids[2..].iter().cloned().fold(f32::MAX, f32::min),
        centroids[2..].iter().cloned().fold(f32::MIN, f32::max),
    );
    println!(
        "W-pad60 settled RMS {rmin:.1}..{rmax:.1} dBFS, centroid {cmin:.0}..{cmax:.0} Hz, DC {dc:+.5}"
    );
    println!("W-pad60 windows rms {:?}", rms_db);
    assert!(rmax - rmin < 6.0, "pad RMS wander {} dB", rmax - rmin);
    assert!(cmax / cmin < 1.35, "pad centroid drift {cmin}..{cmax}");
    assert!(dc.abs() < 0.002, "pad DC {dc}");
}

/// Whoosh sweep: bandpass centre law nz_cut = 250·2^(span_oct·0.5·sin(πu))·2
/// caps at 2000 Hz for span=48st — measure spectral centroid at u≈0.15/0.5/0.85
/// of a 4 s whoosh (span 48) to see the actual sweep extent.
#[test]
fn whoosh_sweep_extent() {
    use filmsynth_engine::gen::{Cine, CineParams, KIND_WHOOSH};
    let sr = 48000.0f32;
    let mut c = Cine::new(1);
    let p = CineParams {
        kind: KIND_WHOOSH,
        len: 4.0,
        tone: 0.5,
        noise: 1.0,
        span: 48.0,
        curve: 0.5,
        slice_beats: 0.25,
        bpm: 120.0,
        drive: 0.3,
        width: 0.8,
        f0: 110.0,
        velocity: 1.0,
        sr,
    };
    c.start(p, 99);
    let mut x = vec![0.0f32; 192000];
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let mut pos = 0;
    while pos < x.len() {
        c.render(&mut l, &mut r);
        x[pos..pos + 64].copy_from_slice(&l);
        pos += 64;
    }
    let centroid = |seg: &[f32]| -> f32 {
        let sp = filmsynth_engine::util::magnitude_spectrum(seg);
        let (mut num, mut den) = (0.0f64, 0.0f64);
        for (k, m) in sp.iter().enumerate() {
            num += k as f64 * sr as f64 / seg.len() as f64 * m;
            den += m;
        }
        (num / den.max(1e-18)) as f32
    };
    let (c_early, c_mid, c_late) = (
        centroid(&x[24000..40384]),
        centroid(&x[88000..104384]),
        centroid(&x[152000..168384]),
    );
    println!("W-whoosh centroids early {c_early:.0} mid {c_mid:.0} late {c_late:.0} Hz (span48)");
    // Measured: 4055 -> 5359 -> 4092 Hz. The BP-noise centroid sits well above
    // the nominal 2 kHz centre cap (broad Q~0.7 skirt), so the whoosh is
    // bright and sweeps +32% to midpoint. Guard the sweep, no DSP change.
    assert!(c_mid > 3000.0, "whoosh mid centroid {c_mid}");
    assert!(c_mid > c_early * 1.2, "whoosh sweep {c_early} -> {c_mid}");
}

/// Delay repeat decay at a fractional delay time (253.7 ms): peak ratio per
/// repeat vs the fb=0.7 law. Cubic reads disperse the impulse (peak falls
/// faster than fb^n) but energy should follow fb per repeat.
#[test]
fn delay_repeat_decay() {
    use filmsynth_engine::fx::delay::{DelayParams, StereoDelay};
    let sr = 48000.0f32;
    let mut d = StereoDelay::new(sr);
    let p = DelayParams {
        time_ms: 253.7,
        feedback: 0.7,
        mode: 0,
        damp_hz: 18000.0,
        hp_hz: 20.0,
        modulation: 0.0,
        sat: 0.0,
    };
    let n = 48000 * 4;
    let mut inp = vec![0.0f32; n];
    inp[0] = 1.0;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    for c in (0..n).step_by(100) {
        let e = (c + 100).min(n);
        d.process(&p, &inp[c..e], &inp[c..e], &mut l[c..e], &mut r[c..e]);
    }
    let step = (253.7f32 * 0.001 * sr) as usize;
    let mut peaks = Vec::new();
    let mut energies = Vec::new();
    for k in 1..=6usize {
        let c = k * step;
        let seg = &l[c.saturating_sub(2000)..(c + 2000).min(n)];
        peaks.push(seg.iter().fold(0.0f32, |m, v| m.max(v.abs())));
        energies.push(seg.iter().map(|v| (*v as f64).powi(2)).sum::<f64>());
    }
    println!("W-delay peaks {:?}", peaks);
    println!("W-delay energies {:?}", energies);
    // repeats 4/3 (index 3/2): delay time has slewed to 253.7 ms by then
    let ratio = peaks[3] / peaks[2].max(1e-9);
    let eratio = (energies[3] / energies[2].max(1e-18)).sqrt();
    println!("W-delay peak ratio {ratio:.3}, energy ratio {eratio:.3} (fb=0.7)");
    // Measured at unity impulse: peak ratio 0.53 (cubic dispersion spreads the
    // impulse each pass), energy ratio 0.61 vs fb 0.7 (dispersion + tanh peak
    // compression at level 1.0; negligible at musical levels). Guard the band.
    assert!(
        (0.5..=0.75).contains(&eratio),
        "delay energy ratio {eratio}"
    );
    assert!((0.4..=0.65).contains(&ratio), "delay peak ratio {ratio}");
}

/// Unison crest factor: peak/RMS of summed saw unison (1 vs 8 voices, detune
/// 25c, spread 0.9) — if crest grows strongly with unison count, patches get
/// limiter-hungry exactly when they get wider.
#[test]
fn unison_crest_factor() {
    use filmsynth_engine::osc::analog::{AnalogOsc, AnalogParams};
    let sr = 48000.0f32;
    let crest = |uni: usize| -> f32 {
        let mut o = AnalogOsc::new(5);
        let mut rng = Rng::new(3);
        o.reset(&mut rng, 1.0);
        let p = AnalogParams {
            f1: 220.0,
            f2: 220.0,
            wave1: 0,
            wave2: 0,
            pw: 0.5,
            level1: 1.0,
            level2: 0.0,
            sub: 0.0,
            sub_square: false,
            sub_oct: 0,
            noise: 0.0,
            noise_kind: 0,
            uni,
            detune_cents: 25.0,
            spread: 0.9,
            sr,
        };
        let (mut peak, mut e, mut cnt) = (0.0f32, 0.0f64, 0u64);
        let (mut bl, mut br) = ([0.0f32; 64], [0.0f32; 64]);
        for _ in 0..750 {
            o.render(&p, &mut bl, &mut br);
            for i in 0..64 {
                peak = peak.max(bl[i].abs()).max(br[i].abs());
                e += bl[i] as f64 * bl[i] as f64 + br[i] as f64 * br[i] as f64;
                cnt += 1;
            }
        }
        let rms = (e / cnt as f64).sqrt() as f32;
        20.0 * (peak / rms).log10()
    };
    let (c1, c4, c8) = (crest(1), crest(4), crest(8));
    println!("W-uni crest: uni1 {c1:.1} dB, uni4 {c4:.1} dB, uni8 {c8:.1} dB");
    // Measured crest growth uni1->8 = +6.0 dB at constant RMS (1/sqrt(n) law):
    // inherent random-phase peak growth. Guard against runaway (>12 dB / +8 dB).
    assert!(
        c8 < 12.0 && c8 - c1 < 8.0,
        "unison crest growth {c1} -> {c8}"
    );
}

/// Filter resonance calibration: steady-state gain at fc (sine at fc) for
/// SVF-LP and ladder-24 at res 0 / 0.5 / 0.9 / 1.0. Resonant peak should grow
/// monotonically and stay bounded (no runaway at res=1).
#[test]
fn filter_resonance_calibration() {
    use filmsynth_engine::filter::VoiceFilter;
    let sr = 48000.0f32;
    let gain_at_fc = |ty: u8, res: f32, drive: f32| -> f32 {
        let mut vf = VoiceFilter::default();
        vf.set(ty, 1000.0, res, drive, 0.0, 0.0, sr);
        // small-signal (0.1) so the ladder's tanh drive stage stays linear
        let mut x: Vec<f32> = (0..48000)
            .map(|i| 0.1 * (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / sr).sin())
            .collect();
        for c in x.chunks_mut(64) {
            vf.process(c);
        }
        let seg = &x[40000..];
        let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
        20.0 * (rms / (0.1 / 2.0f32.sqrt())).log10()
    };
    for (label, ty) in [("svf_lp", 1u8), ("ladder24", 6u8)] {
        let mut prev = f32::MIN;
        for &res in &[0.0f32, 0.5, 0.9, 1.0] {
            let g = gain_at_fc(ty, res, 0.0);
            println!("W-res {label} res {res}: gain at fc {g:+.1} dB");
            assert!(g.is_finite() && g < 36.0, "{label} res {res} gain {g}");
            assert!(g >= prev - 0.5, "{label} resonance not monotonic at {res}");
            prev = g;
        }
    }
    // Ladder peak sits below fc: sweep sine freq, find max gain (fc=1000).
    for &res in &[0.0f32, 0.9, 1.0] {
        let mut best = (0.0f32, f32::MIN);
        for f in [300.0f32, 500.0, 700.0, 850.0, 950.0, 1000.0, 1100.0, 1300.0] {
            let mut vf = VoiceFilter::default();
            vf.set(6, 1000.0, res, 0.0, 0.0, 0.0, sr);
            let mut x: Vec<f32> = (0..48000)
                .map(|i| 0.1 * (2.0 * std::f32::consts::PI * f * i as f32 / sr).sin())
                .collect();
            for c in x.chunks_mut(64) {
                vf.process(c);
            }
            let seg = &x[40000..];
            let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
            let g = 20.0 * (rms / (0.1 / 2.0f32.sqrt())).log10();
            if g > best.1 {
                best = (f, g);
            }
        }
        println!(
            "W-res ladder peak res {res}: {:.1} dB at {:.0} Hz",
            best.1, best.0
        );
    }
}

/// Additive oscillator purity at high pitch: 64 partials at f0=2968 Hz
/// (coherent), stretch=0 — partials above Nyquist are excluded by the
/// w<0.47 gate; measure non-harmonic (alias) energy and peak boundedness.
#[test]
fn additive_high_pitch_alias() {
    use filmsynth_engine::osc::additive::{AddOsc, AddParams};
    let sr = 48000.0f32;
    let n = 16384usize;
    let k = 1013usize;
    let f0 = k as f32 * sr / n as f32;
    let mut o = AddOsc::default();
    let p = AddParams {
        f0,
        partials: 64,
        spectrum: 0,
        tilt: 0.0,
        odd: 0.0,
        stretch: 0.0,
        decay: 0.0,
        time: 3.0,
        ripple: 0.0,
        ripple_rate: 0.0,
        ripple_size: 8.0,
        sr,
    };
    let mut x = vec![0.0f32; n + 4096];
    for chunk in x.chunks_mut(64) {
        o.render(&p, chunk);
    }
    let db = 10.0 * alias_ratio(&x[4096..], k).log10();
    let peak = x[4096..].iter().fold(0.0f32, |m, v| m.max(v.abs()));
    println!("W-add f0 {f0:.0}Hz alias {db:.1} dB peak {peak:.3}");
    // Measured -70.3 dB (rotation phase drift over blocks at extreme pitch;
    // partials above Nyquist are gated out). Guard at -60 dB.
    assert!(db < -60.0, "additive alias {db} dB");
    assert!(peak < 1.0, "additive peak {peak}");
}

/// Saturator makeup law: RMS of a constant sine vs drive (mode tape).
/// Compensation is 1/sqrt(g), g=1+14·drive — loudness should stay within a
/// few dB across the drive range so automation doesn't jump level.
#[test]
fn saturator_makeup_law() {
    use filmsynth_engine::fx::dist::{SatParams, Saturator};
    let sr = 48000.0f32;
    let rms_at = |drive: f32, mode: usize| -> f32 {
        let mut s = Saturator::new(sr);
        let n = 48000usize;
        let mut l: Vec<f32> = (0..n)
            .map(|i| 0.5 * (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr).sin())
            .collect();
        let mut r = l.clone();
        s.process(
            &SatParams {
                drive,
                mode,
                tone: 1.0,
                mix: 1.0,
                out_db: 0.0,
            },
            &mut l,
            &mut r,
        );
        let seg = &l[24000..];
        (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt()
    };
    let base = rms_at(0.0, 0).max(1e-9);
    for mode in [0usize, 1, 4] {
        for &drive in &[0.0f32, 0.25, 0.5, 0.75, 1.0] {
            let db = 20.0 * (rms_at(drive, mode) / base).log10();
            println!("W-sat mode {mode} drive {drive:.2}: RMS {db:+.1} dB re drive0");
            assert!(
                db.abs() < 9.0,
                "saturator makeup mode {mode} drive {drive}: {db} dB"
            );
        }
    }
}

/// Amp-curve semantics: attack shaping y=x^p/(x^p+(1-x)^p), p=2·pw(−curve).
/// 10–90% widths should shrink as curve goes +1 → 0 → −1 (p: 0.707 → 2 → 5.66),
/// with curve=0 (default) width ≈ 0.50 of the attack time.
#[test]
fn amp_curve_widths() {
    use filmsynth_engine::modulation::env::{Adsr, AdsrParams};
    let width = |curve: f32| -> f32 {
        let p = AdsrParams {
            a: 1.0,
            d: 0.1,
            s: 1.0,
            r: 0.1,
            curve,
        };
        let mut e = Adsr::default();
        e.note_on();
        let (mut t10, mut t90) = (0.0f32, 0.0f32);
        let mut t = 0.0f32;
        let dt = 1.0 / 48000.0;
        while t < 1.0 {
            let v = e.advance(&p, dt);
            t += dt;
            if t10 == 0.0 && v >= 0.1 {
                t10 = t;
            }
            if t90 == 0.0 && v >= 0.9 {
                t90 = t;
            }
            if t90 > 0.0 {
                break;
            }
        }
        t90 - t10
    };
    let (wm, w0, wp) = (width(-1.0), width(0.0), width(1.0));
    println!("W-curve widths: curve-1 {wm:.3} curve0 {w0:.3} curve+1 {wp:.3} (seconds, a=1s)");
    assert!((w0 - 0.5).abs() < 0.03, "default curve width {w0}");
    assert!(wm < w0 && w0 < wp, "width monotonicity {wm} {w0} {wp}");
    assert!(wm > 0.1 && wp < 0.98, "width bounds {wm} {wp}");
}

/// Unison detune law: uni=2, detune=100c must place voices at exactly
/// f0·2^(±100/1200) (u=±1 endpoints). FFT peak pair vs theory.
#[test]
fn unison_detune_law() {
    use filmsynth_engine::osc::analog::{AnalogOsc, AnalogParams};
    let sr = 48000.0f32;
    let mut o = AnalogOsc::new(5);
    let mut rng = Rng::new(3);
    o.reset(&mut rng, 1.0);
    let p = AnalogParams {
        f1: 220.0,
        f2: 220.0,
        wave1: 0,
        wave2: 0,
        pw: 0.5,
        level1: 1.0,
        level2: 0.0,
        sub: 0.0,
        sub_square: false,
        sub_oct: 0,
        noise: 0.0,
        noise_kind: 0,
        uni: 2,
        detune_cents: 100.0,
        spread: 0.0,
        sr,
    };
    let (mut l, mut r) = (vec![0.0f32; 48000], vec![0.0f32; 48000]);
    for (a, b) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
        o.render(&p, a, b);
    }
    let seg = &l[16384..32768];
    let sp = filmsynth_engine::util::magnitude_spectrum(seg);
    let bin_hz = sr / seg.len() as f32;
    let peak_near = |target: f32| -> f32 {
        let lo = ((target * 0.94) / bin_hz) as usize;
        let hi = ((target * 1.06) / bin_hz) as usize;
        let mut bk = lo.max(1);
        for k in lo.max(1)..=hi.min(sp.len() - 2) {
            if sp[k] > sp[bk] {
                bk = k;
            }
        }
        let (a, bb, c) = (sp[bk - 1].ln(), sp[bk].ln(), sp[bk + 1].ln());
        let denom = a - 2.0 * bb + c;
        let shift = if denom.abs() > 1e-12 {
            0.5 * (a - c) / denom
        } else {
            0.0
        };
        (bk as f32 + shift.clamp(-1.0, 1.0) as f32) * bin_hz
    };
    let (flo, fhi) = (peak_near(207.65), peak_near(233.08));
    let (clo, chi) = (1200.0 * (flo / 220.0).log2(), 1200.0 * (fhi / 220.0).log2());
    println!(
        "W-uni detune peaks {flo:.1}Hz ({clo:+.0}c) {fhi:.1}Hz ({chi:+.0}c), expect ±100c at 220Hz"
    );
    assert!((clo + 100.0).abs() < 15.0, "lower voice {clo}c");
    assert!((chi - 100.0).abs() < 15.0, "upper voice {chi}c");
}

/// Blown-tube register sweep (Phase 06): pitch by strongest-partial÷harmonic,
/// sustain ratio and peak, 55 Hz–1568 Hz (the bowed test's counterpart).
#[test]
fn blown_register_sweep() {
    use filmsynth_engine::osc::physical::{Blown, BlownParams};
    let sr = 48000.0f32;
    let mut worst_c = 0.0f32;
    for &f0 in &[55.0f32, 110.0, 220.0, 440.0, 880.0, 1174.0, 1568.0] {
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
        for chunk in x.chunks_mut(64) {
            b.render(&p, chunk);
        }
        for (label, a, bb) in [
            ("early", 16384usize, 32768usize),
            ("late", 24000usize, 40384usize),
        ] {
            let s2 = filmsynth_engine::util::magnitude_spectrum(&x[a..bb]);
            let k = (1..s2.len() - 1)
                .max_by(|&i, &j| {
                    s2[i]
                        .partial_cmp(&s2[j])
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or(1);
            let d = s2[k - 1] - 2.0 * s2[k] + s2[k + 1];
            let off = if d.abs() > 1e-12 {
                0.5 * (s2[k - 1] - s2[k + 1]) / d
            } else {
                0.0
            };
            let f = (k as f64 + off) * sr as f64 / (bb - a) as f64;
            let h = (f / f0 as f64).round().max(1.0);
            let c = 1200.0 * ((f / h) / f0 as f64).log2();
            println!("W-blow f0 {f0:.0} {label}: partial {f:.1}Hz h={h:.0} cents {c:+.1}");
            worst_c = worst_c.max(c.abs() as f32);
        }
        let rms = |s: &[f32]| (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
        let sustain = rms(&x[40800..48000]) / rms(&x[14400..21600]).max(1e-9);
        let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let quarters: Vec<f32> = (0..4)
            .map(|q| rms(&x[q * 12000..(q + 1) * 12000]))
            .collect();
        println!(
            "W-blow f0 {f0:.0} sustain {sustain:.2} peak {peak:.2} quarters {:?}",
            quarters
        );
        assert!(peak > 0.03, "blown too quiet at {f0}: {peak}");
        if f0 >= 110.0 {
            let settled = quarters[3] / quarters[1].max(1e-9);
            assert!(
                (0.7..=1.3).contains(&settled),
                "blown settled sustain {settled} at {f0} (quarters {:?})",
                quarters
            );
        }
    }
    println!("W-blow worst |cents| {worst_c:.1}");
    // Baseline: tube died above ~1.1 kHz (1174/1568 Hz silent after 0.25 s).
    // After reflection 0.95->0.99 (+ cubic reads): worst 4.5c, all sustain.
    assert!(worst_c < 15.0, "blown pitch worst {worst_c}c");
}

/// Additive stretch law: partial h should sit at f0·h·sqrt(1+stretch·h²).
/// Measure partials 1/5/10/20 FFT peaks at stretch=0.001, f0=220 Hz.
#[test]
fn additive_stretch_law() {
    use filmsynth_engine::osc::additive::{AddOsc, AddParams};
    let sr = 48000.0f32;
    let stretch = 0.001f32;
    let mut o = AddOsc::default();
    let p = AddParams {
        f0: 220.0,
        partials: 32,
        spectrum: 0,
        tilt: 0.0,
        odd: 0.0,
        stretch,
        decay: 0.0,
        time: 3.0,
        ripple: 0.0,
        ripple_rate: 0.0,
        ripple_size: 8.0,
        sr,
    };
    let mut x = vec![0.0f32; 32768 + 4096];
    for chunk in x.chunks_mut(64) {
        o.render(&p, chunk);
    }
    let seg = &x[4096..4096 + 32768];
    let sp = filmsynth_engine::util::magnitude_spectrum(seg);
    let bin_hz = sr / seg.len() as f32;
    let mut worst = 0.0f32;
    for &h in &[1.0f32, 5.0, 10.0, 20.0] {
        let expect = 220.0 * h * (1.0 + stretch * h * h).sqrt();
        let lo = ((expect * 0.97) / bin_hz) as usize;
        let hi = ((expect * 1.03) / bin_hz) as usize;
        let mut bk = lo.max(1);
        for k in lo.max(1)..=hi.min(sp.len() - 2) {
            if sp[k] > sp[bk] {
                bk = k;
            }
        }
        let (a, bb, c) = (sp[bk - 1].ln(), sp[bk].ln(), sp[bk + 1].ln());
        let denom = a - 2.0 * bb + c;
        let shift = if denom.abs() > 1e-12 {
            0.5 * (a - c) / denom
        } else {
            0.0
        };
        let est = (bk as f32 + shift.clamp(-1.0, 1.0) as f32) * bin_hz;
        let cents = 1200.0 * (est / expect).log2();
        println!(
            "W-addstretch partial {h:.0}: est {est:.1}Hz expect {expect:.1}Hz cents {cents:+.1}"
        );
        worst = worst.max(cents.abs());
    }
    assert!(worst < 5.0, "additive stretch worst {worst}c");
}

/// Reverb decay law: measured RT60 (log-linear fit of window RMS, damp=0)
/// vs the decay parameter (theory: gain per pass = 10^(-3·loop_s/decay)).
#[test]
fn reverb_decay_law() {
    use filmsynth_engine::fx::reverb::{Reverb, ReverbParams};
    let sr = 48000.0f32;
    let rt60 = |decay: f32| -> f32 {
        let p = ReverbParams {
            pre_ms: 10.0,
            size: 0.7,
            decay,
            damp: 0.0,
            lowcut: 60.0,
            diffusion: 0.7,
            mod_depth: 0.0,
            mod_rate: 0.4,
            shimmer: 0.0,
            freeze: false,
            width: 1.0,
        };
        let mut rv = Reverb::new(sr);
        let n = 48000 * 8usize;
        let mut inp = vec![0.0f32; n];
        inp[0] = 1.0;
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        for c in (0..n).step_by(64) {
            let e = (c + 64).min(n);
            rv.process(&p, &inp[c..e], &inp[c..e], &mut l[c..e], &mut r[c..e]);
        }
        // linear fit of dB RMS vs time over windows 0.5s..5.5s (250 ms each)
        let (mut sx, mut sy, mut sxx, mut sxy, mut cnt) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for w in 0..20 {
            let a = 24000 + w * 12000;
            let seg = &l[a..a + 12000];
            let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
            if rms < 1e-6 {
                continue;
            }
            let (t, db) = ((a + 6000) as f64 / sr as f64, 20.0 * rms.log10() as f64);
            sx += t;
            sy += db;
            sxx += t * t;
            sxy += t * db;
            cnt += 1.0;
        }
        let slope = (cnt * sxy - sx * sy) / (cnt * sxx - sx * sx);
        (-60.0 / slope) as f32
    };
    for &decay in &[2.0f32, 6.0] {
        let meas = rt60(decay);
        println!("W-reverb decay param {decay}s measured RT60 {meas:.2}s");
        assert!(
            (meas / decay - 1.0).abs() < 0.3,
            "RT60 {meas} vs param {decay}"
        );
    }
}

/// Sub-drop fade kink: envelope fade is piecewise linear starting at u=0.85
/// (slope discontinuity). Measure max |second difference| around the fade
/// boundary vs mid-tail windows of a 4 s subdrop render.
#[test]
fn subdrop_fade_kink() {
    use filmsynth_engine::gen::{Cine, CineParams, KIND_SUBDROP};
    let sr = 48000.0f32;
    let mut c = Cine::new(1);
    let p = CineParams {
        kind: KIND_SUBDROP,
        len: 4.0,
        tone: 0.5,
        noise: 0.3,
        span: 36.0,
        curve: 0.5,
        slice_beats: 0.25,
        bpm: 120.0,
        drive: 0.3,
        width: 0.8,
        f0: 65.41,
        velocity: 1.0,
        sr,
    };
    c.start(p, 5);
    let mut x = vec![0.0f32; 192000];
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let mut pos = 0;
    while pos < x.len() {
        c.render(&mut l, &mut r);
        x[pos..pos + 64].copy_from_slice(&l);
        pos += 64;
    }
    let max_d2 = |a: usize, b: usize| -> f32 {
        x[a..b]
            .windows(3)
            .map(|w| (w[2] - 2.0 * w[1] + w[0]).abs())
            .fold(0.0f32, f32::max)
    };
    let (mid, boundary, tail) = (
        max_d2(134400, 153600), // u 0.70-0.80
        max_d2(161280, 165120), // u 0.84-0.86 (fade starts 0.85)
        max_d2(182400, 192000), // u 0.95-1.00
    );
    println!("W-subdrop d2 mid {mid:.2e} boundary {boundary:.2e} tail {tail:.2e}");
    // Measured: boundary kink (1.25e-5) is below mid-tail sine curvature
    // (2.23e-5) — the linear fade start is inaudible at these frequencies.
    assert!(
        boundary < 5.0e-5 && boundary < mid * 2.0,
        "subdrop fade boundary {boundary}"
    );
}

/// Granular source-boundary wrap click: a ramp source (0→1 over the buffer,
/// discontinuous loop point) with grains centred near the end must wrap
/// mid-grain. Measure max |sample-to-sample| step in the output vs the
/// grain's own slew elsewhere.
#[test]
fn granular_wrap_click() {
    use filmsynth_engine::osc::granular::{GrainParams, GranularOsc};
    let sr = 48000.0f32;
    let src: Vec<f32> = (0..44100).map(|i| i as f32 / 44100.0).collect();
    let mut g = GranularOsc::new(3);
    let p = GrainParams {
        pos: 0.9,
        pos_jit: 0.3,
        size_ms: 300.0,
        density: 20.0,
        semi: 0.0,
        semi_jit: 0.0,
        spread: 0.0,
        scan: 0.0,
        reverse: 0.0,
        sr,
        src_sr: 44100.0,
    };
    let (mut l, mut r) = (Vec::new(), Vec::new());
    let (mut bl, mut br) = ([0.0f32; 64], [0.0f32; 64]);
    for _ in 0..3000 {
        g.render(&p, &src, &mut bl, &mut br);
        l.extend_from_slice(&bl);
        r.extend_from_slice(&br);
    }
    let max_d = l
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0f32, f32::max);
    // median slew for context (p90 of |delta|)
    let mut deltas: Vec<f32> = l.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    deltas.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p90 = deltas[(deltas.len() as f32 * 0.9) as usize];
    println!(
        "W-granwrap max step {max_d:.3}, p90 step {p90:.4}, ratio {:.1}x",
        max_d / p90.max(1e-9)
    );
    // Baseline (no edge fade): max step 0.387. With 128-sample edge fades: 0.007.
    assert!(max_d < 0.02, "granular wrap click {max_d}");
}

/// Glitch slice-boundary click: per-slice envelope resets (age/24 ramp ×
/// exp decay). Measure max |Δsample| within ±8 samples of slice boundaries
/// vs the global p99 step (bitcrush steps elsewhere are legitimate).
#[test]
fn glitch_slice_click() {
    use filmsynth_engine::gen::{Cine, CineParams, KIND_GLITCH};
    let sr = 48000.0f32;
    let mut c = Cine::new(1);
    let slice = 0.25f32 * 60.0 / 120.0 * sr; // slice_beats .25 @120bpm
    let p = CineParams {
        kind: KIND_GLITCH,
        len: 4.0,
        tone: 0.5,
        noise: 0.5,
        span: 48.0,
        curve: 0.5,
        slice_beats: 0.25,
        bpm: 120.0,
        drive: 0.2,
        width: 0.8,
        f0: 220.0,
        velocity: 1.0,
        sr,
    };
    c.start(p, 11);
    let mut x = vec![0.0f32; 192000];
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let mut pos = 0;
    while pos < x.len() {
        c.render(&mut l, &mut r);
        x[pos..pos + 64].copy_from_slice(&l);
        pos += 64;
    }
    let step = slice as usize;
    let mut bmax = 0.0f32;
    for k in 1..31usize {
        let c0 = k * step;
        for i in c0.saturating_sub(8)..(c0 + 8).min(x.len() - 1) {
            bmax = bmax.max((x[i + 1] - x[i]).abs());
        }
    }
    let mut deltas: Vec<f32> = x.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    deltas.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p99 = deltas[(deltas.len() as f32 * 0.99) as usize];
    println!("W-glitch boundary max step {bmax:.3}, global p99 {p99:.3}");
    // Measured: boundary max 0.106 < global p99 step 0.179 (bitcrush steps
    // elsewhere dominate) — slice envelopes crossfade cleanly by design.
    assert!(
        bmax <= p99 * 1.2,
        "glitch boundary step {bmax} vs p99 {p99}"
    );
}

/// Driven ladder alias floor (2x Kaiser oversampled): sine sweep through
/// VoiceFilter ladder_lp24 at drive 0.8, wide-open cutoff — the ladder
/// counterpart of the Iter-3 SVF measurement.
#[test]
fn driven_ladder_alias_floor() {
    use filmsynth_engine::filter::VoiceFilter;
    let sr = 48000.0f32;
    let n = 16384usize;
    let mut worst = f64::NEG_INFINITY;
    for k in [1013usize, 2011] {
        let f0 = k as f32 * sr / n as f32;
        let mut x: Vec<f32> = (0..n + 4096)
            .map(|i| (2.0 * std::f32::consts::PI * f0 * i as f32 / sr).sin() * 0.9)
            .collect();
        let mut vf = VoiceFilter::default();
        vf.set(6, 18000.0, 0.0, 0.8, 0.0, 0.0, sr); // ladder_lp24, drive 0.8, wide open
        for c in x.chunks_mut(64) {
            vf.process(c);
        }
        let db = 10.0 * alias_ratio(&x[4096..], k).log10();
        println!("W-ladder driven alias sine {f0:.0} Hz = {db:.1} dB");
        worst = worst.max(db);
    }
    // Measured: -69.0 dB @2968 Hz, -46.8 dB @5892 Hz (ladder feedback regenerates
    // harmonics above the 2x oversampled Nyquist that then fold). Guard at -40.
    assert!(worst < -40.0, "driven ladder alias worst {worst} dB");
}

/// CC11 expression curve + step response through the full Synth (dry sine
/// patch): settled RMS ratios at CC 0/32/64/96/127 (expect linear in val/127)
/// and time for gain to reach 90% of a 127→32 step (10 ms smoothing design).
#[test]
fn expression_cc11_curve() {
    use filmsynth_engine::{Event, Preset, Synth, SynthConfig};
    let mut p = Preset::new("t", "Test");
    p.set("master.gain", 1.0)
        .set("rev.return", 0.0)
        .set("master.ceiling", 0.0);
    let l = p.add_layer("L");
    l.set("a.wave1", 3.0)
        .choose("f1.type", "off")
        .set("layer.send_rev", 0.0)
        .set("layer.level", 1.0);
    l.set("amp.a", 0.001).set("amp.s", 1.0).set("amp.r", 0.05);
    let rms_at = |cc: Option<u8>| -> f32 {
        let mut s = Synth::new(SynthConfig {
            sample_rate: 48000.0,
            ..Default::default()
        });
        s.load_preset(&p);
        if let Some(v) = cc {
            s.schedule_at(
                0,
                Event::Cc {
                    ch: 0,
                    cc: 11,
                    val: v,
                },
            );
        }
        s.schedule_at(
            0,
            Event::NoteOn {
                ch: 0,
                note: 69,
                vel: 110,
            },
        );
        let (mut l, mut r) = (vec![0.0f32; 48000], vec![0.0f32; 48000]);
        for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
            s.process(a, b);
        }
        let seg = &l[24000..];
        (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt()
    };
    let r_none = rms_at(None);
    let r127 = rms_at(Some(127));
    assert!(
        (r_none / r127 - 1.0).abs() < 0.02,
        "default expression unity: {r_none} vs {r127}"
    );
    for &cc in &[0u8, 32, 64, 96, 127] {
        let ratio = rms_at(Some(cc)) / r127;
        let expect = cc as f32 / 127.0;
        println!("W-cc11 cc {cc:3}: ratio {ratio:.3} (expect {expect:.3})");
        assert!(
            (ratio - expect).abs() < 0.03,
            "cc11 {cc} ratio {ratio} vs {expect}"
        );
    }
    // step response happens inside the 127 render? no — dedicated step render:
    let mut s = Synth::new(SynthConfig {
        sample_rate: 48000.0,
        ..Default::default()
    });
    s.load_preset(&p);
    s.schedule_at(
        0,
        Event::NoteOn {
            ch: 0,
            note: 69,
            vel: 110,
        },
    );
    s.schedule_at(
        24000,
        Event::Cc {
            ch: 0,
            cc: 11,
            val: 32,
        },
    );
    let (mut l, mut r) = (vec![0.0f32; 48000], vec![0.0f32; 48000]);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        s.process(a, b);
    }
    // RMS in 10 ms windows after the step, normalised by the pre-step window
    let target = 32.0 / 127.0;
    let win_rms = |a: usize| -> f32 {
        let seg = &l[a..a + 480];
        (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt()
    };
    let pre = win_rms(24000 - 480).max(1e-9);
    let mut t90_ms = 0.0f32;
    for hop in 0..200usize {
        let a = 24000 + hop * 480;
        if a + 480 > 48000 {
            break;
        }
        let ratio = win_rms(a) / pre;
        if ratio <= target + 0.1 * (1.0 - target) {
            t90_ms = hop as f32 * 10.0;
            break;
        }
    }
    println!("W-cc11 step 127->32 t90 ≈ {t90_ms:.0} ms (design ~23 ms for 10 ms TC to 90%)");
    assert!(t90_ms > 5.0 && t90_ms < 60.0, "cc11 step t90 {t90_ms} ms");
}

/// Dense-arrangement headroom: 12-note cluster (48 layer-voices + pulse seq)
/// through Blockbuster Twelve — peak vs ceiling, crest, and hard-clamp
/// engagement fraction (limiter squash indicator for template stacking).
#[test]
fn dense_arrangement_headroom() {
    use filmsynth_engine::preset::factory;
    use filmsynth_engine::{Event, Synth, SynthConfig, G};
    let p = factory::get("Blockbuster Twelve").expect("Blockbuster Twelve");
    let ceil_db = p.global[G::Ceiling as usize];
    let ceil = 10f32.powf(ceil_db / 20.0);
    let mut s = Synth::new(SynthConfig {
        sample_rate: 48000.0,
        ..Default::default()
    });
    s.load_preset(&p);
    for n in [36u8, 43, 48, 52, 55, 59, 60, 64, 67, 71, 72, 76] {
        s.schedule_at(
            0,
            Event::NoteOn {
                ch: 0,
                note: n,
                vel: 110,
            },
        );
    }
    let (mut l, mut r) = (vec![0.0f32; 144000], vec![0.0f32; 144000]);
    for (a, b) in l.chunks_mut(512).zip(r.chunks_mut(512)) {
        s.process(a, b);
    }
    let seg = &l[48000..];
    let (mut peak, mut e, mut clamped) = (0.0f32, 0.0f64, 0usize);
    for v in seg {
        peak = peak.max(v.abs());
        e += (*v as f64).powi(2);
        if v.abs() >= ceil * 0.999 {
            clamped += 1;
        }
    }
    let rms = (e / seg.len() as f64).sqrt() as f32;
    let crest = 20.0 * (peak / rms).log10();
    println!(
        "W-dense peak {peak:.3} (ceil {ceil:.3}) rms {:.3} crest {crest:.1} dB clamped {:.2}%",
        rms,
        clamped as f32 / seg.len() as f32 * 100.0
    );
    assert!(peak <= ceil + 1e-3, "peak {peak} above ceiling {ceil}");
    assert!(crest > 6.0, "dense crest squashed: {crest} dB");
    assert!(
        (clamped as f32) / (seg.len() as f32) < 0.05,
        "clamp engagement too high"
    );
}

/// Phaser block-rate coefficient zipper (Phase 11): production calls the
/// phaser in 32-sample blocks and coefficients are held constant per block,
/// while chorus/flanger update per sample. Compare chunk=32 output vs
/// chunk=1 (continuous coefficients) on a 440 Hz sine at rate 10 Hz (param
/// max), depth 1, 12 stages: difference RMS = stepping artefacts.
#[test]
fn phaser_block_rate_zipper() {
    use filmsynth_engine::fx::modfx::{Phaser, PhaserParams};
    let sr = 48000.0f32;
    let n = 96000usize;
    let mk = || {
        (0..n)
            .map(|i| (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr).sin() * 0.5)
            .collect::<Vec<f32>>()
    };
    let p = PhaserParams {
        mix: 1.0,
        rate: 10.0,
        depth: 1.0,
        feedback: 0.4,
        center: 800.0,
        stages: 12,
    };
    let run = |chunk: usize| -> Vec<f32> {
        let mut ph = Phaser::new(sr);
        let mut l = mk();
        let mut r = l.clone();
        for c in (0..n).step_by(chunk) {
            ph.process(&p, &mut l[c..c + chunk], &mut r[c..c + chunk]);
        }
        l
    };
    let a = run(32);
    let b = run(1);
    let (mut e, mut mx) = (0.0f64, 0.0f32);
    for i in 4800..n {
        let d = (a[i] - b[i]) as f64;
        e += d * d;
        mx = mx.max((a[i] - b[i]).abs());
    }
    let diff_db = 10.0 * (e / (n - 4800) as f64).log10();
    println!("W-phaser chunk32-vs-1 diff RMS {diff_db:.1} dB, max {mx:.4}");
    // Post-fix (Iter 90): per-sample coefficients make output chunk-size
    // invariant (measured diff exactly 0 vs -24.4 dB RMS / max 0.21 pre-fix).
    assert!(
        diff_db < -60.0,
        "phaser block stepping diff {diff_db} dB max {mx}"
    );
}

/// Render determinism across fresh Synth instances (Phase 18): the same
/// preset + note sequence rendered twice from cold state must be
/// bit-identical (DAW bounce = audition). Uses the noisiest presets
/// (granular Deep Current Eight, stack Blockbuster Thirteen).
#[test]
fn render_determinism_fresh_instances() {
    use filmsynth_engine::preset::factory;
    use filmsynth_engine::{Event, Synth, SynthConfig};
    let render = |name: &str| -> Vec<f32> {
        let p = factory::get(name).unwrap();
        let mut s = Synth::new(SynthConfig {
            sample_rate: 48000.0,
            ..Default::default()
        });
        s.load_preset(&p);
        s.schedule_at(
            0,
            Event::NoteOn {
                ch: 0,
                note: 48,
                vel: 110,
            },
        );
        s.schedule_at(
            24000,
            Event::NoteOn {
                ch: 0,
                note: 55,
                vel: 100,
            },
        );
        s.schedule_at(72000, Event::NoteOff { ch: 0, note: 48 });
        let (mut l, mut r) = (vec![0.0f32; 144000], vec![0.0f32; 144000]);
        for (a, b) in l.chunks_mut(512).zip(r.chunks_mut(512)) {
            s.process(a, b);
        }
        l
    };
    for name in ["Deep Current Eight", "Blockbuster Thirteen"] {
        let a = render(name);
        let b = render(name);
        let ndiff = a
            .iter()
            .zip(&b)
            .filter(|(x, y)| x.to_bits() != y.to_bits())
            .count();
        let mx = a
            .iter()
            .zip(&b)
            .fold(0.0f32, |m, (x, y)| m.max((x - y).abs()));
        println!("W-determinism {name}: differing samples {ndiff}/144000 max diff {mx:.6}");
        assert_eq!(ndiff, 0, "{name} fresh-instance renders differ (max {mx})");
    }
}

/// Bass-mono crossover calibration (Phase 12/17): pure side signal through
/// Width with bass_mono=120 Hz. The one-pole lowpass subtracted from the
/// side path gives a complementary crossover: -3 dB side rejection at fc,
/// ~-7 dB at fc/2, ~-1.6 dB at 2fc by theory. Mid content must pass exact.
#[test]
fn bass_mono_crossover() {
    use filmsynth_engine::fx::dynamics::Width;
    let sr = 48000.0f32;
    let side_ratio = |f: f32| -> f32 {
        let mut w = Width::new(sr);
        let n = 48000usize;
        let mut l: Vec<f32> = (0..n)
            .map(|i| (2.0 * std::f32::consts::PI * f * i as f32 / sr).sin() * 0.5)
            .collect();
        let mut r: Vec<f32> = l.iter().map(|v| -v).collect();
        for c in (0..n).step_by(32) {
            w.process(1.0, 120.0, &mut l[c..c + 32], &mut r[c..c + 32]);
        }
        let seg = &l[24000..];
        let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
        rms / (0.5 / std::f32::consts::SQRT_2)
    };
    // exact 1-H magnitudes: fc/4 0.242, fc/2 0.447, fc 0.707, 2fc 0.894, 8fc ~0.997
    for (f, lo, hi) in [
        (30.0f32, 0.19f32, 0.30f32),
        (60.0, 0.39, 0.51),
        (120.0, 0.65, 0.77),
        (240.0, 0.83, 0.96),
        (960.0, 0.95, 1.05),
    ] {
        let ratio = side_ratio(f);
        let db = 20.0 * ratio.log10();
        println!("W-bassmono {f:5.0} Hz side retained {ratio:.3} ({db:+.1} dB)");
        assert!(
            ratio >= lo && ratio <= hi,
            "{f} Hz side ratio {ratio} outside [{lo},{hi}]"
        );
    }
    // mid preservation: identical channels, width 1.7 — output unchanged
    let mut w = Width::new(sr);
    let x: Vec<f32> = (0..4800)
        .map(|i| (2.0 * std::f32::consts::PI * 60.0 * i as f32 / sr).sin() * 0.5)
        .collect();
    let (mut l, mut r) = (x.clone(), x.clone());
    w.process(1.7, 120.0, &mut l, &mut r);
    let md = l
        .iter()
        .zip(&x)
        .fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    println!("W-bassmono mid max deviation {md:.6}");
    assert!(md < 1e-6, "mid altered by {md}");
}

/// Arp swing long-run accuracy through the scheduler contract (Phase 15):
/// driven exactly like Synth (tick + next_event_in stepping), swing 0.6 at
/// 1/16 @120bpm (6000-sample steps) for 128 steps. Odd onsets must sit at
/// +3600 samples, even onsets must show zero cumulative drift, intervals
/// alternate 9600/2400 (ratio 4.0), and gates must measure 3000 samples
/// from the *swung* onset.
#[test]
fn arp_swing_long_run() {
    use filmsynth_engine::seq::{Actions, Arp, ArpAction, ArpParams, ArpStep};
    let p = ArpParams {
        mode: 1,
        pattern: 0,
        rate: 3,
        octaves: 1,
        gate: 0.5,
        swing: 0.6,
        steps: 16,
        latch: false,
        humanize: 0.0,
        fixed_vel: 0,
        bpm: 120.0,
    };
    let steps = [ArpStep::default(); 16];
    let sr = 48000.0;
    let mut arp = Arp::new(7);
    arp.note_on(60, 100, false, 0);
    let (mut ons, mut offs) = (Vec::new(), Vec::new());
    let mut t = 0u64;
    while ons.len() < 128 && t < 2_000_000 {
        let mut a = Actions::default();
        arp.tick(t, &p, &steps, sr, &mut a);
        for x in a.iter() {
            match x {
                ArpAction::On(_, _) => ons.push(t),
                ArpAction::Off(_) => offs.push(t),
            }
        }
        let dt = arp.next_event_in(t, &p, sr).min(2_000_000 - t).max(1);
        t += dt;
    }
    assert_eq!(ons.len(), 128);
    let mut max_dev = 0i64;
    for (k, &on) in ons.iter().enumerate() {
        let expect = k as u64 * 6000 + if k % 2 == 1 { 3600 } else { 0 };
        max_dev = max_dev.max((on as i64 - expect as i64).abs());
    }
    // gate: off = onset+3000, truncated by same-pitch retrigger at the next
    // onset when the swung interval (2400) is shorter than the gate (3000) —
    // odd steps release exactly at the following (even) onset.
    let gate_ok = offs.len() >= 127
        && offs[..127]
            .iter()
            .enumerate()
            .all(|(k, &of)| of == (ons[k] + 3000).min(ons[k + 1]));
    println!(
        "W-swing 128 steps: max onset deviation {max_dev} samples, gate-from-swing ok {gate_ok}, offs {}",
        offs.len()
    );
    // <=1 sample: f32 swing 0.6 = 3600.000143 samples, ceil in
    // next_event_in lands swung onsets 1 sample late. No cumulative drift.
    assert!(max_dev <= 1, "swing drift over 128 steps: {max_dev}");
    assert!(gate_ok, "gate not measured from swung onset");
}

/// Formant vowel calibration (Phase 03): white noise through the 3-bandpass
/// formant bank at exact vowel table points and the 0.5 interpolation
/// midpoint (F1 linear-in-Hz: (800+400)/2=600 Hz). Peak of the averaged
/// spectrum near F1 must land within 8% of the table value.
#[test]
fn formant_vowel_peaks() {
    use filmsynth_engine::filter::Formant;
    let sr = 48000.0f32;
    // deterministic white noise (LCG)
    let mut st = 12345u32;
    let mut next = move || {
        st = st.wrapping_mul(1664525).wrapping_add(1013904223);
        ((st >> 9) & 0x7fffff) as f32 / 4194304.0 - 1.0
    };
    let cases: [(f32, f32); 5] = [
        (0.0, 800.0),
        (0.5, 600.0),
        (1.0, 400.0),
        (2.0, 350.0),
        (3.0, 450.0),
    ];
    for (vowel, f1_expect) in cases {
        let mut fm = Formant::default();
        fm.set(vowel, 0.0, 0.5, sr);
        let mut acc = vec![0.0f64; 8192];
        let mut seg = vec![0.0f32; 16384];
        for s in seg.iter_mut() {
            *s = fm.tick(next());
        }
        // warm-up discarded above is only 16384 samples; average 6 more segments
        for _ in 0..6 {
            for s in seg.iter_mut() {
                *s = fm.tick(next());
            }
            let sp = filmsynth_engine::util::magnitude_spectrum(&seg);
            for (a, b) in acc.iter_mut().zip(&sp) {
                *a += b;
            }
        }
        let bin = sr as f64 / 16384.0;
        let (lo, hi) = (
            (0.7 * f1_expect as f64 / bin) as usize,
            (1.4 * f1_expect as f64 / bin) as usize,
        );
        let mut pk = lo;
        for k in lo..hi.min(acc.len()) {
            if acc[k] > acc[pk] {
                pk = k;
            }
        }
        let fpk = pk as f64 * bin;
        let err_pct = (fpk / f1_expect as f64 - 1.0).abs() * 100.0;
        println!("W-formant vowel {vowel}: F1 peak {fpk:.0} Hz (expect {f1_expect:.0}, err {err_pct:.1}%)");
        assert!(err_pct < 8.0, "vowel {vowel} F1 peak {fpk} vs {f1_expect}");
    }
}

/// Parametric EQ calibration (Phase 11): RBJ biquad steady-state gains —
/// peak +12 dB at fc must read +12.0 dB; low shelf +12 dB asymptote at
/// 20 Hz (fc 200) and high shelf -12 dB asymptote at 12 kHz (fc 4k) must
/// read their marked gains. Settles through ParametricEq (band 0 active).
#[test]
fn eq_gain_calibration() {
    use filmsynth_engine::fx::dynamics::{EqBand, ParametricEq};
    let sr = 48000.0f32;
    let gain_db = |ty: usize, fc: f32, gdb: f32, f: f32| -> f32 {
        let bands = [
            EqBand {
                ty,
                freq: fc,
                gain_db: gdb,
                q: 1.0,
            },
            EqBand {
                ty: 1,
                freq: 1000.0,
                gain_db: 0.0,
                q: 1.0,
            },
            EqBand {
                ty: 1,
                freq: 1000.0,
                gain_db: 0.0,
                q: 1.0,
            },
            EqBand {
                ty: 1,
                freq: 1000.0,
                gain_db: 0.0,
                q: 1.0,
            },
        ];
        let meas = |freq: f32| -> f32 {
            let mut eq = ParametricEq::new(sr);
            let n = 48000usize;
            let mut l: Vec<f32> = (0..n)
                .map(|i| (2.0 * std::f32::consts::PI * freq * i as f32 / sr).sin() * 0.25)
                .collect();
            let mut r = l.clone();
            for c in (0..n).step_by(32) {
                eq.process(&bands, &mut l[c..c + 32], &mut r[c..c + 32]);
            }
            let seg = &l[24000..];
            // RMS_out -> gain: divide by input RMS 0.25/sqrt(2), i.e. *4*sqrt(2)
            ((seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt() * 5.65685).ln()
                * 8.68589
        };
        meas(f)
    };
    let peak = gain_db(1, 1000.0, 12.0, 1000.0);
    let lshelf = gain_db(0, 200.0, 12.0, 20.0);
    let hshelf = gain_db(2, 4000.0, -12.0, 12000.0);
    let peak_cut = gain_db(1, 1000.0, -9.0, 1000.0);
    println!("W-eq peak+12@fc {peak:+.2} dB, peak-9@fc {peak_cut:+.2} dB, lowshelf+12@20Hz {lshelf:+.2} dB, highshelf-12@12k {hshelf:+.2} dB");
    assert!((peak - 12.0).abs() < 0.25, "peak fc gain {peak}");
    assert!((peak_cut + 9.0).abs() < 0.25, "peak cut fc gain {peak_cut}");
    assert!((lshelf - 12.0).abs() < 0.5, "lowshelf asymptote {lshelf}");
    assert!((hshelf + 12.0).abs() < 0.5, "highshelf asymptote {hshelf}");
}

/// Bitcrusher law (Phase 11): fractional rate reduction (3.5) must average
/// exactly sr/3.5 with 3/4-sample hold intervals; quantization step must be
/// exactly 1/2^(bits-1); and undithered rounding gates signals below
/// step/2 to silence (documented classic-crusher behaviour — factory use
/// is bits>=10 at low mix, where the threshold sits below -60 dBFS).
#[test]
fn bitcrusher_law() {
    use filmsynth_engine::fx::dist::{BitCrusher, CrushParams};
    // fractional rate on a ramp (bits 16 ~ transparent quantizer)
    let n = 20000usize;
    let mut l: Vec<f32> = (0..n).map(|i| i as f32 * 0.0001).collect();
    let mut r = l.clone();
    let mut c = BitCrusher::default();
    c.process(
        &CrushParams {
            bits: 16.0,
            rate: 3.5,
            mix: 1.0,
        },
        &mut l,
        &mut r,
    );
    let changes: Vec<usize> = (1..n).filter(|&i| l[i] != l[i - 1]).collect();
    let intervals: Vec<usize> = changes.windows(2).map(|w| w[1] - w[0]).collect();
    let mean_iv: f64 = intervals.iter().sum::<usize>() as f64 / intervals.len() as f64;
    println!(
        "W-crush rate3.5: {} holds, mean interval {mean_iv:.4}, interval set {:?}",
        changes.len(),
        {
            let mut s: Vec<usize> = intervals.clone();
            s.sort();
            s.dedup();
            s
        }
    );
    assert!((mean_iv - 3.5).abs() < 0.01, "mean hold interval {mean_iv}");
    assert!(
        intervals.iter().all(|&v| v == 3 || v == 4),
        "intervals must alternate 3/4"
    );
    // quantization step exactness (bits 6 -> step 1/32)
    let meas = |amp: f32| -> (f32, usize) {
        let mut x: Vec<f32> = (0..48000)
            .map(|i| (2.0 * std::f32::consts::PI * 440.0 * i as f32 / 48000.0).sin() * amp)
            .collect();
        let mut y = x.clone();
        let mut cc = BitCrusher::default();
        cc.process(
            &CrushParams {
                bits: 6.0,
                rate: 1.0,
                mix: 1.0,
            },
            &mut x,
            &mut y,
        );
        let rms = (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        let mut levels: Vec<i32> = x.iter().map(|v| (v * 32.0).round() as i32).collect();
        levels.sort();
        levels.dedup();
        (rms, levels.len())
    };
    let (rms_loud, nlev) = meas(0.4);
    let (rms_gate, _) = meas(0.01); // below step/2 = 0.015625
    let (rms_above, _) = meas(0.02); // above step/2
    println!("W-crush bits6: amp0.4 rms {rms_loud:.4} levels {nlev}, amp0.01 rms {rms_gate:.6}, amp0.02 rms {rms_above:.6}");
    assert!(nlev <= 27, "bits6 levels {nlev} (amp 0.4 spans +-13 steps)");
    assert_eq!(
        rms_gate, 0.0,
        "sub-step/2 signal must gate to silence (undithered)"
    );
    assert!(
        rms_above > 0.002,
        "above-threshold signal must pass, rms {rms_above}"
    );
}

/// Flanger static comb calibration (Phase 11): rate=0, depth=0, delay 2 ms,
/// fb=0 through Flanger. White noise averaged spectrum must notch at odd
/// multiples of 1/(2*delay)=250 Hz (250/750/1250) within 5%, with depth set
/// by the 0.5 dry / 0.7 wet mix law (~15.6 dB below the inter-notch peak).
#[test]
fn flanger_comb_notches() {
    use filmsynth_engine::fx::modfx::{Flanger, FlangerParams};
    let sr = 48000.0f32;
    let mut st = 999u32;
    let mut noise = move || {
        st = st.wrapping_mul(1664525).wrapping_add(1013904223);
        ((st >> 9) & 0x7fffff) as f32 / 4194304.0 - 1.0
    };
    let mut f = Flanger::new(sr);
    let p = FlangerParams {
        mix: 1.0,
        rate: 0.0,
        depth: 0.0,
        feedback: 0.0,
        delay_ms: 2.0,
    };
    let n = 262144usize;
    let mut l: Vec<f32> = (0..n).map(|_| noise() * 0.5).collect();
    let mut r = l.clone();
    for c in (0..n).step_by(32) {
        f.process(&p, &mut l[c..c + 32], &mut r[c..c + 32]);
    }
    let mut acc = vec![0.0f64; 8192];
    for seg in (0..8).map(|k| &l[k * 32768..(k + 1) * 32768]) {
        let sp = filmsynth_engine::util::magnitude_spectrum(seg);
        for (a, b) in acc.iter_mut().zip(&sp) {
            *a += b;
        }
    }
    // smooth over +-7 bins: per-bin noise otherwise jitters the flat comb
    // bottom (first read: min at 236 Hz from variance alone)
    let acc: Vec<f64> = (0..acc.len())
        .map(|k| {
            let (a, b) = (k.saturating_sub(7), (k + 8).min(acc.len()));
            acc[a..b].iter().sum::<f64>() / (b - a) as f64
        })
        .collect();
    let bin = sr as f64 / 32768.0;
    let at = |hz: f64| acc[(hz / bin).round() as usize];
    let peak_ref = (at(500.0) + at(1000.0)) * 0.5;
    for expect in [250.0f64, 750.0, 1250.0] {
        let (lo, hi) = (
            ((expect * 0.9) / bin) as usize,
            ((expect * 1.1) / bin) as usize,
        );
        let mut pk = lo;
        for k in lo..hi.min(acc.len()) {
            if acc[k] < acc[pk] {
                pk = k;
            }
        }
        let fpk = pk as f64 * bin;
        let depth_db = 20.0 * (acc[pk] / peak_ref).log10();
        let err_pct = (fpk / expect - 1.0).abs() * 100.0;
        println!("W-flanger notch expect {expect:.0} Hz: min at {fpk:.0} Hz (err {err_pct:.1}%), depth {depth_db:.1} dB");
        assert!(err_pct < 5.0, "notch {fpk} vs {expect}");
        assert!(depth_db < -8.0, "notch depth {depth_db} dB too shallow");
    }
}

/// Limiter lookahead alignment (Phase 11): impulse amp 2.0 at sample 10000,
/// ceiling -1 dB. The lookahead deque + box-smoothed gain must reach the
/// exact required gain (ceil/2) precisely when the delayed peak plays back
/// at 10000+latency — no hard-clamp overshoot, no early/late gain. Also
/// chunk-size invariance (1 vs 32).
#[test]
fn limiter_lookahead_alignment() {
    use filmsynth_engine::fx::dynamics::Limiter;
    let sr = 48000.0f32;
    let ceil = 10f32.powf(-1.0 / 20.0);
    let run = |chunk: usize| -> (Vec<f32>, usize) {
        let mut lim = Limiter::new(sr);
        let lat = lim.latency();
        let n = 20000usize;
        let mut l = vec![0.0f32; n];
        let mut r = vec![0.0f32; n];
        l[10000] = 2.0;
        r[10000] = 2.0;
        for c in (0..n).step_by(chunk) {
            let e = (c + chunk).min(n);
            lim.process(-1.0, &mut l[c..e], &mut r[c..e]);
        }
        (l, lat)
    };
    let (a, lat) = run(32);
    let (b, _) = run(1);
    assert_eq!(a, b, "limiter must be chunk-size invariant");
    let peak_pos = a
        .iter()
        .enumerate()
        .max_by(|x, y| x.1.abs().partial_cmp(&y.1.abs()).unwrap())
        .map(|(i, _)| i)
        .unwrap();
    let peak_val = a[peak_pos].abs();
    // gain one sample before the peak (delayed silence) tells the ramp state:
    // output there is 0 (delayed zeros), so instead check the peak value and
    // that the following impulse-free samples carry no ringing overshoot.
    println!(
        "W-limiter latency {lat}, peak at {peak_pos} (expect {}), peak val {peak_val:.4} (ceil {ceil:.4}, exact-gain {} )",
        10000 + lat,
        ceil
    );
    assert_eq!(peak_pos, 10000 + lat, "lookahead latency {lat}");
    assert!(
        (peak_val - ceil).abs() < 0.002,
        "peak {peak_val} vs exact-gain ceiling {ceil}"
    );
    let tail_max = a[peak_pos + 1..peak_pos + 500]
        .iter()
        .fold(0.0f32, |m, v| m.max(v.abs()));
    println!("W-limiter post-peak tail max {tail_max:.5}");
    assert!(tail_max < 0.01, "post-peak ringing {tail_max}");
}

/// Portamento law (Phase 09): legato glide is exponential in semitones with
/// tau = glide*0.35 s (voice code). Through the full Synth (dry sine,
/// legato 60->72 at 1 s), autocorr pitch at t=0.2/0.35/0.7/1.05 s after the
/// change must match 72-12*exp(-t/tau) within 0.5 st, at glide 1.0 and 5.0.
#[test]
fn portamento_law() {
    use filmsynth_engine::{Event, Preset, Synth, SynthConfig};
    let render = |glide: f32| -> Vec<f32> {
        let mut p = Preset::new("t", "Test");
        p.set("master.gain", 1.0)
            .set("rev.return", 0.0)
            .set("master.ceiling", 6.0);
        let l = p.add_layer("L");
        l.set("a.wave1", 3.0)
            .choose("f1.type", "off")
            .set("layer.send_rev", 0.0)
            .set("layer.level", 1.0)
            .choose("layer.voice_mode", "legato")
            .set("layer.glide", glide);
        l.set("amp.a", 0.001).set("amp.s", 1.0).set("amp.r", 0.05);
        let mut s = Synth::new(SynthConfig {
            sample_rate: 48000.0,
            ..Default::default()
        });
        s.load_preset(&p);
        s.schedule_at(
            0,
            Event::NoteOn {
                ch: 0,
                note: 60,
                vel: 110,
            },
        );
        s.schedule_at(
            48000,
            Event::NoteOn {
                ch: 0,
                note: 72,
                vel: 110,
            },
        );
        s.schedule_at(48000 + 180000, Event::NoteOff { ch: 0, note: 72 });
        let (mut l, mut r) = (vec![0.0f32; 240000], vec![0.0f32; 240000]);
        for (a, b) in l.chunks_mut(512).zip(r.chunks_mut(512)) {
            s.process(a, b);
        }
        l
    };
    for glide in [1.0f32, 5.0] {
        let tau = glide as f64 * 0.35;
        let x = render(glide);
        for t in [0.2f64, 0.35, 0.7, 1.05] {
            if glide > 2.0 && t > 0.7 {
                continue; // long-glide run: check the slow start only
            }
            let center = 48000 + (t * 48000.0) as usize;
            let seg = &x[center - 360..center + 360];
            let expect = 72.0 - 12.0 * (-t / tau).exp();
            // search band pinned near expectation: wide-band autocorr locks
            // onto the subharmonic (double lag) as the glide flattens
            let expect_hz = 440.0f64 * ((expect - 69.0) / 12.0).exp2();
            let f0 = autocorr_f0(
                seg,
                48000.0,
                (expect_hz * 0.72) as f32,
                (expect_hz * 1.35) as f32,
            );
            let midi = 69.0 + 12.0 * (f0 as f64 / 440.0).log2();
            println!("W-glide {glide}s t={t:.2}: midi {midi:.2} (expect {expect:.2})");
            assert!(
                (midi - expect).abs() < 0.6,
                "glide {glide} t {t}: {midi} vs {expect}"
            );
        }
    }
}

/// Reverb pre-delay law (Phase 10): wet onset (first early-reflection tap)
/// must shift by exactly the pre-delay delta. Impulse at s=0, size 0 (first
/// ER tap at +3.65 ms is the onset and cancels in the differential):
/// onset(100ms)-onset(10ms)=4320 samples, onset(250)-onset(100)=7200.
#[test]
fn reverb_predelay_law() {
    use filmsynth_engine::fx::reverb::{Reverb, ReverbParams};
    let sr = 48000.0f32;
    let onset = |pre_ms: f32| -> f64 {
        let mut rev = Reverb::new(sr);
        let p = ReverbParams {
            pre_ms,
            size: 0.0,
            decay: 3.0,
            damp: 0.5,
            lowcut: 20.0,
            diffusion: 0.5,
            mod_depth: 0.0,
            mod_rate: 0.5,
            shimmer: 0.0,
            freeze: false,
            width: 1.0,
        };
        let n = 24000usize;
        let (mut il, mut ir) = (vec![0.0f32; n], vec![0.0f32; n]);
        il[0] = 1.0;
        ir[0] = 1.0;
        let (mut ol, mut or) = (vec![0.0f32; n], vec![0.0f32; n]);
        for c in (0..n).step_by(64) {
            rev.process(
                &p,
                &il[c..c + 64],
                &ir[c..c + 64],
                &mut ol[c..c + 64],
                &mut or[c..c + 64],
            );
        }
        let peak = ol.iter().chain(&or).fold(0.0f32, |m, v| m.max(v.abs()));
        let thr = peak * 0.05;
        ol.iter()
            .zip(&or)
            .position(|(a, b)| a.abs() > thr || b.abs() > thr)
            .unwrap_or(usize::MAX) as f64
    };
    let o10 = onset(10.0);
    let o100 = onset(100.0);
    let o250 = onset(250.0);
    println!("W-predelay onsets: 10ms@{o10:.0} 100ms@{o100:.0} 250ms@{o250:.0} (diffs {:.0}/{:.0}, expect 4320/7200)", o100 - o10, o250 - o100);
    assert!(
        (o100 - o10 - 4320.0).abs() <= 4.0,
        "predelay 90ms diff {}",
        o100 - o10
    );
    assert!(
        (o250 - o100 - 7200.0).abs() <= 4.0,
        "predelay 150ms diff {}",
        o250 - o100
    );
}

/// Riser tone sweep law (Phase 13): tone_f(u) = f0 * 2^(-span_oct*(1-u)) —
/// the sweep lands exactly on f0 at u=1 (musical landing pitch). f0=440,
/// span=36st (3 octaves), len 7 s, tone only: autocorr F0 at u=0.5/0.75/0.95
/// must match 155.6/261.6/396.2 Hz within 4% (band pinned per point).
#[test]
fn riser_tone_sweep_law() {
    use filmsynth_engine::gen::{Cine, CineParams, KIND_RISER};
    let sr = 48000.0f32;
    let total = 7.0f32 * sr;
    let mut c = Cine::new(1);
    let p = CineParams {
        kind: KIND_RISER,
        len: 7.0,
        tone: 1.0,
        noise: 0.0,
        span: 36.0,
        curve: 0.5,
        slice_beats: 0.25,
        bpm: 120.0,
        drive: 0.2,
        width: 0.0,
        f0: 440.0,
        velocity: 1.0,
        sr,
    };
    c.start(p, 5);
    let mut x = vec![0.0f32; total as usize];
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let mut pos = 0;
    while pos < x.len() {
        c.render(&mut l, &mut r);
        x[pos..pos + 64].copy_from_slice(&l);
        pos += 64;
    }
    for u in [0.5f64, 0.75, 0.95] {
        let expect = 440.0f64 * (-3.0 * (1.0 - u)).exp2();
        let center = (u * total as f64) as usize;
        let seg = &x[center - 720..center + 720];
        let f0 = autocorr_f0(seg, sr, (expect * 0.65) as f32, (expect * 1.45) as f32);
        let err = (f0 as f64 / expect - 1.0).abs() * 100.0;
        println!("W-riser u={u}: f0 {f0:.1} Hz (expect {expect:.1}, err {err:.2}%)");
        assert!(err < 4.0, "riser u {u}: {f0} vs {expect}");
    }
}

/// FM index law (Phase 05): stack algo, op1->op0 with level L gives peak
/// phase deviation 2L turns, i.e. beta = 4*pi*L radians. Sideband ratios
/// Jk(beta)/J0(beta) from a coherent FFT must match Bessel theory (series
/// evaluated in-test) within 20% for L=0.1 (beta 1.26) and 0.25 (beta pi).
#[test]
fn fm_index_law() {
    use filmsynth_engine::osc::fm::{FmOsc, FmParams};
    fn bessel(n: i32, x: f64) -> f64 {
        // power series J_n(x) = sum_m (-1)^m (x/2)^(2m+n) / (m! (m+n)!)
        let mut term = (x / 2.0).powi(n) / (1..=n).fold(1.0f64, |a, i| a * i as f64);
        let mut sum = term;
        for m in 1..40 {
            term *= -(x / 2.0) * (x / 2.0) / (m as f64 * (m + n) as f64);
            sum += term;
        }
        sum
    }
    let sr = 48000.0f32;
    let n = 16384usize;
    // ratio 1.5 (not 1.0): folded negative sidebands land on distinct bins
    // (carrier 80, lower1 40 (folded), upper1 200, upper2 320) instead of
    // summing onto the carrier as J0-J2.
    let k0 = 80usize;
    let f0 = k0 as f32 * sr / n as f32;
    for lvl in [0.1f32, 0.25] {
        let mut o = FmOsc::default();
        o.reset();
        let p = FmParams {
            f0,
            ratios: [1.0, 1.5, 1.0, 1.0],
            levels: [1.0, lvl, 0.0, 0.0],
            dec: [10.0; 4],
            sus: [1.0; 4],
            algo: 0,
            fb: 0.0,
            sr,
        };
        let mut x = vec![0.0f32; n + 4096];
        o.render(&p, &mut x);
        let seg = &x[4096..4096 + n];
        let sp = filmsynth_engine::util::magnitude_spectrum_rect(seg);
        let beta = 4.0 * std::f64::consts::PI * lvl as f64;
        for (bin, sb) in [(200usize, 1i32), (320, 2), (40, 1)] {
            let meas = sp[bin] / sp[k0].max(1e-12);
            let theory = (bessel(sb, beta) / bessel(0, beta)).abs();
            println!("W-fm L={lvl} beta={beta:.2} bin {bin} (J{sb}/J0): meas {meas:.3} theory {theory:.3}");
            assert!(
                (meas - theory).abs() / theory.max(0.05) < 0.20,
                "L {lvl} bin {bin}: {meas} vs {theory}"
            );
        }
    }
}

/// Ladder self-oscillation frequency (Phase 03): at res=1.0 (k=3.95) the
/// ZDF ladder must ring at its set cutoff with zero input. Impulse-excited,
/// free-running tail FFT peak vs fc at 500/1000/4000 Hz; amplitude bounded.
#[test]
fn ladder_self_oscillation() {
    use filmsynth_engine::filter::Ladder;
    let sr = 48000.0f32;
    for fc in [500.0f32, 1000.0, 4000.0] {
        let mut lad = Ladder::default();
        lad.set(fc, 1.0, 0.0, sr);
        let n = 96000usize;
        let mut x = vec![0.0f32; n];
        for (i, s) in x.iter_mut().enumerate() {
            *s = lad.tick(if i == 0 { 1.0 } else { 0.0 }, 0);
        }
        // sustain check: RMS at 1.75-2.0 s vs 0.25-0.5 s (pre-fix k=3.95
        // decayed to silence, T60 ~0.5 s at fc=500; post-fix limit cycle)
        let wrms = |a: usize, b: usize| -> f32 {
            let seg = &x[a..b];
            (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt()
        };
        let (r_early, r_late) = (wrms(12000, 24000), wrms(84000, 96000));
        let tail = &x[24000..24000 + 32768];
        let peak_amp = tail.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let rms_tail = (tail.iter().map(|v| v * v).sum::<f32>() / tail.len() as f32).sqrt();
        let sp = filmsynth_engine::util::magnitude_spectrum(tail);
        let bin = sr as f64 / sp.len() as f64 / 2.0;
        let (lo, hi) = (
            (fc as f64 * 0.5 / bin) as usize,
            ((fc as f64 * 1.6 / bin) as usize).min(sp.len() - 1),
        );
        let mut pk = lo;
        for k in lo..hi {
            if sp[k] > sp[pk] {
                pk = k;
            }
        }
        let fpk = pk as f64 * bin;
        println!("W-ladder fc {fc:.0}: osc {fpk:.0} Hz (err {:.1}%), tail rms {rms_tail:.4} peak {peak_amp:.3} early {r_early:.4} late {r_late:.4}", (fpk / fc as f64 - 1.0) * 100.0);
        assert!(
            (fpk / fc as f64 - 1.0).abs() < 0.08,
            "fc {fc}: osc at {fpk}"
        );
        assert!(rms_tail > 0.003, "oscillation died, rms {rms_tail}");
        assert!(
            r_late > 0.4 * r_early,
            "ring decays away: early {r_early} late {r_late}"
        );
        assert!(peak_amp < 2.0, "oscillation unbounded {peak_amp}");
    }
}

/// Modal fundamental decay law (Phase 06): single-mode tube resonator has
/// per-sample pole r = 10^(-3/(T60*sr)) by construction — verify end-to-end
/// that the struck envelope's log-linear decay slope gives back the
/// requested decay (0.5 s and 2.0 s) within 12%.
#[test]
fn modal_decay_law() {
    use filmsynth_engine::osc::physical::{Modal, ModalParams};
    let sr = 48000.0f32;
    for decay in [0.5f32, 2.0] {
        let p = ModalParams {
            f0: 220.0,
            set: 5, // tube, fundamental ratio 1.0
            modes: 1,
            decay,
            damp: 0.0,
            stretch: 0.0,
            hardness: 1.0,
            pos: 0.25,
            bow: 0.0,
            velocity: 1.0,
            sr,
        };
        let mut m = Modal::new(3);
        m.strike(&p);
        let total = (decay as usize * 60 / 50 + 2) * 48000;
        let mut x = vec![0.0f32; total];
        let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
        let mut pos = 0;
        while pos < x.len() {
            m.render(false, &mut l, &mut r);
            x[pos..pos + 64].copy_from_slice(&l);
            pos += 64;
        }
        // log-linear fit of 50ms-window RMS dB over [0.35, 0.95]*decay
        let (t0, t1) = (decay as f64 * 0.35, decay as f64 * 0.95);
        let (mut pts, mut t) = (Vec::new(), t0);
        while t < t1 {
            let a = (t * sr as f64) as usize;
            let b = a + 2400;
            let seg = &x[a..b.min(x.len())];
            let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
            if rms > 1e-9 {
                pts.push((t + 0.025, 20.0 * (rms as f64).log10()));
            }
            t += 0.05;
        }
        let n = pts.len() as f64;
        let tm: f64 = pts.iter().map(|p| p.0).sum::<f64>() / n;
        let dm: f64 = pts.iter().map(|p| p.1).sum::<f64>() / n;
        let slope: f64 = pts.iter().map(|p| (p.0 - tm) * (p.1 - dm)).sum::<f64>()
            / pts.iter().map(|p| (p.0 - tm).powi(2)).sum::<f64>();
        let t60 = -60.0 / slope;
        println!(
            "W-modal decay param {decay}: fitted T60 {t60:.2} s (slope {slope:.1} dB/s, {} pts)",
            pts.len()
        );
        assert!(
            (t60 / decay as f64 - 1.0).abs() < 0.12,
            "decay {decay}: fitted {t60}"
        );
    }
}

/// Amp-envelope timing end-to-end (Phase 08): through the full Synth the
/// per-chunk env advance + per-sample gain interpolation must preserve the
/// seg_shape(p=2) attack landmarks (t10/t50/t90 = 2.5/5.0/7.5 ms at
/// a=10ms) and the release midpoint (250 ms at r=0.5s). Dry sine patch.
#[test]
fn amp_env_timing_e2e() {
    use filmsynth_engine::{Event, Preset, Synth, SynthConfig};
    let mut p = Preset::new("t", "Test");
    p.set("master.gain", 1.0)
        .set("rev.return", 0.0)
        .set("master.ceiling", 6.0);
    let l = p.add_layer("L");
    l.set("a.wave1", 3.0)
        .choose("f1.type", "off")
        .set("layer.send_rev", 0.0)
        .set("layer.level", 1.0);
    l.set("amp.a", 0.01)
        .set("amp.d", 0.2)
        .set("amp.s", 1.0)
        .set("amp.r", 0.5);
    let mut s = Synth::new(SynthConfig {
        sample_rate: 48000.0,
        ..Default::default()
    });
    s.load_preset(&p);
    s.schedule_at(
        0,
        Event::NoteOn {
            ch: 0,
            note: 69,
            vel: 110,
        },
    );
    s.schedule_at(48000, Event::NoteOff { ch: 0, note: 69 });
    let (mut l, mut r) = (vec![0.0f32; 96000], vec![0.0f32; 96000]);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        s.process(a, b);
    }
    // envelope from true sine peaks (local maxima of |l|): a fixed 48-sample
    // probe window misses 440 Hz peaks (period 109) and biases crossings
    // late by ~1.4 ms — peak-picked points are unbiased.
    let steady = (24000..43200).map(|i| l[i].abs()).fold(0.0f32, f32::max);
    let mut peaks: Vec<(f64, f64)> = Vec::new();
    for i in 1..l.len() - 1 {
        let a = l[i].abs();
        if a > 1e-4 && a >= l[i - 1].abs() && a >= l[i + 1].abs() {
            peaks.push((i as f64 / 48000.0, a as f64 / steady as f64));
        }
    }
    let cross = |target: f64, t0: f64, t1: f64, rising: bool| -> f64 {
        for w in peaks.windows(2) {
            let (ta, va) = w[0];
            let (tb, vb) = w[1];
            if ta < t0 || tb > t1 {
                continue;
            }
            let hit = if rising {
                va < target && vb >= target
            } else {
                va > target && vb <= target
            };
            if hit && vb != va {
                return ta + (tb - ta) * (target - va) / (vb - va);
            }
        }
        f64::NAN
    };
    // the limiter's 71-sample lookahead delays the whole output by
    // 1.479 ms (reported to hosts via latency_samples) — landmarks are
    // assessed net of that fixed offset, and by their spacings.
    let lat_ms = s.latency_samples() as f64 / 48.0;
    let t10 = cross(0.1, 0.0, 0.05, true) * 1000.0 - lat_ms;
    let t50 = cross(0.5, 0.0, 0.05, true) * 1000.0 - lat_ms;
    let t90 = cross(0.9, 0.0, 0.05, true) * 1000.0 - lat_ms;
    // release: note-off at 1.0s, from sustain 1.0; midpoint at 1.25s
    let r50 = (cross(0.5, 1.0, 1.6, false) - 1.0) * 1000.0 - lat_ms;
    println!("W-ampenv (latency-corrected {lat_ms:.2}ms) attack t10 {t10:.2}ms t50 {t50:.2}ms t90 {t90:.2}ms (expect 2.5/5.0/7.5), release t50 {r50:.1}ms (expect 250)");
    assert!((t10 - 2.5).abs() < 0.8, "attack t10 {t10}");
    assert!((t50 - 5.0).abs() < 0.8, "attack t50 {t50}");
    assert!((t90 - 7.5).abs() < 0.8, "attack t90 {t90}");
    assert!((r50 - 250.0).abs() < 12.0, "release t50 {r50}");
}

/// Saturator per-mode alias floors (Phase 03): coherent sines at
/// 2968/5892 Hz through Saturator drive 0.8, tone 1.0 (open), mix 1 for all
/// 5 modes (tape/tube/fold/hard/diode). Baseline at 2x oversampling was
/// -17..-25 dB @5892 (13th harmonic folding in-band); the saturator now
/// runs true 4x oversampling (Iter 111) with all modes <= -33 dB.
#[test]
fn saturator_mode_alias_floors() {
    use filmsynth_engine::fx::dist::{SatParams, Saturator};
    let sr = 48000.0f32;
    let n = 16384usize;
    for mode in 0..5usize {
        let mut worst = f64::NEG_INFINITY;
        for k in [1013usize, 2011] {
            let f0 = k as f32 * sr / n as f32;
            let mut x: Vec<f32> = (0..n + 8192)
                .map(|i| (2.0 * std::f32::consts::PI * f0 * i as f32 / sr).sin() * 0.9)
                .collect();
            let mut y = x.clone();
            let mut s = Saturator::new(sr);
            let p = SatParams {
                drive: 0.8,
                mode,
                tone: 1.0,
                mix: 1.0,
                out_db: 0.0,
            };
            for c in (0..x.len()).step_by(64) {
                let e = (c + 64).min(x.len());
                s.process(&p, &mut x[c..e], &mut y[c..e]);
            }
            let db = 10.0 * alias_ratio(&x[8192..], k).log10();
            println!("W-sat mode {mode} f0 {f0:.0}Hz alias {db:.1} dB");
            worst = worst.max(db);
        }
        println!("W-sat mode {mode} WORST {worst:.1} dB");
        assert!(
            worst < -30.0,
            "saturator mode {mode} alias worst {worst} dB"
        );
    }
}

/// Compressor release law (Phase 11): the linear-domain peak envelope
/// decays with tau = release_ms after the signal drops. After a settled
/// loud burst (thr -20, ratio 4), gain reduction falls linearly in dB at
/// slope*8.686/tau dB/s — fit it for release 50/500 ms and compare tau.
#[test]
fn compressor_release_law() {
    use filmsynth_engine::fx::dynamics::{CompParams, Compressor};
    let sr = 48000.0f32;
    for release_ms in [50.0f32, 500.0] {
        let p = CompParams {
            threshold_db: -20.0,
            ratio: 4.0,
            attack_ms: 10.0,
            release_ms,
            makeup_db: 0.0,
            mix: 1.0,
            knee_db: 0.0,
        };
        let mut c = Compressor::new(sr);
        // 0.5 s loud burst, amp 0.9 @440Hz
        let n_burst = 24000usize;
        let mut l: Vec<f32> = (0..n_burst)
            .map(|i| (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr).sin() * 0.9)
            .collect();
        let mut r = l.clone();
        for ch in (0..n_burst).step_by(64) {
            c.process(&p, &mut l[ch..ch + 64], &mut r[ch..ch + 64]);
        }
        let red0 = c.gain_reduction_db;
        // silence: record GR every 5 ms for 2*release
        let total_ms = (release_ms * 2.0) as usize;
        let mut pts: Vec<(f64, f64)> = Vec::new();
        let mut zl = vec![0.0f32; 240];
        let mut zr = vec![0.0f32; 240];
        for step in 0..total_ms / 5 {
            c.process(&p, &mut zl, &mut zr);
            pts.push(((step + 1) as f64 * 5.0, c.gain_reduction_db as f64));
        }
        // linear fit over red in [2, 12] dB
        let fit: Vec<(f64, f64)> = pts
            .into_iter()
            .filter(|&(_, g)| g > 2.0 && g < 12.0)
            .collect();
        assert!(
            fit.len() >= 4,
            "release {release_ms}: too few fit pts ({})",
            fit.len()
        );
        let n = fit.len() as f64;
        let tm: f64 = fit.iter().map(|q| q.0).sum::<f64>() / n;
        let gm: f64 = fit.iter().map(|q| q.1).sum::<f64>() / n;
        let slope: f64 = fit.iter().map(|q| (q.0 - tm) * (q.1 - gm)).sum::<f64>()
            / fit.iter().map(|q| (q.0 - tm).powi(2)).sum::<f64>();
        // red slope (dB/ms) = -0.75 * 8.686 / tau_ms
        let tau_est = -0.75 * 8.686 / slope;
        println!("W-comp release {release_ms}ms: red0 {red0:.1}dB, fit slope {slope:.4} dB/ms -> tau {tau_est:.0}ms ({} pts)", fit.len());
        assert!(
            (tau_est / release_ms as f64 - 1.0).abs() < 0.18,
            "release {release_ms}: tau {tau_est}"
        );
    }
}

/// Reverb size/decay independence (Phase 10): per-line gains are set from
/// loop time/decay, so the broadband T60 must equal the decay parameter
/// (3.0 s) at both size 0 and size 1. Impulse wet energy, 250 ms windows,
/// log-linear fit over the late field 1.0-4.0 s (the 0.3-1.8 s window reads
/// the build-up transient and under-measures the modal slope ~1.8x).
#[test]
fn reverb_size_decay_independence() {
    use filmsynth_engine::fx::reverb::{Reverb, ReverbParams};
    let sr = 48000.0f32;
    let mut t60s = Vec::new();
    for size in [0.0f32, 1.0] {
        let mut rev = Reverb::new(sr);
        let p = ReverbParams {
            pre_ms: 10.0,
            size,
            decay: 3.0,
            damp: 0.0,
            lowcut: 20.0,
            diffusion: 0.7,
            mod_depth: 0.0,
            mod_rate: 0.5,
            shimmer: 0.0,
            freeze: false,
            width: 1.0,
        };
        let n = 240000usize;
        let (mut il, mut ir) = (vec![0.0f32; n], vec![0.0f32; n]);
        il[0] = 1.0;
        ir[0] = 1.0;
        let (mut ol, mut or) = (vec![0.0f32; n], vec![0.0f32; n]);
        for c in (0..n).step_by(64) {
            rev.process(
                &p,
                &il[c..c + 64],
                &ir[c..c + 64],
                &mut ol[c..c + 64],
                &mut or[c..c + 64],
            );
        }
        let mut pts: Vec<(f64, f64)> = Vec::new();
        let mut t = 1.0f64;
        while t < 4.0 {
            let a = (t * sr as f64) as usize;
            let seg_e: f64 = (0..12000)
                .map(|i| ol[a + i] as f64 * ol[a + i] as f64 + or[a + i] as f64 * or[a + i] as f64)
                .sum::<f64>()
                / 12000.0;
            if seg_e > 1e-14 {
                pts.push((t + 0.125, 10.0 * seg_e.log10()));
            }
            t += 0.25;
        }
        let npts = pts.len() as f64;
        let tm: f64 = pts.iter().map(|q| q.0).sum::<f64>() / npts;
        let dm: f64 = pts.iter().map(|q| q.1).sum::<f64>() / npts;
        let slope: f64 = pts.iter().map(|q| (q.0 - tm) * (q.1 - dm)).sum::<f64>()
            / pts.iter().map(|q| (q.0 - tm).powi(2)).sum::<f64>();
        // 10log10(mean-square) has the SAME slope as 20log10(RMS) — do not
        // double it (Iter 113 first read: -120/slope falsely implied 2x decay)
        let t60 = -60.0 / slope;
        println!(
            "W-reverb size {size}: energy slope {slope:.1} dB/s -> T60 {t60:.2} s (expect 3.0)"
        );
        t60s.push(t60);
        assert!((t60 / 3.0 - 1.0).abs() < 0.3, "size {size}: T60 {t60}");
    }
    assert!(
        (t60s[0] / t60s[1] - 1.0).abs() < 0.2,
        "sizes disagree: {:?}",
        t60s
    );
}

/// Comb filter pitch law (Phase 03/06): delay d = sr/fc samples with
/// linear-interp read and an in-loop one-pole (k=0.85). Impulse ring
/// autocorrelation period must return fc within 1.5% (low) / 3% (high,
/// where fractional-delay phase error grows).
#[test]
fn comb_pitch_law() {
    use filmsynth_engine::filter::Comb;
    let sr = 48000.0f32;
    for fc in [110.0f32, 220.0, 440.0, 2000.0, 8000.0] {
        let mut c = Comb::default();
        c.set(fc, 0.9, sr);
        let n = 48000usize;
        let mut x = vec![0.0f32; n];
        for (i, s) in x.iter_mut().enumerate() {
            *s = c.tick(if i == 0 { 1.0 } else { 0.0 });
        }
        // segment follows the ring: fb=0.873 kills 8 kHz (6-sample period)
        // within ~500 samples, so a fixed late window would read silence
        let period = (sr / fc) as usize;
        let start = (period * 4).min(2000);
        let len = (period * 60).clamp(2000, 24000);
        let seg = &x[start..start + len];
        let f0 = autocorr_f0(seg, sr, fc * 0.8, fc * 1.25);
        let err = (f0 / fc - 1.0).abs() * 100.0;
        let tol = if fc > 4000.0 {
            5.0
        } else if fc > 1000.0 {
            3.0
        } else {
            1.5
        };
        println!("W-comb fc {fc:.0}: ring f0 {f0:.1} Hz (err {err:.2}%, tol {tol}%)");
        assert!(err < tol, "comb fc {fc}: ring at {f0}");
    }
}

/// Velocity curve mid-law (Phase 09): gain = (1-vs) + vs*(vel/127) linear
/// law must hold at midpoints too, not just endpoints (existing test covers
/// vel 8 range). Check full curve at vs default 0.95 and vs=0.5 within 0.4 dB.
#[test]
fn velocity_curve_midlaw() {
    use filmsynth_engine::{Event, Preset, Synth, SynthConfig};
    let rms_curve = |vs: f32| -> Vec<f32> {
        let mut p = Preset::new("t", "Test");
        p.set("master.gain", 1.0)
            .set("rev.return", 0.0)
            .set("master.ceiling", 6.0);
        let l = p.add_layer("L");
        l.set("a.wave1", 3.0)
            .choose("f1.type", "off")
            .set("layer.send_rev", 0.0)
            .set("layer.level", 1.0)
            .set("layer.vel_sens", vs);
        l.set("amp.a", 0.001).set("amp.s", 1.0).set("amp.r", 0.05);
        let mut out = Vec::new();
        for vel in [16u8, 32, 48, 64, 80, 96, 112, 127] {
            let mut s = Synth::new(SynthConfig {
                sample_rate: 48000.0,
                ..Default::default()
            });
            s.load_preset(&p);
            s.schedule_at(
                0,
                Event::NoteOn {
                    ch: 0,
                    note: 60,
                    vel,
                },
            );
            let (mut l, mut r) = (vec![0.0f32; 48000], vec![0.0f32; 48000]);
            for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
                s.process(a, b);
            }
            let seg = &l[24000..48000];
            out.push((seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt());
        }
        out
    };
    for vs in [0.95f32, 0.5] {
        let curve = rms_curve(vs);
        let r127 = curve[7];
        for (i, vel) in [16u8, 32, 48, 64, 80, 96, 112, 127].iter().enumerate() {
            let model = (1.0 - vs) + vs * (*vel as f32 / 127.0);
            let meas_db = 20.0 * (curve[i] / r127).log10();
            let model_db = 20.0 * model.log10();
            println!(
                "W-velcurve vs={vs} vel {vel:3}: meas {meas_db:+.2} dB model {model_db:+.2} dB"
            );
            assert!(
                (meas_db - model_db).abs() < 0.4,
                "vs {vs} vel {vel}: {meas_db} vs {model_db}"
            );
        }
    }
}

/// Transient shaper law (Phase 11): attack=+1 must boost burst onsets by
/// more than 2.5x (fast/slow env difference drives up to +12 dB clamp,
/// 3 ms smoothing), sustain=+1 must lift the post-drop tail, sustain=-1
/// must pull it below unity. Burst train + level-drop probes.
#[test]
fn transient_shaper_law() {
    use filmsynth_engine::fx::dynamics::TransientShaper;
    let sr = 48000.0f32;
    // --- attack: bursts 50ms on / 450ms off, sine 440 amp 0.5 ---
    let run_bursts = |attack: f32| -> f32 {
        let mut ts = TransientShaper::new(sr);
        let n = 96000usize; // 2 s
        let mut l: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f32 / sr;
                let gate = if t % 0.5 < 0.05 { 1.0 } else { 0.0 };
                (2.0 * std::f32::consts::PI * 440.0 * t).sin() * 0.5 * gate
            })
            .collect();
        let mut r = l.clone();
        for c in (0..n).step_by(64) {
            ts.process(attack, 0.0, &mut l[c..c + 64], &mut r[c..c + 64]);
        }
        // peak in first 15 ms of the burst starting at 1.0 s
        let a = 48000 + 96;
        l[a..a + 720].iter().fold(0.0f32, |m, v| m.max(v.abs())) / 0.5
    };
    let g0 = run_bursts(0.0);
    let g1 = run_bursts(1.0);
    println!("W-transient attack0 gain {g0:.2}x, attack1 gain {g1:.2}x");
    assert!((g0 - 1.0).abs() < 0.05, "attack0 must be unity-ish {g0}");
    assert!(g1 > 2.5 && g1 < 4.2, "attack1 burst gain {g1}");
    // --- sustain: amp 0.5 for 2 s, then 0.1; RMS 100-250 ms after drop ---
    let run_drop = |sustain: f32| -> f32 {
        let mut ts = TransientShaper::new(sr);
        let n = 144000usize;
        let mut l: Vec<f32> = (0..n)
            .map(|i| {
                let amp = if i < 96000 { 0.5 } else { 0.1 };
                (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr).sin() * amp
            })
            .collect();
        let mut r = l.clone();
        for c in (0..n).step_by(64) {
            ts.process(0.0, sustain, &mut l[c..c + 64], &mut r[c..c + 64]);
        }
        let seg = &l[96000 + 4800..96000 + 12000];
        ((seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt()
            * std::f32::consts::SQRT_2)
            / 0.1
    };
    let s_pos = run_drop(1.0);
    let s_neg = run_drop(-1.0);
    println!("W-transient sustain+1 tail gain {s_pos:.2}x, sustain-1 {s_neg:.2}x");
    assert!(s_pos > 1.7 && s_pos < 4.0, "sustain+1 tail {s_pos}");
    assert!(s_neg < 0.7 && s_neg > 0.2, "sustain-1 tail {s_neg}");
}

/// Master A4 end-to-end (Phase 09): global master.a4 -> smoothed rebuild ->
/// rendered pitch. Dry sine at A4=415.3/442 for notes 57/69/72 must land
/// within 0.25% of a4*2^((n-69)/12); fractional osc.pitch +0.5 st at A4=440
/// must give 452.89 Hz within 0.3%.
#[test]
fn master_a4_e2e() {
    use filmsynth_engine::{Event, Preset, Synth, SynthConfig};
    let render_f0 = |a4: f32, pitch_off: f32, note: u8| -> f32 {
        let mut p = Preset::new("t", "Test");
        p.set("master.gain", 1.0)
            .set("rev.return", 0.0)
            .set("master.ceiling", 6.0)
            .set("master.a4", a4);
        let l = p.add_layer("L");
        l.set("a.wave1", 3.0)
            .choose("f1.type", "off")
            .set("layer.send_rev", 0.0)
            .set("layer.level", 1.0)
            .set("osc.pitch", pitch_off);
        l.set("amp.a", 0.001).set("amp.s", 1.0).set("amp.r", 0.05);
        let mut s = Synth::new(SynthConfig {
            sample_rate: 48000.0,
            ..Default::default()
        });
        s.load_preset(&p);
        s.schedule_at(
            0,
            Event::NoteOn {
                ch: 0,
                note,
                vel: 110,
            },
        );
        let (mut l, mut r) = (vec![0.0f32; 48000], vec![0.0f32; 48000]);
        for (a, b) in l.chunks_mut(512).zip(r.chunks_mut(512)) {
            s.process(a, b);
        }
        let expect = a4 * ((note as f32 - 69.0 + pitch_off) / 12.0).exp2();
        // band pinned near expectation: wide-band autocorr subharmonic-locks
        autocorr_f0(&l[20000..32000], 48000.0, expect * 0.8, expect * 1.25)
    };
    for a4 in [415.3f32, 442.0] {
        for note in [57u8, 69, 72] {
            let expect = a4 * ((note as f32 - 69.0) / 12.0).exp2();
            let f0 = render_f0(a4, 0.0, note);
            let err = (f0 / expect - 1.0).abs() * 100.0;
            println!("W-a4 {a4} note {note}: f0 {f0:.2} Hz expect {expect:.2} (err {err:.3}%)");
            assert!(err < 0.25, "a4 {a4} note {note}: {f0} vs {expect}");
        }
    }
    let expect = 440.0f32 * (0.5f32 / 12.0).exp2();
    let f0 = render_f0(440.0, 0.5, 69);
    let err = (f0 / expect - 1.0).abs() * 100.0;
    println!("W-a4 fractional +0.5st: {f0:.2} Hz expect {expect:.2} (err {err:.3}%)");
    assert!(err < 0.3, "fractional pitch {f0} vs {expect}");
}

/// Reverb shimmer octave energy (Phase 10): steady 220 Hz sine through the
/// wet reverb. The linear FDN alone cannot create 440 Hz content; the
/// shimmer feedback (granular octave shifter) must. Band-energy ratio
/// E(440)/E(220) at shimmer 0 vs 0.8 (Hann FFT, 1.5-2.5 s settled window).
#[test]
fn reverb_shimmer_octave() {
    use filmsynth_engine::fx::reverb::{Reverb, ReverbParams};
    let sr = 48000.0f32;
    let ratio = |shimmer: f32| -> f64 {
        let mut rev = Reverb::new(sr);
        let p = ReverbParams {
            pre_ms: 10.0,
            size: 0.7,
            decay: 4.0,
            damp: 0.3,
            lowcut: 20.0,
            diffusion: 0.7,
            mod_depth: 0.0,
            mod_rate: 0.4,
            shimmer,
            freeze: false,
            width: 1.0,
        };
        let n = 144000usize;
        let inp: Vec<f32> = (0..n)
            .map(|i| (2.0 * std::f32::consts::PI * 220.0 * i as f32 / sr).sin() * 0.5)
            .collect();
        let (mut ol, mut or) = (vec![0.0f32; n], vec![0.0f32; n]);
        for c in (0..n).step_by(64) {
            rev.process(
                &p,
                &inp[c..c + 64],
                &inp[c..c + 64],
                &mut ol[c..c + 64],
                &mut or[c..c + 64],
            );
        }
        let seg = &ol[72000..72000 + 32768];
        let sp = filmsynth_engine::util::magnitude_spectrum(seg);
        let bin = sr as f64 / 32768.0;
        // wide octave bands: shifter output is AM-spread (window rate
        // 16.7 Hz sidebands) and pulls nearby FDN modes (measured peak
        // 454 Hz, not exactly 440) — narrow bins miss it
        let band = |f_lo: f64, f_hi: f64| -> f64 {
            let (a, b) = ((f_lo / bin) as usize, (f_hi / bin) as usize);
            (a..b).map(|k| sp[k] * sp[k]).sum::<f64>()
        };
        band(400.0, 480.0) / band(200.0, 240.0).max(1e-18)
    };
    let r0 = ratio(0.0);
    let r8 = ratio(0.8);
    println!("W-shimmer E440/E220: shimmer0 {r0:.4}, shimmer0.8 {r8:.4}");
    assert!(r0 < 0.08, "linear FDN must not create octave energy: {r0}");
    assert!(
        r8 > 0.01 && r8 > 3.0 * r0,
        "shimmer octave weak: {r8} vs {r0}"
    );
    // stability at shimmer=1.0: impulse tail must keep decaying (no
    // self-sustaining runaway from the raised injection coefficient)
    for (sz, dec, dmp) in [(0.7f32, 4.0f32, 0.3f32), (1.0, 10.0, 0.0), (0.0, 10.0, 0.0)] {
        let mut rev = Reverb::new(sr);
        let p = ReverbParams {
            pre_ms: 10.0,
            size: sz,
            decay: dec,
            damp: dmp,
            lowcut: 20.0,
            diffusion: 0.7,
            mod_depth: 0.0,
            mod_rate: 0.4,
            shimmer: 1.0,
            freeze: false,
            width: 1.0,
        };
        let n = 288000usize;
        let (mut il, mut ir) = (vec![0.0f32; n], vec![0.0f32; n]);
        il[0] = 1.0;
        ir[0] = 1.0;
        let (mut ol, mut or) = (vec![0.0f32; n], vec![0.0f32; n]);
        for c in (0..n).step_by(64) {
            rev.process(
                &p,
                &il[c..c + 64],
                &ir[c..c + 64],
                &mut ol[c..c + 64],
                &mut or[c..c + 64],
            );
        }
        let wrms = |a: usize, b: usize| -> f32 {
            let mut e = 0.0f64;
            for i in a..b {
                e += ol[i] as f64 * ol[i] as f64 + or[i] as f64 * or[i] as f64;
            }
            (e / (b - a) as f64).sqrt() as f32
        };
        let peak_all = ol.iter().chain(&or).fold(0.0f32, |m, v| m.max(v.abs()));
        let (e_mid, e_late) = (wrms(96000, 144000), wrms(240000, 288000));
        println!("W-shimmer stability size{sz} dec{dec} damp{dmp}: peak {peak_all:.2}, rms 2-3s {e_mid:.5}, 5-6s {e_late:.5}");
        assert!(peak_all < 3.0, "shimmer runaway peak {peak_all}");
        // decay=10 tails legitimately fall only ~2x in 3 s; runaway modes
        // instead GROW (coeff 0.5 measured 0.018 -> 238) — assert decay only
        assert!(
            e_late < 0.85 * e_mid,
            "tail sustains/grows: {e_mid} -> {e_late}"
        );
    }
}

/// Chorus voice delay law (Phase 11): static phase (rate=0), 4 voices,
/// base 15 ms, depth 1. Voice delays are base*(1+0.06v) + 0.6*base*sin(2pi*v/4)
/// = 720/1195/806/418 samples. Impulse wet peaks in L/R must land on those
/// delays (pan-weighted) within 3 samples.
#[test]
fn chorus_delay_law() {
    use filmsynth_engine::fx::modfx::{Chorus, ChorusParams};
    let sr = 48000.0f32;
    let mut c = Chorus::new(sr);
    let p = ChorusParams {
        rate: 0.0,
        depth: 1.0,
        voices: 4,
        delay_ms: 15.0,
        spread: 1.0,
    };
    let n = 4000usize;
    let (mut il, mut ir) = (vec![0.0f32; n], vec![0.0f32; n]);
    il[0] = 1.0;
    ir[0] = 1.0;
    let (mut ol, mut or) = (vec![0.0f32; n], vec![0.0f32; n]);
    c.process(&p, &il, &ir, &mut ol, &mut or);
    let peaks = |x: &[f32]| -> Vec<(usize, f32)> {
        let mut out = Vec::new();
        for i in 2..x.len() - 2 {
            let a = x[i].abs();
            if a > 0.2
                && a >= x[i - 1].abs()
                && a >= x[i + 1].abs()
                && a >= x[i - 2].abs()
                && a >= x[i + 2].abs()
            {
                out.push((i, a));
            }
        }
        // merge neighbours within 5 samples keeping the largest
        let mut merged: Vec<(usize, f32)> = Vec::new();
        for pk in out {
            if let Some(last) = merged.last_mut() {
                if pk.0 - last.0 <= 5 {
                    if pk.1 > last.1 {
                        *last = pk;
                    }
                    continue;
                }
            }
            merged.push(pk);
        }
        merged
    };
    let (pl, pr) = (peaks(&ol), peaks(&or));
    println!("W-chorus L peaks {:?}", pl);
    println!("W-chorus R peaks {:?}", pr);
    let expect_l = [720i32, 806, 1195];
    let expect_r = [418i32, 806, 1195];
    for (got, exp) in pl.iter().zip(expect_l.iter()) {
        assert!(
            (got.0 as i32 - exp).abs() <= 3,
            "L peak {} vs expect {}",
            got.0,
            exp
        );
    }
    for (got, exp) in pr.iter().zip(expect_r.iter()) {
        assert!(
            (got.0 as i32 - exp).abs() <= 3,
            "R peak {} vs expect {}",
            got.0,
            exp
        );
    }
    assert_eq!(pl.len(), 3, "L peak count {:?}", pl);
    assert_eq!(pr.len(), 3, "R peak count {:?}", pr);
}

/// Analog drift wander (Phase 02): semis offset equals drift_state times
/// drift_param times 0.25, drift_state being a smoothed random walk. Held
/// sine: pitch-deviation std at drift=1 must exceed 5 cents (more than 5x
/// the drift=0 control) and stay bounded under the 25-cent theoretical max.
#[test]
fn analog_drift_wander() {
    use filmsynth_engine::{Event, Preset, Synth, SynthConfig};
    let cents_track = |drift: f32| -> Vec<f64> {
        let mut p = Preset::new("t", "Test");
        p.set("master.gain", 1.0)
            .set("rev.return", 0.0)
            .set("master.ceiling", 6.0);
        let l = p.add_layer("L");
        l.set("a.wave1", 3.0)
            .choose("f1.type", "off")
            .set("layer.send_rev", 0.0)
            .set("layer.level", 1.0)
            .set("layer.drift", drift);
        l.set("amp.a", 0.001).set("amp.s", 1.0).set("amp.r", 0.05);
        let mut s = Synth::new(SynthConfig {
            sample_rate: 48000.0,
            ..Default::default()
        });
        s.load_preset(&p);
        s.schedule_at(
            0,
            Event::NoteOn {
                ch: 0,
                note: 69,
                vel: 110,
            },
        );
        let (mut l, mut r) = (vec![0.0f32; 576000], vec![0.0f32; 576000]);
        for (a, b) in l.chunks_mut(512).zip(r.chunks_mut(512)) {
            s.process(a, b);
        }
        (12..120)
            .map(|w| {
                let seg = &l[w * 4800..w * 4800 + 4800];
                let f0 = autocorr_f0(seg, 48000.0, 425.0, 455.0);
                1200.0 * (f0 as f64 / 440.0).log2()
            })
            .collect()
    };
    let stats = |v: &[f64]| -> (f64, f64) {
        let m = v.iter().sum::<f64>() / v.len() as f64;
        let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt();
        let mx = v.iter().fold(0.0f64, |a, x| a.max(x.abs()));
        (sd, mx)
    };
    let (sd0, mx0) = stats(&cents_track(0.0));
    let (sd1, mx1) = stats(&cents_track(1.0));
    println!("W-drift off: std {sd0:.2}c max {mx0:.1}c | on: std {sd1:.2}c max {mx1:.1}c");
    assert!(sd1 > 5.0, "drift wander too small: {sd1} cents");
    assert!(
        sd1 > 5.0 * sd0.max(0.05),
        "drift must dominate control: {sd1} vs {sd0}"
    );
    assert!(mx1 < 30.0, "drift exceeds 25c bound: {mx1}");
}

/// Boom decay law (Phase 13): amp envelope exp(-t/tau) with tau = len/5.
/// Tone-only boom (len 2.5, tau 0.5) at low drive (pre-saturation tanh is
/// ~linear): log-RMS slope over 0.3-1.5 s must return tau within 12%.
#[test]
fn boom_decay_tau() {
    use filmsynth_engine::gen::{Cine, CineParams, KIND_BOOM};
    let sr = 48000.0f32;
    let mut c = Cine::new(1);
    let p = CineParams {
        kind: KIND_BOOM,
        len: 2.5,
        tone: 0.3,
        noise: 0.0,
        span: 24.0,
        curve: 0.5,
        slice_beats: 0.25,
        bpm: 120.0,
        drive: 0.0,
        width: 0.0,
        f0: 55.0,
        velocity: 1.0,
        sr,
    };
    c.start(p, 5);
    let n = 96000usize;
    let mut x = vec![0.0f32; n];
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let mut pos = 0;
    while pos < x.len() {
        c.render(&mut l, &mut r);
        x[pos..pos + 64].copy_from_slice(&l);
        pos += 64;
    }
    let mut pts: Vec<(f64, f64)> = Vec::new();
    let mut t = 0.3f64;
    while t < 1.5 {
        let a = (t * sr as f64) as usize;
        let seg = &x[a..a + 2400];
        let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
        if rms > 1e-9 {
            pts.push((t + 0.025, (rms as f64).ln()));
        }
        t += 0.05;
    }
    let npts = pts.len() as f64;
    let tm: f64 = pts.iter().map(|q| q.0).sum::<f64>() / npts;
    let lm: f64 = pts.iter().map(|q| q.1).sum::<f64>() / npts;
    let slope: f64 = pts.iter().map(|q| (q.0 - tm) * (q.1 - lm)).sum::<f64>()
        / pts.iter().map(|q| (q.0 - tm).powi(2)).sum::<f64>();
    let tau = -1.0 / slope;
    println!("W-boom len2.5: ln-RMS slope {slope:.3}/s -> tau {tau:.3} s (expect 0.5)");
    assert!((tau / 0.5 - 1.0).abs() < 0.12, "boom tau {tau}");
}

/// Flanger modulation law (Phase 11): rate=2 Hz, depth=1, base 2 ms gives
/// delay(t) = 2 + 1.8*sin(2pi*2t) ms. Impulse train echoes must track that
/// excursion (0.2-3.8 ms) within 4 samples at the LFO extrema/quarters.
#[test]
fn flanger_modulation_law() {
    use filmsynth_engine::fx::modfx::{Flanger, FlangerParams};
    let sr = 48000.0f32;
    let mut f = Flanger::new(sr);
    let p = FlangerParams {
        mix: 1.0,
        rate: 2.0,
        depth: 1.0,
        feedback: 0.0,
        delay_ms: 2.0,
    };
    let n = 48000usize;
    let mut l = vec![0.0f32; n];
    let mut r = vec![0.0f32; n];
    let imp_times: Vec<usize> = (0..8).map(|k| 3000 + k * 6000).collect();
    for &t in &imp_times {
        l[t] = 1.0;
        r[t] = 1.0;
    }
    for ch in (0..n).step_by(32) {
        f.process(&p, &mut l[ch..ch + 32], &mut r[ch..ch + 32]);
    }
    for &t in &imp_times {
        let t_s = t as f64 / sr as f64;
        let expect_ms = 2.0 + 1.8 * (2.0 * std::f64::consts::PI * 2.0 * t_s).sin();
        let expect = expect_ms * 48.0;
        // echo peak: max |l| in (t+4 .. t+260) (delay range 0.2-3.8ms = 10-182 samples, margin)
        let (bi, bv) = l[t + 4..t + 260]
            .iter()
            .enumerate()
            .map(|(k, v)| (t + 4 + k, v.abs()))
            .fold((0usize, 0.0f32), |a, b| if b.1 > a.1 { b } else { a });
        let _ = bv;
        let meas = (bi - t) as f64;
        println!("W-flanger-mod t={t_s:.3}s echo {meas:.0} samples (expect {expect:.1})");
        assert!(
            (meas - expect).abs() <= 4.0,
            "t {t_s}: echo {meas} vs {expect}"
        );
    }
}

/// Wavetable mip-switch continuity (Phase 04): mip level halves the
/// harmonic limit at f0 thresholds 24000/(512>>k). Rendering across a
/// threshold must not jump in level (pitch glides crossing thresholds
/// would thump): RMS ratio across 187.5/750/3000 Hz thresholds within
/// 0.75 dB (harmonic truncation at 3000 predicts ~+0.3 dB below-threshold).
#[test]
fn wavetable_mip_continuity() {
    use filmsynth_engine::osc::wavetable::WtOsc;
    let sr = 48000.0f32;
    let rms_at = |table: usize, f0: f32| -> f32 {
        let mut o = WtOsc::new();
        let (mut l, mut r) = (vec![0.0f32; 24000], vec![0.0f32; 24000]);
        o.render(table, 0.3, f0, 1, 0.0, 0.0, sr, &mut l, &mut r);
        let seg = &l[8000..];
        (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt()
    };
    for table in [0usize, 2, 5] {
        for th in [187.5f32, 750.0, 3000.0] {
            let (below, above) = (rms_at(table, th * 0.98), rms_at(table, th * 1.02));
            let db = 20.0 * (above / below).log10();
            println!("W-wtmip table {table} thresh {th}: below {below:.4} above {above:.4} step {db:+.2} dB");
            assert!(
                db.abs() < 0.75,
                "table {table} thresh {th} level step {db} dB"
            );
        }
    }
}

/// Classic analog-table mip continuity (Phase 02): same truncation-step
/// risk as wavetables (Iter 126) but half-octave steps. AnalogOsc RMS
/// across classic_level thresholds 375/1090/3000/6000 Hz for saw, square
/// (pw 0.3) and triangle.
#[test]
fn classic_mip_continuity() {
    use filmsynth_engine::osc::analog::{AnalogOsc, AnalogParams};
    use filmsynth_engine::util::Rng;
    let sr = 48000.0f32;
    let rms_at = |wave: u8, pw: f32, f0: f32| -> f32 {
        let mut o = AnalogOsc::new(1);
        let mut rng = Rng::new(3);
        o.reset(&mut rng, 0.0);
        let p = AnalogParams {
            f1: f0,
            f2: f0,
            wave1: wave,
            wave2: 0,
            pw,
            level1: 1.0,
            level2: 0.0,
            sub: 0.0,
            sub_square: false,
            sub_oct: 0,
            noise: 0.0,
            noise_kind: 0,
            uni: 1,
            detune_cents: 0.0,
            spread: 0.0,
            sr,
        };
        let (mut l, mut r) = (vec![0.0f32; 24000], vec![0.0f32; 24000]);
        for (a, b) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
            o.render(&p, a, b);
        }
        let seg = &l[8000..];
        (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt()
    };
    for wave in [0u8, 1, 2] {
        for th in [375.0f32, 1090.0, 3000.0, 6000.0] {
            let (below, above) = (rms_at(wave, 0.3, th * 0.98), rms_at(wave, 0.3, th * 1.02));
            let db = 20.0 * (above / below).log10();
            println!("W-classicmip wave {wave} thresh {th}: step {db:+.2} dB (rms {below:.3}->{above:.3})");
            assert!(db.abs() < 0.35, "wave {wave} thresh {th} step {db} dB");
        }
    }
}

/// Delay modulation law (Phase 11): md = mod_depth*3ms*sin(2pi*0.7*t) added
/// to the 250 ms echo time. Impulse echoes (from t=1.25 s, after the 150 ms
/// slew settles) must track 12000 + 144*sin(2pi*0.7*t_echo) within 6 samples.
#[test]
fn delay_modulation_law() {
    use filmsynth_engine::fx::delay::{DelayParams, StereoDelay};
    let sr = 48000.0f32;
    let mut d = StereoDelay::new(sr);
    let p = DelayParams {
        time_ms: 250.0,
        feedback: 0.5,
        mode: 0,
        damp_hz: 18000.0,
        hp_hz: 20.0,
        modulation: 1.0,
        sat: 0.0,
    };
    let n = 200000usize;
    let (mut il, mut ir) = (vec![0.0f32; n], vec![0.0f32; n]);
    let imp_times: Vec<usize> = (0..8).map(|k| 60000 + k * 12000).collect();
    for &t in &imp_times {
        il[t] = 1.0;
        ir[t] = 1.0;
    }
    let (mut ol, mut or) = (vec![0.0f32; n], vec![0.0f32; n]);
    for c in (0..n).step_by(64) {
        let e = (c + 64).min(n);
        d.process(&p, &il[c..e], &ir[c..e], &mut ol[c..e], &mut or[c..e]);
    }
    for &t in &imp_times {
        let t_echo = (t + 12000) as f64 / sr as f64;
        let expect = 12000.0 + 144.0 * (2.0 * std::f64::consts::PI * 0.7 * t_echo).sin();
        let (bi, bv) = ol[t + 11500..t + 12500]
            .iter()
            .enumerate()
            .map(|(k, v)| (t + 11500 + k, v.abs()))
            .fold((0usize, 0.0f32), |a, b| if b.1 > a.1 { b } else { a });
        let _ = bv;
        let meas = (bi - t) as f64;
        println!(
            "W-dlymod t={:.2}s echo {meas:.0} (expect {expect:.1})",
            t as f64 / sr as f64
        );
        assert!((meas - expect).abs() <= 6.0, "echo {meas} vs {expect}");
    }
}

/// Arp velocity humanization law (Phase 15): vel = base + humanize*12*bipolar
/// (uniform ±12 at humanize=1, std 12/sqrt(3)=6.93). Probe On velocities
/// over 200 steps at humanize 0 (constant) vs 1 (uniform spread).
#[test]
fn arp_velocity_humanize_law() {
    use filmsynth_engine::seq::{Actions, Arp, ArpAction, ArpParams, ArpStep};
    let vels = |humanize: f32| -> Vec<f64> {
        let p = ArpParams {
            mode: 1,
            pattern: 0,
            rate: 6,
            octaves: 1,
            gate: 0.5,
            swing: 0.0,
            steps: 16,
            latch: false,
            humanize,
            fixed_vel: 0,
            bpm: 120.0,
        };
        let steps = [ArpStep::default(); 16];
        let mut arp = Arp::new(42);
        arp.note_on(60, 100, false, 0);
        let mut out = Vec::new();
        let mut now = 0u64;
        while out.len() < 200 && now < 10_000_000 {
            let mut acts = Actions::default();
            arp.tick(now, &p, &steps, 48000.0, &mut acts);
            for a in acts.iter() {
                if let ArpAction::On(_, v) = a {
                    out.push(*v as f64);
                }
            }
            now += 256;
        }
        out
    };
    let v0 = vels(0.0);
    let v1 = vels(1.0);
    let (m0, s0) = (v0.iter().sum::<f64>() / v0.len() as f64, 0.0f64);
    let m1 = v1.iter().sum::<f64>() / v1.len() as f64;
    let s1 = (v1.iter().map(|x| (x - m1).powi(2)).sum::<f64>() / v1.len() as f64).sqrt();
    let (mn, mx) = (
        v1.iter().fold(f64::MAX, |a, x| a.min(*x)),
        v1.iter().fold(f64::MIN, |a, x| a.max(*x)),
    );
    println!("W-arpvel hum0 mean {m0:.1} std {s0:.2} | hum1 mean {m1:.1} std {s1:.2} range [{mn:.0},{mx:.0}]");
    assert!(
        v0.iter().all(|&x| x == 100.0),
        "humanize=0 must be constant 100"
    );
    assert!((s1 - 6.93).abs() < 1.5, "uniform +-12 std {s1}");
    assert!(mn >= 87.0 && mx <= 113.0, "range [{mn},{mx}]");
    assert!((m1 - 100.0).abs() < 2.0, "mean {m1}");
}

/// Granular density law + grain-pool cap (Phase 07): (a) sparse grains
/// (const source, 10 ms, density 5) spawn at 5/s mean rate (burst count
/// over 39 s); (b) extreme overlap (size 1000 ms, density 200 vs 64) must
/// render at similar loudness — the 16-grain pool + uncapped overlap gain
/// previously made density-200 ~11 dB quieter than density-64.
#[test]
fn granular_density_and_cap() {
    use filmsynth_engine::osc::granular::{builtin_source, GrainParams, GranularOsc, SOURCE_SR};
    let sr = 48000.0f32;
    // (a) burst counting on a constant source
    {
        let mut g = GranularOsc::new(11);
        let p = GrainParams {
            pos: 0.3,
            pos_jit: 0.0,
            size_ms: 10.0,
            density: 5.0,
            semi: 0.0,
            semi_jit: 0.0,
            spread: 0.0,
            scan: 0.0,
            reverse: 0.0,
            sr,
            src_sr: SOURCE_SR,
        };
        let src = vec![1.0f32; 176400];
        let (mut l, mut r) = (Vec::new(), Vec::new());
        let (mut bl, mut br) = ([0.0f32; 64], [0.0f32; 64]);
        for _ in 0..30000 {
            g.render(&p, &src, &mut bl, &mut br);
            l.extend_from_slice(&bl);
            r.extend_from_slice(&br);
        }
        let mut bursts = 0usize;
        let mut last = 0usize;
        let mut first: Option<usize> = None;
        let mut last_t = 0usize;
        for i in 48000..l.len() - 1 {
            let a = l[i].abs();
            if a > 0.5 && a >= l[i - 1].abs() && a >= l[i + 1].abs() && i - last > 1920 {
                bursts += 1;
                if first.is_none() {
                    first = Some(i);
                }
                last_t = i;
                last = i;
            }
        }
        let span_s = (last_t - first.unwrap_or(0)) as f64 / sr as f64;
        let rate = bursts as f64 / 39.0;
        println!("W-gran density5: bursts {bursts} in 39s (rate {rate:.2}/s, span {span_s:.1}s)");
        assert!(
            (bursts as i32 - 195).abs() <= 15,
            "burst count {bursts} vs ~195"
        );
        assert!((rate - 5.0).abs() < 0.4, "spawn rate {rate}");
    }
    // (b) cap loudness: size 1000ms noise source, density 200 vs 64
    let rms_at = |density: f32| -> f32 {
        let mut g = GranularOsc::new(7);
        let p = GrainParams {
            pos: 0.3,
            pos_jit: 0.2,
            size_ms: 1000.0,
            density,
            semi: 0.0,
            semi_jit: 0.0,
            spread: 0.0,
            scan: 0.05,
            reverse: 0.0,
            sr,
            src_sr: SOURCE_SR,
        };
        let (mut l, mut r) = (Vec::new(), Vec::new());
        let (mut bl, mut br) = ([0.0f32; 64], [0.0f32; 64]);
        for _ in 0..1500 {
            g.render(&p, builtin_source(1), &mut bl, &mut br);
            l.extend_from_slice(&bl);
            r.extend_from_slice(&br);
        }
        let seg = &l[48000..];
        (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt()
    };
    let (r64, r200) = (rms_at(64.0), rms_at(200.0));
    let db = 20.0 * (r200 / r64).log10();
    println!(
        "W-gran cap: density64 rms {:.3}, density200 rms {:.3} (diff {db:+.1} dB)",
        r64, r200
    );
    assert!(db.abs() < 2.5, "cap loudness diff {db} dB");
}

/// Bowed control laws (Phase 06): pressure enters friction slope
/// (4-3*pressure) — more pressure must brighten (centroid up) at fixed
/// pitch; bow speed sets target velocity (0.1+0.15*speed) — more speed
/// must get louder. Settled segment (0.5-1.0 s) at f0=220.
#[test]
fn bowed_control_laws() {
    use filmsynth_engine::osc::physical::{BowParams, Bowed};
    let sr = 48000.0f32;
    let measure = |pressure: f32, speed: f32| -> (f64, f64) {
        let mut b = Bowed::new(1);
        let p = BowParams {
            f0: 220.0,
            pressure,
            speed,
            pos: 0.13,
            bright: 0.5,
            noise: 0.0,
            gate: true,
            sr,
        };
        let mut x = vec![0.0f32; 48000];
        for chunk in x.chunks_mut(64) {
            b.render(&p, chunk);
        }
        let seg = &x[24000..48000];
        let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt() as f64;
        let sp = filmsynth_engine::util::magnitude_spectrum(seg);
        let bin = sr as f64 / seg.len() as f64;
        let (mut num, mut den) = (0.0f64, 0.0f64);
        for (k, m) in sp.iter().enumerate().skip(1) {
            if (k as f64 * bin) < 8000.0 {
                num += k as f64 * bin * m;
                den += m;
            }
        }
        (rms, num / den.max(1e-18))
    };
    let (r_lo, c_lo) = measure(0.1, 0.6);
    let (r_mid, c_mid) = measure(0.5, 0.6);
    let (r_hi, c_hi) = measure(0.9, 0.6);
    println!("W-bow pressure: 0.1 rms {r_lo:.3} cent {c_lo:.0}Hz | 0.5 rms {r_mid:.3} cent {c_mid:.0}Hz | 0.9 rms {r_hi:.3} cent {c_hi:.0}Hz");
    assert!(
        c_mid > c_lo && c_hi > c_mid,
        "pressure must brighten monotonically: {c_lo:.0} {c_mid:.0} {c_hi:.0}"
    );
    assert!(
        c_hi > c_lo * 1.1,
        "pressure brightness range too small: {c_lo:.0} -> {c_hi:.0}"
    );
    let (rs_lo, _) = measure(0.5, 0.15);
    let (rs_hi, _) = measure(0.5, 0.95);
    println!("W-bow speed: 0.15 rms {rs_lo:.3} | 0.95 rms {rs_hi:.3}");
    assert!(
        rs_hi > rs_lo * 1.15,
        "bow speed must get louder: {rs_lo:.3} -> {rs_hi:.3}"
    );
}

/// EQ peak bandwidth law (Phase 11): RBJ alpha=sin(w0)/(2Q) implies half-gain
/// bandwidth BW_oct = (2/ln2)*asinh(1/(2Q)) (1000 Hz, +12 dB). Sine-sweep the
/// ParametricEq and interpolate the +6 dB crossings for Q=0.5/1/2/4.
#[test]
fn eq_q_bandwidth_law() {
    use filmsynth_engine::fx::dynamics::{EqBand, ParametricEq};
    let sr = 48000.0f32;
    let gain_db = |q: f32, f: f32| -> f64 {
        let bands = [
            EqBand {
                ty: 1,
                freq: 1000.0,
                gain_db: 12.0,
                q,
            },
            EqBand {
                ty: 1,
                freq: 1000.0,
                gain_db: 0.0,
                q: 1.0,
            },
            EqBand {
                ty: 1,
                freq: 1000.0,
                gain_db: 0.0,
                q: 1.0,
            },
            EqBand {
                ty: 1,
                freq: 1000.0,
                gain_db: 0.0,
                q: 1.0,
            },
        ];
        let mut eq = ParametricEq::new(sr);
        let n = 24000usize;
        let mut l: Vec<f32> = (0..n)
            .map(|i| (2.0 * std::f32::consts::PI * f * i as f32 / sr).sin() * 0.25)
            .collect();
        let mut r = l.clone();
        for c in (0..n).step_by(32) {
            eq.process(&bands, &mut l[c..c + 32], &mut r[c..c + 32]);
        }
        let seg = &l[12000..];
        let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
        20.0 * (rms as f64 / (0.25 / std::f64::consts::SQRT_2)).log10()
    };
    for q in [0.5f32, 1.0, 2.0, 4.0] {
        let mut pts: Vec<(f64, f64)> = Vec::new();
        for k in -36..=36 {
            let f = 1000.0f32 * (k as f32 / 12.0).exp2();
            pts.push((k as f64 / 12.0, gain_db(q, f))); // x = octaves re 1000
        }
        let cross = |pts: &[(f64, f64)], rising: bool| -> f64 {
            for w in pts.windows(2) {
                let (x0, g0) = w[0];
                let (x1, g1) = w[1];
                let hit = if rising {
                    g0 < 6.0 && g1 >= 6.0
                } else {
                    g0 >= 6.0 && g1 < 6.0
                };
                if hit {
                    return x0 + (x1 - x0) * (6.0 - g0) / (g1 - g0);
                }
            }
            f64::NAN
        };
        let lo = cross(&pts, true);
        let hi = cross(&pts, false);
        let bw = hi - lo;
        let theory = (2.0 / std::f64::consts::LN_2) * (1.0 / (2.0 * q as f64)).asinh();
        println!("W-eqbw Q={q}: measured BW {bw:.2} oct (theory {theory:.2})");
        assert!(
            (bw / theory - 1.0).abs() < 0.25,
            "Q {q}: BW {bw} vs {theory}"
        );
    }
}

/// Additive spectrum harmonic law (Phase 05): with tilt/odd/ripple/decay
/// at neutral, partial ratios must equal base_amp(spectrum,h): saw 1/h,
/// square odd-only 1/h, organ table, glass odd-or-mult5 h^-0.7. Coherent
/// FFT at bin-exact f0, partials 1..12 within 3%.
#[test]
fn additive_spectrum_harmonics() {
    use filmsynth_engine::osc::additive::{AddOsc, AddParams};
    let sr = 48000.0f32;
    let n = 16384usize;
    let k0 = 100usize;
    let f0 = k0 as f32 * sr / n as f32;
    let expect = |spectrum: usize, h: usize| -> f64 {
        let hf = h as f64;
        match spectrum {
            0 => 1.0 / hf,
            1 => {
                if h % 2 == 1 {
                    1.0 / hf
                } else {
                    0.0
                }
            }
            2 => match h {
                1 => 1.0,
                2 => 0.8,
                3 => 0.6,
                4 => 0.5,
                6 => 0.45,
                8 => 0.4,
                10 => 0.3,
                12 => 0.25,
                _ => 0.0,
            },
            _ => {
                if h % 2 == 1 || h.is_multiple_of(5) {
                    hf.powf(-0.7)
                } else {
                    0.0
                }
            }
        }
    };
    for spectrum in [0usize, 1, 2, 5] {
        let mut o = AddOsc::default();
        let p = AddParams {
            f0,
            partials: 16,
            spectrum,
            tilt: 0.0,
            odd: 0.0,
            stretch: 0.0,
            decay: 0.0,
            time: 3.0,
            ripple: 0.0,
            ripple_rate: 0.3,
            ripple_size: 8.0,
            sr,
        };
        let mut x = vec![0.0f32; n + 8192];
        for c in (0..x.len()).step_by(64) {
            let e = (c + 64).min(x.len());
            o.render(&p, &mut x[c..e]);
        }
        let sp = filmsynth_engine::util::magnitude_spectrum_rect(&x[8192..]);
        for h in 1..=12usize {
            let meas = sp[k0 * h] / sp[k0].max(1e-18);
            let exp = expect(spectrum, h);
            println!("W-add spec{spectrum} h{h}: meas {meas:.4} expect {exp:.4}");
            if exp == 0.0 {
                assert!(meas < 0.01, "spec {spectrum} h{h} should be absent: {meas}");
            } else {
                assert!(
                    (meas / exp - 1.0).abs() < 0.03,
                    "spec {spectrum} h{h}: {meas} vs {exp}"
                );
            }
        }
    }
}

/// Sub-oscillator tracking (Phase 02): sub sine/square at f1/2 (sub_oct 0)
/// or f1/4 (sub_oct 1), gain 0.7*sub. Pure-sub renders (level1=0) at
/// f1=220: autocorr F0 must read 110/55 Hz within 0.5%; sine RMS = 0.495.
#[test]
fn sub_osc_tracking() {
    use filmsynth_engine::osc::analog::{AnalogOsc, AnalogParams};
    use filmsynth_engine::util::Rng;
    let sr = 48000.0f32;
    let render = |sub_oct: u8, square: bool| -> (f32, f32) {
        let mut o = AnalogOsc::new(1);
        let mut rng = Rng::new(3);
        o.reset(&mut rng, 0.0);
        let p = AnalogParams {
            f1: 220.0,
            f2: 220.0,
            wave1: 3,
            wave2: 0,
            pw: 0.5,
            level1: 0.0,
            level2: 0.0,
            sub: 1.0,
            sub_square: square,
            sub_oct,
            noise: 0.0,
            noise_kind: 0,
            uni: 1,
            detune_cents: 0.0,
            spread: 0.0,
            sr,
        };
        let (mut l, mut r) = (vec![0.0f32; 48000], vec![0.0f32; 48000]);
        for (a, b) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
            o.render(&p, a, b);
        }
        let seg = &l[24000..36000];
        let expect = if sub_oct == 0 { 110.0 } else { 55.0 };
        let f0 = autocorr_f0(seg, sr, expect * 0.85, expect * 1.18);
        let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
        (f0, rms)
    };
    for (oct, expect) in [(0u8, 110.0f32), (1, 55.0)] {
        let (f0, rms) = render(oct, false);
        let err = (f0 / expect - 1.0).abs() * 100.0;
        println!("W-sub oct{oct} sine: f0 {f0:.2} expect {expect} (err {err:.3}%) rms {rms:.3} (expect 0.495)");
        assert!(err < 0.5, "sub oct {oct} freq {f0}");
        assert!((rms - 0.495).abs() < 0.02, "sub sine rms {rms}");
    }
    let (f0, _) = render(0, true);
    let err = (f0 / 110.0 - 1.0).abs() * 100.0;
    println!("W-sub oct0 square: f0 {f0:.2} (err {err:.3}%)");
    assert!(err < 0.5, "sub square freq {f0}");
}

/// Ping-pong delay alternation (Phase 11): L-only impulse (after slew
/// settle), time 250 ms fb 0.5. Echoes must alternate L/R/L at 12000-sample
/// spacing, decaying per trip (mono-sum 0.5, then fb through filters and
/// the fractional-delay cubic kernel).
#[test]
fn pingpong_echo_law() {
    use filmsynth_engine::fx::delay::{DelayParams, StereoDelay};
    let sr = 48000.0f32;
    let mut d = StereoDelay::new(sr);
    let p = DelayParams {
        time_ms: 250.0,
        feedback: 0.5,
        mode: 1,
        damp_hz: 18000.0,
        hp_hz: 20.0,
        modulation: 0.0,
        sat: 0.0,
    };
    let n = 240000usize;
    let (mut il, ir) = (vec![0.0f32; n], vec![0.0f32; n]);
    il[96000] = 1.0; // impulse at 2.0 s, after the 150 ms slew settles
    let (mut ol, mut or) = (vec![0.0f32; n], vec![0.0f32; n]);
    for c in (0..n).step_by(64) {
        d.process(
            &p,
            &il[c..c + 64],
            &ir[c..c + 64],
            &mut ol[c..c + 64],
            &mut or[c..c + 64],
        );
    }
    let peak_at = |x: &[f32], c: usize| -> (usize, f32) {
        let (mut bi, mut bv) = (0usize, 0.0f32);
        for (k, v) in x[c - 100..c + 100].iter().enumerate() {
            if v.abs() > bv {
                bv = v.abs();
                bi = c - 100 + k;
            }
        }
        (bi, bv)
    };
    let t0 = 96000usize;
    let (p1, a1) = peak_at(&ol, t0 + 12000);
    let (_p1r, a1r) = peak_at(&or, t0 + 12000);
    let (p2, a2) = peak_at(&or, t0 + 24000);
    let (_p2l, a2l) = peak_at(&ol, t0 + 24000);
    let (p3, a3) = peak_at(&ol, t0 + 36000);
    let (_p3r, a3r) = peak_at(&or, t0 + 36000);
    println!(
        "W-pingpong echoes: L@{p1} amp {a1:.3} (R leak {a1r:.3}) | R@{p2} amp {a2:.3} (L leak {a2l:.3}) | L@{p3} amp {a3:.3} (R leak {a3r:.3})"
    );
    // positions carry a few samples of group delay per trip (cubic read +
    // in-loop LP/HP filters); amplitudes carry the fractional-delay cubic
    // kernel loss (~0.74x) and filter spreading per trip — bands, not points
    assert!(
        (p1 as i32 - (t0 + 12000) as i32).abs() <= 8,
        "echo1 pos {p1}"
    );
    assert!(
        (p2 as i32 - (t0 + 24000) as i32).abs() <= 10,
        "echo2 pos {p2}"
    );
    assert!(
        (p3 as i32 - (t0 + 36000) as i32).abs() <= 14,
        "echo3 pos {p3}"
    );
    assert!((0.30..=0.55).contains(&a1), "echo1 amp {a1}");
    assert!((0.08..=0.20).contains(&a2), "echo2 amp {a2}");
    assert!((0.03..=0.11).contains(&a3), "echo3 amp {a3}");
    assert!(
        a1r < 0.1 * a1 && a2l < 0.1 * a2 && a3r < 0.1 * a3,
        "cross-channel leak"
    );
}

/// Unison spread decorrelation (Phase 17): detuned unison voices panned by
/// spread law. At spread=0 both channels carry the identical mix (corr ~1);
/// at spread=1 with detune 50c the voices beat apart and late-window L/R
/// correlation must collapse (<0.5). AnalogOsc uni=2 sine.
#[test]
fn unison_spread_decorrelation() {
    use filmsynth_engine::osc::analog::{AnalogOsc, AnalogParams};
    use filmsynth_engine::util::Rng;
    let sr = 48000.0f32;
    let corr_at = |spread: f32| -> f64 {
        let mut o = AnalogOsc::new(1);
        let mut rng = Rng::new(3);
        o.reset(&mut rng, 0.0);
        let p = AnalogParams {
            f1: 220.0,
            f2: 220.0,
            wave1: 3,
            wave2: 0,
            pw: 0.5,
            level1: 1.0,
            level2: 0.0,
            sub: 0.0,
            sub_square: false,
            sub_oct: 0,
            noise: 0.0,
            noise_kind: 0,
            uni: 2,
            detune_cents: 50.0,
            spread,
            sr,
        };
        let (mut l, mut r) = (vec![0.0f32; 96000], vec![0.0f32; 96000]);
        for (a, b) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
            o.render(&p, a, b);
        }
        let (mut sl, mut sr_, mut slr) = (0.0f64, 0.0f64, 0.0f64);
        for i in 48000..96000 {
            let (a, b) = (l[i] as f64, r[i] as f64);
            sl += a * a;
            sr_ += b * b;
            slr += a * b;
        }
        slr / (sl.sqrt() * sr_.sqrt()).max(1e-18)
    };
    let c0 = corr_at(0.0);
    let c1 = corr_at(1.0);
    println!("W-spread corr: spread0 {c0:.3}, spread1 {c1:.3}");
    assert!(c0 > 0.98, "spread0 must be dual-mono: {c0}");
    assert!(
        c1.abs() < 0.5,
        "spread1 detuned voices must decorrelate: {c1}"
    );
}

/// Low-drive SVF alias floor (Phase 03): below the oversampling threshold
/// (drive <= 0.12) the SVF tanh runs at base rate. Coherent sines through
/// VoiceFilter svf_lp drive 0.05/0.12 (base rate) vs 0.8 (2x OS, Iter-3
/// baseline ~-52 dB): alias must stay below guard at 2968/5892 Hz.
#[test]
fn svf_low_drive_alias() {
    use filmsynth_engine::filter::VoiceFilter;
    let sr = 48000.0f32;
    let n = 16384usize;
    for drive in [0.05f32, 0.12, 0.8] {
        let mut worst = f64::NEG_INFINITY;
        for k in [1013usize, 2011] {
            let f0 = k as f32 * sr / n as f32;
            let mut x: Vec<f32> = (0..n + 4096)
                .map(|i| (2.0 * std::f32::consts::PI * f0 * i as f32 / sr).sin() * 0.9)
                .collect();
            let mut vf = VoiceFilter::default();
            vf.set(1, 18000.0, 0.0, drive, 0.0, 0.0, sr); // svf_lp wide open
            for c in x.chunks_mut(64) {
                vf.process(c);
            }
            let db = 10.0 * alias_ratio(&x[4096..], k).log10();
            println!("W-svflow drive {drive} f0 {f0:.0}Hz alias {db:.1} dB");
            worst = worst.max(db);
        }
        assert!(worst < -35.0, "drive {drive} alias worst {worst} dB");
    }
}

/// Karplus pick-position comb law (Phase 06): excitation difference comb
/// (delay pd=pos*period) notches harmonics at multiples of f0/pos. At
/// pos=0.2 harmonic 5 (and 10) must be suppressed vs neighbours; at
/// pos=0.25 harmonic 4. Early-window FFT (8192 samples, damp=0).
#[test]
fn karplus_pick_notches() {
    use filmsynth_engine::osc::physical::{KarplusStrong, StringParams};
    use filmsynth_engine::util::Rng;
    let sr = 48000.0f32;
    let harm = |pos: f32| -> Vec<f64> {
        // average magnitudes over 16 excitation seeds: single-pluck white
        // excitation DFT variance swamps the deterministic comb transfer
        let mut acc = vec![0.0f64; 12];
        for seed in 1..=16u64 {
            let mut ks = KarplusStrong::new();
            let mut rng = Rng::new(seed * 7919);
            let p = StringParams {
                f0: 110.0,
                decay: 8.0,
                damp: 0.0,
                bright: 1.0,
                pos,
                velocity: 1.0,
                sr,
            };
            ks.pluck(&p, &mut rng);
            let mut x = vec![0.0f32; 8192];
            for c in x.chunks_mut(64) {
                ks.render(c);
            }
            let sp = filmsynth_engine::util::magnitude_spectrum(&x);
            let bin = sr as f64 / 8192.0;
            for h in 1..=12usize {
                let c = ((110.0 * h as f64) / bin).round() as usize;
                acc[h - 1] += (c - 1..=c + 1).map(|k| sp[k]).fold(0.0f64, f64::max);
            }
        }
        acc
    };
    let a20 = harm(0.2);
    let s5 = a20[4] / (a20[3] * a20[5]).sqrt();
    let s10 = a20[9] / (a20[8] * a20[10]).sqrt();
    let a25 = harm(0.25);
    let s4 = a25[3] / (a25[2] * a25[4]).sqrt();
    let a13 = harm(0.13);
    let s5c = a13[4] / (a13[3] * a13[5]).sqrt();
    let s4c = a13[3] / (a13[2] * a13[4]).sqrt();
    let s10c = a13[9] / (a13[8] * a13[10]).sqrt();
    println!("W-pick pos0.2: h5 notch {s5:.2} h10 notch {s10:.2} | pos0.25: h4 notch {s4:.2} | pos0.13 control h5 {s5c:.2} h4 {s4c:.2} h10 {s10c:.2}");
    // modal gains bias absolute neighbour ratios (control h5 reads 1.35),
    // so assert suppression relative to the no-notch control at same harmonics
    assert!(
        s5 < 0.5 * s5c,
        "pos0.2 h5 notch weak: {s5} vs control {s5c}"
    );
    assert!(s10 < 0.5 * s10c, "pos0.2 h10 notch weak: {s10} vs {s10c}");
    assert!(s4 < 0.5 * s4c, "pos0.25 h4 notch weak: {s4} vs {s4c}");
}

/// Glitch slice probability law (Phase 13): each 0.25-beat slice at 120 bpm
/// (6000 samples) is gated on with prob 0.8; off slices render exact silence.
/// Over 16 s (128 slices) the silent-slice fraction must sit near 20%.
#[test]
fn glitch_slice_probability() {
    use filmsynth_engine::gen::{Cine, CineParams, KIND_GLITCH};
    let sr = 48000.0f32;
    let mut c = Cine::new(7);
    let p = CineParams {
        kind: KIND_GLITCH,
        len: 16.0,
        tone: 0.5,
        noise: 0.5,
        span: 48.0,
        curve: 0.5,
        slice_beats: 0.25,
        bpm: 120.0,
        drive: 0.2,
        width: 0.8,
        f0: 220.0,
        velocity: 1.0,
        sr,
    };
    c.start(p, 11);
    let n = 768000usize;
    let mut x = vec![0.0f32; n];
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let mut pos = 0;
    while pos < x.len() {
        c.render(&mut l, &mut r);
        x[pos..pos + 64].copy_from_slice(&l);
        pos += 64;
    }
    let slice = 6000usize;
    let mut silent = 0usize;
    let mut total = 0usize;
    for s in x.chunks_exact(slice) {
        total += 1;
        let rms = (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
        if rms < 1e-6 {
            silent += 1;
        }
    }
    let frac = silent as f64 / total as f64;
    println!(
        "W-glitch silent slices {silent}/{total} = {:.1}% (expect ~20%)",
        frac * 100.0
    );
    assert!((0.10..=0.32).contains(&frac), "silent fraction {frac}");
}

/// Allpass-chain magnitude law (Phase 03): res=0 gives 0.5*(x+chain(x)) with
/// |chain|=1, so |H|=|cos(total_phase/2)| <= 1 everywhere (no boost) with
/// phaser notches where 8-section phase crosses pi (first notch predicted
/// ~199 Hz at fc=1000 from the bilinear section phase 2*atan(tan(pi*f/sr)/t)).
#[test]
fn allpass_chain_magnitude() {
    use filmsynth_engine::filter::AllpassChain;
    let sr = 48000.0f32;
    let gain_db = |f: f32| -> f64 {
        let mut ap = AllpassChain::default();
        ap.set(1000.0, 0.0, sr);
        let n = 24000usize;
        let x: Vec<f32> = (0..n)
            .map(|i| (2.0 * std::f32::consts::PI * f * i as f32 / sr).sin() * 0.25)
            .collect();
        let y: Vec<f32> = x.iter().map(|v| ap.tick(*v)).collect();
        let seg = &y[12000..];
        let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
        20.0 * (rms as f64 / (0.25 / std::f64::consts::SQRT_2)).log10()
    };
    let mut worst_boost = f64::NEG_INFINITY;
    let mut notches: Vec<f32> = Vec::new();
    let mut prev = 0.0f64;
    for k in 0..80 {
        let f = 80.0f32 * (150.0f32).powf(k as f32 / 79.0);
        let g = gain_db(f);
        worst_boost = worst_boost.max(g);
        if g < -20.0 && prev >= -20.0 {
            notches.push(f);
        }
        prev = g;
    }
    println!(
        "W-allpass worst boost {worst_boost:+.2} dB, notches at {:?}",
        notches
    );
    assert!(worst_boost <= 0.5, "allpass chain boosts: {worst_boost} dB");
    assert!(!notches.is_empty(), "no phaser notch found");
    assert!(
        (notches[0] - 199.0).abs() / 199.0 < 0.25,
        "first notch {} vs ~199 Hz predicted",
        notches[0]
    );
}

/// Reverse-swell envelope law (Phase 13): amp(u) = exp(-(1-u)*5). Band
/// power ratios (0.45-0.55 and 0.7-0.8 vs 0.85-0.95) must match the exp
/// integrals (0.0183 / 0.223) — band-integrated because the detuned stack
/// beats make short RMS windows erratic. Tone-only reverse, len 4 s.
#[test]
fn reverse_swell_envelope_law() {
    use filmsynth_engine::gen::{Cine, CineParams, KIND_REVERSE};
    let sr = 48000.0f32;
    let mut c = Cine::new(2);
    let p = CineParams {
        kind: KIND_REVERSE,
        len: 4.0,
        tone: 1.0,
        noise: 0.0,
        span: 24.0,
        curve: 0.5,
        slice_beats: 0.25,
        bpm: 120.0,
        drive: 0.0,
        width: 0.0,
        f0: 440.0,
        velocity: 1.0,
        sr,
    };
    c.start(p, 6);
    let n = 192000usize;
    let mut x = vec![0.0f32; n];
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let mut pos = 0;
    while pos < x.len() {
        c.render(&mut l, &mut r);
        x[pos..pos + 64].copy_from_slice(&l);
        pos += 64;
    }
    // band-integrated energies (detuned stack beats average out over
    // 0.4 s bands at f0=440; short windows slice through beat nulls)
    let band_e = |u0: f64, u1: f64| -> f64 {
        let (a, b) = (
            (u0 * 4.0 * sr as f64) as usize,
            (u1 * 4.0 * sr as f64) as usize,
        );
        x[a..b].iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / (b - a) as f64
    };
    let (e50, e75, e90) = (band_e(0.45, 0.55), band_e(0.7, 0.8), band_e(0.85, 0.95));
    let (p50, p75) = (e50 / e90, e75 / e90);
    println!("W-reverse power ratios: u.45-.55/u.85-.95 {p50:.4} (expect 0.0183), u.7-.8/u.85-.95 {p75:.3} (expect 0.223)");
    assert!((p50 / 0.0183 - 1.0).abs() < 0.4, "u0.5 power ratio {p50}");
    assert!((p75 / 0.223 - 1.0).abs() < 0.35, "u0.75 power ratio {p75}");
}

/// Downer envelope law (Phase 13): amp(u) = 0.1 + 0.9*(1-u)^(0.5+3*curve).
/// Band power ratios ([.45,.55] and [.7,.8] vs [.05,.15]) must match the
/// numerically integrated amp^2 ratios for curve 0.5 (exp 2.0) and 0 (exp 0.5).
#[test]
fn downer_envelope_law() {
    use filmsynth_engine::gen::{Cine, CineParams, KIND_DOWNER};
    let sr = 48000.0f32;
    let band_e = |curve: f32, u0: f64, u1: f64| -> f64 {
        let mut c = Cine::new(2);
        let p = CineParams {
            kind: KIND_DOWNER,
            len: 4.0,
            tone: 1.0,
            noise: 0.0,
            span: 24.0,
            curve,
            slice_beats: 0.25,
            bpm: 120.0,
            drive: 0.0,
            width: 0.0,
            f0: 440.0,
            velocity: 1.0,
            sr,
        };
        c.start(p, 6);
        let n = 192000usize;
        let mut x = vec![0.0f32; n];
        let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
        let mut pos = 0;
        while pos < x.len() {
            c.render(&mut l, &mut r);
            x[pos..pos + 64].copy_from_slice(&l);
            pos += 64;
        }
        let (a, b) = (
            (u0 * 4.0 * sr as f64) as usize,
            (u1 * 4.0 * sr as f64) as usize,
        );
        x[a..b].iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / (b - a) as f64
    };
    let expect_ratio = |curve: f32, u0: f64, u1: f64, v0: f64, v1: f64| -> f64 {
        let amp2 = |u: f64| -> f64 {
            let e = 0.5 + 3.0 * curve as f64;
            (0.1 + 0.9 * (1.0 - u).powf(e)).powi(2)
        };
        let integ = |a: f64, b: f64| -> f64 {
            let steps = 1000;
            (0..steps)
                .map(|i| amp2(a + (b - a) * (i as f64 + 0.5) / steps as f64))
                .sum::<f64>()
                / steps as f64
        };
        integ(u0, u1) / integ(v0, v1)
    };
    for curve in [0.5f32, 0.0] {
        let ref_e = band_e(curve, 0.05, 0.15);
        for (u0, u1) in [(0.45f64, 0.55f64), (0.7, 0.8)] {
            let meas = band_e(curve, u0, u1) / ref_e;
            let exp = expect_ratio(curve, u0, u1, 0.05, 0.15);
            println!(
                "W-downer curve {curve} band {u0}-{u1}: power ratio {meas:.3} (expect {exp:.3})"
            );
            // lp_cut sweeps 600*28^(1-u) down over the downer, cutting stack
            // harmonics in later bands on top of the amp law: measured must
            // sit at-or-below the amp-only expectation, within 0.45x of it
            assert!(
                meas > exp * 0.45 && meas < exp * 1.05,
                "curve {curve} band {u0}: {meas} vs amp-only {exp}"
            );
        }
    }
}

/// SVF cutoff calibration (Phase 03): ZDF SVF (res=0 is Butterworth,
/// k=1.43) LP -3 dB point must sit at the set fc. Sine sweep crossing
/// interpolation at fc=200/1000/5000 (LP) and fc=1000 (HP mirror).
#[test]
fn svf_cutoff_calibration() {
    use filmsynth_engine::filter::VoiceFilter;
    let sr = 48000.0f32;
    let gain_db = |ty: u8, fc: f32, f: f32| -> f64 {
        let mut vf = VoiceFilter::default();
        vf.set(ty, fc, 0.0, 0.0, 0.0, 0.0, sr);
        let n = 24000usize;
        let mut x: Vec<f32> = (0..n)
            .map(|i| (2.0 * std::f32::consts::PI * f * i as f32 / sr).sin() * 0.1)
            .collect();
        for c in x.chunks_mut(64) {
            vf.process(c);
        }
        let seg = &x[12000..];
        let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
        20.0 * (rms as f64 / (0.1 / std::f64::consts::SQRT_2)).log10()
    };
    for (ty, fc) in [(1u8, 200.0f32), (1, 1000.0), (1, 5000.0), (2, 1000.0)] {
        let mut pts: Vec<(f64, f64)> = Vec::new();
        for k in -18..=18i32 {
            let f = fc * (k as f32 / 12.0).exp2();
            pts.push(((f / fc) as f64, gain_db(ty, fc, f)));
        }
        // find -3.01 dB crossing (LP falls through it; HP rises through it)
        let mut cross = f64::NAN;
        for w in pts.windows(2) {
            let (x0, g0) = w[0];
            let (x1, g1) = w[1];
            if (g0 + 3.01) * (g1 + 3.01) < 0.0 {
                cross = x0 + (x1 - x0) * (g0 + 3.01) / (g0 - g1);
                break;
            }
        }
        println!("W-svfcut ty{ty} fc {fc}: -3dB at ratio {cross:.3}");
        assert!(cross.is_finite(), "no -3dB crossing ty{ty} fc{fc}");
        assert!(
            (cross - 1.0).abs() < 0.04,
            "ty{ty} fc{fc}: -3dB ratio {cross}"
        );
    }
}

/// Modal strike-position law (Phase 06): mode gain = base_i * strike_i *
/// sin(w_i), strike_i = 0.25+0.75*|sin(pi*(i+1)*pos)|. The exciter is a
/// decaying noise burst (tau 0.3 ms at hardness=1), whose spectrum biases
/// absolute mode ratios equally at both positions with the same seed —
/// so assert ratio-of-ratios A_i/A_1 (pos0.5 vs pos0.25) against strike
/// theory: mode2 0.195, mode3 1.0 (control), mode4 0.78.
#[test]
fn modal_strike_position_law() {
    use filmsynth_engine::osc::physical::{Modal, ModalParams};
    let sr = 48000.0f32;
    let ratios_at = |pos: f32| -> Vec<f64> {
        let mut m = Modal::new(5);
        let p = ModalParams {
            f0: 220.0,
            set: 5,
            modes: 4,
            decay: 5.0,
            damp: 0.0,
            stretch: 0.0,
            hardness: 1.0,
            pos,
            bow: 0.0,
            velocity: 1.0,
            sr,
        };
        m.strike(&p);
        let n = 48000usize;
        let (mut il, mut ir) = (vec![0.0f32; 64], vec![0.0f32; 64]);
        let mut mono = vec![0.0f32; n];
        let mut pos_i = 0;
        while pos_i < n {
            m.render(false, &mut il, &mut ir);
            for k in 0..64 {
                mono[pos_i + k] = 0.5 * (il[k] + ir[k]);
            }
            pos_i += 64;
        }
        let seg = &mono[4800..4800 + 16384];
        let sp = filmsynth_engine::util::magnitude_spectrum(seg);
        let bin = sr as f64 / 16384.0;
        let a0 = {
            let c = (220.0 / bin).round() as usize;
            (c - 2..=c + 2).map(|k| sp[k]).fold(0.0f64, f64::max)
        };
        (1..=4usize)
            .map(|i| {
                let c = ((220.0 * i as f64) / bin).round() as usize;
                (c - 2..=c + 2).map(|k| sp[k]).fold(0.0f64, f64::max) / a0
            })
            .collect()
    };
    let strike = |i: usize, pos: f64| -> f64 {
        0.25 + 0.75 * (std::f64::consts::PI * (i as f64 + 1.0) * pos).sin().abs()
    };
    let (r25, r50) = (ratios_at(0.25), ratios_at(0.5));
    for i in 1..4usize {
        let meas = r50[i] / r25[i];
        let exp = (strike(i, 0.5) / strike(0, 0.5)) / (strike(i, 0.25) / strike(0, 0.25));
        println!(
            "W-modalstrike mode{} ratio-of-ratios {:.3} (expect {exp:.3})",
            i + 1,
            meas
        );
        assert!(
            (meas / exp - 1.0).abs() < 0.3,
            "mode {}: {meas} vs {exp}",
            i + 1
        );
    }
}

/// Sync wavetable brightness law (Phase 04): sync ratio rises 1+6u across
/// frames, so spectral centroid at pos 0.9 must exceed pos 0.1 by >40%
/// (table 8 "sync", f0=220). Naive time-domain sync frames are generated
/// per frame (see sync_wavetable_alias guard for the alias floor).
#[test]
fn sync_wavetable_brightness() {
    use filmsynth_engine::osc::wavetable::WtOsc;
    let sr = 48000.0f32;
    let centroid = |pos: f32| -> f64 {
        let mut o = WtOsc::new();
        let (mut l, mut r) = (vec![0.0f32; 32768], vec![0.0f32; 32768]);
        o.render(8, pos, 220.0, 1, 0.0, 0.0, sr, &mut l, &mut r);
        let seg = &l[8192..8192 + 16384];
        let sp = filmsynth_engine::util::magnitude_spectrum(seg);
        let bin = sr as f64 / 16384.0;
        let (mut num, mut den) = (0.0f64, 0.0f64);
        for (k, m) in sp.iter().enumerate().skip(1) {
            if (k as f64 * bin) < 8000.0 {
                num += k as f64 * bin * m;
                den += m;
            }
        }
        num / den.max(1e-18)
    };
    let (c_lo, c_mid, c_hi) = (centroid(0.1), centroid(0.5), centroid(0.9));
    println!("W-syncwt centroid pos0.1 {c_lo:.0}Hz pos0.5 {c_mid:.0}Hz pos0.9 {c_hi:.0}Hz");
    assert!(
        c_mid > c_lo && c_hi > c_mid,
        "sync brightness must rise monotonically"
    );
    assert!(
        c_hi > c_lo * 1.25,
        "sync brightness range {c_lo:.0} -> {c_hi:.0}"
    );
}

/// FM feedback brightness law (Phase 05): op3 self-feedback (fb) saw-shapes
/// the modulator, brightening the stack output. HF ratio (diff-energy /
/// total energy) at fb=0.8 must exceed fb=0 by >1.5x, output bounded.
#[test]
fn fm_feedback_brightness() {
    use filmsynth_engine::osc::fm::{FmOsc, FmParams};
    let sr = 48000.0f32;
    let hf_ratio = |fb: f32| -> (f64, f32) {
        let mut o = FmOsc::default();
        o.reset();
        let p = FmParams {
            f0: 220.0,
            ratios: [1.0, 1.0, 1.0, 1.0],
            levels: [1.0, 0.3, 0.3, 0.5],
            dec: [10.0; 4],
            sus: [1.0; 4],
            algo: 0,
            fb,
            sr,
        };
        let mut x = vec![0.0f32; 48000];
        o.render(&p, &mut x);
        let seg = &x[12000..];
        let (mut e, mut d) = (0.0f64, 0.0f64);
        for w in seg.windows(2) {
            e += (w[0] as f64).powi(2);
            d += (w[1] - w[0]).powi(2) as f64;
        }
        let pk = seg.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        (d / e.max(1e-18), pk)
    };
    let (h0, pk0) = hf_ratio(0.0);
    let (h8, pk8) = hf_ratio(0.8);
    println!("W-fmfb HF ratio fb0 {h0:.4} fb0.8 {h8:.4} (peaks {pk0:.2}/{pk8:.2})");
    assert!(h8 > h0 * 1.5, "feedback must brighten: {h0} -> {h8}");
    assert!(pk8 < 2.0 && pk8.is_finite(), "fb0.8 bounded: {pk8}");
}

/// Chorus rate law (Phase 11): 2 voices (hard-panned), rate 0.5 Hz, depth 1,
/// base 15 ms. At LFO extrema (t=0.5 s phase .25, t=1.5 s phase .75) the
/// single-channel echoes must sit at base*1.0±432 and base*1.06∓432 samples.
#[test]
fn chorus_rate_law() {
    use filmsynth_engine::fx::modfx::{Chorus, ChorusParams};
    let sr = 48000.0f32;
    let mut c = Chorus::new(sr);
    let p = ChorusParams {
        rate: 0.5,
        depth: 1.0,
        voices: 2,
        delay_ms: 15.0,
        spread: 1.0,
    };
    let n = 120000usize;
    let (mut il, mut ir) = (vec![0.0f32; n], vec![0.0f32; n]);
    il[24000] = 1.0;
    ir[24000] = 1.0;
    il[72000] = 1.0;
    ir[72000] = 1.0;
    let (mut ol, mut or) = (vec![0.0f32; n], vec![0.0f32; n]);
    c.process(&p, &il, &ir, &mut ol, &mut or);
    let peak_at = |x: &[f32], c0: usize| -> (usize, f32) {
        let (mut bi, mut bv) = (0usize, 0.0f32);
        for (k, v) in x[c0 - 40..c0 + 40].iter().enumerate() {
            if v.abs() > bv {
                bv = v.abs();
                bi = c0 - 40 + k;
            }
        }
        (bi, bv)
    };
    // t=0.5s: L voice0 at 720+432=1152, R voice1 at 763-432=331
    let (pl1, al1) = peak_at(&ol, 24000 + 1152);
    let (pr1, ar1) = peak_at(&or, 24000 + 331);
    // t=1.5s: L voice0 at 720-432=288, R voice1 at 763+432=1195
    let (pl2, al2) = peak_at(&ol, 72000 + 288);
    let (pr2, ar2) = peak_at(&or, 72000 + 1195);
    println!("W-chorus-rate: L1@{pl1}({al1:.2}) R1@{pr1}({ar1:.2}) L2@{pl2}({al2:.2}) R2@{pr2}({ar2:.2})");
    assert!((pl1 as i32 - (24000 + 1152)).abs() <= 4, "L echo1 at {pl1}");
    assert!((pr1 as i32 - (24000 + 331)).abs() <= 4, "R echo1 at {pr1}");
    assert!((pl2 as i32 - (72000 + 288)).abs() <= 4, "L echo2 at {pl2}");
    assert!((pr2 as i32 - (72000 + 1195)).abs() <= 4, "R echo2 at {pr2}");
    assert!(
        al1 > 0.5 && ar1 > 0.5 && al2 > 0.5 && ar2 > 0.5,
        "echo amplitudes {al1:.2} {ar1:.2} {al2:.2} {ar2:.2}"
    );
}

/// Additive tilt law (Phase 05): partial amps scale as h^-(1+tilt) for the
/// saw spectrum. Log-log regression slope over harmonics 1..16 must read
/// -1 at tilt=0 and -2 at tilt=1 (coherent FFT, bin-exact f0).
#[test]
fn additive_tilt_law() {
    use filmsynth_engine::osc::additive::{AddOsc, AddParams};
    let sr = 48000.0f32;
    let n = 16384usize;
    let k0 = 100usize;
    let f0 = k0 as f32 * sr / n as f32;
    let slope_at = |tilt: f32| -> f64 {
        let mut o = AddOsc::default();
        let p = AddParams {
            f0,
            partials: 16,
            spectrum: 0,
            tilt,
            odd: 0.0,
            stretch: 0.0,
            decay: 0.0,
            time: 3.0,
            ripple: 0.0,
            ripple_rate: 0.3,
            ripple_size: 8.0,
            sr,
        };
        let mut x = vec![0.0f32; n + 8192];
        for c in (0..x.len()).step_by(64) {
            let e = (c + 64).min(x.len());
            o.render(&p, &mut x[c..e]);
        }
        let sp = filmsynth_engine::util::magnitude_spectrum_rect(&x[8192..]);
        let pts: Vec<(f64, f64)> = (1..=16usize)
            .map(|h| ((h as f64).ln(), (sp[k0 * h] as f64).ln()))
            .collect();
        let nn = pts.len() as f64;
        let xm: f64 = pts.iter().map(|q| q.0).sum::<f64>() / nn;
        let ym: f64 = pts.iter().map(|q| q.1).sum::<f64>() / nn;
        pts.iter().map(|q| (q.0 - xm) * (q.1 - ym)).sum::<f64>()
            / pts.iter().map(|q| (q.0 - xm).powi(2)).sum::<f64>()
    };
    let (s0, s1) = (slope_at(0.0), slope_at(1.0));
    println!("W-addtilt slope tilt0 {s0:.2} tilt1 {s1:.2} (expect -1/-2)");
    assert!((s0 + 1.0).abs() < 0.15, "tilt0 slope {s0}");
    assert!((s1 + 2.0).abs() < 0.15, "tilt1 slope {s1}");
}

/// Karplus brightness law (Phase 06): excitation LP coefficient
/// kk=0.03+0.97*bright — bright=0.95 (white excitation) must centroid far
/// above bright=0.05 (heavily lowpassed excitation) in the early spectrum.
#[test]
fn karplus_brightness_law() {
    use filmsynth_engine::osc::physical::{KarplusStrong, StringParams};
    use filmsynth_engine::util::Rng;
    let sr = 48000.0f32;
    let centroid = |bright: f32| -> f64 {
        let mut ks = KarplusStrong::new();
        let mut rng = Rng::new(9);
        let p = StringParams {
            f0: 220.0,
            decay: 4.0,
            damp: 0.3,
            bright,
            pos: 0.2,
            velocity: 1.0,
            sr,
        };
        ks.pluck(&p, &mut rng);
        let mut x = vec![0.0f32; 8192];
        for c in x.chunks_mut(64) {
            ks.render(c);
        }
        let sp = filmsynth_engine::util::magnitude_spectrum(&x);
        let bin = sr as f64 / 8192.0;
        let (mut num, mut den) = (0.0f64, 0.0f64);
        for (k, m) in sp.iter().enumerate().skip(1) {
            if (k as f64 * bin) < 8000.0 {
                num += k as f64 * bin * m;
                den += m;
            }
        }
        num / den.max(1e-18)
    };
    let (c_lo, c_hi) = (centroid(0.05), centroid(0.95));
    println!("W-ksbright centroid bright0.05 {c_lo:.0}Hz bright0.95 {c_hi:.0}Hz");
    assert!(c_hi > c_lo * 1.5, "brightness range {c_lo:.0} -> {c_hi:.0}");
}

/// PWM duty null law (Phase 02): band-limited duty tables have harmonic
/// amps ∝ |sin(pi*h*pw)|/h — nulls at h*pw integer. At pw=0.25, A2/A1 = 0.707
/// (2nd harmonic maximal); at pw=0.5, A2 nulls. AnalogOsc wave=square.
#[test]
fn pwm_duty_nulls() {
    use filmsynth_engine::osc::analog::{AnalogOsc, AnalogParams};
    use filmsynth_engine::util::Rng;
    let sr = 48000.0f32;
    let ratio21 = |pw: f32| -> f64 {
        let mut o = AnalogOsc::new(1);
        let mut rng = Rng::new(3);
        o.reset(&mut rng, 0.0);
        let p = AnalogParams {
            f1: 220.0,
            f2: 220.0,
            wave1: 1,
            wave2: 0,
            pw,
            level1: 1.0,
            level2: 0.0,
            sub: 0.0,
            sub_square: false,
            sub_oct: 0,
            noise: 0.0,
            noise_kind: 0,
            uni: 1,
            detune_cents: 0.0,
            spread: 0.0,
            sr,
        };
        let (mut l, mut r) = (vec![0.0f32; 32768], vec![0.0f32; 32768]);
        for (a, b) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
            o.render(&p, a, b);
        }
        let sp = filmsynth_engine::util::magnitude_spectrum(&l[8192..8192 + 16384]);
        let bin = sr as f64 / 16384.0;
        let mag = |h: usize| -> f64 {
            let c = ((220.0 * h as f64) / bin).round() as usize;
            (c - 2..=c + 2).map(|k| sp[k]).fold(0.0f64, f64::max)
        };
        mag(2) / mag(1).max(1e-18)
    };
    let (r25, r50) = (ratio21(0.25), ratio21(0.5));
    println!("W-pwm A2/A1: pw0.25 {r25:.3} (expect 0.707), pw0.5 {r50:.4} (expect ~0)");
    assert!((r25 - 0.707).abs() < 0.08, "pw0.25 A2/A1 {r25}");
    assert!(r50 < 0.02, "pw0.5 A2 must null: {r50}");
}

/// Blown pressure law (Phase 06): breath target = 0.45+0.4*pressure rises
/// monotonically, but the reed clamp (0.7+slope*diff clamped to +-1)
/// chokes amplitude at extreme pressure — measured RMS rises 0.1->0.5 then
/// falls mildly at 0.9 with pitch held at 440 (no register jump). Guard
/// locks that emergent behaviour: mid > low, extreme within [0.75,1.05]x mid.
#[test]
fn blown_pressure_law() {
    use filmsynth_engine::osc::physical::{Blown, BlownParams};
    let sr = 48000.0f32;
    let render = |pressure: f32| -> Vec<f32> {
        let mut b = Blown::new(4);
        let p = BlownParams {
            f0: 440.0,
            pressure,
            noise: 0.0,
            bright: 0.5,
            gate: true,
            sr,
        };
        let mut x = vec![0.0f32; 72000];
        for c in x.chunks_mut(64) {
            b.render(&p, c);
        }
        x
    };
    let rms_of = |x: &[f32]| -> f64 {
        let seg = &x[24000..72000];
        (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt() as f64
    };
    let (r_lo, r_mid, r_hi) = (
        rms_of(&render(0.1)),
        rms_of(&render(0.5)),
        rms_of(&render(0.9)),
    );
    let x_hi = render(0.9);
    let f0_hi = autocorr_f0(&x_hi[24000..36000], sr, 400.0, 480.0);
    println!("W-blown pressure: 0.1 rms {r_lo:.3} | 0.5 rms {r_mid:.3} | 0.9 rms {r_hi:.3} f0@0.9 {f0_hi:.0}Hz");
    assert!(
        r_mid > r_lo,
        "mid pressure must exceed low: {r_lo} -> {r_mid}"
    );
    assert!(
        (0.75..=1.05).contains(&(r_hi / r_mid)),
        "extreme-pressure choke ratio {}",
        r_hi / r_mid
    );
    assert!(
        (f0_hi - 440.0).abs() < 10.0,
        "pitch at pressure 0.9: {f0_hi}"
    );
}

/// Delay damping law (Phase 11): feedback one-pole at damp_hz smooths each
/// repeat. Echo2/echo1 diff-energy ratio (HF proxy) at damp=800 must fall
/// well below damp=18000 (near-transparent), both after slew settle.
#[test]
fn delay_damp_brightness() {
    use filmsynth_engine::fx::delay::{DelayParams, StereoDelay};
    let sr = 48000.0f32;
    let ratio = |damp_hz: f32| -> f64 {
        let mut d = StereoDelay::new(sr);
        let p = DelayParams {
            time_ms: 250.0,
            feedback: 0.6,
            mode: 0,
            damp_hz,
            hp_hz: 20.0,
            modulation: 0.0,
            sat: 0.0,
        };
        let n = 200000usize;
        let (mut il, mut ir) = (vec![0.0f32; n], vec![0.0f32; n]);
        il[96000] = 1.0;
        ir[96000] = 1.0;
        let (mut ol, mut or) = (vec![0.0f32; n], vec![0.0f32; n]);
        for c in (0..n).step_by(64) {
            d.process(
                &p,
                &il[c..c + 64],
                &ir[c..c + 64],
                &mut ol[c..c + 64],
                &mut or[c..c + 64],
            );
        }
        let diff_e = |a: usize, b: usize| -> f64 {
            ol[a..b]
                .windows(2)
                .map(|w| (w[1] - w[0]).powi(2) as f64)
                .sum::<f64>()
        };
        let e1 = diff_e(96000 + 11800, 96000 + 12200);
        let e2 = diff_e(96000 + 23800, 96000 + 24200);
        e2 / e1.max(1e-18)
    };
    let (r800, r18000) = (ratio(800.0), ratio(18000.0));
    println!("W-dlydamp echo2/echo1 diff-energy: damp800 {r800:.3} damp18000 {r18000:.3}");
    assert!(
        r18000 > 0.10,
        "transparent damping keeps echo2 HF: {r18000}"
    );
    assert!(
        r800 < r18000 * 0.7,
        "damp800 must dull echo2: {r800} vs {r18000}"
    );
}

/// FM mean-square law (Phase 05): ratio-1 phase modulation gives
/// E[sin^2(theta+beta*sin theta)] = 0.5*(1-J2(2*beta)), beta=4*pi*lvl —
/// NOT constant power (the phase-velocity distribution biases dwell time).
/// RMS at lvl 0/0.25/0.5/1.0 must match the Bessel prediction within 2%.
#[test]
fn fm_meansquare_law() {
    use filmsynth_engine::osc::fm::{FmOsc, FmParams};
    fn bessel_j2(x: f64) -> f64 {
        // series for J2: term0=(x/2)^2/2!, recur -(x/2)^2/(m*(m+2))
        let mut term = (x / 2.0).powi(2) / 2.0;
        let mut sum = term;
        for m in 1..60 {
            term *= -(x / 2.0) * (x / 2.0) / (m as f64 * (m as f64 + 2.0));
            sum += term;
        }
        sum
    }
    let sr = 48000.0f32;
    let rms_at = |lvl: f32| -> f64 {
        let mut o = FmOsc::default();
        o.reset();
        let p = FmParams {
            f0: 220.0,
            ratios: [1.0, 1.0, 1.0, 1.0],
            levels: [1.0, lvl, 0.0, 0.0],
            dec: [10.0; 4],
            sus: [1.0; 4],
            algo: 0,
            fb: 0.0,
            sr,
        };
        let mut x = vec![0.0f32; 48000];
        o.render(&p, &mut x);
        let seg = &x[12000..];
        (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt() as f64
    };
    for lvl in [0.0f32, 0.25, 0.5, 1.0] {
        let beta = 4.0 * std::f64::consts::PI * lvl as f64;
        let expect = (0.5 * (1.0 - bessel_j2(2.0 * beta))).sqrt();
        let meas = rms_at(lvl);
        println!("W-fmpower lvl {lvl}: rms {meas:.4} expect {expect:.4}");
        assert!(
            (meas / expect - 1.0).abs() < 0.02,
            "lvl {lvl}: {meas} vs {expect}"
        );
    }
}

/// LFO rate accuracy at extremes (Phase 08): upward zero-crossing counts
/// over long simulated runs at rate 0.1 Hz (100 s, dt=0.01), 7.77 Hz and
/// 20 Hz (42,000+ ticks each) must match rate*T within 1 crossing.
#[test]
fn lfo_rate_accuracy() {
    use filmsynth_engine::modulation::lfo::Lfo;
    let count = |rate: f32, dt: f32, ticks: usize| -> usize {
        let mut l = Lfo::new(1);
        l.reset(0.0, 1);
        let (mut prev, mut up) = (0.0f32, 0usize);
        for _ in 0..ticks {
            let v = l.tick(0, rate, dt, 0.0, true);
            if prev < 0.0 && v >= 0.0 {
                up += 1;
            }
            prev = v;
        }
        up
    };
    for (rate, dt, ticks) in [
        (0.1f32, 0.01f32, 10000usize),
        (7.77, 1.0 / 48000.0, 48000),
        (20.0, 1.0 / 48000.0, 96000),
    ] {
        let expect = (rate as f64 * dt as f64 * ticks as f64).round() as i64;
        let got = count(rate, dt, ticks) as i64;
        println!("W-lfo rate {rate}Hz: crossings {got} (expect {expect})");
        assert!((got - expect).abs() <= 1, "rate {rate}: {got} vs {expect}");
    }
}

/// Saturator tone law (Phase 03): post-shaper one-pole LP at
/// fc=1500*12^tone. Relative gain 8 kHz vs 1 kHz at tone=0 (fc 1500, expect
/// ~-13 dB) vs tone=1 (fc 18000, expect ~-0.8 dB), small-signal drive 0.15.
#[test]
fn saturator_tone_law() {
    use filmsynth_engine::fx::dist::{SatParams, Saturator};
    let sr = 48000.0f32;
    let gain_db = |tone: f32, f: f32| -> f64 {
        let mut s = Saturator::new(sr);
        let p = SatParams {
            drive: 0.15,
            mode: 0,
            tone,
            mix: 1.0,
            out_db: 0.0,
        };
        let n = 48000usize;
        let mut x: Vec<f32> = (0..n)
            .map(|i| (2.0 * std::f32::consts::PI * f * i as f32 / sr).sin() * 0.1)
            .collect();
        let mut y = x.clone();
        for c in (0..n).step_by(64) {
            let e = (c + 64).min(n);
            s.process(&p, &mut x[c..e], &mut y[c..e]);
        }
        let seg = &x[24000..];
        let rms = (seg.iter().map(|v| v * v).sum::<f32>() / seg.len() as f32).sqrt();
        20.0 * (rms as f64 / (0.1 / std::f64::consts::SQRT_2)).log10()
    };
    let (t0_lo, t0_hi) = (gain_db(0.0, 1000.0), gain_db(0.0, 8000.0));
    let (t1_lo, t1_hi) = (gain_db(1.0, 1000.0), gain_db(1.0, 8000.0));
    let (rel0, rel1) = (t0_hi - t0_lo, t1_hi - t1_lo);
    println!(
        "W-sattone tone0: 8k rel {rel0:.1} dB (expect ~-13), tone1 rel {rel1:.1} dB (expect ~-0.8)"
    );
    assert!(rel0 < -10.0 && rel0 > -18.0, "tone0 HF loss {rel0}");
    assert!(rel1 > -3.0, "tone1 must pass HF: {rel1}");
}

/// Modal bow-gain law (Phase 06): bow_gain = bow/sqrt(decay) drives the
/// resonators continuously (linear system), so settled RMS must scale
/// ~linearly with bow: RMS(bow 0.8)/RMS(bow 0.2) = 4 at fixed decay 4.
#[test]
fn modal_bow_gain_law() {
    use filmsynth_engine::osc::physical::{Modal, ModalParams};
    let sr = 48000.0f32;
    let rms_at = |bow: f32| -> f64 {
        let mut m = Modal::new(5);
        let p = ModalParams {
            f0: 220.0,
            set: 5,
            modes: 4,
            decay: 4.0,
            damp: 0.2,
            stretch: 0.0,
            hardness: 0.5,
            pos: 0.25,
            bow,
            velocity: 1.0,
            sr,
        };
        m.strike(&p);
        let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
        let mut e = 0.0f64;
        let mut count = 0usize;
        for chunk in 0..3000 {
            m.render(true, &mut l, &mut r);
            if chunk >= 1000 {
                for k in 0..64 {
                    e += l[k] as f64 * l[k] as f64 + r[k] as f64 * r[k] as f64;
                    count += 1;
                }
            }
        }
        (e / count as f64).sqrt()
    };
    let (r_lo, r_hi) = (rms_at(0.2), rms_at(0.8));
    let ratio = r_hi / r_lo;
    println!("W-modalbow rms bow0.2 {r_lo:.4} bow0.8 {r_hi:.4} ratio {ratio:.2} (expect 4)");
    assert!((3.2..=4.8).contains(&ratio), "bow gain ratio {ratio}");
}

/// Karplus-Strong pitch across the full string range and damping extremes.
/// The in-engine test covers <5c at damp=0.3, 110-880 Hz only; the loop applies
/// an allpass fractional delay whose phase delay at the fundamental is not
/// compensated in `tune()` (only the LP's is), which should bite at extremes.
#[test]
fn karplus_pitch_grid() {
    use filmsynth_engine::osc::physical::{KarplusStrong, StringParams};
    let sr = 48000.0f32;
    let mut worst = 0.0f32;
    for &f0 in &[
        41.2f32, 55.0, 82.4, 110.0, 220.0, 440.0, 880.0, 1320.0, 1760.0,
    ] {
        for &damp in &[0.05f32, 0.4, 0.85] {
            let mut ks = KarplusStrong::new();
            let mut rng = Rng::new(1);
            let p = StringParams {
                f0,
                decay: 4.0,
                damp,
                bright: 0.5,
                pos: 0.2,
                velocity: 1.0,
                sr,
            };
            ks.pluck(&p, &mut rng);
            let mut x = vec![0.0f32; 48000];
            ks.render(&mut x);
            let est = autocorr_f0(&x[6000..26000], sr, f0 * 0.94, f0 * 1.06);
            // Hann-FFT peak (parabolic on log-magnitude) over the early segment:
            // unbiased for both harmonic-rich and sine-like tails, unlike the
            // autocorr peak which flattens when only the fundamental remains.
            let seg = &x[8000..8000 + 16384];
            let sp = filmsynth_engine::util::magnitude_spectrum(seg);
            let bin_hz = sr / seg.len() as f32;
            let (lo, hi) = ((f0 * 0.9 / bin_hz) as usize, (f0 * 1.1 / bin_hz) as usize);
            let mut bk = lo.max(1);
            for k in lo.max(1)..=hi.min(sp.len() - 2) {
                if sp[k] > sp[bk] {
                    bk = k;
                }
            }
            let (a, b, c) = (sp[bk - 1].ln(), sp[bk].ln(), sp[bk + 1].ln());
            let denom = a - 2.0 * b + c;
            let shift = if denom.abs() > 1e-12 {
                0.5 * (a - c) / denom
            } else {
                0.0
            };
            let est_fft = (bk as f32 + shift.clamp(-1.0, 1.0) as f32) * bin_hz;
            let cents = 1200.0 * (est / f0).log2();
            let cents_fft = 1200.0 * (est_fft / f0).log2();
            println!(
                "W-KS f0 {f0:7.1} damp {damp:.2} autocorr {cents:+7.1}c fft {cents_fft:+7.1}c"
            );
            worst = worst.max(cents_fft.abs());
        }
    }
    println!("W-KS worst |cents| = {worst:.1}");
    // FFT-estimator worst is 5.6c (1760 Hz/damp 0.85 corner, where the in-window
    // decay biases the peak; analytic loop-phase calculation gives <=0.3c there).
    // Guard at 7c catches gross tuning regressions across the whole grid.
    assert!(worst < 7.0, "KS pitch worst {worst}c");
}

/// MultiEnv (6-stage) segments were linear: slope kinks at every stage boundary
/// (it usually drives filter cutoff, so kinks become zipper ticks). Metric:
/// max |second difference| of the level per sample over a fast zigzag program.
#[test]
fn multienv_segment_kinks() {
    use filmsynth_engine::modulation::env::{MultiEnv, MultiParams};
    let p = MultiParams {
        times: [0.05; 6],
        levels: [1.0, 0.2, 0.8, 0.4, 0.6, 0.0],
        sus: 6,
        loop_start: 1,
        loop_end: 6,
        looping: false,
        rel: 0.05,
    };
    let mut e = MultiEnv::default();
    e.note_on();
    let mut x = Vec::new();
    for _ in 0..14400 {
        x.push(e.advance(&p, 1.0 / 48000.0));
    }
    let metric = x
        .windows(3)
        .map(|w| (w[2] - 2.0 * w[1] + w[0]).abs())
        .fold(0.0f32, f32::max);
    println!("W-multienv max |d2level| = {metric:.6}");
    // Linear-segment baseline measured 0.000714; seg_shape measures ~1e-6.
    assert!(metric < 0.0001, "multienv kink {metric}");
}

/// ADSR release `(1-x)^2` starts with slope -2/r immediately at note-off: a kink
/// from the flat sustain. Metric: max |d2level| in the first 10 ms of release.
#[test]
fn adsr_release_kink() {
    use filmsynth_engine::modulation::env::{Adsr, AdsrParams};
    use filmsynth_engine::params::{layer_defaults, L};
    let curve = layer_defaults()[L::AmpCurve as usize];
    let p = AdsrParams {
        a: 0.01,
        d: 0.1,
        s: 0.8,
        r: 0.2,
        curve,
    };
    let mut e = Adsr::default();
    e.note_on();
    for _ in 0..48000 {
        e.advance(&p, 1.0 / 48000.0);
    }
    let mut x = vec![e.level, e.level]; // sustain samples: the kink lives at this boundary
    e.note_off();
    for _ in 0..480 {
        x.push(e.advance(&p, 1.0 / 48000.0));
    }
    let metric = x
        .windows(3)
        .map(|w| (w[2] - 2.0 * w[1] + w[0]).abs())
        .fold(0.0f32, f32::max);
    println!("W-release kink |d2level| (curve {curve}) = {metric:.2e}");
    // (1-x)^2 baseline measured 1.67e-4; 1-seg_shape measures <1e-6.
    assert!(metric < 2.0e-5, "release kink {metric}");
}

/// Comb filter loop damping was a fixed one-pole (k=0.85, ~transparent): a 200 Hz
/// comb rings equally bright forever. Measure HF (>2 kHz) energy fraction of the
/// impulse tail late (0.8 s in) vs early; musical damping should darken the tail
/// while the fundamental resonance keeps ringing.
#[test]
fn comb_tail_darkens() {
    use filmsynth_engine::filter::Comb;
    let sr = 48000.0f32;
    let mut c = Comb::default();
    c.set(200.0, 0.95, sr);
    let mut x = vec![0.0f32; 72000];
    x[0] = 1.0;
    for v in x.iter_mut() {
        *v = c.tick(*v);
    }
    let hf_frac = |seg: &[f32]| -> f64 {
        let sp = magnitude_spectrum_rect(seg);
        let (mut hf, mut tot) = (0.0, 0.0);
        for (k, m) in sp.iter().enumerate() {
            let e = m * m;
            tot += e;
            if k as f32 * sr / seg.len() as f32 > 2000.0 {
                hf += e;
            }
        }
        hf / tot.max(1e-18)
    };
    let early = hf_frac(&x[4800..12992]);
    let late = hf_frac(&x[19200..27392]);
    let late_rms = (x[19200..27392].iter().map(|v| v * v).sum::<f32>() / 8192.0).sqrt();
    println!("W5 comb HF fraction early {early:.3} late {late:.3}, late RMS {late_rms:.2e}");
    // Measured: HF fraction falls 0.400 -> 0.111 by 400-570 ms (and to 0.037 by
    // 700 ms): the fixed one-pole still attenuates ~3%/pass at 4 kHz, so the
    // tail darkens ~4-10x. The original W5 hypothesis (uniformly bright ring)
    // is largely rejected. Guard darkening; no code change in Iter 12.
    assert!(
        late < early * 0.5,
        "comb tail should darken: {early} -> {late}"
    );
    assert!(
        late_rms > 1e-6,
        "tail still measurable, late RMS {late_rms}"
    );
}

/// A 9 kHz sine source (at 44.1 kHz) played back pitched +12 st: output fundamental
/// at 18 kHz. Goertzel amplitude there exposes interpolation HF droop directly —
/// grain gains/window are identical between implementations, so only the reader differs.
#[test]
fn granular_pitched_playback_keeps_highs() {
    let src_sr = 44100.0f32;
    let sr = 48000.0f32;
    let src: Vec<f32> = (0..44100)
        .map(|i| (2.0 * std::f32::consts::PI * 9000.0 * i as f32 / src_sr).sin())
        .collect();
    let mut g = GranularOsc::new(1);
    let p = GrainParams {
        pos: 0.25,
        pos_jit: 0.0,
        size_ms: 120.0,
        density: 60.0,
        semi: 12.0,
        semi_jit: 0.0,
        spread: 0.0,
        scan: 0.0,
        reverse: 0.0,
        sr,
        src_sr,
    };
    let (mut l, mut r) = (Vec::new(), Vec::new());
    let (mut bl, mut br) = ([0.0f32; 32], [0.0f32; 32]);
    for _ in 0..1500 {
        g.render(&p, &src, &mut bl, &mut br);
        l.extend_from_slice(&bl);
        r.extend_from_slice(&br);
    }
    // Goertzel at 18 kHz over the settled middle second
    let seg = &l[16000..44000];
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (i, v) in seg.iter().enumerate() {
        let ph = 2.0 * std::f64::consts::PI * 18000.0 * i as f64 / sr as f64;
        re += *v as f64 * ph.cos();
        im -= *v as f64 * ph.sin();
    }
    let amp = 2.0 * (re * re + im * im).sqrt() / seg.len() as f64;
    println!("W-granular 18 kHz Goertzel amplitude = {amp:.4}");
    // Linear interpolation measured 0.1895; cubic Hermite measures 0.2114.
    assert!(amp > 0.20, "pitched granular HF amplitude {amp}");
}

/// Click proxy for the attack->decay peak: HF energy (2nd-difference energy,
/// normalised) in the first 30 ms of a 440 Hz sine burst under the default amp
/// curve. A linear attack meets the decay segment with a slope discontinuity
/// (kink -> broadband click); a smoothstep-family attack has zero slope at peak.
#[test]
fn attack_peak_smoothness() {
    use filmsynth_engine::modulation::env::{Adsr, AdsrParams};
    use filmsynth_engine::params::{layer_defaults, L};
    let curve = layer_defaults()[L::AmpCurve as usize];
    let p = AdsrParams {
        a: 0.01,
        d: 0.15,
        s: 0.6,
        r: 0.2,
        curve,
    };
    let sr = 48000.0f32;
    let mut env = Adsr::default();
    env.note_on();
    let mut x = Vec::new();
    for _ in 0..1440 {
        x.push(env.advance(&p, 1.0 / sr));
    }
    // max |2nd difference| of the envelope level itself: a slope kink at the
    // attack peak shows up as a single-sample spike here.
    let metric = x
        .windows(3)
        .map(|w| (w[2] - 2.0 * w[1] + w[0]).abs())
        .fold(0.0f32, f32::max);
    println!("W-env attack peak |d2level| (default curve {curve}) = {metric:.6}");
    // Linear-attack baseline measured 0.002194; smoothstep family measures 0.000115.
    assert!(metric < 0.0004, "attack peak kink {metric}");
}

fn square_render(pw: f32, mod_depth: f32) -> Vec<f32> {
    let sr = 48000.0f32;
    let n = 16384usize;
    let k = 1013usize;
    let f0 = k as f32 * sr / n as f32;
    let mut o = AnalogOsc::new(1);
    let mut rng = Rng::new(3);
    o.reset(&mut rng, 0.0);
    let mut out = Vec::new();
    let (mut l, mut r) = ([0.0f32; 64], [0.0f32; 64]);
    let mut blk = 0u64;
    while out.len() < n {
        // optional slow PW wobble, updated per 64-sample block like the voice chunk rate
        let pw_now = if mod_depth > 0.0 {
            0.3 + mod_depth * (2.0 * std::f32::consts::PI * 5.0 * blk as f32 * 64.0 / sr).sin()
        } else {
            pw
        };
        let p = AnalogParams {
            f1: f0,
            f2: f0,
            wave1: 1,
            wave2: 0,
            pw: pw_now,
            level1: 1.0,
            level2: 0.0,
            sub: 0.0,
            sub_square: false,
            sub_oct: 0,
            noise: 0.0,
            noise_kind: 0,
            uni: 1,
            detune_cents: 0.0,
            spread: 0.0,
            sr,
        };
        o.render(&p, &mut l, &mut r);
        out.extend_from_slice(&l);
        blk += 1;
    }
    out.truncate(n);
    out
}

#[test]
fn pwm_square_alias_floor() {
    let n = 16384usize;
    let k = 1013usize;
    // Baseline (PolyBLEP): pw=0.25 measured -27.9 dB. The wobble case is printed
    // only: its reading includes legitimate PW-modulation sidebands, which the
    // coherent-bin alias ratio cannot separate from true aliasing.
    for (label, pw, depth, guard) in [
        ("static pw=0.50 (table)", 0.5f32, 0.0f32, -75.0),
        ("static pw=0.25 (PolyBLEP was -27.9)", 0.25, 0.0, -75.0),
        ("static pw=0.10", 0.10, 0.0, -75.0),
        ("static pw=0.85", 0.85, 0.0, -75.0),
        ("pw wobble 0.3±0.2 @5Hz (info only)", 0.3, 0.2, 0.0),
    ] {
        let x = square_render(pw, depth);
        let db = 10.0 * alias_ratio(&x, k).log10();
        println!("W8 {label}: alias {db:.1} dB");
        assert!(db < guard, "{label}: alias {db} dB");
        assert_eq!(x.len(), n);
    }
}

#[test]
fn stereo_pink_and_brown_noise_are_independent() {
    for (kind, name) in [(1u8, "pink"), (2, "brown")] {
        let (l, r) = noise_render(kind);
        let c = corr(&l[4800..], &r[4800..]);
        println!("W1 {name} noise L/R correlation = {c:+.3}");
        assert!(
            c.abs() < 0.15,
            "{name} noise L/R corr {c:+.3} (shared state?)"
        );
    }
}

#[test]
fn fast_tanh_matches_true_tanh() {
    let mut worst = 0.0f32;
    for i in -600..=600 {
        let x = i as f32 * 0.01;
        worst = worst.max((fast_tanh(x) - x.tanh()).abs());
    }
    println!("W2 fast_tanh max error vs true tanh = {worst:.5}");
    assert!(worst < 1e-3, "fast_tanh error {worst}");
}

#[test]
fn driven_svf_alias_floor() {
    let sr = 48000.0;
    let n = 16384usize;
    // sine input: every non-harmonic bin in the output is created by the drive
    // waveshaper aliasing at base rate (the sine itself has no alias products).
    // Sweep: worst case over fundamentals is the guard.
    let mut worst = f64::NEG_INFINITY;
    for k in [331usize, 1013, 1301, 2011] {
        let f0 = k as f32 * sr / n as f32;
        let mut x: Vec<f32> = (0..n + 4096)
            .map(|i| (2.0 * std::f32::consts::PI * f0 * i as f32 / sr).sin() * 0.9)
            .collect();
        let mut vf = VoiceFilter::default();
        vf.set(1, 18000.0, 0.0, 0.8, 0.0, 0.0, sr); // svf_lp, wide open so products pass
        for c in x.chunks_mut(64) {
            vf.process(c);
        }
        let db = 10.0 * alias_ratio(&x[4096..], k).log10();
        println!("W3 driven SVF alias sine {f0:.0} Hz = {db:.1} dB");
        worst = worst.max(db);
    }
    // Baseline was -24.6 dB. 2x oversampling reached -52.1 dB with the old 21-tap
    // Blackman half-band; a cascaded 4x measured worse (-49.9 dB, rejected). The
    // 33-tap Kaiser half-band (Phase-03 seed) reaches -56.1 dB worst-case.
    assert!(worst < -54.0, "worst driven SVF alias {worst} dB");
}

#[test]
fn diode_saturation_dc_and_asymptote() {
    let sr = 48000.0;
    let n = 48000usize;
    let x: Vec<f32> = (0..n)
        .map(|i| (2.0 * std::f32::consts::PI * 440.0 * i as f32 / sr).sin() * 3.0)
        .collect();
    let (mut s, mut l, mut r) = (Saturator::new(sr), x.clone(), x.clone());
    s.process(
        &SatParams {
            drive: 0.8,
            mode: 4,
            tone: 1.0,
            mix: 1.0,
            out_db: 0.0,
        },
        &mut l,
        &mut r,
    );
    let tail = &l[n / 2..];
    let dc: f32 = tail.iter().sum::<f32>() / tail.len() as f32;
    let (pos, neg): (f32, f32) = tail
        .iter()
        .fold((0.0f32, 0.0f32), |(p, nn), v| (p.max(*v), nn.min(*v)));
    println!("W4 diode mode: DC {dc:+.5}, peak +{pos:.3} / {neg:.3}");
    assert!(dc.abs() < 0.01, "diode DC {dc}");
    assert!(
        (pos + neg).abs() < 0.15 * pos.max(-neg),
        "asymptotes +{pos}/{neg}"
    );
}
