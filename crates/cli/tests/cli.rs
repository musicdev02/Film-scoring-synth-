//! End-to-end tests that drive the compiled `filmsynth` binary.
use std::path::PathBuf;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_filmsynth"))
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("filmsynth-test-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

fn wav_info(path: &PathBuf) -> (u16, u16, u32, usize) {
    let b = std::fs::read(path).unwrap();
    assert_eq!(&b[0..4], b"RIFF");
    assert_eq!(&b[8..12], b"WAVE");
    let tag = u16::from_le_bytes([b[20], b[21]]);
    let ch = u16::from_le_bytes([b[22], b[23]]);
    let sr = u32::from_le_bytes([b[24], b[25], b[26], b[27]]);
    (tag, ch, sr, b.len())
}

#[test]
fn render_preset_24bit_and_float() {
    let p = tmp("pad24.wav");
    let out = bin()
        .args([
            "render",
            "--preset",
            "Glass Cathedral",
            "--tail",
            "0.5",
            "--max-tail",
            "1",
            "--check",
            "--out",
        ])
        .arg(&p)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let (tag, ch, sr, len) = wav_info(&p);
    assert_eq!((tag, ch, sr), (1, 2, 48000));
    assert!(len > 44 + 48000 * 6 * 4);
    let f = tmp("pad32.wav");
    let out = bin()
        .args([
            "render",
            "--preset",
            "Harp Pluck",
            "--bits",
            "32",
            "--sr",
            "44100",
            "--tail",
            "0.5",
            "--max-tail",
            "1",
            "--out",
        ])
        .arg(&f)
        .output()
        .unwrap();
    assert!(out.status.success());
    let (tag, _, sr, _) = wav_info(&f);
    assert_eq!((tag, sr), (3, 44100));
}

#[test]
fn renders_are_deterministic() {
    let a = tmp("det_a.wav");
    let b = tmp("det_b.wav");
    for p in [&a, &b] {
        let out = bin()
            .args([
                "render",
                "--preset",
                "Cavern Whispers",
                "--tail",
                "0.5",
                "--max-tail",
                "0.5",
                "--seed",
                "5",
                "--out",
            ])
            .arg(p)
            .output()
            .unwrap();
        assert!(out.status.success());
    }
    assert_eq!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
}

#[test]
fn render_midi_file() {
    // C major triad, one bar at 120 bpm, 480 ppq, hand-assembled type-0 SMF
    let mut t: Vec<u8> = vec![0, 0xFF, 0x51, 3, 0x07, 0xA1, 0x20];
    for n in [60u8, 64, 67] {
        t.extend_from_slice(&[0, 0x90, n, 100]);
    }
    t.extend_from_slice(&[0x83, 0x60, 0x80, 60, 0, 0, 64, 0, 0, 67, 0]); // delta 480*... = 0x83 0x60 = 480 ticks
    t.extend_from_slice(&[0, 0xFF, 0x2F, 0]);
    let mut f = b"MThd".to_vec();
    f.extend_from_slice(&6u32.to_be_bytes());
    f.extend_from_slice(&0u16.to_be_bytes());
    f.extend_from_slice(&1u16.to_be_bytes());
    f.extend_from_slice(&480u16.to_be_bytes());
    f.extend_from_slice(b"MTrk");
    f.extend_from_slice(&(t.len() as u32).to_be_bytes());
    f.extend_from_slice(&t);
    let mid = tmp("chord.mid");
    std::fs::write(&mid, f).unwrap();
    let wav = tmp("chord.wav");
    let out = bin()
        .args([
            "render",
            "--preset",
            "Warm Analog Bed",
            "--tail",
            "1",
            "--max-tail",
            "2",
            "--check",
            "--midi",
        ])
        .arg(&mid)
        .arg("--out")
        .arg(&wav)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let a = bin()
        .arg("analyze")
        .arg(&wav)
        .arg("--check")
        .output()
        .unwrap();
    assert!(a.status.success(), "{}", String::from_utf8_lossy(&a.stdout));
    assert!(String::from_utf8_lossy(&a.stdout).contains("healthy"));
}

#[test]
fn presets_inspect_validate_export() {
    let out = bin().arg("presets").output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && text.contains("Braam Classic") && text.contains("Choir of Ghosts")
    );
    let out = bin().args(["inspect", "Braam Classic"]).output().unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).contains("osc.uni"));
    let out = bin().args(["validate", "--all"]).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let dir = tmp("exported");
    let out = bin()
        .args(["export-presets", "--dir"])
        .arg(&dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    let n = std::fs::read_dir(&dir).unwrap().count();
    assert!(n >= 30, "{n} files");
    let out = bin().arg("validate").arg(&dir).output().unwrap();
    assert!(out.status.success());
    // an invalid file is reported and gives a non-zero exit
    let bad = tmp("bad.json");
    std::fs::write(&bad, r#"{"format":"filmsynth-preset","version":1,"name":"x","layers":[{"params":{"osc.nonsense":1}}]}"#).unwrap();
    let out = bin().arg("validate").arg(&bad).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("osc.nonsense"));
}

#[test]
fn bench_reports_realtime_factor() {
    let out = bin()
        .args(["bench", "--voices", "16", "--seconds", "1"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("realtime"), "{text}");
}

#[test]
fn bad_input_gives_errors_not_panics() {
    let out = bin()
        .args(["render", "--preset", "No Such Preset"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown preset"));
    let out = bin().args(["render", "--bits", "12"]).output().unwrap();
    assert!(!out.status.success());
    let out = bin().arg("frobnicate").output().unwrap();
    assert!(!out.status.success());
    let junk = tmp("junk.mid");
    std::fs::write(&junk, b"definitely not midi").unwrap();
    let out = bin()
        .args(["render", "--midi"])
        .arg(&junk)
        .output()
        .unwrap();
    assert!(!out.status.success());
}

#[test]
fn macros_and_articulations_change_the_sound() {
    let a = tmp("m0.wav");
    let b = tmp("m1.wav");
    let run = |args: &[&str], out: &PathBuf| {
        let o = bin()
            .args([
                "render",
                "--preset",
                "Vast Strings",
                "--tail",
                "0.5",
                "--max-tail",
                "0.5",
                "--out",
            ])
            .arg(out)
            .args(args)
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    };
    run(&[], &a);
    run(
        &["--macro", "darkness=1.0", "--articulation", "staccato"],
        &b,
    );
    assert_ne!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
}
