//! Oscillators and sound generators.

pub mod additive;
pub mod analog;
pub mod fm;
pub mod granular;
pub mod noise;
pub mod physical;
pub mod wavetable;

/// Step discontinuity correction (PolyBLEP) for a step of size `s` located at phase 0.
#[inline(always)]
pub fn blep_step(t: f32, dt: f32, s: f32) -> f32 {
    if t < dt {
        let x = 1.0 - t / dt;
        -0.5 * s * x * x
    } else if t > 1.0 - dt {
        let x = 1.0 + (t - 1.0) / dt;
        0.5 * s * x * x
    } else {
        0.0
    }
}

/// Slope discontinuity correction (PolyBLAMP) for slope change `ds` (per sample) at phase 0.
#[inline(always)]
pub fn blamp_corner(t: f32, dt: f32, ds: f32) -> f32 {
    if t < dt {
        let x = 1.0 - t / dt;
        ds * x * x * x * (1.0 / 6.0)
    } else if t > 1.0 - dt {
        let x = 1.0 + (t - 1.0) / dt;
        ds * x * x * x * (1.0 / 6.0)
    } else {
        0.0
    }
}

#[inline(always)]
pub fn wrap01(x: f32) -> f32 {
    x - x.floor()
}
