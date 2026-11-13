//! Minimal WAV (RIFF/WAVE) reader and demo-signal writer.
//!
//! Supports PCM 8/16-bit and IEEE float 32-bit, mono or multi-channel
//! (downmixed to mono). No external decoder dependency.
#![forbid(unsafe_code)]

use crate::AudioError;
use std::path::Path;

/// Decoded WAV audio, downmixed to mono.
#[derive(Clone, Debug, PartialEq)]
pub struct WavAudio {
    pub sample_rate: u32,
    pub channels: u16,
    pub samples: Vec<f32>,
}

fn le_u16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*b.get(at)?, *b.get(at + 1)?]))
}

fn le_u32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes([
        *b.get(at)?,
        *b.get(at + 1)?,
        *b.get(at + 2)?,
        *b.get(at + 3)?,
    ]))
}

/// Parse a WAV file from raw bytes.
pub fn parse_wav(bytes: &[u8]) -> Result<WavAudio, AudioError> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(AudioError::DecodeFailed("not a RIFF/WAVE file".into()));
    }

    let mut pos = 12usize;
    let mut fmt: Option<(u16, u16, u32, u16)> = None; // format, channels, rate, bits
    let mut data: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = le_u32(bytes, pos + 4)
            .ok_or_else(|| AudioError::DecodeFailed("truncated chunk header".into()))?
            as usize;
        let body_start = pos + 8;
        let body_end = body_start.saturating_add(size).min(bytes.len());
        let body = &bytes[body_start..body_end];

        if id == b"fmt " {
            if body.len() < 16 {
                return Err(AudioError::DecodeFailed("short fmt chunk".into()));
            }
            let format = le_u16(body, 0).unwrap_or(0);
            let channels = le_u16(body, 2).unwrap_or(0);
            let rate = le_u32(body, 4).unwrap_or(0);
            let bits = le_u16(body, 14).unwrap_or(0);
            fmt = Some((format, channels, rate, bits));
        } else if id == b"data" {
            data = Some(body);
        }

        // Chunks are word-aligned.
        pos = body_start.saturating_add(size).saturating_add(size & 1);
    }

    let (format, channels, sample_rate, bits) =
        fmt.ok_or_else(|| AudioError::DecodeFailed("missing fmt chunk".into()))?;
    let data = data.ok_or_else(|| AudioError::DecodeFailed("missing data chunk".into()))?;
    if channels == 0 || sample_rate < 8000 {
        return Err(AudioError::InvalidSampleRate(sample_rate));
    }

    let ch = channels as usize;
    let mut mono: Vec<f32> = Vec::new();
    match (format, bits) {
        (1, 16) => {
            let frames = data.len() / (2 * ch);
            mono.reserve(frames);
            for f in 0..frames {
                let mut acc = 0.0f32;
                for c in 0..ch {
                    let at = (f * ch + c) * 2;
                    let v = le_u16(data, at).unwrap_or(0) as i16;
                    acc += (v as f32) / 32768.0;
                }
                mono.push(acc / (ch as f32));
            }
        }
        (1, 8) => {
            let frames = data.len() / ch;
            mono.reserve(frames);
            for f in 0..frames {
                let mut acc = 0.0f32;
                for c in 0..ch {
                    let v = data.get(f * ch + c).copied().unwrap_or(128) as f32;
                    acc += (v - 128.0) / 128.0;
                }
                mono.push(acc / (ch as f32));
            }
        }
        (3, 32) => {
            let frames = data.len() / (4 * ch);
            mono.reserve(frames);
            for f in 0..frames {
                let mut acc = 0.0f32;
                for c in 0..ch {
                    let at = (f * ch + c) * 4;
                    let raw = [
                        *data.get(at).unwrap_or(&0),
                        *data.get(at + 1).unwrap_or(&0),
                        *data.get(at + 2).unwrap_or(&0),
                        *data.get(at + 3).unwrap_or(&0),
                    ];
                    acc += f32::from_le_bytes(raw);
                }
                mono.push(acc / (ch as f32));
            }
        }
        _ => {
            return Err(AudioError::DecodeFailed(format!(
                "unsupported WAV encoding format={format} bits={bits}"
            )));
        }
    }

    if mono.is_empty() {
        return Err(AudioError::EmptyBuffer);
    }

    Ok(WavAudio {
        sample_rate,
        channels,
        samples: mono,
    })
}

/// Read and decode a WAV file from disk.
pub fn read_wav(path: impl AsRef<Path>) -> Result<WavAudio, AudioError> {
    let bytes = std::fs::read(path.as_ref())
        .map_err(|e| AudioError::DecodeFailed(format!("read failed: {e}")))?;
    parse_wav(&bytes)
}

/// Write a synthetic speech-like mono 16 kHz 16-bit WAV.
///
/// Not speech: a formant-swept harmonic stack with syllable envelopes, used so
/// the lip-sync pipeline can be exercised without an external asset.
pub fn write_demo_wav(path: impl AsRef<Path>, seconds: f32) -> Result<(), AudioError> {
    if seconds <= 0.0 {
        return Err(AudioError::InvalidFps(seconds));
    }
    let sample_rate = 16_000u32;
    let total = (seconds * sample_rate as f32).round() as usize;
    let mut samples: Vec<i16> = Vec::with_capacity(total);
    for i in 0..total {
        let t = i as f32 / sample_rate as f32;
        // Syllable envelope: 4 syllables per second, 70% voiced.
        let syllable = (t * 4.0).fract();
        let env = if syllable < 0.7 {
            (std::f32::consts::PI * (syllable / 0.7)).sin()
        } else {
            0.0
        };
        // Formant sweep to move between vowel-like sounds.
        let f1 = 300.0 + 500.0 * (0.5 + 0.5 * (t * 2.3).sin());
        let f2 = 900.0 + 1200.0 * (0.5 + 0.5 * (t * 1.7).cos());
        let phase1 = 2.0 * std::f32::consts::PI * f1 * t;
        let phase2 = 2.0 * std::f32::consts::PI * f2 * t;
        let carrier = 0.45 * phase1.sin() + 0.30 * phase2.sin();
        let sample = (carrier * env * 0.55).clamp(-1.0, 1.0);
        samples.push((sample * 32767.0).round() as i16);
    }

    let data_bytes = samples.len().saturating_mul(2);
    let mut out: Vec<u8> = Vec::with_capacity(44 + data_bytes);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((36 + data_bytes) as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_bytes as u32).to_le_bytes());
    for s in &samples {
        out.extend_from_slice(&s.to_le_bytes());
    }

    std::fs::write(path.as_ref(), out)
        .map_err(|e| AudioError::DecodeFailed(format!("write failed: {e}")))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn demo_wav_round_trips() {
        let path = std::env::temp_dir().join(format!("celcraft-demo-{}.wav", std::process::id()));
        write_demo_wav(&path, 1.0).unwrap();
        let audio = read_wav(&path).unwrap();
        assert_eq!(audio.sample_rate, 16_000);
        assert_eq!(audio.channels, 1);
        assert!(audio.samples.len() > 15_000);
        assert!(audio.samples.iter().any(|s| s.abs() > 0.05));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn rejects_non_wav() {
        assert!(parse_wav(b"not a wav file").is_err());
    }
}
