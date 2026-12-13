//! `filmsynth`: command line front-end for the FilmSynth engine.

mod analyze;
mod args;
mod audit;
mod bench;
mod demo;
mod midi;
#[cfg(feature = "realtime")]
mod realtime;
mod render;
mod wav;

use args::Args;
use filmsynth_engine::params::*;
use filmsynth_engine::preset::{factory, io};
use filmsynth_engine::{Event, Preset};
use std::process::ExitCode;

const USAGE: &str = "\
filmsynth - cinematic sound-design synthesizer (pure Rust)

USAGE:
  filmsynth <command> [options]

COMMANDS:
  render         Render a MIDI file, a built-in demo cue, or a preset audition to WAV
                   --preset NAME|FILE.json   preset to play (default: Vast Strings)
                   --midi FILE.mid           play a Standard MIDI File
                   --demo NAME               render a built-in cue (see `demos`)
                   --out FILE.wav            output path (default out.wav)
                   --bits 16|24|32           PCM depth, 32 = IEEE float (default 24)
                   --sr HZ                   sample rate (default 48000)
                   --tail SEC                minimum tail after the last note (default 3)
                   --max-tail SEC            extend while audible, up to this (default 12)
                   --bpm BPM                 override tempo
                   --seed N                  RNG seed (renders are deterministic)
                   --macro NAME=VALUE        set a macro 0..1 (tension, intensity, darkness,
                                             space, motion, weight, grit, evolve); repeatable
                   --articulation NAME|N     sustain staccato tremolo pulsing swell bright
                   --cc1 VALUE               fixed mod-wheel/dynamics value 0..127
                   --grain FILE.wav[:LAYER]  user sample for the granular engine
                   --gain DB                 output gain in dB
                   --normalize               scale peak to -1 dBFS (default for demos)
                   --check                   exit non-zero if clipping/NaN/silence is found
  presets        List factory presets (--json prints the JSON of one: `presets --json NAME`)
  inspect X      Describe a preset (name or .json file)
  validate X...  Validate preset files or factory preset names (--all: every factory preset)
  export-presets Write all factory presets as JSON (--dir presets)
  params         List every parameter: id, name, range, default, unit, smoothing
                   (--global or --layer to restrict)
  demos          List built-in demo cues
  analyze FILE   Peak/RMS/centroid/clipping/silence report for a WAV (--check)
  audit          Render every factory preset through one standardised phrase and
                   print comparable metrics as CSV (--out FILE.csv --sr HZ
                   --preset NAME --check); progress goes to stderr
  bench          CPU benchmark (--voices 64 --seconds 8 --preset NAME, or --all)
  play           Realtime audio + MIDI (needs: cargo build --release --features realtime)
";

pub fn load_preset(name: &str) -> Result<Preset, String> {
    if name.to_ascii_lowercase().ends_with(".json") || std::path::Path::new(name).is_file() {
        let src = std::fs::read_to_string(name).map_err(|e| format!("{name}: {e}"))?;
        return io::from_json(&src).map_err(|e| format!("{name}: {e}"));
    }
    factory::get(name).ok_or_else(|| {
        let lower = name.to_ascii_lowercase();
        let near: Vec<String> = factory::names()
            .into_iter()
            .filter(|n| n.to_ascii_lowercase().contains(&lower))
            .collect();
        if near.is_empty() {
            format!("unknown preset '{name}' (try `filmsynth presets`)")
        } else {
            format!("unknown preset '{name}'; did you mean: {}", near.join(", "))
        }
    })
}

fn slug(name: &str) -> String {
    let mut s = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c.to_ascii_lowercase());
        } else if !s.ends_with('-') {
            s.push('-');
        }
    }
    s.trim_matches('-').to_string()
}

fn macro_events(args: &Args) -> Result<Vec<Event>, String> {
    let mut v = Vec::new();
    for m in args.all("macro") {
        let (k, val) = m
            .split_once('=')
            .ok_or_else(|| format!("--macro expects NAME=VALUE, got '{m}'"))?;
        let idx = filmsynth_engine::preset::MACRO_NAMES
            .iter()
            .position(|n| n.eq_ignore_ascii_case(k))
            .or_else(|| {
                k.parse::<usize>()
                    .ok()
                    .and_then(|n| n.checked_sub(1))
                    .filter(|n| *n < 8)
            })
            .ok_or_else(|| format!("unknown macro '{k}'"))?;
        let val: f32 = val
            .parse()
            .map_err(|_| format!("bad macro value '{val}'"))?;
        v.push(Event::SetParam {
            layer: -1,
            param: (G::Macro1 as usize + idx) as u16,
            value: val.clamp(0.0, 1.0),
        });
    }
    Ok(v)
}

fn cmd_render(args: &Args) -> Result<(), String> {
    let sr = args.num("sr", 48000.0)?;
    let bits = args.num("bits", 24.0)? as u32;
    let fmt = wav::Format::from_bits(bits).ok_or("--bits must be 16, 24 or 32")?;
    let seed = args.num("seed", 0.0)? as u64 ^ 0xF11A_5EED;
    let mut tracks: Vec<render::Track>;
    let multi;
    let default_out;
    if let Some(name) = args.get("demo") {
        tracks = demo::build(name, sr)
            .ok_or_else(|| format!("unknown demo '{name}' (see `filmsynth demos`)"))?;
        multi = true;
        default_out = format!("{name}.wav");
        if args.get("preset").is_some() || args.get("midi").is_some() {
            eprintln!("note: --demo uses its own presets; --preset/--midi are ignored");
        }
    } else {
        let preset = load_preset(args.get("preset").unwrap_or("Vast Strings"))?;
        let events = if let Some(m) = args.get("midi") {
            let bytes = std::fs::read(m).map_err(|e| format!("{m}: {e}"))?;
            let song = midi::parse(&bytes, sr).map_err(|e| format!("{m}: {e}"))?;
            eprintln!(
                "midi: {} tracks, {} events, {:.1} bpm, {:.1} s",
                song.tracks,
                song.events.len(),
                song.initial_bpm,
                song.length_samples as f32 / sr
            );
            song.events
        } else {
            render::audition(&preset, sr)
        };
        default_out = format!("{}.wav", slug(&preset.name));
        tracks = vec![render::Track {
            preset,
            events,
            gain: 1.0,
            bpm: None,
            grain: None,
        }];
        multi = false;
    }
    let extra = macro_events(args)?;
    let art = match args.get("articulation") {
        None => None,
        Some(a) => Some(
            filmsynth_engine::preset::ARTICULATION_NAMES
                .iter()
                .position(|n| n.eq_ignore_ascii_case(a))
                .or_else(|| a.parse::<usize>().ok())
                .ok_or_else(|| format!("unknown articulation '{a}'"))?
                .min(5),
        ),
    };
    let bpm = match args.get("bpm") {
        Some(_) => Some(args.num("bpm", 100.0)?),
        None => None,
    };
    let grain = match args.get("grain") {
        None => None,
        Some(g) => {
            let (path, layer) = match g.rsplit_once(':') {
                Some((p, l)) if l.parse::<usize>().is_ok() => (p, l.parse::<usize>().unwrap()),
                _ => (g, 0),
            };
            let w = wav::read_file(path)?;
            let n = w.channels[0].len();
            let mono: Vec<f32> = (0..n)
                .map(|i| w.channels.iter().map(|c| c[i]).sum::<f32>() / w.channels.len() as f32)
                .collect();
            Some((layer, mono, w.sample_rate as f32))
        }
    };
    for t in tracks.iter_mut() {
        for e in &extra {
            t.events.insert(0, (0, *e));
        }
        if let Some(a) = art {
            t.events.insert(0, (0, Event::SetArticulation(a as u8)));
        }
        if let Some(v) = args.get("cc1") {
            let v: u8 = v
                .parse::<f32>()
                .map_err(|_| "--cc1 needs a number".to_string())?
                .clamp(0.0, 127.0) as u8;
            t.events.insert(
                0,
                (
                    0,
                    Event::Cc {
                        ch: 0,
                        cc: 1,
                        val: v,
                    },
                ),
            );
        }
        if bpm.is_some() {
            t.bpm = bpm;
        }
        if grain.is_some() {
            t.grain = grain.clone();
        }
    }
    let opt = render::Options {
        sample_rate: sr,
        seed,
        tail: args.num("tail", 3.0)?,
        max_tail: args.num("max-tail", 12.0)?,
    };
    let (mut l, mut r) = render::render(&tracks, &opt);
    let gain_db = args.num("gain", 0.0)?;
    if gain_db != 0.0 {
        let g = 10f32.powf(gain_db / 20.0);
        l.iter_mut().chain(r.iter_mut()).for_each(|x| *x *= g);
    }
    if args.flag("normalize") || (multi && !args.flag("no-normalize")) {
        render::normalize(&mut l, &mut r, -1.0, args.flag("boost"));
    }
    let out = args
        .get("out")
        .map(|s| s.to_string())
        .unwrap_or(default_out);
    wav::write_file(&out, &l, &r, sr as u32, fmt).map_err(|e| format!("{out}: {e}"))?;
    let stats = analyze::analyze(&l, &r, sr);
    stats.print(&out);
    let problems = stats.problems();
    if args.flag("check") && !problems.is_empty() {
        return Err(format!("check failed: {}", problems.join("; ")));
    }
    Ok(())
}

fn cmd_presets(args: &Args) -> Result<(), String> {
    if args.flag("json") {
        let name = args.positional.get(1).ok_or("usage: presets --json NAME")?;
        println!("{}", io::to_json(&load_preset(name)?));
        return Ok(());
    }
    let all = factory::all();
    println!("{} factory presets\n", all.len());
    let mut cats: Vec<&str> = all.iter().map(|p| p.category.as_str()).collect();
    cats.sort();
    cats.dedup();
    for c in cats {
        println!("{c}");
        for p in all.iter().filter(|p| p.category == c) {
            println!("  {:<26} {}", p.name, p.description);
        }
    }
    Ok(())
}

fn cmd_inspect(args: &Args) -> Result<(), String> {
    let name = args
        .positional
        .get(1)
        .ok_or("usage: inspect NAME|FILE.json")?;
    let p = load_preset(name)?;
    println!("{}  [{}]  by {}", p.name, p.category, p.author);
    if !p.description.is_empty() {
        println!("{}", p.description);
    }
    let gd = global_defaults();
    println!("\nglobal (non-default):");
    for i in 0..NG {
        if p.global[i] != gd[i] {
            println!(
                "  {:<22} {}",
                GLOBAL_PARAMS[i].id,
                GLOBAL_PARAMS[i].display(p.global[i])
            );
        }
    }
    let ld = layer_defaults();
    for (li, l) in p.layers.iter().enumerate() {
        println!("\nlayer {li}: {}", l.name);
        for i in 0..NL {
            if l.p[i] != ld[i] {
                println!(
                    "  {:<22} {}",
                    LAYER_PARAMS[i].id,
                    LAYER_PARAMS[i].display(l.p[i])
                );
            }
        }
        for s in l.slots.iter().filter(|s| s.src != Src::None) {
            println!(
                "  mod {} -> {} {:+.3}{}{}",
                s.src.name(),
                LAYER_PARAMS[s.dst as usize].id,
                s.amount,
                if s.via != Src::None {
                    format!(" via {}", s.via.name())
                } else {
                    String::new()
                },
                if s.curve != Curve::Linear {
                    format!(" ({})", CURVE_NAMES[s.curve as usize])
                } else {
                    String::new()
                }
            );
        }
    }
    if !p.macro_maps.is_empty() {
        println!("\nmacros:");
        for m in &p.macro_maps {
            let id = if m.layer == -1 {
                GLOBAL_PARAMS[m.param as usize].id
            } else {
                LAYER_PARAMS[m.param as usize].id
            };
            println!(
                "  {:<10} -> {:<22} {:+.2}  ({})",
                filmsynth_engine::preset::MACRO_NAMES[m.macro_idx as usize],
                id,
                m.amount,
                match m.layer {
                    -1 => "global".to_string(),
                    -2 => "all layers".to_string(),
                    n => format!("layer {n}"),
                }
            );
        }
    }
    println!(
        "\narticulations (keyswitch base + index): {}",
        filmsynth_engine::preset::ARTICULATION_NAMES.join(", ")
    );
    Ok(())
}

fn cmd_validate(args: &Args) -> Result<(), String> {
    let mut targets: Vec<(String, String)> = Vec::new();
    if args.flag("all") {
        for p in factory::all() {
            targets.push((format!("factory:{}", p.name), io::to_json(&p)));
        }
    }
    for n in &args.positional[1..] {
        if std::path::Path::new(n).is_dir() {
            let mut files: Vec<_> = std::fs::read_dir(n)
                .map_err(|e| format!("{n}: {e}"))?
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "json"))
                .collect();
            files.sort();
            for f in files {
                targets.push((
                    f.display().to_string(),
                    std::fs::read_to_string(&f).map_err(|e| e.to_string())?,
                ));
            }
        } else if std::path::Path::new(n).is_file() {
            targets.push((
                n.clone(),
                std::fs::read_to_string(n).map_err(|e| format!("{n}: {e}"))?,
            ));
        } else if let Some(p) = factory::get(n) {
            targets.push((format!("factory:{}", p.name), io::to_json(&p)));
        } else {
            return Err(format!("{n}: no such file or factory preset"));
        }
    }
    if targets.is_empty() {
        return Err("usage: validate FILE|DIR|NAME... or validate --all".into());
    }
    let mut bad = 0;
    for (name, src) in &targets {
        let rep = io::validate(src);
        if rep.ok() && rep.warnings.is_empty() {
            println!("ok       {name}");
        } else if rep.ok() {
            println!("ok       {name}");
            rep.warnings.iter().for_each(|w| println!("  warning: {w}"));
        } else {
            bad += 1;
            println!("INVALID  {name}");
            rep.errors.iter().for_each(|e| println!("  error: {e}"));
            rep.warnings.iter().for_each(|w| println!("  warning: {w}"));
        }
    }
    println!("\n{} checked, {} invalid", targets.len(), bad);
    if bad > 0 {
        Err(format!("{bad} invalid preset(s)"))
    } else {
        Ok(())
    }
}

fn cmd_export(args: &Args) -> Result<(), String> {
    let dir = args.get("dir").unwrap_or("presets");
    std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
    let all = factory::all();
    for p in &all {
        let path = format!("{dir}/{}.json", slug(&p.name));
        std::fs::write(&path, io::to_json(p) + "\n").map_err(|e| format!("{path}: {e}"))?;
    }
    println!("wrote {} presets to {dir}/", all.len());
    Ok(())
}

fn cmd_params(args: &Args) -> Result<(), String> {
    let show = |title: &str, tab: &[PDef]| {
        println!("{title} ({} parameters)", tab.len());
        println!(
            "{:<20} {:<26} {:>10} {:>10} {:>10} {:<7} {:<7} {:>8}",
            "id", "name", "min", "max", "default", "unit", "scale", "smooth"
        );
        for d in tab {
            let (min, max, def) = if d.scale == Scale::Choice {
                (0.0, d.max, d.def)
            } else {
                (d.min, d.max, d.def)
            };
            let extra = if d.scale == Scale::Choice {
                format!(
                    "  [{}] default {}",
                    d.choices.join("|"),
                    d.choices[d.def as usize]
                )
            } else {
                String::new()
            };
            println!(
                "{:<20} {:<26} {:>10.3} {:>10.3} {:>10.3} {:<7} {:<7} {:>6}ms{}",
                d.id,
                d.name,
                min,
                max,
                def,
                d.unit.label(),
                format!("{:?}", d.scale).to_lowercase(),
                SMOOTH_MS[d.smooth as usize],
                extra
            );
        }
    };
    if !args.flag("global") {
        show("layer parameters", &LAYER_PARAMS);
        println!();
    }
    if !args.flag("layer") {
        show("global parameters", &GLOBAL_PARAMS);
    }
    Ok(())
}

fn cmd_analyze(args: &Args) -> Result<(), String> {
    let path = args.positional.get(1).ok_or("usage: analyze FILE.wav")?;
    let w = wav::read_file(path)?;
    let l = &w.channels[0];
    let r = w.channels.get(1).unwrap_or(l);
    let s = analyze::analyze(l, r, w.sample_rate as f32);
    s.print(path);
    let p = s.problems();
    if p.is_empty() {
        println!("healthy: no clipping, NaN, DC or silence problems");
    } else {
        println!("problems: {}", p.join("; "));
        if args.flag("check") {
            return Err("analysis found problems".into());
        }
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = Args::parse(&argv)?;
    let cmd = args
        .positional
        .first()
        .map(|s| s.as_str())
        .unwrap_or("help");
    if args.flag("help") || cmd == "help" {
        print!("{USAGE}");
        return Ok(());
    }
    match cmd {
        "render" => cmd_render(&args),
        "presets" => cmd_presets(&args),
        "inspect" => cmd_inspect(&args),
        "validate" => cmd_validate(&args),
        "export-presets" => cmd_export(&args),
        "params" => cmd_params(&args),
        "demos" => {
            for (n, d) in demo::DEMOS {
                println!("{n:<16} {d}");
            }
            Ok(())
        }
        "analyze" => cmd_analyze(&args),
        "audit" => audit::main(&args),
        "bench" => bench::main(&args),
        #[cfg(feature = "realtime")]
        "play" => realtime::main(&args),
        #[cfg(not(feature = "realtime"))]
        "play" => Err("realtime support is not compiled in; rebuild with `cargo build --release --features realtime`".into()),
        other => Err(format!("unknown command '{other}'; run `filmsynth help`")),
    }
}

fn main() -> ExitCode {
    // `filmsynth presets | head` should not print a panic message
    std::panic::set_hook(Box::new(|info| {
        let msg = info.to_string();
        if msg.contains("Broken pipe") {
            std::process::exit(0);
        }
        eprintln!("{msg}");
    }));
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
