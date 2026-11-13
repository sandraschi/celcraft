//! Waveform peak cache for timeline display.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// One bucket of the waveform cache: absolute peak and RMS.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WavePeak {
    pub peak: f32,
    pub rms: f32,
}

/// Reduce samples to `buckets` peak/RMS pairs.
///
/// An empty input or zero bucket count yields an empty vector.
pub fn peaks(samples: &[f32], buckets: usize) -> Vec<WavePeak> {
    if samples.is_empty() || buckets == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(buckets);
    for b in 0..buckets {
        let start = samples.len().saturating_mul(b) / buckets;
        let end = samples.len().saturating_mul(b + 1) / buckets;
        let slice = samples.get(start..end).unwrap_or(&[]);
        let mut peak = 0.0f32;
        let mut sum_sq = 0.0f64;
        for &s in slice {
            let a = s.abs();
            if a > peak {
                peak = a;
            }
            sum_sq += (s as f64) * (s as f64);
        }
        let rms = if slice.is_empty() {
            0.0
        } else {
            (sum_sq / slice.len() as f64).sqrt() as f32
        };
        out.push(WavePeak { peak, rms });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peaks_shapes_match_buckets() {
        let samples: Vec<f32> = (0..1000).map(|i| ((i as f32) * 0.1).sin()).collect();
        let p = peaks(&samples, 25);
        assert_eq!(p.len(), 25);
        assert!(p.iter().all(|w| w.peak >= 0.0 && w.peak <= 1.01));
        assert!(peaks(&[], 10).is_empty());
        assert!(peaks(&samples, 0).is_empty());
    }
}
