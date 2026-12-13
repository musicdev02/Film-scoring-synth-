//! Numeric "listening checks" on rendered audio.

use filmsynth_engine::util::magnitude_spectrum;

#[derive(Debug, Clone)]
pub struct Stats {
    pub seconds: f32,
    pub peak: f32,
    pub rms: f32,
    pub dc: f32,
    pub clipped: usize,
    pub non_finite: usize,
    pub centroid_hz: f32,
    /// fraction of 100 ms windows quieter than -70 dBFS
    pub silent_fraction: f32,
    pub stereo_correlation: f32,
    /// peak-to-RMS ratio in dB
    pub crest_db: f32,
    /// spectral energy fractions (magnitude-weighted, loud windows):
    /// sub <120 Hz, low 120-500 Hz, mid 500 Hz-4 kHz, high >4 kHz. Sums to ~1.
    pub band_sub: f32,
    pub band_low: f32,
    pub band_mid: f32,
    pub band_high: f32,
    /// Mono fold-down loss: 20log10(RMS((L+R)/2) / RMS(stereo)).
    /// 0 dB = perfectly mono-compatible; -3 dB = uncorrelated stereo (physics
    /// floor for equal-power decorrelated content); below ~-4.5 dB = cancellation.
    pub mono_loss_db: f32,
}

pub fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

pub fn analyze(l: &[f32], r: &[f32], sr: f32) -> Stats {
    let n = l.len().min(r.len());
    let (mut peak, mut sum, mut e, mut el, mut er, mut elr, mut emono) =
        (0.0f32, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let (mut clipped, mut bad) = (0usize, 0usize);
    for i in 0..n {
        for (k, v) in [l[i], r[i]].into_iter().enumerate() {
            if !v.is_finite() {
                bad += 1;
                continue;
            }
            peak = peak.max(v.abs());
            if v.abs() >= 0.9999 {
                clipped += 1;
            }
            sum += v as f64;
            e += (v as f64) * (v as f64);
            if k == 0 {
                el += (v as f64).powi(2);
            } else {
                er += (v as f64).powi(2);
            }
        }
        if l[i].is_finite() && r[i].is_finite() {
            elr += l[i] as f64 * r[i] as f64;
            let m = 0.5 * (l[i] as f64 + r[i] as f64);
            emono += m * m;
        }
    }
    let denom = (n.max(1) * 2) as f64;
    let rms = (e / denom).sqrt() as f32;
    // spectral centroid over loud-enough windows
    let mono: Vec<f32> = (0..n).map(|i| 0.5 * (l[i] + r[i])).collect();
    let win = 8192;
    let (mut csum, mut cw) = (0.0f64, 0.0f64);
    let (mut bsub, mut blow, mut bmid, mut bhigh) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut pos = 0;
    while pos + win <= n {
        let seg = &mono[pos..pos + win];
        let wrms = (seg.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / win as f64).sqrt();
        if wrms > 1.0e-3 {
            let sp = magnitude_spectrum(seg);
            let (mut num, mut den) = (0.0f64, 0.0f64);
            for (k, m) in sp.iter().enumerate() {
                let f = k as f64 * sr as f64 / win as f64;
                num += f * m;
                den += m;
                if f < 120.0 {
                    bsub += m * wrms;
                } else if f < 500.0 {
                    blow += m * wrms;
                } else if f < 4000.0 {
                    bmid += m * wrms;
                } else {
                    bhigh += m * wrms;
                }
            }
            if den > 0.0 {
                csum += num / den * wrms;
                cw += wrms;
            }
        }
        pos += win;
    }
    let btot = bsub + blow + bmid + bhigh;
    let w100 = (sr * 0.1) as usize;
    let (mut quiet, mut windows) = (0usize, 0usize);
    let mut p = 0;
    while p + w100 <= n {
        let wr = (mono[p..p + w100]
            .iter()
            .map(|v| (*v as f64).powi(2))
            .sum::<f64>()
            / w100 as f64)
            .sqrt();
        if wr < 3.2e-4 {
            quiet += 1;
        }
        windows += 1;
        p += w100;
    }
    Stats {
        seconds: n as f32 / sr,
        peak,
        rms,
        dc: (sum / denom) as f32,
        clipped,
        non_finite: bad,
        centroid_hz: if cw > 0.0 { (csum / cw) as f32 } else { 0.0 },
        silent_fraction: if windows > 0 {
            quiet as f32 / windows as f32
        } else {
            1.0
        },
        stereo_correlation: if el > 0.0 && er > 0.0 {
            (elr / (el * er).sqrt()) as f32
        } else {
            0.0
        },
        crest_db: if rms > 1.0e-9 {
            20.0 * (peak / rms).log10()
        } else {
            0.0
        },
        mono_loss_db: {
            let mono_rms = (emono / n.max(1) as f64).sqrt();
            if rms > 1.0e-9 && mono_rms > 0.0 {
                (20.0 * (mono_rms / rms as f64).log10()) as f32
            } else {
                0.0
            }
        },
        band_sub: if btot > 0.0 {
            (bsub / btot) as f32
        } else {
            0.0
        },
        band_low: if btot > 0.0 {
            (blow / btot) as f32
        } else {
            0.0
        },
        band_mid: if btot > 0.0 {
            (bmid / btot) as f32
        } else {
            0.0
        },
        band_high: if btot > 0.0 {
            (bhigh / btot) as f32
        } else {
            0.0
        },
    }
}

impl Stats {
    pub fn print(&self, label: &str) {
        println!(
            "{label}: {:.2}s  peak {:.1} dBFS  rms {:.1} dBFS  crest {:.1} dB  centroid {:.0} Hz  dc {:+.5}  corr {:+.2}  silent {:.0}%  clipped {}  non-finite {}",
            self.seconds,
            db(self.peak),
            db(self.rms),
            self.crest_db,
            self.centroid_hz,
            self.dc,
            self.stereo_correlation,
            self.silent_fraction * 100.0,
            self.clipped,
            self.non_finite
        );
        println!(
            "  bands: sub {:.0}%  low {:.0}%  mid {:.0}%  high {:.0}%  mono-loss {:+.1} dB",
            self.band_sub * 100.0,
            self.band_low * 100.0,
            self.band_mid * 100.0,
            self.band_high * 100.0,
            self.mono_loss_db
        );
    }

    /// Returns a list of problems (empty = healthy).
    pub fn problems(&self) -> Vec<String> {
        let mut v = Vec::new();
        if self.non_finite > 0 {
            v.push(format!("{} non-finite samples", self.non_finite));
        }
        if self.clipped > 0 {
            v.push(format!("{} clipped samples", self.clipped));
        }
        if self.rms < 1.0e-3 {
            v.push("signal is (nearly) silent".into());
        }
        if self.dc.abs() > 0.01 {
            v.push(format!("DC offset {:.4}", self.dc));
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sine_stats() {
        let sr = 48000.0;
        let x: Vec<f32> = (0..48000)
            .map(|i| 0.5 * (std::f32::consts::TAU * 1000.0 * i as f32 / sr).sin())
            .collect();
        let s = analyze(&x, &x, sr);
        assert!((s.peak - 0.5).abs() < 0.001);
        assert!((s.rms - 0.3536).abs() < 0.002);
        assert!((s.centroid_hz - 1000.0).abs() < 60.0, "{}", s.centroid_hz);
        assert!((s.stereo_correlation - 1.0).abs() < 1e-3);
        assert!(s.band_mid > 0.9, "1 kHz sine bands: {}", s.band_mid);
        assert!((s.band_sub + s.band_low + s.band_mid + s.band_high - 1.0).abs() < 0.01);
        assert!((s.crest_db - 3.01).abs() < 0.1, "sine crest {}", s.crest_db);
        assert!(
            s.mono_loss_db.abs() < 0.1,
            "identical L/R mono loss {}",
            s.mono_loss_db
        );
        assert!(s.problems().is_empty());
        let z = vec![0.0; 48000];
        assert!(!analyze(&z, &z, sr).problems().is_empty());
    }
}
