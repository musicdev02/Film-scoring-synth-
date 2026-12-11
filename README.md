# FilmSynth

A cinematic sound-design synthesizer written in **pure Rust**: no C/C++ dependencies, no FFI, no
`unsafe` in the DSP. The engine crate has **zero dependencies**. It renders offline to 24-bit or
32-bit-float WAV from a MIDI file or built-in demo cue, and can play live through an optional
feature.

It is built for film-scoring work: long-attack pads and drones, braams, risers, impacts,
evolving textures, plucked and bowed strings, hybrid percussion, tension beds, with eight
performance macros, CC1 dynamics crossfades across layers, keyswitch articulations, a tempo-exact
arpeggiator / pulse sequencer, and Scala microtuning.

## Build and run

```sh
cargo build --release            # needs only a Rust toolchain; no system libraries
cargo test --workspace           # 100+ unit/integration tests, ~30 s
cargo clippy --all-targets -- -D warnings

# render a preset audition, a MIDI file, or a built-in cue
target/release/filmsynth render --preset "Braam Classic" --out braam.wav
target/release/filmsynth render --preset "Vast Strings" --midi score.mid --out score.wav --bits 32
target/release/filmsynth render --demo tension-rise --out tension.wav

demos/render_demos.sh            # renders all demo cues + sample auditions into demos/out/
```

Renders are deterministic: the same preset, events and `--seed` give bit-identical files.

## CLI

```
filmsynth render         render MIDI / demo / audition to WAV (16/24/32-bit, any sample rate)
    --preset NAME|FILE.json  --midi FILE.mid  --demo NAME  --out FILE.wav  --bits 16|24|32
    --sr HZ  --tail SEC  --bpm BPM  --seed N  --macro tension=0.7 (repeatable)
    --articulation staccato  --cc1 0..127  --grain FILE.wav[:LAYER]  --gain DB  --check
filmsynth presets        list the factory presets by category
filmsynth inspect NAME   show layers, non-default parameters, mod slots, macro assignments
filmsynth validate X...  validate .json presets / directories / factory names (--all)
filmsynth export-presets write every factory preset as JSON (default dir: presets/)
filmsynth params         list every parameter: id, name, range, default, unit, smoothing
filmsynth demos          list built-in cues
filmsynth analyze F.wav  peak / RMS / spectral centroid / DC / clipping / silence report
filmsynth bench          CPU benchmark and realtime factor (--voices 64, --all)
filmsynth play           live audio + MIDI (feature `realtime`)
```

`--check` makes `render` and `analyze` exit non-zero on NaN, clipping, DC offset or silence.

### Realtime play

```sh
sudo apt install libasound2-dev pkg-config     # Linux only; macOS and Windows need nothing
cargo build --release --features realtime
target/release/filmsynth play --preset "Vast Strings" [--midi-port 0] [--list]
```

The audio callback owns the synth and receives MIDI through an `mpsc` channel (no locks).
The default build does not depend on cpal, midir or ALSA. The `realtime` build compiles and links
here, but it could not be exercised against a real audio device or MIDI controller in the headless
environment where this was written, so treat live playback as untested.

## What is in the box

| area | contents |
|------|----------|
| oscillators | band-limited saw / square / triangle / sine, supersaw unison (up to 8), white / pink / brown noise, 12 generated wavetables with morphing, 4-operator FM with 8 algorithms and feedback, additive (up to 64 partials, 6 spectra, ripple, per-partial decay), granular (4 generated sources or a user WAV), physical models (Karplus-Strong, bowed and blown waveguides, 16-mode modal bells / bars / plates / bowls / glass / tubes / gongs), cinematic generators (riser, downer, impact, boom, braam, whoosh, sub drop, glitch, reverse) |
| filters | ZDF state-variable (LP / HP / BP / notch / peak), 12 and 24 dB ladder with drive (oversampled), formant / vowel morph, comb, allpass chain, second filter |
| modulation | ADSR with curve, 6-stage looping envelope, 3 LFOs (12 shapes incl. sample-and-hold, smooth random; tempo sync, fade-in), 16-slot-per-layer mod matrix with 25 sources (velocity, key, aftertouch, mod wheel CC1, expression CC11, slide CC74, pitch bend, random, 8 macros, envelopes, LFOs), "via" scaling and 6 curves, MPE-style per-note expression |
| film features | 8 macros (Tension, Intensity, Darkness, Space, Motion, Weight, Grit, Evolve); up to 8 layers with key / velocity ranges, own filter and FX sends; CC1 (or velocity) dynamics crossfade pp to ff; 6 keyswitch articulations (sustain, staccato, tremolo, pulsing, swell, bright) as patch variants; mono, legato and glide; sustain pedal; 128-voice pool with oldest / quietest / released-first stealing; arpeggiator (up, down, up-down, random, played, chord) and pulse sequencer with swing, gate, humanise, 16 per-step controls; Scala `.scl` / `.kbm` microtuning and A4 reference |
| effects | 8-line FDN reverb (pre-delay, damping, modulation, shimmer, freeze), stereo / ping-pong tempo delay, chorus / ensemble, flanger, phaser, tape / tube / fold / hard / diode saturation (2x oversampled), bitcrusher, 4-band parametric EQ, transient shaper, compressor, auto-pan / tremolo, stereo width with bass mono, lookahead master limiter |
| presets | 44 factory presets (below), versioned JSON format with validation, exported to `presets/*.json` |

### Factory presets

| category | presets |
|----------|---------|
| Pad | Vast Strings, Glass Cathedral, Aurora Wash, Warm Analog Bed |
| Choir | Choir of Ghosts |
| Drone | Abyss Drone, Singing Bowl Drone, Bowed Cello Drone, Breathing Machine |
| Braam | Braam Classic, Braam Hybrid Brass, Low Horns |
| Riser | Riser Four Bars, Reverse Swell, Whoosh Pass |
| Impact | Impact Boom, Sub Drop, Gong Hit |
| Texture | Evolving Glass, Granular Cloud, Frozen Choir Grains, Shimmer Freeze |
| Strings | Pizzicato Strings, Harp Pluck, Sul Pont Violins, Cello Legato Solo |
| Percussion | Taiko Hybrid, Metal Percussion, Glitch Stutter |
| Bass | Sub Cinema, Sub Growl |
| Arp | Ostinato Strings, Dark Arp, Heartbeat |
| Bell | Glass Bells, Music Box Ice, Crystal Additive Bells |
| Tension | Anxiety Bed, Dread Cluster |
| Dark Ambient | Dark Fog, Cavern Whispers |
| Microtonal | Quarter-Tone Pad (24-EDO via embedded Scala data) |
| Hybrid | Trailer Dynamics (3 layers on a CC1 crossfade), FM Brass Hit |

Macros are at 0 when a preset loads, so each patch sounds as authored; raising a macro moves the
patch toward the named character. Keyswitches live at note 24 (+ articulation index) by default
(`ks.base`). Several presets use CC1 for dynamics and CC11 for expression.

Preset files are plain JSON (`format: "filmsynth-preset"`, `version: 1`) listing only non-default
values, with choices by name:

```json
{ "format": "filmsynth-preset", "version": 1, "name": "My Pad", "category": "Pad",
  "global": { "rev.decay": 9.0, "rev.shimmer": 0.3 },
  "layers": [ { "name": "Main",
      "params": { "osc.uni": 6, "a.wave1": "saw", "f1.type": "ladder_lp24", "f1.cutoff": 900 },
      "mod": [ { "src": "lfo1", "dst": "f1.cutoff", "amount": 0.1 } ] } ],
  "macro_map": [ { "macro": "darkness", "layer": "all", "param": "f1.cutoff", "amount": -0.4 } ] }
```

`filmsynth params` lists every valid id. Mod and macro amounts are in normalised parameter units.

## Using the engine as a library

```rust
use filmsynth_engine::{Synth, SynthConfig, preset::factory};

let mut synth = Synth::new(SynthConfig { sample_rate: 48000.0, ..Default::default() });
synth.load_preset(&factory::get("Braam Classic").unwrap());
synth.note_on(36, 120);
let (mut l, mut r) = (vec![0.0f32; 512], vec![0.0f32; 512]);
synth.process(&mut l, &mut r);          // no allocation, no locks
// also: note_off, cc, pitch_bend, aftertouch, set_macro, set_articulation, schedule_at(sample, Event)
```

## Quality checks that are tested

* A4 = 440 Hz within 1 cent across the keyboard (autocorrelation through the full synth), plus an
  alternative A4 reference and Scala quarter-tone tuning
* alias products of saw / square under -90 dB (FFT, coherent sampling), triangle and PWM measured
* envelope attack / release timing, sample-accurate event timing, arpeggiator step spacing
* voice stealing in all three modes, 64-note polyphony, mono / legato / glide, keyswitches,
  CC1 dynamics crossfade, pitch-bend range, mod matrix, macros
* no NaN / inf under a fuzz of random events and extreme parameter writes on every preset
* limiter holds the configured ceiling, DC is blocked, renders are bit-deterministic
* every factory preset renders finite, under the ceiling and audible; JSON round-trips

## Performance

`filmsynth bench` renders a deliberately heavy 3-layer patch (8x unison saws into an oversampled
driven ladder, 4x wavetable unison into a formant filter, 64-partial additive into a comb, with
shimmer reverb, chorus, delay, phaser, flanger, saturation, crusher and compressor all active) with
about 60 voices sounding. See the numbers in the benchmark section of the project report or run it
yourself: `target/release/filmsynth bench --voices 64`. `bench --all` times every factory preset.

## Architecture

See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

## Known gaps

* No GUI (engine and CLI only).
* No IR convolution reverb (the FDN reverb is the only reverb).
* The bowed-string model is stable and in tune up to about 880 Hz fundamentals and degrades above
  roughly 1.7 kHz; it is meant for string registers.
* Saw / square are table based; PolyBLEP is only used for pulse-width modulation, and the triangle
  alias floor is around -45 to -60 dB rather than the -90 dB of the saw / square.
* Live playback (`--features realtime`) compiles but has not been tested with real hardware.
* MPE support is "MPE-ish": per-channel pitch bend / pressure / slide on per-note voices, without
  the MPE configuration messages.
