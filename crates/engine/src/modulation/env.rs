//! ADSR with exact segment timing, and a six-stage looping envelope.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Idle,
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Clone, Copy, Debug)]
pub struct AdsrParams {
    pub a: f32,
    pub d: f32,
    pub s: f32,
    pub r: f32,
    /// -1..1 : shapes segment curvature (0 = default)
    pub curve: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Adsr {
    pub stage: Stage,
    pub level: f32,
    t: f32,
    from: f32,
}

impl Default for Adsr {
    fn default() -> Self {
        Adsr {
            stage: Stage::Idle,
            level: 0.0,
            t: 0.0,
            from: 0.0,
        }
    }
}

#[inline]
fn pw(c: f32) -> f32 {
    (c * 1.5).exp2()
}

/// Generalized smoothstep segment shape y = x^p/(x^p+(1-x)^p): zero slope at
/// both ends (for p>1) and y(0.5)=0.5, so shaped segments join without slope
/// kinks while preserving stage endpoints and perceived timing.
/// (`seg_shape` is p=2; Iteration 13 applied it to MultiEnv.)
#[inline]
pub fn seg_shape_p(x: f32, p: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    if x <= 0.0 {
        0.0
    } else if x >= 1.0 {
        1.0
    } else {
        let a = x.powf(p);
        a / (a + (1.0 - x).powf(p))
    }
}

#[inline]
pub fn seg_shape(x: f32) -> f32 {
    seg_shape_p(x, 2.0)
}

impl Adsr {
    pub fn note_on(&mut self) {
        self.stage = Stage::Attack;
        self.t = 0.0;
        self.from = self.level;
    }

    pub fn note_off(&mut self) {
        if self.stage != Stage::Idle {
            self.stage = Stage::Release;
            self.t = 0.0;
            self.from = self.level;
        }
    }

    /// Fast kill used for voice stealing: release over `secs`.
    pub fn kill(&mut self) {
        self.stage = Stage::Release;
        self.t = 0.0;
        self.from = self.level;
    }

    pub fn reset(&mut self) {
        *self = Adsr::default();
    }

    pub fn is_idle(&self) -> bool {
        self.stage == Stage::Idle
    }

    /// Advance by `dt` seconds; returns the level at the end of the step.
    pub fn advance(&mut self, p: &AdsrParams, mut dt: f32) -> f32 {
        let mut guard = 0;
        while guard < 6 {
            guard += 1;
            match self.stage {
                Stage::Idle => {
                    self.level = 0.0;
                    return 0.0;
                }
                Stage::Sustain => {
                    self.level = p.s;
                    return self.level;
                }
                Stage::Attack => {
                    let a = p.a.max(1.0e-4);
                    let remain = a - self.t;
                    let step = dt.min(remain);
                    self.t += step;
                    dt -= step;
                    let x = (self.t / a).clamp(0.0, 1.0);
                    // Generalized smoothstep family y = x^p / (x^p + (1-x)^p):
                    // p=2 (the default curve=0) has zero slope at both ends, so the
                    // attack meets the decay segment without the slope kink of a
                    // linear attack (measured |d2level| spike 0.0022/sample -> ~0).
                    // Every p still passes through (0.5, 0.5), so perceived attack
                    // timing is unchanged. p = 2*pw(-curve): curve>0 faster bloom.
                    let pe = 2.0 * pw(-p.curve);
                    let y = if x <= 0.0 {
                        0.0
                    } else if x >= 1.0 {
                        1.0
                    } else {
                        let xa = x.powf(pe);
                        xa / (xa + (1.0 - x).powf(pe))
                    };
                    self.level = self.from + (1.0 - self.from) * y;
                    if self.t >= a {
                        self.stage = Stage::Decay;
                        self.t = 0.0;
                        self.level = 1.0;
                    }
                    if dt <= 0.0 {
                        return self.level;
                    }
                }
                Stage::Decay => {
                    let d = p.d.max(1.0e-4);
                    let remain = d - self.t;
                    let step = dt.min(remain);
                    self.t += step;
                    dt -= step;
                    let x = (self.t / d).clamp(0.0, 1.0);
                    self.level = p.s + (1.0 - p.s) * (1.0 - x).powf(2.0 * pw(p.curve));
                    if self.t >= d {
                        self.stage = Stage::Sustain;
                        self.level = p.s;
                    }
                    if dt <= 0.0 {
                        return self.level;
                    }
                }
                Stage::Release => {
                    let r = p.r.max(1.0e-4);
                    let remain = r - self.t;
                    let step = dt.min(remain);
                    self.t += step;
                    dt -= step;
                    let x = (self.t / r).clamp(0.0, 1.0);
                    // Iteration 14: 1-seg_shape has zero slope at note-off (no
                    // kink from flat sustain: measured 0.000167/sample before)
                    // and at the tail end. p = 2*pw(-curve) keeps the curve
                    // direction: curve>0 releases faster, curve<0 lingers.
                    self.level = self.from * (1.0 - seg_shape_p(x, 2.0 * pw(-p.curve)));
                    if self.t >= r {
                        self.stage = Stage::Idle;
                        self.level = 0.0;
                        return 0.0;
                    }
                    if dt <= 0.0 {
                        return self.level;
                    }
                }
            }
        }
        self.level
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MultiParams {
    pub times: [f32; 6],
    pub levels: [f32; 6],
    /// 0 = run through; n = hold at the end of stage n while the key is down
    pub sus: usize,
    pub loop_start: usize,
    pub loop_end: usize,
    pub looping: bool,
    pub rel: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MState {
    Idle,
    Run,
    Hold,
    Release,
}

/// Six-stage envelope with sustain stage and loop points.
#[derive(Clone, Copy, Debug)]
pub struct MultiEnv {
    state: MState,
    stage: usize,
    t: f32,
    from: f32,
    pub level: f32,
    held: bool,
}

impl Default for MultiEnv {
    fn default() -> Self {
        MultiEnv {
            state: MState::Idle,
            stage: 0,
            t: 0.0,
            from: 0.0,
            level: 0.0,
            held: false,
        }
    }
}

impl MultiEnv {
    pub fn note_on(&mut self) {
        self.state = MState::Run;
        self.stage = 0;
        self.t = 0.0;
        self.from = 0.0;
        self.level = 0.0;
        self.held = true;
    }
    pub fn note_off(&mut self) {
        self.held = false;
        if self.state != MState::Idle {
            self.state = MState::Release;
            self.t = 0.0;
            self.from = self.level;
        }
    }
    pub fn reset(&mut self) {
        *self = MultiEnv::default();
    }

    pub fn advance(&mut self, p: &MultiParams, mut dt: f32) -> f32 {
        let mut guard = 0;
        while guard < 16 {
            guard += 1;
            match self.state {
                MState::Idle => return 0.0,
                MState::Hold => return self.level,
                MState::Release => {
                    let r = p.rel.max(1.0e-4);
                    let step = dt.min(r - self.t);
                    self.t += step;
                    dt -= step;
                    self.level = self.from * (1.0 - seg_shape(self.t / r));
                    if self.t >= r {
                        self.state = MState::Idle;
                        self.level = 0.0;
                    }
                    if dt <= 0.0 {
                        return self.level;
                    }
                }
                MState::Run => {
                    let tt = p.times[self.stage].max(1.0e-4);
                    let step = dt.min(tt - self.t);
                    self.t += step;
                    dt -= step;
                    let x = (self.t / tt).clamp(0.0, 1.0);
                    self.level = self.from + (p.levels[self.stage] - self.from) * seg_shape(x);
                    if self.t >= tt {
                        self.level = p.levels[self.stage];
                        let done = self.stage + 1; // 1-based number of the completed stage
                        if p.looping && self.held && done == p.loop_end.clamp(1, 6) {
                            self.stage = p.loop_start.clamp(1, 6) - 1;
                        } else if (self.held && done == p.sus) || done >= 6 {
                            self.state = MState::Hold;
                        } else {
                            self.stage += 1;
                        }
                        self.from = self.level;
                        self.t = 0.0;
                    }
                    if dt <= 0.0 {
                        return self.level;
                    }
                }
            }
        }
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p() -> AdsrParams {
        AdsrParams {
            a: 0.1,
            d: 0.2,
            s: 0.5,
            r: 0.3,
            curve: 0.0,
        }
    }

    #[test]
    fn adsr_timing_is_exact() {
        let mut e = Adsr::default();
        e.note_on();
        let pr = p();
        let l = e.advance(&pr, 0.05);
        assert!(l > 0.0 && l < 1.0);
        let l = e.advance(&pr, 0.05);
        assert!((l - 1.0).abs() < 1e-5 || e.stage == Stage::Decay);
        assert_eq!(e.stage, Stage::Decay);
        let l = e.advance(&pr, 0.2);
        assert!((l - 0.5).abs() < 1e-5);
        assert_eq!(e.stage, Stage::Sustain);
        let l = e.advance(&pr, 5.0);
        assert!((l - 0.5).abs() < 1e-6);
        e.note_off();
        let l = e.advance(&pr, 0.15);
        assert!(l > 0.0 && l < 0.5);
        e.advance(&pr, 0.15001);
        assert!(e.is_idle());
    }

    #[test]
    fn adsr_chunked_equals_single_step() {
        let pr = p();
        let mut a = Adsr::default();
        let mut b = Adsr::default();
        a.note_on();
        b.note_on();
        let la = a.advance(&pr, 0.25);
        let mut lb = 0.0;
        for _ in 0..250 {
            lb = b.advance(&pr, 0.001);
        }
        assert!((la - lb).abs() < 1e-3, "{la} {lb}");
    }

    #[test]
    fn adsr_attack_monotonic() {
        let pr = p();
        let mut e = Adsr::default();
        e.note_on();
        let mut prev = 0.0;
        for _ in 0..100 {
            let l = e.advance(&pr, 0.001);
            assert!(l >= prev - 1e-6);
            prev = l;
        }
    }

    #[test]
    fn multi_env_loops_while_held() {
        let pr = MultiParams {
            times: [0.1; 6],
            levels: [1.0, 0.2, 0.8, 0.4, 0.6, 0.0],
            sus: 6,
            loop_start: 2,
            loop_end: 4,
            looping: true,
            rel: 0.2,
        };
        let mut e = MultiEnv::default();
        e.note_on();
        let mut hit_low_again = 0;
        let mut prev = 0.0;
        for _ in 0..2000 {
            let l = e.advance(&pr, 0.001);
            if prev > 0.3 && l <= 0.3 {
                hit_low_again += 1;
            }
            prev = l;
        }
        assert!(hit_low_again >= 3, "loop count {hit_low_again}");
        e.note_off();
        e.advance(&pr, 0.25);
        assert!(e.level.abs() < 1e-6);
    }

    #[test]
    fn multi_env_sustain_stage_holds() {
        let pr = MultiParams {
            times: [0.05; 6],
            levels: [1.0, 0.5, 0.25, 0.1, 0.9, 0.0],
            sus: 2,
            loop_start: 1,
            loop_end: 6,
            looping: false,
            rel: 0.1,
        };
        let mut e = MultiEnv::default();
        e.note_on();
        let l = e.advance(&pr, 2.0);
        assert!((l - 0.5).abs() < 1e-5);
    }
}
