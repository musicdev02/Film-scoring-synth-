//! The audio path must never touch the heap: a counting global allocator watches every
//! allocation and free made on this thread while `Synth::process` runs through notes, voice
//! stealing, parameter / A4 automation, live mod-matrix / macro / sequencer edits, preset
//! installs and grain-source swaps.
use filmsynth_engine::params::*;
use filmsynth_engine::preset::{factory, MacroMap};
use filmsynth_engine::seq::ArpStep;
use filmsynth_engine::synth::PreparedPreset;
use filmsynth_engine::{Event, Synth, SynthConfig};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

fn note() {
    // try_with: the allocator runs during thread start-up / tear-down too
    let _ = ARMED.try_with(|a| {
        if a.get() {
            let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        }
    });
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        note();
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        note();
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        note();
        System.realloc(p, l, n)
    }
}

#[global_allocator]
static A: Counting = Counting;

/// Run `f` and return how many heap operations it made on this thread.
fn heap_ops(f: impl FnOnce()) -> usize {
    COUNT.with(|c| c.set(0));
    ARMED.with(|a| a.set(true));
    f();
    ARMED.with(|a| a.set(false));
    COUNT.with(|c| c.get())
}

fn block(s: &mut Synth, l: &mut [f32], r: &mut [f32], n: usize) {
    for _ in 0..n {
        s.process(l, r);
    }
}

#[test]
fn audio_path_does_not_allocate() {
    let presets = factory::all();
    let mut s = Synth::new(SynthConfig {
        sample_rate: 48000.0,
        max_voices: 32,
        ..Default::default()
    });
    s.load_preset(&presets[0]);
    // prepared off the "audio thread", outside the counted region
    let mut next: Vec<PreparedPreset> = presets
        .iter()
        .take(6)
        .map(|p| PreparedPreset::new(p.clone()))
        .collect();
    let grain = vec![0.1f32; 48000];
    let scl =
        "! t\nt\n12\n100.\n200.\n300.\n400.\n500.\n600.\n700.\n800.\n900.\n1000.\n1100.\n2/1\n";
    s.set_scala(scl, None).unwrap();
    let (mut l, mut r) = (vec![0.0f32; 512], vec![0.0f32; 512]);
    // warm-up: first-use tables
    s.note_on(60, 100);
    block(&mut s, &mut l, &mut r, 20);
    let a4 = G::A4 as u16;
    let gain = layer_param_index("amp.gain").unwrap() as u16;
    let mut returned = Vec::with_capacity(4);

    let ops = heap_ops(|| {
        // polyphony limit + released-first stealing (the old path collected into a Vec)
        s.set_global_param("master.polyphony", 4.0);
        s.set_global_param("master.steal", 2.0);
        for k in 0..24u8 {
            s.note_on(40 + k, 90);
            if k % 3 == 0 {
                s.note_off(40 + k - 1);
            }
            block(&mut s, &mut l, &mut r, 1);
        }
        for m in 0..3u16 {
            s.set_global_param("master.steal", m as f32);
            for k in 0..8u8 {
                s.note_on(70 + k, 80);
            }
            block(&mut s, &mut l, &mut r, 2);
        }
        // A4 automation with a Scala scale loaded
        for i in 0..50 {
            s.schedule(
                0,
                Event::SetParam {
                    layer: -1,
                    param: a4,
                    value: 430.0 + i as f32 * 0.5,
                },
            );
            block(&mut s, &mut l, &mut r, 1);
        }
        // live edits
        for i in 0..NSLOTS as u8 {
            s.schedule(
                0,
                Event::SetSlot {
                    layer: 0,
                    slot: i,
                    value: ModSlot {
                        src: Src::Lfo1,
                        via: Src::None,
                        dst: gain,
                        amount: 0.1,
                        curve: Curve::Linear,
                    },
                },
            );
        }
        for i in 0..40u8 {
            s.schedule(
                0,
                Event::SetMacroMap {
                    idx: i,
                    map: Some(MacroMap {
                        macro_idx: i % 8,
                        layer: -2,
                        param: gain,
                        amount: 0.01,
                    }),
                },
            );
        }
        s.schedule(0, Event::SetMacroMap { idx: 3, map: None });
        for i in 0..16u8 {
            s.schedule(
                0,
                Event::SetArpStep {
                    idx: i,
                    step: ArpStep::default(),
                },
            );
        }
        s.set_global_param("arp.mode_on", 1.0);
        block(&mut s, &mut l, &mut r, 40);
        s.set_global_param("arp.mode_on", 2.0);
        block(&mut s, &mut l, &mut r, 40);
        // MPE, pedal, bends
        s.set_mpe(true);
        for ch in 1..10u8 {
            s.note_on_ch(ch, 60, 100);
            s.schedule(0, Event::PitchBend { ch, val: 0.3 });
        }
        s.cc(64, 127);
        block(&mut s, &mut l, &mut r, 4);
        for ch in 1..10u8 {
            s.note_off_ch(ch, 60);
        }
        s.cc(64, 0);
        block(&mut s, &mut l, &mut r, 4);
        // grain source swap and preset installs: old data comes back to the caller
        returned.push(s.load_grain_source(0, grain, 48000.0));
        for pp in next.drain(..) {
            s.note_on(64, 100);
            block(&mut s, &mut l, &mut r, 4);
            let old = s.install_preset(pp);
            std::mem::forget(old); // dropping it here would be the caller's (counted) free
        }
        s.all_notes_off();
        block(&mut s, &mut l, &mut r, 20);
    });
    assert_eq!(ops, 0, "audio path made {ops} heap operations");
    drop(returned);
}
