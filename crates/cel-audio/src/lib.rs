//! cel-audio: Audio engine, vertical waveform cache, and LPC acoustic lip-sync.
//!
//! Provides CPAL-aligned frame representations and classifies spoken phonemes
//! into standard 5-shape anime mouth tracks (A, I, U, E, O).
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum AudioError {
    #[error("audio sample buffer is empty")]
    EmptyBuffer,
    #[error("invalid sample rate: {0} Hz")]
    InvalidSampleRate(u32),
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

/// Classify speech formants (F1, F2 in Hz) into standard anime mouth shapes.
pub fn classify_formants(f1: f32, f2: f32, rms_energy: f32) -> AnimePhoneme {
    if rms_energy < 0.02 {
        return AnimePhoneme::Closed;
    }

    // Standard acoustic vowel space mapping:
    // A: High F1 (~700-1000 Hz), Mid F2 (~1200-1600 Hz)
    // I: Low F1 (~250-400 Hz), High F2 (~2000-2800 Hz)
    // U: Low F1 (~300-450 Hz), Low F2 (~800-1200 Hz)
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
}
