# Demo cue renders — measured evidence pack

Rendered with `demos/render_demos.sh` (deterministic, `--check` on every file:
no clipping, NaN, DC or silence problems). WAVs are git-ignored (`demos/out/`);
this table is the committed record of the render at master `b6ac727`+ (Iteration 49
re-render; vs Iteration 27 numbers all RMS within 0.3 dB, peaks within 2.2 dB).
Re-verified at Iteration 100 and again at Iteration 150: all four cues
re-rendered `--check` clean; Iteration 150 numbers match this table within
0.2 dB peak / 20 Hz centroid (saturator 4x oversampling + half-band changes).
All numbers below are `filmsynth analyze` output on the rendered WAVs —
headless measurements, not listening impressions.

## Built-in cues

| Cue | Duration | Peak | RMS | Crest | Centroid | Mono-loss | Bands sub/low/mid/high |
|---|---|---|---|---|---|---|---|
| tension-rise | 39.0 s | −6.2 dBFS | −21.5 | 15.4 dB | 1822 Hz | −0.9 dB | 21/25/36/18 % |
| ostinato-chase | 36.7 s | −2.7 | −20.6 | 17.9 | 2253 Hz | −0.3 | 24/22/34/19 % |
| ethereal-dawn | 68.5 s | −3.1 | −19.6 | 16.4 | 3767 Hz | −0.7 | 0/18/48/34 % |
| trailer-hit | 19.0 s | −1.7 | −24.3 | 22.6 | 2301 Hz | −0.3 | 28/16/30/26 % |

What each cue exercises (from `crates/cli/src/demo.rs`):

- **tension-rise** — Dark Fog + Dread Cluster beds, Heartbeat pulse, tempo-synced
  Riser Four Bars into Impact Boom and Sub Drop. Exercises: cluster beating,
  pulse sequencer, cinematic generators, sub management (21% sub band).
- **ostinato-chase** — Ostinato Strings (pulse mode) over Cm–A♭–B♭–G with Low Horns,
  Sub Cinema, Taiko Hybrid hits and legato cello. Exercises: rhythmic scoring
  density at −20.6 dBFS RMS with peaks to −2.7 (dense-arrangement headroom check).
- **ethereal-dawn** — Vast Strings, Choir of Ghosts, harp arpeggios and glass bells
  with shimmer; the bright end of the library (3767 Hz centroid, 34% high band,
  0% sub — a deliberate no-sub cue).
- **trailer-hit** — Reverse swell into a braam hit, metal percussion and glitch
  stutters. Highest crest (22.6 dB): transient punctuation over −24.3 dBFS RMS bed.

## Preset auditions (same script)

| File | Peak | RMS | Crest | Centroid | Mono-loss |
|---|---|---|---|---|---|
| vast-strings.wav | −3.9 | −19.3 | 15.4 | 1371 Hz | −1.2 dB |
| vast-strings-dark.wav | −4.7 | −22.5 | 17.7 | 379 Hz | −1.8 dB |
| braam-classic.wav | −8.2 | −19.6 | 11.4 | 665 Hz | −0.3 dB |
| choir-of-ghosts.wav | −4.2 | −20.6 | 16.4 | 1371 Hz | −1.0 dB |
| glass-bells.wav | −5.3 | −21.2 | 15.9 | 5720 Hz | −0.2 dB |
| sub-growl.wav | −8.1 | −22.6 | 14.4 | 437 Hz | −0.2 dB |
| riser-four-bars.wav | −6.1 | −26.2 | 20.1 | 3179 Hz | −1.9 dB |

`vast-strings-dark.wav` is the macro example (`--macro darkness=0.8 --macro space=0.6`):
same preset as `vast-strings.wav`, centroid 1371 → 379 Hz and high band 7% → 0%,
RMS −19.3 → −22.5 dBFS — the Darkness macro measurably darkens while the
patch stays sustained and present. (An earlier version of the script also applied
`--articulation staccato`, which turned the held pad into 0.18 s plucks over a
21 s render measuring −42.9 dBFS RMS — a misleading demo; fixed in Iteration 27.)

## How to render / listen

```sh
bash demos/render_demos.sh          # -> demos/out/*.wav (git-ignored)
target/release/filmsynth demos      # list the four built-in cues
target/release/filmsynth render --demo tension-rise --out tension.wav --check
target/release/filmsynth analyze demos/out/ethereal-dawn.wav
```

Genuine listening evaluation (composer ears on the WAVs, ideally on monitors +
mono fold-down) is still outstanding for this pack and is tracked as Phase 19 work;
no listening claims are made here.
