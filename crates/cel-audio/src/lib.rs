//! cel-audio: Audio engine, vertical waveform cache, and LPC acoustic lip-sync.
//!
//! Provides CPAL-aligned frame representations and classifies spoken phonemes
//! into standard 5-shape anime mouth tracks (A, I, U, E, O) using Linear Predictive Coding.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod playback;
pub mod wav;
pub mod waveform;

pub use playback::{frame_sample, is_playing, play, play_from, scrub, stop};
pub use wav::{parse_wav, read_wav, write_demo_wav, WavAudio};
pub use waveform::{peaks, WavePeak};

#[derive(Error, Debug, Clone, PartialEq)]
pub enum AudioError {
    #[error("audio sample buffer is empty")]
    EmptyBuffer,
    #[error("invalid sample rate: {0} Hz")]
    InvalidSampleRate(u32),
    #[error("invalid frame rate: {0} fps")]
    InvalidFps(f32),
    #[error("could not decode audio: {0}")]
    DecodeFailed(String),
    #[error("audio device unavailable: {0}")]
    DeviceUnavailable(String),
    #[error("playback failed: {0}")]
    PlaybackFailed(String),
}

/// Traditional 5-shape anime mouth phoneme levels.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum AnimePhoneme {
    /// Mouth open, wide: "A" / "Ah"
    A,
    /// Mouth wide, teeth visible: "I" / "Ee"
    I,
    /// Mouth small circular: "U" / "Oo"
    U,
    /// Mouth relaxed mid-open: "E" / "Eh"
    E,
    /// Mouth rounded open: "O" / "Oh"
    O,
    /// Closed lips / silence: "Rest" / "M, B, P"
    Closed,
}

impl AnimePhoneme {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::A => "A",
            Self::I => "I",
            Self::U => "U",
            Self::E => "E",
            Self::O => "O",
            Self::Closed => "Closed",
        }
    }
}

/// A classified lip-sync exposure keyed to an X-sheet frame.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LipSyncExposure {
    pub frame: u32,
    pub phoneme: AnimePhoneme,
    pub confidence: f32,
    pub label: Option<String>,
}

/// Waveform metrics for a single X-sheet frame (for vertical waveform display).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct FrameWaveform {
    pub frame: u32,
    pub peak: f32,
    pub rms: f32,
}

/// Calculate autocorrelation R[k] for k = 0..=order over Hann-windowed samples.
pub fn autocorrelation(samples: &[f32], order: usize) -> Vec<f64> {
    let n = samples.len();
    if n == 0 {
        return vec![0.0; order + 1];
    }

    // Apply Hann window
    let mut windowed = Vec::with_capacity(n);
    for (i, &s) in samples.iter().enumerate() {
        let w = 0.5 * (1.0 - (2.0 * std::f64::consts::PI * (i as f64) / (n as f64)).cos());
        windowed.push((s as f64) * w);
    }

    let mut r = vec![0.0; order + 1];
    for k in 0..=order {
        let mut sum = 0.0;
        for i in 0..(n.saturating_sub(k)) {
            let s1 = windowed.get(i).copied().unwrap_or(0.0);
            let s2 = windowed.get(i + k).copied().unwrap_or(0.0);
            sum += s1 * s2;
        }
        if let Some(slot) = r.get_mut(k) {
            *slot = sum;
        }
    }
    r
}

/// Levinson-Durbin recursion algorithm to compute LPC coefficients from autocorrelation.
pub fn levinson_durbin(r: &[f64], order: usize) -> Option<Vec<f64>> {
    let r0 = r.first().copied()?;
    if r0 < 1e-9 {
        return None;
    }

    let mut a = vec![0.0; order + 1];
    let mut a_prev = vec![0.0; order + 1];
    let mut e = r0;

    for i in 1..=order {
        let mut sum = 0.0;
        for j in 1..i {
            let a_j = a_prev.get(j).copied().unwrap_or(0.0);
            let r_ij = r.get(i - j).copied().unwrap_or(0.0);
            sum += a_j * r_ij;
        }
        let r_i = r.get(i).copied().unwrap_or(0.0);
        let k = (r_i - sum) / e;

        if let Some(slot) = a.get_mut(i) {
            *slot = k;
        }
        for j in 1..i {
            let prev_j = a_prev.get(j).copied().unwrap_or(0.0);
            let prev_conj = a_prev.get(i - j).copied().unwrap_or(0.0);
            if let Some(slot) = a.get_mut(j) {
                *slot = prev_j - k * prev_conj;
            }
        }

        e *= 1.0 - k * k;
        if e < 1e-9 {
            break;
        }
        a_prev.copy_from_slice(&a);
    }

    Some(a)
}

/// Estimate formants (F1, F2 in Hz) from LPC polynomial frequency response.
pub fn estimate_formants_lpc(lpc_coeffs: &[f64], sample_rate: f64) -> (f32, f32) {
    let num_freqs = 256;
    let max_freq = sample_rate / 2.0;
    let mut spectrum = Vec::with_capacity(num_freqs);

    for i in 0..num_freqs {
        let freq = (i as f64) * (max_freq / (num_freqs as f64));
        let omega = 2.0 * std::f64::consts::PI * freq / sample_rate;

        // Evaluate A(e^{j omega}) = 1 - sum_{k=1}^p a_k e^{-j k omega}
        let mut real = 1.0;
        let mut imag = 0.0;
        for (k, &coeff) in lpc_coeffs.iter().enumerate().skip(1) {
            let angle = -(k as f64) * omega;
            real -= coeff * angle.cos();
            imag -= coeff * angle.sin();
        }
        let mag_sq = real * real + imag * imag;
        let response = if mag_sq > 1e-9 {
            1.0 / mag_sq.sqrt()
        } else {
            0.0
        };
        spectrum.push((freq as f32, response));
    }

    // Find spectral peaks
    let mut peaks = Vec::new();
    for i in 1..(spectrum.len().saturating_sub(1)) {
        let prev = spectrum.get(i - 1).map(|p| p.1).unwrap_or(0.0);
        let curr = spectrum.get(i).map(|p| p.1).unwrap_or(0.0);
        let next = spectrum.get(i + 1).map(|p| p.1).unwrap_or(0.0);
        if curr > prev && curr > next && curr > 1.2 {
            if let Some(f) = spectrum.get(i).map(|p| p.0) {
                peaks.push(f);
            }
        }
    }

    let f1 = peaks.first().copied().unwrap_or(500.0);
    let f2 = peaks.get(1).copied().unwrap_or(1500.0);
    (f1, f2)
}

/// Classify speech formants (F1, F2 in Hz) into standard anime mouth shapes.
pub fn classify_formants(f1: f32, f2: f32, rms_energy: f32) -> AnimePhoneme {
    if rms_energy < 0.02 {
        return AnimePhoneme::Closed;
    }

    // Standard acoustic vowel space mapping:
    // A: High F1 (~650-1000 Hz), Mid F2 (~1200-1600 Hz)
    // I: Low F1 (~250-400 Hz), High F2 (~1900-2800 Hz)
    // U: Low F1 (~300-450 Hz), Low F2 (~800-1300 Hz)
    // E: Mid F1 (~500-650 Hz), High F2 (~1800-2400 Hz)
    // O: Mid F1 (~450-600 Hz), Low F2 (~800-1100 Hz)
    if f1 > 650.0 {
        AnimePhoneme::A
    } else if f2 > 1900.0 {
        if f1 < 450.0 {
            AnimePhoneme::I
        } else {
            AnimePhoneme::E
        }
    } else if f1 < 450.0 && f2 < 1300.0 {
        AnimePhoneme::U
    } else {
        AnimePhoneme::O
    }
}

/// Slice dialogue PCM audio into X-sheet frames and compute automated lip-sync exposures.
pub fn analyze_dialogue_lip_sync(
    samples: &[f32],
    sample_rate: u32,
    fps: f32,
) -> Result<Vec<LipSyncExposure>, AudioError> {
    if samples.is_empty() {
        return Err(AudioError::EmptyBuffer);
    }
    if sample_rate < 8000 {
        return Err(AudioError::InvalidSampleRate(sample_rate));
    }
    if fps <= 0.0 {
        return Err(AudioError::InvalidFps(fps));
    }

    let samples_per_frame = ((sample_rate as f32) / fps).round() as usize;
    if samples_per_frame == 0 {
        return Err(AudioError::InvalidFps(fps));
    }

    let total_frames = samples.len().div_ceil(samples_per_frame);
    let mut exposures = Vec::with_capacity(total_frames);

    let lpc_order = 12;

    for frame_idx in 0..total_frames {
        let start = frame_idx.saturating_mul(samples_per_frame);
        let end = (start.saturating_add(samples_per_frame)).min(samples.len());
        let frame_samples = match samples.get(start..end) {
            Some(s) => s,
            None => break,
        };

        // Compute RMS energy
        let mut sum_sq = 0.0f32;
        for &s in frame_samples {
            sum_sq += s * s;
        }
        let rms = if !frame_samples.is_empty() {
            (sum_sq / (frame_samples.len() as f32)).sqrt()
        } else {
            0.0
        };

        let phoneme = if rms < 0.02 {
            AnimePhoneme::Closed
        } else {
            let r = autocorrelation(frame_samples, lpc_order);
            if let Some(a) = levinson_durbin(&r, lpc_order) {
                let (f1, f2) = estimate_formants_lpc(&a, sample_rate as f64);
                classify_formants(f1, f2, rms)
            } else {
                AnimePhoneme::Closed
            }
        };

        exposures.push(LipSyncExposure {
            frame: (frame_idx as u32).saturating_add(1),
            phoneme,
            confidence: if phoneme == AnimePhoneme::Closed {
                1.0
            } else {
                0.85
            },
            label: Some(phoneme.as_str().into()),
        });
    }

    Ok(exposures)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vowel_formant_classification() {
        assert_eq!(classify_formants(0.0, 0.0, 0.005), AnimePhoneme::Closed);
        assert_eq!(classify_formants(850.0, 1400.0, 0.5), AnimePhoneme::A);
        assert_eq!(classify_formants(300.0, 2400.0, 0.5), AnimePhoneme::I);
        assert_eq!(classify_formants(350.0, 950.0, 0.5), AnimePhoneme::U);
        assert_eq!(classify_formants(550.0, 2100.0, 0.5), AnimePhoneme::E);
        assert_eq!(classify_formants(500.0, 900.0, 0.5), AnimePhoneme::O);
    }

    #[test]
    fn test_autocorrelation_and_levinson() {
        // Simple synthetic 440 Hz sine wave
        let sample_rate = 16000;
        let mut samples = Vec::new();
        for i in 0..640 {
            let t = (i as f32) / (sample_rate as f32);
            samples.push((2.0 * std::f32::consts::PI * 440.0 * t).sin());
        }

        let r = autocorrelation(&samples, 8);
        assert_eq!(r.len(), 9);
        assert!(r[0] > 0.0);

        let lpc = levinson_durbin(&r, 8);
        assert!(lpc.is_some());
        let coeffs = lpc.unwrap_or_default();
        assert_eq!(coeffs.len(), 9);

        let exposures = analyze_dialogue_lip_sync(&samples, sample_rate, 24.0);
        assert!(exposures.is_ok());
        let list = exposures.unwrap_or_default();
        assert!(!list.is_empty());
    }
}
