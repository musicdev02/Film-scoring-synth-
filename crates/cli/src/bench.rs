//! CPU benchmark: renders a dense chord cluster on a heavy multi-layer patch and reports the
//! realtime factor (seconds of audio produced per second of wall-clock).

use filmsynth_engine::preset::factory;
use filmsynth_engine::{Preset, Synth, SynthConfig};
use std::time::Instant;

/// Worst-case-ish patch: three layers (8x unison saw into an oversampled driven ladder, 4x
/// unison wavetable into a formant filter, 64-partial additive into a comb) and every send
/// effect running with shimmer reverb.
pub fn heavy_preset() -> Preset {
    let mut p = Preset::new("Bench Heavy", "Bench");
    p.set("master.polyphony", 128.0)
        .set("rev.shimmer", 0.4)
        .set("rev.return", 0.8)
        .set("rev.decay", 10.0)
        .set("chorus.return", 0.6)
        .set("dly.return", 0.5)
        .set("phaser.mix", 0.3)
        .set("flanger.mix", 0.3)
        .set("sat.drive", 0.4)
        .set("bit.mix", 0.2)
        .set("bit.bits", 12.0)
        .set("comp.threshold", -20.0)
        .set("comp.ratio", 3.0)
        .set("pan.depth", 0.3)
        .set("trans.attack", 0.3);
    let a = p.add_layer("Saw");
    a.set("osc.uni", 8.0)
        .set("a.level2", 1.0)
        .set("a.sub", 0.5)
        .set("layer.send_rev", 0.5)
        .set("layer.send_cho", 0.5)
        .set("layer.send_dly", 0.3);
    a.choose("f1.type", "ladder_lp24")
        .set("f1.cutoff", 900.0)
        .set("f1.drive", 0.6)
        .set("f1.res", 0.4)
        .set("f1.env", 3.0)
        .set("amp.a", 0.5);
    a.modulate("lfo1", "f1.cutoff", 0.1)
        .modulate("lfo2", "osc.detune", 0.2)
        .modulate("env3", "a.pw", 0.2);
    let w = p.add_layer("Wavetable");
    w.choose("osc.mode", "wavetable")
        .set("osc.uni", 4.0)
        .set("layer.send_rev", 0.5)
        .set("amp.a", 0.5);
    w.choose("f1.type", "formant").set("f1.vowel", 1.5);
    w.modulate("lfo1", "wt.pos", 0.3)
        .modulate("lfo1", "f1.vowel", 0.2);
    let d = p.add_layer("Additive");
    d.choose("osc.mode", "additive")
        .set("add.partials", 64.0)
        .set("add.ripple", 0.5)
        .set("layer.send_rev", 0.5)
        .set("amp.a", 0.5);
    d.choose("f1.type", "comb")
        .set("f1.cutoff", 400.0)
        .set("f1.res", 0.5);
    p
}

pub struct BenchResult {
    pub voices: usize,
    pub audio_secs: f64,
    pub wall_secs: f64,
}

impl BenchResult {
    pub fn realtime_factor(&self) -> f64 {
        self.audio_secs / self.wall_secs
    }
}

/// Render `secs` seconds with `notes` simultaneous notes (each note spawns one voice per layer).
pub fn run(preset: &Preset, notes: usize, secs: f32, sr: f32, block: usize) -> BenchResult {
    let mut s = Synth::new(SynthConfig {
        sample_rate: sr,
        ..Default::default()
    });
    s.load_preset(preset);
    for i in 0..notes {
        s.note_on((28 + (i * 3) % 60) as u8, 90 + (i % 30) as u8);
    }
    let (mut l, mut r) = (vec![0.0f32; block], vec![0.0f32; block]);
    // warm up (allocations of lazily built tables are done in Synth::new; this settles envelopes)
    for _ in 0..8 {
        s.process(&mut l, &mut r);
    }
    let voices = s.active_voices();
    let total = (secs * sr) as usize / block * block;
    let t0 = Instant::now();
    let mut sink = 0.0f32;
    for _ in 0..total / block {
        s.process(&mut l, &mut r);
        sink += l[block / 2] + r[block / 3];
    }
    let wall = t0.elapsed().as_secs_f64();
    std::hint::black_box(sink);
    BenchResult {
        voices,
        audio_secs: total as f64 / sr as f64,
        wall_secs: wall,
    }
}

pub fn main(args: &crate::args::Args) -> Result<(), String> {
    let voices: usize = args.num("voices", 64.0)? as usize;
    let secs = args.num("seconds", 8.0)?;
    let sr = args.num("sr", 48000.0)?;
    let block = args.num("block", 512.0)? as usize;
    if args.flag("all") {
        println!(
            "{:<28} {:>7} {:>10} {:>9}",
            "preset (8 notes)", "voices", "realtime x", "cpu %"
        );
        let mut worst = f64::MAX;
        for p in factory::all() {
            let r = run(&p, 8, 3.0, sr, block);
            worst = worst.min(r.realtime_factor());
            println!(
                "{:<28} {:>7} {:>10.1} {:>9.2}",
                p.name,
                r.voices,
                r.realtime_factor(),
                100.0 / r.realtime_factor()
            );
        }
        println!("slowest factory preset: {worst:.1}x realtime");
        return Ok(());
    }
    let preset = match args.get("preset") {
        Some(name) => crate::load_preset(name)?,
        None => heavy_preset(),
    };
    // each note triggers one voice per layer, so size the note count to hit the voice target
    let layers = preset.layers.len().max(1);
    let notes = voices.div_ceil(layers);
    let r = run(&preset, notes, secs, sr, block);
    println!("preset       : {}", preset.name);
    println!("layers       : {layers}");
    println!("active voices: {}", r.voices);
    println!(
        "audio        : {:.2} s @ {} Hz (block {})",
        r.audio_secs, sr, block
    );
    println!("wall clock   : {:.3} s", r.wall_secs);
    println!(
        "realtime     : {:.2}x  (single core CPU load {:.1}%)",
        r.realtime_factor(),
        100.0 / r.realtime_factor()
    );
    println!(
        "per voice    : {:.3}% of one core",
        100.0 / r.realtime_factor() / r.voices.max(1) as f64
    );
    Ok(())
}
