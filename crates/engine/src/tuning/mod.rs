//! Tuning: equal temperament with adjustable A4, Scala `.scl` scales and `.kbm` keyboard maps.

#[derive(Clone, Debug)]
pub struct Tuning {
    freqs: [f32; 128],
    valid: [bool; 128],
    pub name: String,
}

fn et_freq(note: f32, a4: f32) -> f32 {
    a4 * ((note - 69.0) / 12.0).exp2()
}

impl Tuning {
    pub fn equal(a4: f32) -> Tuning {
        let mut freqs = [0.0; 128];
        for (i, f) in freqs.iter_mut().enumerate() {
            *f = et_freq(i as f32, a4);
        }
        Tuning {
            freqs,
            valid: [true; 128],
            name: format!("12-TET A4={a4}"),
        }
    }

    /// Parse a Scala scale (and optional keyboard map). `a4` is used when no `.kbm` is given.
    pub fn from_scl(scl: &str, kbm: Option<&str>, a4: f32) -> Result<Tuning, String> {
        let (desc, ratios) = parse_scl(scl)?;
        let map = match kbm {
            Some(k) => parse_kbm(k)?,
            None => Kbm {
                size: 0,
                first: 0,
                last: 127,
                middle: 60,
                ref_note: 69,
                ref_freq: a4,
                formal: 0,
                map: vec![],
            },
        };
        let n = ratios.len() as i32;
        let period = *ratios.last().unwrap();
        let ratio_of = |deg: i32| -> f64 {
            let oct = deg.div_euclid(n);
            let r = deg.rem_euclid(n);
            let base = if r == 0 {
                1.0
            } else {
                ratios[(r - 1) as usize]
            };
            base * period.powi(oct)
        };
        let degree_of = |note: i32| -> Option<i32> {
            let off = note - map.middle;
            if map.size == 0 {
                return Some(off);
            }
            let size = map.size as i32;
            let oct = off.div_euclid(size);
            let idx = off.rem_euclid(size) as usize;
            let entry = map.map.get(idx).copied().flatten()?;
            let formal = if map.formal > 0 { map.formal } else { n };
            Some(oct * formal + entry)
        };
        let ref_deg = degree_of(map.ref_note).ok_or("reference note is unmapped")?;
        let ref_ratio = ratio_of(ref_deg);
        let mut freqs = [0.0f32; 128];
        let mut valid = [false; 128];
        for note in 0..128i32 {
            if note < map.first || note > map.last {
                continue;
            }
            if let Some(d) = degree_of(note) {
                freqs[note as usize] = (map.ref_freq as f64 * ratio_of(d) / ref_ratio) as f32;
                valid[note as usize] =
                    freqs[note as usize].is_finite() && freqs[note as usize] > 0.0;
            }
        }
        // fill unmapped notes with the nearest-valid ET extrapolation so pitch bend remains smooth
        for note in 0..128usize {
            if !valid[note] {
                freqs[note] = et_freq(note as f32, a4);
            }
        }
        Ok(Tuning {
            freqs,
            valid,
            name: desc,
        })
    }

    pub fn is_mapped(&self, note: u8) -> bool {
        self.valid[(note as usize).min(127)]
    }

    pub fn note_freq(&self, note: u8) -> f32 {
        self.freqs[(note as usize).min(127)]
    }

    /// Frequency for a fractional MIDI pitch (geometric interpolation between scale degrees).
    #[inline]
    pub fn freq(&self, pitch: f32) -> f32 {
        let p = pitch.clamp(0.0, 126.999);
        let i = p as usize;
        let f = p - i as f32;
        let (a, b) = (self.freqs[i], self.freqs[i + 1]);
        let base = if f == 0.0 { a } else { a * (b / a).powf(f) };
        // extrapolate outside MIDI range with 12-TET steps
        base * ((pitch - p) / 12.0).exp2()
    }
}

struct Kbm {
    size: usize,
    first: i32,
    last: i32,
    middle: i32,
    ref_note: i32,
    ref_freq: f32,
    formal: i32,
    map: Vec<Option<i32>>,
}

fn data_lines(s: &str) -> impl Iterator<Item = &str> {
    s.lines().map(|l| l.trim()).filter(|l| !l.starts_with('!'))
}

fn parse_scl(s: &str) -> Result<(String, Vec<f64>), String> {
    let mut it = data_lines(s);
    let desc = it.next().ok_or("empty scl")?.to_string();
    let n: usize = it
        .next()
        .ok_or("missing note count")?
        .split_whitespace()
        .next()
        .unwrap_or("")
        .parse()
        .map_err(|_| "bad note count")?;
    let mut ratios = Vec::new();
    for l in it {
        if l.is_empty() {
            continue;
        }
        let tok = l.split_whitespace().next().unwrap();
        let r = if tok.contains('.') {
            let c: f64 = tok.parse().map_err(|_| format!("bad cents '{tok}'"))?;
            (c / 1200.0).exp2()
        } else if let Some((a, b)) = tok.split_once('/') {
            let a: f64 = a.parse().map_err(|_| format!("bad ratio '{tok}'"))?;
            let b: f64 = b.parse().map_err(|_| format!("bad ratio '{tok}'"))?;
            if b == 0.0 {
                return Err("zero denominator".into());
            }
            a / b
        } else {
            tok.parse::<f64>()
                .map_err(|_| format!("bad ratio '{tok}'"))?
        };
        if r <= 0.0 {
            return Err("non-positive ratio".into());
        }
        ratios.push(r);
        if ratios.len() == n {
            break;
        }
    }
    if ratios.len() != n || n == 0 {
        return Err(format!("expected {n} notes, found {}", ratios.len()));
    }
    Ok((desc, ratios))
}

fn parse_kbm(s: &str) -> Result<Kbm, String> {
    let lines: Vec<&str> = data_lines(s).filter(|l| !l.is_empty()).collect();
    if lines.len() < 7 {
        return Err("kbm needs at least 7 header lines".into());
    }
    let num = |i: usize| -> Result<f64, String> {
        lines[i]
            .split_whitespace()
            .next()
            .unwrap_or("")
            .parse::<f64>()
            .map_err(|_| format!("bad kbm line {}", i + 1))
    };
    let size = num(0)? as usize;
    let mut map = Vec::new();
    for l in lines.iter().skip(7).take(size) {
        let t = l.split_whitespace().next().unwrap_or("x");
        map.push(if t.eq_ignore_ascii_case("x") {
            None
        } else {
            Some(t.parse::<i32>().map_err(|_| "bad map entry")?)
        });
    }
    Ok(Kbm {
        size,
        first: num(1)? as i32,
        last: num(2)? as i32,
        middle: num(3)? as i32,
        ref_note: num(4)? as i32,
        ref_freq: num(5)? as f32,
        formal: num(6)? as i32,
        map,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_temperament_a4() {
        let t = Tuning::equal(440.0);
        assert!((t.note_freq(69) - 440.0).abs() < 1e-3);
        assert!((t.note_freq(57) - 220.0).abs() < 1e-3);
        let t = Tuning::equal(432.0);
        assert!((t.freq(69.0) - 432.0).abs() < 1e-3);
        assert!((t.freq(69.5) / 432.0 - 2f32.powf(0.5 / 12.0)).abs() < 1e-4);
    }

    #[test]
    fn scl_12tet_matches_equal() {
        let scl = "! 12tet\n12 tone equal\n12\n100.0\n200.0\n300.0\n400.0\n500.0\n600.0\n700.0\n800.0\n900.0\n1000.0\n1100.0\n2/1\n";
        let t = Tuning::from_scl(scl, None, 440.0).unwrap();
        let e = Tuning::equal(440.0);
        for n in [0u8, 21, 60, 69, 100, 127] {
            assert!(
                (t.note_freq(n) / e.note_freq(n) - 1.0).abs() < 1e-4,
                "note {n}"
            );
        }
    }

    #[test]
    fn just_intonation_ratios() {
        let scl = "just major\n7\n9/8\n5/4\n4/3\n3/2\n5/3\n15/8\n2/1\n";
        let kbm = "0\n0\n127\n60\n60\n261.6256\n7\n";
        let t = Tuning::from_scl(scl, Some(kbm), 440.0).unwrap();
        assert!((t.note_freq(60) - 261.6256).abs() < 1e-2);
        assert!((t.note_freq(62) / t.note_freq(60) - 1.25).abs() < 1e-5);
        assert!((t.note_freq(64) / t.note_freq(60) - 1.5).abs() < 1e-5);
        assert!((t.note_freq(67) / t.note_freq(60) - 2.0).abs() < 1e-5);
        assert!((t.note_freq(67 + 7) / t.note_freq(67) - 2.0).abs() < 1e-5);
    }

    #[test]
    fn quarter_tone_scale_and_kbm_unmapped() {
        let scl = "24-EDO\n24\n50.\n100.\n150.\n200.\n250.\n300.\n350.\n400.\n450.\n500.\n550.\n600.\n650.\n700.\n750.\n800.\n850.\n900.\n950.\n1000.\n1050.\n1100.\n1150.\n2/1\n";
        let t = Tuning::from_scl(scl, None, 440.0).unwrap();
        // one degree = quarter tone
        let r = t.note_freq(61) / t.note_freq(60);
        assert!((r - 2f32.powf(1.0 / 24.0)).abs() < 1e-4);
        let kbm = "12\n0\n127\n60\n69\n440\n12\n0\nx\n1\nx\n2\n3\nx\n4\nx\n5\n6\nx\n";
        let m = Tuning::from_scl("x\n2\n200.\n2/1\n", Some(kbm), 440.0);
        assert!(m.is_ok());
        assert!(!m.unwrap().is_mapped(61));
    }

    #[test]
    fn bad_input_rejected() {
        assert!(Tuning::from_scl("", None, 440.0).is_err());
        assert!(Tuning::from_scl("d\n3\n100.\n", None, 440.0).is_err());
    }
}
