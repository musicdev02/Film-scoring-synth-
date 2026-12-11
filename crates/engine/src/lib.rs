//! FilmSynth engine: a zero-dependency, pure-Rust DSP engine for cinematic sound design.
//!
//! See `docs/ARCHITECTURE.md` for the overall design.

#![allow(clippy::needless_range_loop)]

pub mod filter;
pub mod fx;
pub mod gen;
pub mod modulation;
pub mod osc;
pub mod params;
pub mod preset;
pub mod seq;
pub mod synth;
pub mod tuning;
pub mod util;
pub mod voice;
pub mod wav;

pub use params::{G, L};
pub use preset::Preset;
pub use synth::{Event, Synth, SynthConfig};
