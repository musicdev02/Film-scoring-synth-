# FilmSynth

A cinematic sound-design synthesizer written in **pure Rust**, available as a **VST3 / CLAP
plugin**, a **standalone app** and a command-line renderer. The DSP engine crate has **zero
dependencies** and no `unsafe`; it also renders offline to 24-bit or 32-bit-float WAV from a MIDI
file or built-in demo cue.

![FilmSynth: Perform page](docs/images/perform.png)

It is built for film-scoring work: long-attack pads and drones, braams, risers, impacts,
evolving textures, plucked and bowed strings, hybrid percussion, tension beds, with eight
performance macros, CC1 dynamics crossfades across layers, keyswitch articulations, a tempo-exact
arpeggiator / pulse sequencer, and Scala microtuning.

## Plugin and standalone

```sh
# Linux needs: libasound2-dev libgl-dev libjack-jackd2-dev libx11-xcb-dev libxcb-icccm4-dev
#              libxcb-dri2-0-dev libxcursor-dev   (macOS and Windows need only Rust)
cargo xtask bundle filmsynth-plugin --release     # -> target/bundled/FilmSynth.vst3, FilmSynth.clap
cargo xtask bundle-universal filmsynth-plugin --release   # macOS: x86_64 + arm64 in one bundle
target/release/filmsynth-standalone               # standalone app (JACK / ALSA / CoreAudio / WASAPI)
target/release/filmsynth-standalone --help        # choose backend, sample rate, period size, MIDI
```

Copy `FilmSynth.vst3` to your VST3 folder (`~/.vst3` on Linux, `~/Library/Audio/Plug-Ins/VST3` on
macOS, `C:\Program Files\Common Files\VST3` on Windows). Every push to `main` also builds
Linux, macOS (universal) and Windows bundles in GitHub Actions; download them from the run's
artifacts.

The CI builds are not code-signed. On macOS, clear the download quarantine before the first use:
`xattr -dr com.apple.quarantine FilmSynth.vst3 FilmSynth.clap filmsynth-standalone`.

The VST3 build passes Steinberg's `validator` from the VST3 SDK (47 of 47 tests).

### The interface

| page | what it does |
|------|--------------|
| **Header** | preset name and category, previous / next, live voice count, output level, stereo peak meters |
| **Browser** | search by name, category or description; category chips; 597 factory presets plus your own (**Save as user preset**, stored in `<data dir>/FilmSynth/Presets`) |
| **Perform** | spectrum analyser with a triggered oscilloscope, the preset's description, the 8 performance macros, and the 6 articulations (also on keyswitches C1 to F1) |
| **Layers** | one card per layer: mix (level, pan, reverb / delay / chorus sends), filter (type, cutoff, resonance, envelope, drive), amp envelope with a live sketch, and four controls specific to the layer's engine (analog, wavetable, FM, additive, granular, physical, modal, cinematic) |
| **Effects** | reverb (incl. shimmer and freeze), delay (mode, tempo sync), chorus, drive (mode), master width / bass mono / gain / ceiling |
| **Keyboard** | play with the mouse (click higher on a key for softer, lower for louder); shows notes from your controller; keyswitch zone in gold; MOD (CC1) and EXP (CC11) strips |

Knobs: drag up / down (hold **Shift** for fine), scroll, double-click to reset.

The macros, the articulation and the output level are host parameters, so they can be automated.
Layer and effect edits change the current preset; the whole preset (with your edits) is saved in
the DAW project, and a dot after the preset name marks unsaved changes. Loading a preset sets the
macros back to 0, because presets are authored with every macro at 0.

| Layers | Effects |
|--------|---------|
| ![Layers](docs/images/layers.png) | ![Effects](docs/images/effects.png) |

## Build and run (engine and CLI)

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
| effects | 16-line Hadamard FDN reverb with early reflections and in-loop diffusion (pre-delay, damping, modulation, shimmer, freeze), stereo / ping-pong tempo delay, chorus / ensemble, flanger, phaser, tape / tube / fold / hard / diode saturation (2x oversampled), bitcrusher, 4-band parametric EQ, transient shaper, compressor, auto-pan / tremolo, stereo width with bass mono, lookahead master limiter |
| presets | 597 factory presets (below), versioned JSON format with validation, exported to `presets/*.json` |

### Factory presets

| category | presets |
|----------|---------|
| Pad | Vast Strings, Glass Cathedral, Aurora Wash, Warm Analog Bed, Northern Pad, Bowed Pad, Vox Pad, Cloud Strings Pad, Desert Pad, Midnight Pad, Iceland Pad, Spring Pad, Sunrise Pad, Autumn Pad, Golden Hour Pad, Velvet Pad, Glasshouse Pad, Ember Pad, Strata Pad, Twilight Pad, Mirage Pad, Sunset Boulevard Pad, Highland Pad, Polar Night Pad, Harvest Pad, Ember Sky Pad, Dune Sea Pad, Dusk Meadow Pad, Dune Sea Two Pad, Dune Sea Three Pad, Dune Sea Four Pad, Dune Sea Five Pad, Dune Sea Six Pad, Dune Sea Seven Pad, Dune Sea Eight Pad, Dune Sea Nine Pad, Dune Sea Ten Pad, Dune Sea Eleven Pad, Dune Sea Twelve Pad, Dune Sea Thirteen Pad, Dune Sea Fourteen Pad, Dune Sea Fifteen Pad, Dune Sea Sixteen Pad, Dune Sea Seventeen Pad, Dune Sea Eighteen Pad, Dune Sea Nineteen Pad, Dune Sea Twenty Pad, Dune Sea Twenty-One Pad |
| Choir | Choir of Ghosts, Angels Choir, Dark Liturgy, Children Choir, Monks Chant |
| Drone | Abyss Drone, Singing Bowl Drone, Bowed Cello Drone, Breathing Machine, Winter Drone, Subharmonic Drone, Granular Drone, Factory Drone, String Drone, Tibetan Drone, Hurdy Drone, Didgeridoo Drone, Bagpipe Drone, Organ Drone, Reactor Drone, Harbor Drone, String Machine Drone, Engine Drone, Beacon Drone, Abyss Choir Drone, Diesel Drone, Shipyard Drone, Harbor Fog Drone, Cathedral Drone, Harbor Bell Drone, Kiln Drone, Kiln Two Drone, Foundry Drone, Kiln Three Drone, Kiln Four Drone, Kiln Five Drone, Kiln Six Drone, Kiln Seven Drone, Kiln Eight Drone, Kiln Nine Drone, Kiln Ten Drone, Kiln Eleven Drone, Kiln Twelve Drone, Kiln Thirteen Drone, Kiln Fourteen Drone, Kiln Fifteen Drone, Kiln Sixteen Drone, Kiln Seventeen Drone, Kiln Eighteen Drone, Kiln Nineteen Drone, Kiln Twenty Drone, Kiln Twenty-One Drone, Kiln Twenty-Two Drone, Kiln Twenty-Three Drone |
| Braam | Braam Classic, Braam Hybrid Brass, Low Horns, Minor Braam Stack, Lyrical Horn Braam, Siren Braam, Tuba Braam, War Horn Braam, Doom Braam, Trombone Braam, Elephant Braam, Baroque Braam, War Braam, Castle Braam, Hydra Braam, Valkyrie Braam, Citadel Braam, Titan Braam, Warship Braam, Bastion Braam, Colossus Braam, Valhalla Braam, Citadel Two Braam, Citadel Three Braam, Titan Two Braam, Titan Three Braam, Titan Four Braam, Titan Five Braam, Titan Six Braam, Titan Seven Braam, Titan Eight Braam, Titan Nine Braam, Titan Ten Braam, Titan Eleven Braam, Titan Twelve Braam, Titan Thirteen Braam, Titan Fourteen Braam, Titan Fifteen Braam, Titan Sixteen Braam, Titan Seventeen Braam, Titan Eighteen Braam, Titan Nineteen Braam, Titan Twenty Braam, Titan Twenty-One Braam, Titan Twenty-Two Braam, Titan Twenty-Three Braam, Titan Twenty-Four Braam |
| Riser | Riser Four Bars, Reverse Swell, Whoosh Pass, Darker Riser, Shepard Riser, Jet Riser, Sub Riser, Stinger Riser, Uplifter Riser, Orchestral Riser, Vocal Riser, Whistle Riser, Staircase Riser, Jetstream Riser, Elevator Riser, Launch Riser, Stairwell Riser, Altitude Riser, Helium Riser, Trill Riser, Vibrato Riser, Staircase Two Riser, Altitude Two Riser, Altitude Three Riser, Altitude Four Riser, Altitude Five Riser, Altitude Six Riser, Altitude Seven Riser, Altitude Eight Riser, Altitude Nine Riser, Altitude Ten Riser, Altitude Eleven Riser, Altitude Twelve Riser, Altitude Thirteen Riser, Altitude Fourteen Riser, Altitude Fifteen Riser, Altitude Sixteen Riser, Altitude Seventeen Riser, Altitude Eighteen Riser, Altitude Nineteen Riser, Altitude Twenty Riser, Altitude Twenty-One Riser, Altitude Twenty-Two Riser, Altitude Twenty-Three Riser, Altitude Twenty-Four Riser, Altitude Twenty-Five Riser, Altitude Twenty-Six Riser |
| Impact | Impact Boom, Sub Drop, Gong Hit, Trailer Hit Stack, Ocean Impact, Iron Impact, Cannon Impact, Glass Smash, Meteor Impact, Thunder Impact, Cymbal Crash, Drum Tower Impact, Cannon Sub, Glass Cannon, Iceberg Impact, Comet Impact, Meteor Shower Impact, Avalanche Impact, Fissure Impact, Quake Impact, Comet Crash, Cave-In Impact, Glacier Impact, Comet Crash Two, Glacier Two Impact, Fissure Two Impact, Fissure Three Impact, Fissure Four Impact, Fissure Five Impact, Fissure Six Impact, Fissure Seven Impact, Fissure Eight Impact, Fissure Nine Impact, Fissure Ten Impact, Fissure Eleven Impact, Fissure Twelve Impact, Fissure Thirteen Impact, Fissure Fourteen Impact, Fissure Fifteen Impact, Fissure Sixteen Impact, Fissure Seventeen Impact, Fissure Eighteen Impact, Fissure Nineteen Impact, Fissure Twenty Impact, Fissure Twenty-One Impact, Fissure Twenty-Two Impact, Fissure Twenty-Three Impact, Fissure Twenty-Four Impact |
| Texture | Evolving Glass, Granular Cloud, Frozen Choir Grains, Shimmer Freeze, Rain Glass, Reverse Bells, Underwater Choir, Vinyl Texture, Ocean Texture |
| Strings | Pizzicato Strings, Harp Pluck, Sul Pont Violins, Cello Legato Solo, Bowed Strings, Col Legno, Tremolo Strings, Harmonic Strings, Viola Solo, Cello Harmonics, Strings Screech, Solo Violin, Double Bass Solo, Cello Section, Pizzicato Solo, Section Violins, Solo Cello, Viola Section, Cello Pizz Solo, Octave Strings, Bass Section, Viola Pizz Solo, Viola Pizz Section, Viola Pizz Choir, Octave Violins, Viola Section Two, Cello Pizz Section, Viola Solo Two, Viola Solo Three, Viola Solo Four, Viola Solo Five, Viola Solo Six, Viola Solo Seven, Viola Solo Eight, Viola Solo Nine, Viola Solo Ten, Viola Solo Eleven, Viola Solo Twelve, Viola Solo Thirteen, Viola Solo Fourteen, Viola Solo Fifteen, Viola Solo Sixteen, Viola Solo Seventeen, Viola Solo Eighteen, Viola Solo Nineteen, Viola Solo Twenty, Viola Solo Twenty-One, Viola Solo Twenty-Two, Viola Solo Twenty-Three, Viola Solo Twenty-Four, Viola Solo Twenty-Five |
| Percussion | Taiko Hybrid, Metal Percussion, Glitch Stutter, War Drums, Taiko Roll, Hail Percussion, Anvil Percussion, Frame Drum, Shaker Percussion, Bongo Percussion, Castanet Percussion, Rattle Roll, Woodblock Percussion, Bass Drum Percussion, Taiko Solo, Bottle Percussion, Hand Drum Percussion, Iron Drum Percussion, Shaman Drum, Tom Percussion, Bongos Percussion, Click Percussion, Anvil Two Percussion, Tom Two Percussion, Tom Three Percussion, Tom Four Percussion, Tom Five Percussion, Tom Six Percussion, Tom Seven Percussion, Tom Eight Percussion, Tom Nine Percussion, Tom Ten Percussion, Tom Eleven Percussion, Tom Twelve Percussion, Tom Thirteen Percussion, Tom Fourteen Percussion, Tom Fifteen Percussion, Tom Sixteen Percussion, Tom Seventeen Percussion, Tom Eighteen Percussion, Tom Nineteen Percussion, Tom Twenty Percussion, Tom Twenty-One Percussion, Tom Twenty-Two Percussion, Tom Twenty-Three Percussion, Tom Twenty-Four Percussion, Tom Twenty-Five Percussion, Tom Twenty-Six Percussion |
| Bass | Sub Cinema, Sub Growl, Reese Pressure, Sub Pulse, Growl Bass, Foghorn Bass, Wobble Bass, 808 Builder, Fuzz Bass, Square Bass, Acid Bass, Dub Bass, Finger Bass, Moog Bass, Wobble Sub, Tracker Bass, Dub Techno Bass, Sub Fuzz Bass, Reese Two, Grind Bass, Breakbeat Bass, Fretless Bass, Acid Two Bass, Hoover Bass, Sub Pulse Two, Sub Saw Bass, Grind Two Bass, Sub Fuzz Two Bass, Sub Fuzz Three Bass, Sub Fuzz Four Bass, Sub Fuzz Five Bass, Sub Fuzz Six Bass, Sub Fuzz Seven Bass, Sub Fuzz Eight Bass, Sub Fuzz Nine Bass, Sub Fuzz Ten Bass, Sub Fuzz Eleven Bass, Sub Fuzz Twelve Bass, Sub Fuzz Thirteen Bass, Sub Fuzz Fourteen Bass, Sub Fuzz Fifteen Bass, Sub Fuzz Sixteen Bass, Sub Fuzz Seventeen Bass, Sub Fuzz Eighteen Bass, Sub Fuzz Nineteen Bass, Sub Fuzz Twenty Bass, Sub Fuzz Twenty-One Bass, Sub Fuzz Twenty-Two Bass, Sub Fuzz Twenty-Three Bass |
| Arp | Ostinato Strings, Dark Arp, Heartbeat, Midnight Ostinato, Clockwork Ostinato, Broken Arp, Machine Arp, Harp Arp |
| Bell | Glass Bells, Music Box Ice, Crystal Additive Bells, Temple Bells, Wind Chimes, Carillon, Glockenspiel, Church Bells, Chime Tower, Hand Pan, Wind Bell, Porcelain Bell, Temple Gong, Singing Bowl Bell, Ice Bells, Music Box Bell, Bronze Bell, Windchime Bell, Dinner Chime, Temple Chime, Porcelain Tower Bell, Crystal Bells Two, Temple Bell Two, Temple Bell Three, Temple Bell Four, Temple Bell Five, Temple Bell Six, Temple Bell Seven, Temple Bell Eight, Temple Bell Nine, Temple Bell Ten, Temple Bell Eleven, Temple Bell Twelve, Temple Bell Thirteen, Temple Bell Fourteen, Temple Bell Fifteen, Temple Bell Sixteen, Temple Bell Seventeen, Temple Bell Eighteen, Temple Bell Nineteen, Temple Bell Twenty, Temple Bell Twenty-One, Temple Bell Twenty-Two, Temple Bell Twenty-Three, Temple Bell Twenty-Four, Temple Bell Twenty-Five, Temple Bell Twenty-Six |
| Tension | Anxiety Bed, Dread Cluster, Cluster Tension, Alarm Cluster, MRI Machine, Geiger Tension, Dental Drill, Klaxon Tension, Power Station, Air Raid Tension, Sub Alarm Tension, Stalker Tension, Deadline Tension, Nightmare Tension, Countdown Tension, Klaxon Drill Tension, Broadcast Tension, Perimeter Tension, Siren Tension, Klaxon Two Tension, Perimeter Two Tension, Deadline Two Tension, Perimeter Three Tension, Perimeter Four Tension, Perimeter Five Tension, Perimeter Six Tension, Perimeter Seven Tension, Perimeter Eight Tension, Perimeter Nine Tension, Perimeter Ten Tension, Perimeter Eleven Tension, Perimeter Twelve Tension, Perimeter Thirteen Tension, Perimeter Fourteen Tension, Perimeter Fifteen Tension, Perimeter Sixteen Tension, Perimeter Seventeen Tension, Perimeter Eighteen Tension, Perimeter Nineteen Tension, Perimeter Twenty Tension, Perimeter Twenty-One Tension, Perimeter Twenty-Two Tension, Perimeter Twenty-Three Tension, Perimeter Twenty-Four Tension, Perimeter Twenty-Five Tension, Perimeter Twenty-Six Tension, Perimeter Twenty-Seven Tension |
| Dark Ambient | Dark Fog, Cavern Whispers, Void Choir Drone, Sunken Bells, Cave Drone, Night Forest, Lava Drone, Ice Cave, Ash Field, Deep Current, Black Sand, Ashen Choir, Deep Sea, Midnight Rain, Ashfall Dark, Foghorn Dark, Lava Field Dark, Ashfall Two Dark, Midnight Surf Dark, Deep Current Two, Deep Current Three, Deep Current Four, Deep Current Five, Deep Current Six, Deep Current Seven, Deep Current Eight, Deep Current Nine, Deep Current Ten, Deep Current Eleven, Deep Current Twelve, Deep Current Thirteen, Deep Current Fourteen, Deep Current Fifteen, Deep Current Sixteen, Deep Current Seventeen, Deep Current Eighteen, Deep Current Nineteen, Deep Current Twenty, Deep Current Twenty-One, Deep Current Twenty-Two, Deep Current Twenty-Three, Deep Current Twenty-Four, Deep Current Twenty-Five, Deep Current Twenty-Six |
| Microtonal | Quarter-Tone Pad (24-EDO via embedded Scala data), 19-EDO Pad, 31-EDO Bells, Just Drone (just intonation) |
| Hybrid | Trailer Dynamics (3 layers on a CC1 crossfade), FM Brass Hit, Orchestral Hit, Hybrid Trailer Pulse, Sci-Fi Interface, Score Starter, Opera Trailer, Neo-Noir Score, Cyber Trailer, Neo-Western Score, Space Station, Final Boss Trailer, Heist Score, Blockbuster Score, Heist Two Score, Final Trailer Score, Blockbuster Two, Blockbuster Three, Blockbuster Four, Blockbuster Five, Blockbuster Six, Blockbuster Seven, Blockbuster Eight, Blockbuster Nine, Blockbuster Ten, Blockbuster Eleven, Blockbuster Twelve, Blockbuster Thirteen, Blockbuster Fourteen, Blockbuster Fifteen, Blockbuster Sixteen, Blockbuster Seventeen, Blockbuster Eighteen, Blockbuster Nineteen, Blockbuster Twenty, Blockbuster Twenty-One, Blockbuster Twenty-Two, Blockbuster Twenty-Three, Blockbuster Twenty-Four, Blockbuster Twenty-Five, Blockbuster Twenty-Six, Blockbuster Twenty-Seven, Blockbuster Twenty-Eight, Blockbuster Twenty-Nine, Blockbuster Thirty, Blockbuster Thirty-One |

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

* Screenshots and the VST3 validator run were made headless on Linux (Xvfb, software OpenGL); the
  plugin has not been tried in a DAW on macOS or Windows here. The macOS and Windows builds come
  from CI.
* The editor window has a fixed size (1200 x 800 logical pixels).
* No IR convolution reverb (the FDN reverb is the only reverb).
* The bowed-string model is stable and in tune up to about 880 Hz fundamentals and degrades above
  roughly 1.7 kHz; it is meant for string registers.
* Saw, square and triangle are band-limited tables (alias products below -95 dB); PolyBLEP is
  only used for pulse-width modulation.
* Live playback (`--features realtime`) compiles but has not been tested with real hardware.
* MPE support is "MPE-ish": per-channel pitch bend / pressure / slide on per-note voices, without
  the MPE configuration messages.

## Licence

The engine and CLI are MIT. The plugin crate (`crates/plugin`) is GPL-3.0-or-later because the
VST3 bindings it links (`vst3-sys`) are GPLv3. The Barlow typeface embedded in the editor is under
the SIL Open Font License (`crates/plugin/assets/OFL.txt`).
