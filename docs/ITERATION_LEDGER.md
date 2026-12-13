# FilmSynth — 2,000-Iteration Sonic Refinement Ledger

Goal: transform FilmSynth into a world-class cinematic synthesizer professional film
composers would permanently include in scoring templates. Sound quality is the absolute
highest priority. Benchmarks (for aspiration/measurement, original algorithms only):
Omnisphere, Zebra, Diva, Pigments, Phase Plant, Heavyocity, Spitfire Audio, SWAM,
Pianoteq, Valhalla.

Repository: https://github.com/musicdev02/Film-scoring-synth-.git (branch `main`)

## Counting rules (anti-triviality)

An **iteration** is counted only when ALL of the following happen and are recorded here:

1. A specific weakness / hypothesis is identified (with file + measurement or code evidence).
2. A baseline is established (render/test/metric before the change).
3. One meaningful experiment is implemented (DSP, preset design with musical intent, or
   evaluation infrastructure that changes what can be measured).
4. Results are evaluated with loudness-matched or clearly-noted level differences,
   deterministic renders, and quantitative metrics (alias floor, THD/HF energy, band
   energies, crest factor, stereo correlation, RT60, CPU, etc.).
5. Regression check: relevant test suite passes (full suite every 50 iterations).
6. The change is accepted or reverted on evidence, and the outcome is documented here.

Trivial edits, repetitive tests, cosmetic changes, and arbitrary parameter variations
do **not** count. No fabricated listening results: headless metrics are labelled as
metrics; subjective listening claims are only made when a human actually listens.

Commits: verified improvements are committed and pushed directly to `main` as we go.

## Phases (20 × 100 iterations)

| Phase | Name | Status |
|-------|------|--------|
| 01 | DSP audit and audio evaluation infrastructure | **in progress** |
| 02 | Oscillators, anti-aliasing and analog character | pending |
| 03 | Nonlinear filters, saturation and oversampling | pending |
| 04 | Wavetable and spectral synthesis | pending |
| 05 | FM, additive synthesis and harmonic complexity | pending |
| 06 | Physical modelling and acoustic realism | pending |
| 07 | Granular synthesis and organic textures | pending |
| 08 | Envelopes, modulation and natural movement | pending |
| 09 | Expressiveness, legato, articulations and dynamics | pending |
| 10 | Cinematic reverb and spatial depth | pending |
| 11 | Professional effects and dynamics processing | pending |
| 12 | Massive controlled bass and braams | pending |
| 13 | Impacts, risers and hybrid percussion | pending |
| 14 | Emotional pads, drones and atmospheres | pending |
| 15 | Rhythmic scoring, ostinatos and humanization | pending |
| 16 | Create 300+ distinctive professional presets | **in progress — 164/300** (batches = Iter 10, 17, 22, 28, 30, 32, 35, 37, 41, 43) |
| 17 | Orchestral integration and mix compatibility | pending |
| 18 | Real-time optimization and plugin stability | pending |
| 19 | Composer workflow and musical evaluation | pending |
| 20 | Exhaustive sonic refinement and validation | pending |

## Baseline audit (iteration 0 — before any change)

Repository state at audit start: commit `8df983b` on `main`.
Codebase: ~18,646 lines of Rust. Engine is zero-dependency ("no unsafe" claimed);
workspace crates: `engine`, `cli`, `plugin`, `xtask`. 44 factory presets.

### Signal path (verified in code)

`Synth` event queue → arpeggiator/sequencer → voices (128 pool) → per-layer
osc engine → filter1 → filter2 → amp env/tremolo → pan → 8 layer buses →
dry chain (saturator 2×OS → bitcrusher → 4-band EQ → transient shaper → flanger →
phaser → auto-pan → compressor) + chorus/delay/FDN-reverb sends →
stereo width/bass-mono → master gain → lookahead limiter → DC blocker → clamp/sanitise.

Osc engines: analog (mip-mapped tables + PolyBLEP PWM, ≤8 unison),
wavetable (12 tables × 16 frames × 9 mips), FM (4-op, 8 algorithms),
additive (≤64 partials), granular, physical (KS, bowed/blown waveguides, modal),
cinematic generators (riser/impact/boom/braam/whoosh/sub-drop/glitch/reverse).

### Weaknesses identified by code audit (to be measured, then fixed in order)

| # | Location | Weakness | Planned measurement |
|---|----------|----------|---------------------|
| W1 | `osc/noise.rs` + `osc/analog.rs` | One shared `Noise` instance is ticked alternately for L and R. Pink/brown filter state is therefore interleaved between channels: each channel effectively runs at half rate through the shared poles (wrong spectral slope/cutoff), and L/R are cross-correlated instead of independent. White is unaffected statistically. | Per-channel pink-noise spectral slope (expect ≈ −3 dB/oct per channel with independent states; interleaved state deviates), L/R correlation for brown noise. |
| W2 | `util.rs::fast_tanh` | Rational tanh clamps flat beyond ±3 (input clamped). In the ladder/SVF/saturator drive paths this produces a hard non-smooth saturation knee for hot signals instead of a progressively softer asymptote, adding harsh odd harmonics/aliasing. | Max abs error vs true tanh over −10..10; continuity of derivative at clamp; THD of driven ladder before/after. |
| W3 | `filter/mod.rs` SVF drive | SVF drive applies `fast_tanh` at base rate **without oversampling** (ladder gets 2× OS when drive > 0.12; SVF never does). Driven SVF generates aliasing harmonics. | Alias-energy ratio (coherent FFT, non-harmonic bins) for driven SVF vs ladder at same drive. |
| W4 | `fx/dist.rs` diode mode | Negative branch asymptote is ≈ −1.28 vs +1.0 positive: asymmetric gain *and* curvature produce strong even-order distortion plus DC that the small internal DC tracker only partly removes. | DC offset and THD after diode saturation of a sine at several levels. |
| W5 | `filter/mod.rs::Comb` | Damping coefficient fixed at 0.15 regardless of `res`/cutoff; loop filter is a single fixed one-pole. Karplus-style comb tone therefore cannot darken with height and rings uniformly bright. | Comb impulse decay spectrum vs `res` setting. |
| W6 | Preset library (44) | Factory presets have hand-set `master.gain` values spanning ~0.26…0.79 with no common loudness reference. Category-to-category level jumps make A/B comparison and template mixing unreliable (a core Phase-17 problem). | Standardised render of every preset (same notes/velocity/length): RMS/peak/crest per preset; spread across the library. |
| W7 | `cli/analyze.rs` | Analyzer reports peak/RMS/centroid/DC/corr but no band energies, crest factor, or short-term loudness trend; there is no repeatable per-preset audit render. Every later phase needs this. | New `audit` command + deterministic musical test renders; baseline CSV committed. |
| W8 | `osc/analog.rs::run` | `classic()` bank (OnceLock) fine, but wave selection uses table for saw/square/tri and PolyBLEP only for PWM square; PW modulation at audio rate re-evaluates `square()` per sample with `blep_step` — verify alias floor under *modulated* PW, not only static. | Alias ratio with PW LFO at 5 Hz / 100 Hz. |

### What already looks strong (do not regress)

- Mip-mapped FFT-built tables, alias reportedly < −95 dB (tested, coherent FFT).
- Cubic Hermite delay reads in modulated delays/reverb (tested −0.6 dB at 0.4·Nyquist).
- Hadamard FDN reverb with in-loop diffusion, measured RT60 test, freeze/shimmer tests.
- Deterministic renders, sample-accurate events, voice stealing, limiter ceiling tests.
- Zero allocation in the audio path after construction (by design).

## Iteration log

| Iteration | Phase | Weakness / hypothesis | Baseline | Experiment | Result | Verdict |
|-----------|-------|------------------------|----------|------------|--------|---------|
| 0 | 01 | Full-repo audit (above) | commit `8df983b` | Code audit of all signal paths; inventory of 44 presets / ~18.6k LOC | 8 candidate weaknesses W1–W8 recorded with planned measurements | Audit complete; fixes sequenced by measurement |
| 1 | 01 | W1: stereo pink/brown noise shares one filter state between L/R (`osc/analog.rs`) | Pink L/R corr **+0.820** (independent generators should be ≈0) | One `Noise` per channel in `AnalogOsc`, independently seeded/reseeded | Pink corr **+0.035**, brown **+0.026**; spectral slope per channel now correct by construction | **Accepted** — guard test `stereo_pink_and_brown_noise_are_independent` |
| 2 | 01/03 | W2: `fast_tanh` rational approx error and flat clamp at ±3 (`util.rs`) | Max error **0.0235** vs true tanh (claimed ~2e-3) | First: libm `tanh` (error 0.00000 but `bench` heavy patch regressed ~+25–35% CPU in alternating pairs). Final: Padé [7/6] derived exactly from the tanh series, clamped ±5 (few multiplies + 1 divide) | Padé max error **0.00010**; alias measurements unchanged; alternating-pair bench vs pre-change binary: Padé ≤ baseline in both pairs (libm was slower in 2 of 3 pairs) | libm **rejected on CPU**, Padé **accepted** — guard test `fast_tanh_matches_true_tanh` |
| 3 | 01/03 | W3: driven SVF waveshapes at base rate, no oversampling (`filter/mod.rs`) | Worst alias **−24.6 dB** (sine sweep 970 Hz–5.9 kHz, coherent FFT) | 2× oversample driven SVF exactly like the ladder. Sub-experiment: cascaded 4× | 2× → **−52.1 dB** worst. 4× → −49.9 dB (worse: stopband-limited) | 2× **accepted**, 4× **rejected** (recorded) — guard `driven_svf_alias_floor` |
| 4 | 03 | W3 continued: 21-tap Blackman half-band caps all oversampled stages ≈−52 dB | −52.1 dB worst (Iter 3) | 33-tap Kaiser β=9 half-band (unit DC gain, Bessel I0 window; latency 10→16, dry-delay compensated in saturator via `LATENCY` const) | Worst **−56.1 dB**; 2968 Hz improved −60.7→−64.5 dB; existing half-band passband test passes | **Accepted** (Phase-03 seed pulled forward on evidence) |
| 5 | 03 | W4 hypothesis: diode saturator asymmetry creates DC / lopsided peaks (`fx/dist.rs`) | Sine ×3.0 amp through diode mode, drive 0.8 | Measured end-to-end (internal DC tracker + tone LP included) | DC **−0.00000**, peaks +0.329/−0.333 — hypothesis **rejected at operating levels**; asymmetry is intentional even-order character | **No code change** — guard test `diode_saturation_dc_and_asymptote` retained |

Baseline test suite at audit start: `cargo test -p filmsynth-engine -p filmsynth-cli` —
82 unit + 20 behaviour + preset/smoke tests all passing (pre-change).

| 6 | 01 | W7: no repeatable per-preset sonic audit; `analyze` lacked band energies/crest (`cli/analyze.rs`, new `cli/audit.rs`) | Ad-hoc preset renders only | `filmsynth audit`: every factory preset through one standardised deterministic phrase (low root + chord, melodic top, sub hit, 4 s tail) → CSV with peak/RMS/crest/centroid/DC/corr/silent/band fractions; `analyze` gains crest + 4-band energies | Baseline captured in `docs/baselines/phase01-audit.csv`: 44 presets, **0 problems**, RMS spread **17.8 dB** (−29.9 Pizzicato Strings … −12.2 Sub Cinema; partly musical duty cycle — see W6) | **Accepted** — this CSV is the regression snapshot for all later phases |

| 7 | 01/17 | W6: preset loudness spread 17.8 dB in the Iter-6 audit; several presets far from the library norm | Audit CSV (Iter 6): Sub Cinema −12.2, Cello Legato −13.2, Sul Pont −13.8, Sub Drop −13.8 dBFS RMS vs sustained-library ≈−19±2; transient presets −26…−30 (crest 26–30 dB) | Ran the engine `calibrate` tool (category targets −18 sustained / −22 transient). Applied its gains where Δ≤+2 dB or any cut (37 presets). **Rejected boosts >+2 dB** (Pizzicato, Harp, Taiko, Metal Percussion, Heartbeat, Music Box, FM Brass Hit): all already peak at the −0.3 dBFS limiter ceiling in the audit phrase, so master-gain boosts would only crush crest through the limiter, not add loudness. Re-exported `presets/*.json` | Re-audit (`phase01-audit-calibrated.csv`): hot four now −21.5…−22.8 dBFS RMS with peaks clear of the ceiling; spread **17.8 → 13.7 dB**; 0 problems; `validate --all` clean. Remaining spread is transient-crest presets, whose fix belongs to dynamics work (Phase 11/13), not gain | **Accepted with rejected sub-experiment** |

| 8 | 07 | Granular pitched playback read with linear interpolation (`osc/granular.rs`): HF droop/imaging when `semi` ≠ 0 | 9 kHz sine source pitched +12 st → 18 kHz output fundamental Goertzel amplitude **0.1895** (identical grains/window/gains; only the reader differs) | Cubic Hermite (Catmull-Rom) 4-point read, same form as `DelayLine::read` | Amplitude **0.2114 (+0.95 dB at 18 kHz)**; existing granular tests pass. Effect grows with source frequency/pitch ratio | **Accepted** — guard test `granular_pitched_playback_keeps_highs` (threshold 0.20) |

| 9 | 02 | W8: PWM square used PolyBLEP at any non-50% duty (`osc/analog.rs::run`) | Coherent-FFT alias (f0 = 1013 bins @48k): pw=0.50 table **−109.9 dB**, pw=0.25 PolyBLEP **−27.9 dB** | Mip-mapped PW-square bank (19 duty steps 0.05–0.95 × 17 mips, FFT-built from the exact duty Fourier series incl. cosine terms; ClassicBank builder generalised to use spec phase), interpolated between adjacent duty tables in the analog osc. Convex mixes of band-limited tables stay within the mip harmonic limit at every duty | pw=0.25 **−108.7 dB**, pw=0.10 −103.6 dB, pw=0.85 −108.9 dB (improvement ~81 dB at pw=0.25). Note: a 5 Hz PW-wobble reading (−5.3 dB) is dominated by legitimate modulation sidebands + block stepping, which this alias ratio cannot separate — static-duty numbers are the alias evidence | **Accepted** — guard test `pwm_square_alias_floor`; all 82 lib tests pass |

| 10 | 16 | Library gaps: Choir had 1 preset, Bass 2, Tension 2; no trailer hit-stack, pulse-sub, bowed-ensemble pad, modal temple bells, pitched-noise rain texture | 44 factory presets (Iter-6 audit) | 12 new presets built on distinct engines/recipes (formant choir ×2, Reese bass w/ PWM tables, pulse-seq sub, 3-layer semitone cluster, cine impact/boom/subdrop stack, reverse+whoosh+boom, bowed waveguide ensemble, wavetable ostinato, modal bowl bells, granular noise rain, additive winter drone), each with macros; exported JSON | All 12 render `--check` clean (no clip/NaN/DC/silence); levels tuned from audition renders (e.g. Midnight Ostinato −37.5→−29.3 dBFS RMS, peak −14→−5.4 dBFS; Dark Liturgy −12.6→−17.0 RMS); factory JSON round-trip + `validate --all` clean; library **44 → 56** | **Accepted** — Phase 16 batch 1 of 300+ programme (`presets/*.json` re-exported, README updated) |

| 11 | 08 | Default ADSR attack was linear: slope discontinuity (kink) where attack meets decay, an AM click transient on every note (`modulation/env.rs`) | Max |Δ²level| of the default-curve envelope (a=10 ms) = **0.002194/sample** at the peak | Generalized smoothstep attack `y=x^p/(x^p+(1-x)^p)` with `p=2·pw(−curve)` (default curve 0 ⇒ p=2, zero slope at both ends; all p pass through (0.5, 0.5) so attack timing perception is unchanged; decay/release untouched) | Kink **0.000115/sample (19× lower)**; existing `attack_and_release_timing` behaviour test passes | **Accepted** — guard test `attack_peak_smoothness` |

| 12 | 03 | W5 hypothesis: comb filter's fixed loop damping (k=0.85) rings uniformly bright forever (`filter/mod.rs::Comb`) | Impulse ring at fc=200 Hz, res=0.95: HF (>2 kHz) energy fraction **0.400** at 100–270 ms | Measured ring spectrum at 400–570 ms and 700 ms before changing anything | HF fraction **0.111** at 400–570 ms, **0.037** at 700 ms — the fixed one-pole still loses ~3%/pass at 4 kHz, so the tail darkens ~4–10× on its own. Hypothesis largely **rejected**; no factory preset uses the comb type, so no musical regression risk either way | **No code change** — guard test `comb_tail_darkens` |

| 13 | 08 | MultiEnv run/release segments were linear: slope kink at every stage boundary (audible zipper when driving resonant filter cutoff) | Max |Δ²level| = **0.000714/sample** on a fast zigzag program (0.05 s stages) | Smoothstep segment shaping `seg_shape` (zero slope at both ends, midpoint preserved) in MultiEnv run + release | Kink **~0.000001/sample**; all 9 modulation unit tests pass (loop/sustain behaviour unchanged) | **Accepted** — guard test `multienv_segment_kinks` |

| 14 | 08 | ADSR release `(1-x)^2` starts at slope −2/r: kink at note-off from flat sustain (click on short releases, e.g. percussive patches) | Max |Δ²level| across the sustain→release boundary (r=0.2 s, s=0.8) = **1.67e-4/sample** | Release shaped as `from·(1−seg_shape_p(x, 2·pw(−curve)))`: zero slope at note-off and at tail end; curve direction preserved (curve>0 faster, curve<0 lingers); ends exactly at r | Kink **<1e-6/sample** (>100× lower); `attack_and_release_timing` behaviour test and modulation unit tests pass | **Accepted** — guard test `adsr_release_kink` |

| 15 | 02 | Check pink/brown noise slopes after Iter-1 channel split (shared-state interleave would have shifted effective pole frequencies) | Log-log spectral regression 500 Hz–8 kHz, averaged Hann spectra | Measured measured slopes (no code change proposed) | Pink **−2.85 dB/oct** (target −3.01), brown **−5.89** (target −6.0): both generators correct per channel; residual pink deviation is 0.16 dB/oct (inaudible tilt, coefficient retuning would be overfitting to the measurement window) | **No code change** — guard test `noise_spectral_slopes` |

| 16 | 06 | Karplus-Strong tuning only verified <5c at damp=0.3, 110–880 Hz in-engine; allpass fractional-delay phase compensation suspected at extremes | Grid sweep 41.2 Hz–1.76 kHz × damp 0.05/0.4/0.85, autocorr + Hann-FFT estimators cross-checked against an analytic loop-phase ring-frequency calculation | FFT estimator: ≤1.3c everywhere except 1760 Hz/damp=0.85 corner (5.6c, estimator decay bias); analytic ring error **≤0.3c on the entire grid**. (Two estimator failures during the investigation — autocorr peak flattening on sine-like tails, zero-crossing miscounts on harmonic tails — documented in the test) | **No DSP change** — tuning design is correct; guard test `karplus_pitch_grid` (7c) now covers the full grid |

| 17 | 16 | Phase-12/13/14/15 coverage gaps (single hybrid hit, no clockwork 16-step, no war drums, no reverse-bell texture, thin riser/impact variants) | 56 factory presets | 12 new presets: Minor Braam Stack, Growl Bass (PWM LFO), Iron Impact (gong+impact+metal burst), Darker Riser (cine+additive swell), Subharmonic Drone, Clockwork Ostinato (16-step pulse), War Drums (modal tube+KS+cine), Reverse Bells (granular, 85% reverse), Alarm Cluster (pulsed cluster), Orchestral Hit (tutti stack), Col Legno (KS pos 0.42 + tick layer), Wind Chimes (dense pitched grains) | All 12 render `--check` clean; 5 gains tuned from audition renders (Wind Chimes −41.0→−29.2 dBFS RMS, Darker Riser −32.3→−24.9, Subharmonic −12.0→−15.3 peak −1.9, Alarm −15.2→−17.6, Minor Braam −23.4→−20.4); factory round-trip + `validate --all` (68) clean; library **56 → 68** | **Accepted** — Phase 16 batch 2 (`presets/*.json` re-exported, README updated) |

| 18 | 04 | Wavetable tables 4 ('digital') and 9 ('grit') drew harmonic phases independently per frame: waveform-domain morphing cancels energy at frame midpoints | Worst midpoint dip vs frame centres: table 4 **−5.2 dB**, table 9 **−4.9 dB** (systematic −2…−3.5 dB), vs coherent tables 0/5 at −1.1/−0.6 dB | Phase-coherent generation for tables 4/9 (phases from a fixed per-table stream, identical every frame; amplitudes still evolve per frame) | Table 9 dip **−1.2 dB**, table 4 **−2.3 dB** (residual = table 4's intentionally sparse per-frame harmonic selection); wavetable tests pass | **Accepted** — guard test `wavetable_morph_energy` (−3 dB) |

| 19 | 09 | Default velocity response crushed dynamics: registry default `layer.vel_sens=0.5` floors vel_gain at 0.5, so a default layer had only ~6 dB from vel 2 to vel 127 (pp ≈ ff) — fatal for orchestral programming | Measured through full Synth (dry sine patch, default vel_sens): vel 8 = **−5.5 dB**, vel 2 = −5.9 dB re vel 127 | Registry default VelSens 0.5 → **0.95** (explicit per-layer values unchanged; formula untouched) | vel 8 now **−19.2 dB**, vel 2 −23.7 dB, vel 24 −12.8 dB; reference vel 100 shifts −1.0 dB by design. Factory spot-audit vs Iter-7 calibrated baseline: RMS drift ≤0.5 dB (Vast Strings −0.2, Sub Cinema −0.5, Braam Classic 0.0) | **Accepted** — guard test `velocity_dynamic_range`; params/behaviour velocity tests pass |

| 20 | 10 | Reverb spatial quality unverified by measurement (early/late balance, tail decorrelation) | Mono impulse → FDN reverb (decay 7 s): tail L/R corr and early(0–80 ms)/total energy | Measured before any change | Tail corr **−0.017** (excellent decorrelation), early energy share **31%** — both healthy; RT60 already covered by in-engine tests | **No code change** — guard test `reverb_tail_decorrelation` |

| 21 | 18 | `bench --all` outlier: Alarm Cluster (new in Iter 17) used **118% of a core** at 8 notes — the only preset over realtime budget; next worst 48% | Alarm Cluster bench --all 118.25% (0.8× realtime); bisection by JSON variants: seq-off 20.5%, cluster-layer-only 143%, SVF-for-ladder 57%, slow arp rate 43% → cost = pulse retrigger rate × release-tail voice overlap × expensive layer (uni4×2 + oversampled ladder) | (a) Engine: skip osc+filter rendering while amp envelope is exactly silent (sustain-0 tails; attack stage and cinematic one-shots excluded, envelopes/LFOs/gains/lifetime still run) and retire sustain-0 poly voices immediately instead of after the 0.3 s quiet timer (mono/legato excluded). (b) Preset: Alarm amp decay/release 0.3/0.4 → 0.12/0.15 so tails fit inside the 0.234 s step | Bench --all: Alarm Cluster **118% → 78%**, slowest preset now **1.3× realtime** (was 0.8×); all other presets ≤48%. Behaviour (20), presets, smoke and lib (82) suites pass. Note: shared-CPU bench variance is ±30% between runs; within-scan rankings and the bisection are the reliable evidence | **Accepted** |

| 22 | 16 | Category gaps after batch 2: Microtonal 1, Dark Ambient 2; no Shepard riser, taiko roll, tremolo strings, carillon, foghorn | 68 factory presets | 12 presets: 19-EDO Pad (generated Scala/KBM), Void Choir Drone, Sunken Bells, Hybrid Trailer Pulse (CC1 braam bloom over pulse sub), Northern Pad (FM glass), Tremolo Strings (bowed + tremolo), Taiko Roll (pulse crescendo), Shepard Riser (dual additive spectra), Foghorn Bass, Lyrical Horn Braam, Carillon (modal+FM), MRI Machine (pulsed modal bars + blown drone) | All render `--check` clean; 4 gains tuned (Northern −14.3→−16.7 RMS, Void −25.3→−21.1, Shepard −27.9→−22.5, Tremolo −23.9→−20.2 dBFS); builder caught+fixed one invalid mod target (`layer.level`); `validate --all` (80) clean; library **68 → 80** | **Accepted** — Phase 16 batch 3 |

| 23 | 13 | Cinematic impact & downer generators started at full amplitude (amp=1.0 at t=0, randomised phases) — a DC step/click, unlike boom/braam/subdrop/whoosh which all ramp | Raw Cine render, 16 seeds: worst first sample **0.542**, worst adjacent-sample step in first 5 ms **1.074** | 2 ms smoothstep attack on impact + downer envelopes (seg_shape, zero slope at both ends; punch preserved, duration ≪ perception threshold for 'instant') | First sample **0.000**; tone-only step <0.15 (residual is saw-edge/noise content, not an onset step); gen unit tests pass | **Accepted** — guard test `cine_impact_attack_step` |

| 24 | 17 | Mono compatibility of the full library never measured (film/TV mixes fold to mono in trailers, broadcast, phones); analyzer had no fold-down metric | Added `mono_loss_db` to `analyze::Stats` + `audit` CSV (0 dB = mono-perfect, −3.01 dB = uncorrelated physics floor), re-audited all 80 presets (`docs/baselines/phase01-audit-mono.csv`) | Worst: Whoosh Pass **−2.99 dB** (decorrelated noise at the theoretical floor — no cancellation), Cavern Whispers −2.47, risers ≈−1.9; **median −0.49 dB; zero presets below −3 dB** | **No preset/DSP change** — library is mono-compatible by measurement; new metric guards future batches (guard: analyze unit test) |

| 25 | 05 | FM aliasing catastrophic at high pitch/index: 2-op phase modulation at 2968 Hz, mod level 1.0 measured **−2.8 dB** alias energy (sidebands fold across spectrum); level 0.7 −9.4 dB | Coherent-FFT alias ratio, f0 = 970/2968 Hz × levels 0.3/0.7/1.0 | Per-operator Carson-rule bandwidth limit: modulator deviation capped so 2(β+1)·fm stays below Nyquist (×0.45 safety; carrier audio path untouched, cap scales only the modulation path). Safety 0.7 measured −34.1 dB worst; 0.45 measured −63.4 dB — kept 0.45 | Worst alias **−63.4 dB** (from −2.8); 970 Hz cases −116…−127 dB (cap barely engages at normal pitches); FM unit tests pass | **Accepted** — guard test `fm_alias_floor` |

| 26 | 15 | Arp `humanize` jittered velocity only; step onsets were sample-exact on the grid (mechanical feel no sequencer setting could soften) | Onset deviations from ideal grid (1/8 @120 BPM) at humanize=1: std **0 samples** | Per-step timing offset drawn at each firing (±25% of step × humanize, uniform), added in `step_time` (swing + offset compose; gate-off times follow the shifted onset; grid re-syncs each step so no drift). No RNG draw when humanize=0 → bit-identical renders there | Onset deviation std **1483 samples (31 ms)**, max 2928 (< 3000 bound) at humanize=1; humanize=0 stays exactly on grid; seq unit tests + arpeggiator behaviour test pass | **Accepted** — guard test `arp_timing_humanize` |

| 27 | 19 | No committed evidence that the four built-in demo cues still render clean after Iterations 1–26; the macro demo example was broken (Darkness + staccato on a held pad measured **−42.9 dBFS RMS**, near-silent) | Ran `demos/render_demos.sh`: all 11 renders pass `--check`, but `vast-strings-dark-staccato.wav` measured peak −14.6 / RMS −42.9 / centroid 435 Hz vs plain Vast Strings −19.3 RMS / 1371 Hz | Fixed the script example (darkness+space macros only, measured −22.5 RMS / 379 Hz centroid — sustained and dark); added `mono-loss` to `analyze` printout; wrote `docs/DEMO_RENDERS.md` with per-cue measured tables (peaks/RMS/crest/centroid/bands/mono-loss) and honest 'no listening claims' note | All 11 demo/audition renders clean; worst cue mono-loss −0.9 dB; demo pack committed as the Phase-19 evidence baseline | **Accepted** |

| 28 | 16 | Phase-12/13/15 depth: library had 1 siren-less braam family member variants, no cannon/ordnance impact, no probability-gated arp or geiger tension, no interface blips | 80 factory presets | 12 presets: Siren Braam (LFO pitch siren layer), Cannon Impact, Wobble Bass (square-LFO filter), Bowed Pad, Granular Drone, Broken Arp (random pattern + prob gates), Hail Percussion (transposed modal glass pulse), Underwater Choir, Harmonic Strings (bow pos 0.5 node), Geiger Tension (prob-gated clicks), Children Choir (gender-shifted formant), Sci-Fi Interface (transposed additive blips) | All render `--check` clean; 3 gains tuned (Broken Arp −36.4→−27.3 RMS, Geiger −31.7→−25.0, Wobble peak −14.8→−11.3 dBFS); `validate --all` (92) clean; library **80 → 92** | **Accepted** — Phase 16 batch 4 |

| 29 | 12 | Braam generator pitch-dive law (span/96 octaves over length) and sub-octave tracking unverified | FFT fundamental-band peak at 0.1–0.44 s and 3.4–3.74 s of a 4 s braam (f0=110 Hz, span 48) | Measured vs analytic prediction (no code change proposed) | Early **106.7 Hz** (predicted 107.4), late **80.0 Hz** (predicted 80.8) — dive law and sub tracking correct within FFT bin resolution | **No code change** — guard test `braam_pitch_dive` |

| 30 | 16 | Library breadth: no 808-style pitch-drop sub, no jet/shpard riser variants, no glockenspiel/anvil/viola solo, no ready-made score-bed hybrid | 92 factory presets | 12 presets: Vox Pad, Factory Drone, 808 Builder (env pitch drop), Tuba Braam (formant squares), Glass Smash, Jet Riser (whistle layer), Viola Solo (bowed), Anvil Percussion (pulsed modal plates), Dental Drill (BP cluster pulse), Glockenspiel (FM+additive), Vinyl Texture (tiny-grain crackle), Score Starter (pulse strings+pad+sub bed) | All render `--check` clean; 3 gains tuned (Score Starter −11.4→−15.7 RMS, Dental Drill −34.1→−25.8, Jet Riser −26.6→−22.9 dBFS); `validate --all` (104) clean; library **92 → 104** | **Accepted** — Phase 16 batch 5 |

| 31 | 18 | Post-Alarm CPU scan of batch-4/5 pulse presets: Dental Drill was the outlier at **147% CPU** (16 voices, within-scan ranking; all others ≤52%) — its 1/16T step (67 ms) was shorter than its envelope life (235 ms), stacking ~3.5× overlapping voices | Scan: Dental Drill 147%, Anvil 48%, Sci-Fi 49%, Score Starter 52%, Taiko Roll 49%, others ≤40% | Preset fit: arp rate 1/16T → dotted-16th (150 ms step), amp decay/release 0.08/0.15 → 0.04/0.08 (life 125 ms < step), gain 1.1 → 1.6 to compensate shorter duty cycle | Active voices at matched bench settings **30 → 15** (structural, load-independent). Absolute % re-measurement was polluted by a co-tenant session on this shared machine (load average 5.4, alternating pairs contradicted each other) — recorded honestly rather than claiming a precise figure; re-scan when the machine is quiet is queued. Render still `--check` clean (−28.6 dBFS RMS, peak −3.3) | **Accepted (structural)** — preset fit; engine unchanged this iteration |

| 32 | 16 | Deepening thin categories: Microtonal 2, Dark Ambient 4, Choir 4; no just-intonation drone, klaxon, opera-trailer crescendo, frame drum | 104 factory presets | 12 presets: 31-EDO Bells, Cave Drone, Night Forest, Monks Chant, Cloud Strings Pad, String Drone, Fuzz Bass, Sub Riser, Frame Drum, Klaxon Tension, Opera Trailer (CC1 choir→braam), Just Drone (5-limit just intonation via Scala/KBM — builder validation caught+fixed a KBM map-format error on first pass) | All render `--check` clean; 2 gains tuned (Just Drone −13.6→−15.9 RMS, Cave Drone −30.0→−24.6 dBFS); `validate --all` (116) clean; library **104 → 116** | **Accepted** — Phase 16 batch 6 |

| 33 | 06 | Bowed-string tuning only verified 110–880 Hz in-engine; README warns of degradation >~880 Hz; narrow-band FFT search suggested −100…−220¢ errors above 220 Hz | Register sweep 55 Hz–2093 Hz, pressure 0.6/pos 0.13 (in-engine test params), pitch by strongest-partial÷harmonic (early+late windows), sustain ratio, peak level | Strongest-partial pitch: ≤2.7¢ everywhere except 2093 Hz early (−10.5¢); sustain ratio 0.91–1.15 (stable, no squeal/decay); peak declines 0.37→0.11 across registers (fixed body-LP ~2.7 kHz — timbre trait, not instability). The alarming narrow-band numbers were an estimator artifact: at bow pos 0.13 the fundamental partial is weak and spurious sub-band energy wins a narrow search — documented in the test | **No DSP change** — guard test `bowed_register_sweep` (15¢, sustain 0.8–1.25) |

| 34 | 11 | TransientShaper bypass clicked: flat `gain=1.0` early-return snapped shaped gain to unity in one sample when automation disengaged it (and stale followers on re-engage) | DC-step signal, disengage 500 samples after step while shaped gain = **3.32×**: bypass jump **2.321** (old code, stashed A/B) | Bypass path now ramps gain to 1.0 with the usual 3 ms smoothing per sample and keeps fast/slow followers tracking | Jump **0.016** (144× lower); dynamics unit tests pass | **Accepted** — guard test `transient_shaper_bypass_click` |

| 35 | 16 | No machine/harp arps, desert/cloud pads, meteor/stinger risers, shaker/church-bell/screech timbres in the library | 116 factory presets | 12 presets: Machine Arp, Harp Arp (KS arp), Desert Pad, Tibetan Drone, Square Bass, War Horn Braam, Meteor Impact (downer→impact→boom), Stinger Riser (beats-synced cine), Cello Harmonics, Shaker Percussion (pulsed noise), Church Bells, Strings Screech (bridge bowed cluster) | All render `--check` clean; 3 gains tuned (Shaker −39.5→−29.8 RMS, Stinger −31.5→−24.5, Machine Arp −28.0→−23.8 dBFS); `validate --all` (128) clean; library **116 → 128** | **Accepted** — Phase 16 batch 7 |

| 36 | 11 | Limiter suspected of steady-state flat-topping: its gain is a moving average of the window minimum, which might sit above ceil/peak on sustained material and leave every cycle peak to the hard clamp | Sine amp 3.0 (ceiling −1 dB) for 2 s through `Limiter`: settled-state clipped fraction, THD (2nd+3rd), onset clamp count | Steady clipped fraction 2.83% = exactly the sine-peak samples at ceiling (gain settles to ceil/peak); **THD −110.8 dB** (pure gain-riding, no flat-top); onset clamp only 4 samples in first 10 ms (lookahead works). Hypothesis rejected on measurement | **No code change** — guard test `limiter_steady_state_clamp` |

| 37 | 16 | Continued breadth: no acid bass, doom braam, thunder/meteor depth, solo violin, bongo/shaker percussion, noir hybrid bed | 128 factory presets | 12 presets: Midnight Pad, Hurdy Drone, Acid Bass (legato ladder squelch), Doom Braam (octave-down stack), Thunder Impact, Uplifter Riser (beats-synced), Solo Violin, Bongo Percussion, Chime Tower, Power Station, Lava Drone, Neo-Noir Score (felt FM keys + pulse strings + sub) | All render `--check` clean; 5 gains tuned (Lava −35.6→−26.8 RMS, Uplifter −35.6→−28.0, Hurdy −29.5→−24.7, Neo-Noir −12.8→−14.7 peak ceiling→−0.3 held, Acid peak −15.6→−12.7 dBFS); `validate --all` (140) clean; library **128 → 140** | **Accepted** — Phase 16 batch 8 |

| 38 | 02/08 | Suspected chunk-rate modulation zipper: mod values constant per 32-sample chunk → staircase sidebands at ±1500 Hz under LFO cutoff modulation | Sideband energy at harmonic±1500 Hz: static control −40.3 dB (rect window) / **−70.4 dB (Hann)**; 5 Hz LFO depth 0.5: −19.0 dB rect / −18.6 dB Hann; 50 Hz: −11.1 dB Hann | Experiment: 2 ms one-pole smoothing of LFO-sourced mod deltas in Voice (A/B via stash) | Smoothing changed 5 Hz by **0.2 dB** (nothing) and 50 Hz by 2.5 dB → the ±1500 Hz energy is genuine AM/FM spectrum of the deep ±2.3-octave cutoff sweep (sharp harmonic-amplitude transitions), not staircase artifacts. Rect-window leakage initially masqueraded as zipper (control −40 → −70 dB with Hann) | **Experiment reverted** — guard test `chunk_modulation_zipper` documents the measured levels |

| 39 | 04 | Sync wavetable frames generated from a naive time-domain sawtooth — generation aliasing might bake inharmonic partials into the table | Coherent-FFT alias ratio at 970/2968 Hz, sync (8) vs basic (0) control | Measured before any change | Sync: **−96.2 / −103.5 dB** vs basic −106.3 / −114.9 dB — only ~10 dB worse and inaudible in absolute terms; mip limiting + taper already contains generation alias. Spectral regeneration would chase −100 dB at the cost of timbre churn | **No DSP change** — guard test `sync_wavetable_alias` |

| 40 | 10 | Reverb freeze sagged: frozen tail lost **−4.4 dB over 28 s** (ratio 0.600) — cubic-interpolation reads at fractional modulated delays are lossy per recirculation, so HF energy decays every pass despite the 0.99995 freeze gain | 30 s frozen-tail test (excite 0.2 s, freeze from 1 s): RMS sec29/sec1 = 0.600 | Snap each FDN line's read delay to the nearest integer as freeze engages (`d·(1−fz) + round(d)·fz`; integer reads are exact/lossless, fz itself is the existing 50 ms ramp) | Ratio **0.969** (−0.27 dB over 28 s); in-engine reverb tests (RT60/freeze/shimmer) pass | **Accepted** — guard test `reverb_freeze_drift` |

| 41 | 16 | No Iceland/didgeridoo/dub/trombone/cymbal/orchestral-riser/double-bass/castanet/hand-pan/air-raid/ocean/cyber timbres | 140 factory presets | 12 presets: Iceland Pad, Didgeridoo Drone, Dub Bass, Trombone Braam, Cymbal Crash, Orchestral Riser, Double Bass Solo, Castanet Percussion, Hand Pan, Air Raid Tension, Ocean Texture, Cyber Trailer (CC1 glitch+braam layers) | All render `--check` clean; 4 gains tuned (Castanet −40.2→−29.8 RMS, Didgeridoo −32.3→−25.4, Orchestral Riser −29.6→−24.4, Iceland −15.4→−17.0 dBFS); `validate --all` (152) clean; library **140 → 152** | **Accepted** — Phase 16 batch 9 |

| 42 | 08 | LFO shape statistics unverified beyond range/frequency smoke tests (means/RMS per shape affect every mod destination's scaling) | 10 cycles @2 Hz per shape, seed-fixed: min/max/mean/RMS vs theoretical | Measured (no code change proposed) | All 12 shapes match theory: deterministic shapes exact (sine RMS 0.707, triangle/saw 0.577, square 1.000, pulse mean −0.500, shape9 mean +0.500/RMS 0.816, exp mean −0.509/RMS 0.720); random shapes within statistical tolerance (S&H RMS 0.525 vs 0.577 uniform ideal over finite anchors) | **No code change** — guard test `lfo_shape_statistics` |

| 43 | 16 | Continued breadth: no spring/bagpipe/finger-bass/elephant/tower-drum/vocal-riser/cello-section/rattle/wind-bell/sub-alarm/ice-cave/western timbres | 152 factory presets | 12 presets: Spring Pad, Bagpipe Drone, Finger Bass (legato glide), Elephant Braam (octave-down formant stack), Drum Tower Impact (3 modal tubes + boom + impact), Vocal Riser (env vowel sweep), Cello Section, Rattle Roll (crescendo pulse), Wind Bell, Sub Alarm Tension, Ice Cave, Neo-Western Score (bowed pulse + felt FM + sub + toll) | All render `--check` clean; 4 gains tuned (Vocal Riser −28.7→−24.8 RMS, Elephant −26.8→−23.9, Neo-Western −13.4→−14.9, Spring −15.4→−16.6 dBFS); `validate --all` (164) clean; library **152 → 164** | **Accepted** — Phase 16 batch 10 |

Next queue: iterations 44–49, then the iteration-50 comprehensive checkpoint.
