//! Minimal WAV reader/writer: 16/24-bit PCM and 32-bit float, mono or stereo (used by the CLI
//! for renders and by the plugin to load user grain sources).

use std::io::Write;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Pcm16,
    Pcm24,
    Float32,
}

impl Format {
    pub fn from_bits(bits: u32) -> Option<Format> {
        match bits {
            16 => Some(Format::Pcm16),
            24 => Some(Format::Pcm24),
            32 => Some(Format::Float32),
            _ => None,
        }
    }
}

/// Encode interleaved-from-planar stereo audio as a WAV file image.
pub fn encode(l: &[f32], r: &[f32], sample_rate: u32, fmt: Format) -> Vec<u8> {
    let n = l.len().min(r.len());
    let (bytes, tag) = match fmt {
        Format::Pcm16 => (2usize, 1u16),
        Format::Pcm24 => (3, 1),
        Format::Float32 => (4, 3),
    };
    let data_len = n * 2 * bytes;
    let ext = fmt == Format::Float32;
    let fmt_len = if ext { 18 } else { 16 };
    let riff_len = 4 + (8 + fmt_len) + if ext { 12 } else { 0 } + (8 + data_len + (data_len & 1));
    let mut out = Vec::with_capacity(riff_len + 8);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(riff_len as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&(fmt_len as u32).to_le_bytes());
    out.extend_from_slice(&tag.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2 * bytes as u32).to_le_bytes());
    out.extend_from_slice(&(2 * bytes as u16).to_le_bytes());
    out.extend_from_slice(&(bytes as u16 * 8).to_le_bytes());
    if ext {
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(b"fact");
        out.extend_from_slice(&4u32.to_le_bytes());
        out.extend_from_slice(&(n as u32).to_le_bytes());
    }
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_len as u32).to_le_bytes());
    for i in 0..n {
        for s in [l[i], r[i]] {
            let s = if s.is_finite() { s } else { 0.0 };
            match fmt {
                Format::Pcm16 => out.extend_from_slice(
                    &((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes(),
                ),
                Format::Pcm24 => {
                    let v = (s.clamp(-1.0, 1.0) as f64 * 8_388_607.0).round() as i32;
                    out.extend_from_slice(&v.to_le_bytes()[..3]);
                }
                Format::Float32 => out.extend_from_slice(&s.to_le_bytes()),
            }
        }
    }
    if data_len & 1 == 1 {
        out.push(0);
    }
    out
}

pub fn write_file(
    path: &str,
    l: &[f32],
    r: &[f32],
    sample_rate: u32,
    fmt: Format,
) -> std::io::Result<()> {
    let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
    f.write_all(&encode(l, r, sample_rate, fmt))?;
    f.flush()
}

pub struct Wav {
    pub sample_rate: u32,
    pub channels: Vec<Vec<f32>>,
}

impl Wav {
    /// Average of all channels (a grain source is mono).
    pub fn mono(&self) -> Vec<f32> {
        let n = self.channels.first().map_or(0, |c| c.len());
        let k = 1.0 / self.channels.len().max(1) as f32;
        (0..n)
            .map(|i| self.channels.iter().map(|c| c[i]).sum::<f32>() * k)
            .collect()
    }
}

fn u16le(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
fn u32le(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

pub fn decode(b: &[u8]) -> Result<Wav, String> {
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return Err("not a RIFF/WAVE file".into());
    }
    let mut pos = 12;
    let (mut tag, mut ch, mut sr, mut bits) = (0u16, 0usize, 0u32, 0u16);
    let mut data: Option<&[u8]> = None;
    while pos + 8 <= b.len() {
        let id = &b[pos..pos + 4];
        let len = u32le(b, pos + 4) as usize;
        let body = pos + 8;
        let end = (body + len).min(b.len());
        if id == b"fmt " && end - body >= 16 {
            tag = u16le(b, body);
            ch = u16le(b, body + 2) as usize;
            sr = u32le(b, body + 4);
            bits = u16le(b, body + 14);
            if tag == 0xFFFE && end - body >= 26 {
                tag = u16le(b, body + 24);
            }
        } else if id == b"data" {
            data = Some(&b[body..end]);
        }
        pos = body + len + (len & 1);
    }
    let data = data.ok_or("no data chunk")?;
    if ch == 0 || ch > 8 {
        return Err("bad channel count".into());
    }
    let bytes = (bits / 8) as usize;
    if bytes == 0 || !matches!((tag, bits), (1, 16) | (1, 24) | (1, 32) | (3, 32)) {
        return Err(format!("unsupported WAV format (tag {tag}, {bits} bits)"));
    }
    let frames = data.len() / (bytes * ch);
    let mut channels = vec![Vec::with_capacity(frames); ch];
    for f in 0..frames {
        for (c, chan) in channels.iter_mut().enumerate() {
            let o = (f * ch + c) * bytes;
            let v = match (tag, bits) {
                (1, 16) => i16::from_le_bytes([data[o], data[o + 1]]) as f32 / 32768.0,
                (1, 24) => {
                    (i32::from_le_bytes([0, data[o], data[o + 1], data[o + 2]]) >> 8) as f32
                        / 8_388_608.0
                }
                (1, 32) => {
                    i32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]) as f32
                        / 2_147_483_648.0
                }
                _ => f32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]),
            };
            chan.push(v);
        }
    }
    Ok(Wav {
        sample_rate: sr,
        channels,
    })
}

pub fn read_file(path: &str) -> Result<Wav, String> {
    decode(&std::fs::read(path).map_err(|e| format!("{path}: {e}"))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_formats() {
        let l: Vec<f32> = (0..1000).map(|i| (i as f32 * 0.05).sin() * 0.8).collect();
        let r: Vec<f32> = (0..1000).map(|i| (i as f32 * 0.031).cos() * 0.5).collect();
        for (fmt, tol) in [
            (Format::Pcm16, 1.0 / 15000.0),
            (Format::Pcm24, 1.0e-6),
            (Format::Float32, 0.0),
        ] {
            let w = decode(&encode(&l, &r, 44100, fmt)).unwrap();
            assert_eq!(w.sample_rate, 44100);
            assert_eq!(w.channels.len(), 2);
            for i in 0..1000 {
                assert!((w.channels[0][i] - l[i]).abs() <= tol, "{fmt:?} {i}");
                assert!((w.channels[1][i] - r[i]).abs() <= tol);
            }
        }
    }

    #[test]
    fn headers_are_well_formed() {
        let b = encode(&[0.0; 10], &[0.0; 10], 48000, Format::Pcm24);
        assert_eq!(&b[0..4], b"RIFF");
        assert_eq!(u32le(&b, 4) as usize, b.len() - 8);
        assert_eq!(u16le(&b, 20), 1);
        assert_eq!(u16le(&b, 34), 24);
        assert_eq!(b.len(), 44 + 10 * 2 * 3);
        let f = encode(&[0.0; 3], &[0.0; 3], 48000, Format::Float32);
        assert_eq!(u32le(&f, 4) as usize, f.len() - 8);
        assert_eq!(u16le(&f, 20), 3);
    }

    #[test]
    fn rejects_garbage() {
        assert!(decode(b"hello").is_err());
    }
}
