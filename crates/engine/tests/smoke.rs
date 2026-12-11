#![allow(clippy::needless_range_loop)]
use filmsynth_engine::params::*;
use filmsynth_engine::*;

fn render(s: &mut Synth, secs: f32) -> (Vec<f32>, Vec<f32>) {
    let n = (secs * s.sample_rate()) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    for c in (0..n).step_by(480) {
        let e = (c + 480).min(n);
        s.process(&mut l[c..e], &mut r[c..e]);
    }
    (l, r)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

#[test]
fn every_engine_mode_makes_sound() {
    for mode in 0..10 {
        let mut p = Preset::new("t", "t");
        let l = p.add_layer("L");
        l.set("osc.mode", mode as f32);
        l.set("amp.s", 1.0);
        let mut s = Synth::new(SynthConfig::default());
        s.load_preset(&p);
        s.note_on(57, 100);
        let (l, r) = render(&mut s, 1.5);
        let a = rms(&l[10000..40000]);
        println!("mode {mode} {} rms {a:.4}", OSC_MODES[mode]);
        assert!(
            l.iter()
                .chain(r.iter())
                .all(|v| v.is_finite() && v.abs() <= 1.0),
            "mode {mode}"
        );
        assert!(a > 0.003, "mode {mode} silent: {a}");
    }
}
