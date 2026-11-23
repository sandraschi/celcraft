//! CPAL playback worker.
//!
//! The audio stream lives on a dedicated thread so no `!Send` device handle
//! crosses the command bus. `play`/`stop` post messages to that worker.
#![forbid(unsafe_code)]

use crate::AudioError;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, OnceLock};

static PLAYING: AtomicBool = AtomicBool::new(false);
static TX: OnceLock<Option<Sender<Cmd>>> = OnceLock::new();

enum Cmd {
    Play(Vec<f32>, u32),
    Stop,
}

fn worker_sender() -> Result<&'static Sender<Cmd>, AudioError> {
    match TX.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Cmd>();
        match std::thread::Builder::new()
            .name("celcraft-audio".into())
            .spawn(move || worker(rx))
        {
            Ok(_) => Some(tx),
            Err(_) => None,
        }
    }) {
        Some(tx) => Ok(tx),
        None => Err(AudioError::DeviceUnavailable(
            "could not start audio worker thread".into(),
        )),
    }
}

fn worker(rx: mpsc::Receiver<Cmd>) {
    let host = cpal::default_host();
    let mut stream: Option<cpal::Stream> = None;
    while let Ok(cmd) = rx.recv() {
        match cmd {
            Cmd::Play(samples, rate) => {
                let _ = stream.take();
                PLAYING.store(false, Ordering::Relaxed);
                if let Ok(s) = build_stream(&host, samples, rate) {
                    if s.play().is_ok() {
                        PLAYING.store(true, Ordering::Relaxed);
                        stream = Some(s);
                    }
                }
            }
            Cmd::Stop => {
                let _ = stream.take();
                PLAYING.store(false, Ordering::Relaxed);
            }
        }
    }
}

fn build_stream(
    host: &cpal::Host,
    samples: Vec<f32>,
    sample_rate: u32,
) -> Result<cpal::Stream, AudioError> {
    let device = host
        .default_output_device()
        .ok_or_else(|| AudioError::DeviceUnavailable("no default output device".into()))?;
    let supported = device
        .default_output_config()
        .map_err(|e| AudioError::DeviceUnavailable(e.to_string()))?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let out_rate = config.sample_rate.0;
    let channels = config.channels.max(1) as usize;

    let data = Arc::new(resample_linear(&samples, sample_rate, out_rate));
    let cursor = Arc::new(AtomicUsize::new(0));
    let total = data.len();

    let data_cb = Arc::clone(&data);
    let cur_cb = Arc::clone(&cursor);
    let on_error = move |_e: cpal::StreamError| {
        PLAYING.store(false, Ordering::Relaxed);
    };

    let stream = match format {
        cpal::SampleFormat::F32 => device
            .build_output_stream(
                &config,
                move |out: &mut [f32], _| {
                    let mut pos = cur_cb.load(Ordering::Relaxed);
                    for frame in out.chunks_mut(channels) {
                        let v = data_cb.get(pos).copied().unwrap_or(0.0);
                        pos += 1;
                        for s in frame {
                            *s = v;
                        }
                    }
                    cur_cb.store(pos, Ordering::Relaxed);
                    if pos >= total {
                        PLAYING.store(false, Ordering::Relaxed);
                    }
                },
                on_error,
                None,
            )
            .map_err(|e| AudioError::PlaybackFailed(e.to_string()))?,
        cpal::SampleFormat::I16 => device
            .build_output_stream(
                &config,
                move |out: &mut [i16], _| {
                    let mut pos = cur_cb.load(Ordering::Relaxed);
                    for frame in out.chunks_mut(channels) {
                        let v = data_cb.get(pos).copied().unwrap_or(0.0).clamp(-1.0, 1.0);
                        pos += 1;
                        let q = (v * 32767.0).round() as i16;
                        for s in frame {
                            *s = q;
                        }
                    }
                    cur_cb.store(pos, Ordering::Relaxed);
                    if pos >= total {
                        PLAYING.store(false, Ordering::Relaxed);
                    }
                },
                on_error,
                None,
            )
            .map_err(|e| AudioError::PlaybackFailed(e.to_string()))?,
        cpal::SampleFormat::U16 => device
            .build_output_stream(
                &config,
                move |out: &mut [u16], _| {
                    let mut pos = cur_cb.load(Ordering::Relaxed);
                    for frame in out.chunks_mut(channels) {
                        let v = data_cb.get(pos).copied().unwrap_or(0.0).clamp(-1.0, 1.0);
                        pos += 1;
                        let q = ((v * 0.5 + 0.5) * 65535.0).round() as u16;
                        for s in frame {
                            *s = q;
                        }
                    }
                    cur_cb.store(pos, Ordering::Relaxed);
                    if pos >= total {
                        PLAYING.store(false, Ordering::Relaxed);
                    }
                },
                on_error,
                None,
            )
            .map_err(|e| AudioError::PlaybackFailed(e.to_string()))?,
        other => {
            return Err(AudioError::DeviceUnavailable(format!(
                "unsupported output sample format: {other:?}"
            )));
        }
    };

    Ok(stream)
}

fn resample_linear(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    if samples.is_empty() || from == 0 || from == to {
        return samples.to_vec();
    }
    let ratio = to as f64 / from as f64;
    let out_len = ((samples.len() as f64) * ratio).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src = i as f64 / ratio;
        let i0 = src.floor() as usize;
        let frac = (src - i0 as f64) as f32;
        let a = samples.get(i0).copied().unwrap_or(0.0);
        let b = samples.get(i0 + 1).copied().unwrap_or(a);
        out.push(a + (b - a) * frac);
    }
    out
}

/// Sample index of a 1-based timeline frame.
pub fn frame_sample(frame: u32, fps: f32, sample_rate: u32) -> usize {
    if fps <= 0.0 || sample_rate == 0 {
        return 0;
    }
    let seconds = frame.saturating_sub(1) as f32 / fps;
    (seconds * sample_rate as f32).round().max(0.0) as usize
}

/// Start playing mono samples at `sample_rate`. Replaces any current playback.
pub fn play(samples: Vec<f32>, sample_rate: u32) -> Result<(), AudioError> {
    if samples.is_empty() {
        return Err(AudioError::EmptyBuffer);
    }
    worker_sender()?
        .send(Cmd::Play(samples, sample_rate))
        .map_err(|_| AudioError::DeviceUnavailable("audio worker stopped".into()))
}

/// Play from a sample index through the end of the buffer.
pub fn play_from(samples: Vec<f32>, sample_rate: u32, start: usize) -> Result<(), AudioError> {
    if samples.is_empty() {
        return Err(AudioError::EmptyBuffer);
    }
    let start = start.min(samples.len().saturating_sub(1));
    play(samples[start..].to_vec(), sample_rate)
}

/// Play a short window at `start` with a 32-sample fade so a scrub does not click.
pub fn scrub(samples: Vec<f32>, sample_rate: u32, start: usize) -> Result<(), AudioError> {
    if samples.is_empty() {
        return Err(AudioError::EmptyBuffer);
    }
    let start = start.min(samples.len().saturating_sub(1));
    let window = (sample_rate as usize / 12).max(32);
    let end = (start.saturating_add(window)).min(samples.len());
    let mut slice = samples[start..end].to_vec();
    fade_edges(&mut slice, 32);
    play(slice, sample_rate)
}

fn fade_edges(samples: &mut [f32], fade: usize) {
    let len = samples.len();
    let fade = fade.min(len / 2);
    for (index, sample) in samples.iter_mut().enumerate() {
        let edge = if index < fade {
            index as f32 / fade.max(1) as f32
        } else if index + fade >= len {
            (len - index) as f32 / fade.max(1) as f32
        } else {
            1.0
        };
        *sample *= edge.clamp(0.0, 1.0);
    }
}

/// Stop playback and drop the active stream.
pub fn stop() -> Result<(), AudioError> {
    worker_sender()?
        .send(Cmd::Stop)
        .map_err(|_| AudioError::DeviceUnavailable("audio worker stopped".into()))
}

/// Whether the worker currently holds a playing stream.
pub fn is_playing() -> bool {
    PLAYING.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resampling_preserves_duration_roughly() {
        let input = vec![0.0f32; 16_000];
        let out = resample_linear(&input, 16_000, 48_000);
        assert!((out.len() as i64 - 48_000).abs() < 4);
        let same = resample_linear(&input, 16_000, 16_000);
        assert_eq!(same.len(), input.len());
    }

    #[test]
    fn frame_sample_is_zero_on_frame_one() {
        assert_eq!(frame_sample(1, 24.0, 16_000), 0);
        assert_eq!(frame_sample(25, 24.0, 16_000), 16_000);
        assert_eq!(frame_sample(3, 0.0, 16_000), 0);
    }
}
