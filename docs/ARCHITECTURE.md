# FilmSynth architecture

FilmSynth is a pure-Rust synthesizer aimed at film-scoring sound design. The workspace has three
crates (plus `xtask`, the nih-plug bundler):

| crate | role |
|-------|------|
| `crates/engine` (`filmsynth-engine`) | the instrument: oscillators, filters, modulation, voices, effects, presets. **Zero dependencies**, no `unsafe`, no allocation or locking in the audio path after construction. |
| `crates/plugin` (`filmsynth-plugin`) | VST3 / CLAP plugin and standalone app built with nih-plug, with an egui editor. `lib.rs`: host parameters (8 macros, articulation, output), MIDI to engine events (sample accurate), preset hand-over and the state shared with the editor (lock-free GUI message queue, scope ring buffer, meters, held notes). `ui/`: the editor (`mod.rs`: state, header, undo / redo, A/B, scaling, knob context menu; `perform.rs`, `edit.rs`, `modpage.rs`, `fxpage.rs`, `arp.rs`: the pages; `keys.rs`: on-screen and computer keyboard). Response graphs (filters, EQ, reverb decay) are measured by running the engine's own processors, not redrawn from formulas. `widgets.rs`: theme and custom-painted knobs / pills. `presets.rs`: factory + user preset library. |
| `crates/cli` (`filmsynth-cli`, binary `filmsynth`) | WAV writer/reader, Standard MIDI File parser, built-in demo cues, analysis, benchmark, preset tooling. Optional `realtime` feature adds cpal (audio) + midir (MIDI) for live play. |

## Signal flow

```
 events (note/cc/bend/pressure/SetParam) --> sorted event queue (sample-timed, 4096 slots)
                                                   |
                         arpeggiator / pulse sequencer (tempo-exact, swing, 16 per-step controls)
                                                   |
   voices (128, pooled)  ----  per-layer routing (key/vel range, articulation mask, CC1 dynamics window)
      osc -> filter1 -> filter2 -> amp (+tremolo, velocity, expression) -> pan
                                                   |
                     8 layer buses (level, pan, reverb/delay/chorus sends)
                                                   |
      DRY chain: saturator (2x oversampled) -> bitcrusher -> 4-band EQ -> transient shaper
                 -> flanger -> phaser -> auto-pan/tremolo -> compressor
      SENDS:     chorus/ensemble, stereo or ping-pong tempo delay (-> reverb), FDN reverb
                 (predelay, damping, modulation, shimmer, freeze)
                                                   |
                 stereo width (mid/side, bass-mono) -> master gain -> lookahead limiter
                 -> DC blocker -> hard clamp -> NaN/inf sanitiser
```

## Module map (`crates/engine/src`)

| module | contents |
|--------|----------|
| `params.rs` | The parameter registry. Every parameter has an id, name, range, default, unit, scale (linear / log / int / choice) and smoothing class (0 / 5 / 20 / 80 / 300 ms). Layer parameters `L` (173) and global parameters `G` (105) are flat `f32` arrays addressed by enum, so the mod matrix, macros, articulations and preset I/O are all uniform. Also modulation sources (`Src`), curves and `ModSlot`. |
| `osc/` | `analog` (mip-mapped band-limited saw/square/triangle built by FFT, PolyBLEP PWM, sine), `noise` (white/pink/brown), `wavetable` (12 generated tables x 16 frames x 9 octave mips, morphing), `fm` (4 operators, 8 algorithms, feedback), `additive` (up to 64 partials, spectra, ripple, per-partial decay), `granular` (generated or user sources), `physical` (Karplus-Strong, bowed and blown waveguides, 16-mode modal resonator with 7 sets). |
| `filter/` | Zero-delay-feedback state-variable filter, TPT ladder (12/24 dB, tanh drive, 2x oversampled when driven), formant/vowel morph, comb, allpass chain, RBJ biquads, half-band oversampler. |
| `modulation/` | `env` (exact-timing ADSR with curve, 6-stage multi-envelope with sustain stage and loop), `lfo` (12 shapes incl. S&H, smooth random, tempo sync, fade-in, key retrigger). |
| `voice/` | A voice: oscillator engine selection, filters, envelopes, LFOs, per-voice mod-matrix evaluation (16 slots per layer, 25 sources, 6 curves, "via" scaling), glide, drift, kill-fade for stealing. |
| `synth.rs` | The `Synth`: event queue, voice allocation (oldest / quietest / released-first stealing, mono, legato, sustain pedal), layers, keyswitch articulations, macros, parameter smoothing, effects chain, limiter. |
| `fx/` | `reverb` (16-line FDN, Hadamard mixing, in-loop allpass diffusion, early reflections), `delay`, `modfx` (chorus, flanger, phaser, auto-pan), `dist` (saturator modes, bitcrusher), `dynamics` (EQ, transient shaper, compressor, lookahead limiter, width). |
| `gen/` | Cinematic generators: riser, downer, impact, boom, braam, whoosh, sub drop, glitch/stutter, reverse swell; tempo-synchronised length. |
| `seq/` | Arpeggiator and pulse sequencer. |
| `tuning/` | 12-TET with A4 reference, Scala `.scl` + `.kbm` parsing, fractional-pitch interpolation. |
| `preset/` | Data model + builder DSL (`mod.rs`), a small JSON parser/printer (`json.rs`), preset <-> JSON with validation reports (`io.rs`), and the factory presets (`factory.rs`). |
| `util.rs` | Denormal flushing, xorshift RNG, one-pole/DC blocker/delay line, FFT used by table generation and tests. |

## Key design decisions

* **Chunked processing.** The audio is rendered in 32-sample chunks. Parameters are smoothed, macros
  and modulation evaluated once per chunk, and gains are ramped linearly across it. Chunks are cut
  at event times and arpeggiator steps, so events are sample accurate.
* **One parameter model.** Anything an event, preset, macro, articulation or mod slot can touch
  is a registry entry, so automation, validation and the CLI `params` listing come for free. Mod
  slots and macros work in the normalised domain (log parameters therefore modulate in octaves).
  Mod slots are evaluated per voice; layer-bus parameters (level, pan, sends) and note-selection
  parameters are not valid targets (`is_modulatable`) and the validator says so.
* **Film features are data.** Articulations are lists of parameter overrides applied on top of the
  preset when a keyswitch is pressed; macros are lists of (parameter, amount) pairs; dynamic layers
  are ordinary layers with a CC1 window. There is no special-case DSP for them.
* **Safety.** All outputs pass through a lookahead limiter, DC blocker, hard clamp and a final
  sanitiser that replaces NaN/inf with 0, and recursive filters flush denormals. A fuzz test
  hammers every factory preset with random events and extreme parameter writes.
* **Determinism.** Every random source is seeded from `SynthConfig::seed`; the same events render to
  the same bits (tested).
* **Aliasing.** Saw, square and triangle come from half-octave mip-mapped tables built by inverse
  FFT (alias products measured at -95 dB or lower in tests); PWM uses PolyBLEP. Modulated delay
  reads (chorus, flanger, delay, reverb) use cubic Hermite interpolation.
  Saturating stages (ladder drive, saturator) run 2x oversampled through a polyphase Kaiser
  half-band pair (flat to 20 kHz, more than 73 dB image rejection above 30 kHz). The ladder decides
  per note whether to oversample, so modulating drive never switches paths mid-note.
* **Zipper-free filters.** Voice filters ramp their coefficients per sample inside each chunk, so
  a resonant sweep has no block-rate steps (stepping error below -85 dB).
* **Reverb decay.** Each FDN line has its own absorption filters (Jot), so the decay time at high
  and low frequencies is a fixed fraction / multiple of the mid decay at any room size (damping,
  bass decay).
* **Live edits.** The editor changes mod slots, macro assignments and arp steps with events, not
  by reloading the preset, so held notes keep sounding.

## Testing

`cargo test --workspace` runs unit tests inside each module, plus integration tests:
`crates/engine/tests/behavior.rs` (pitch accuracy, envelope timing, stealing, legato, keyswitches,
CC1 crossfade, arpeggiator timing, determinism, limiter ceiling, fuzz), `tests/presets.rs` (every
factory preset renders finite, below the ceiling and not silent), and `crates/cli/tests/cli.rs`
(drives the real binary).

## Plugin threading

The audio thread owns the `Synth`. The editor never touches it directly: it sends note, CC and
parameter messages through a lock-free `ArrayQueue`, and hands over a new preset through a
`Mutex<Option<Box<Preset>>>` that the audio thread only `try_lock`s. Host parameters are read once
per block and written to the engine only when they change. The audio thread publishes a mono
scope ring buffer, peak levels, the voice count, the active articulation and held notes as atomics
for the editor. The current preset, including edits made in the editor, is persisted as preset
JSON in the plugin state.
