---
name: celcraft-lipsync
description: Dialogue WAV waveform analysis, Levinson-Durbin LPC 5-shape anime lip-sync, and X-Sheet exposure mapping in CelCraft.
---

# CelCraft Audio & Lip-Sync Pipeline

Use this skill when generating, inspecting, or mapping dialogue audio to anime mouth shapes (`A/I/U/E/O`) on the CelCraft X-Sheet.

## 1. Synthetic Demo Audio & Playback

- Generate a 16 kHz speech-like test WAV: `cel_write_demo_wav` (`path`, `seconds`)
- Play a WAV through the default CPAL output device: `cel_play_audio` (`path`)
- Stop active CPAL playback: `cel_stop_audio`

## 2. Waveform & LPC Lip-Sync Analysis

- Extract timeline waveform peaks from a WAV: `cel_audio_waveform` (`path`, `buckets`)
- Run synthetic LPC formant estimation without a file: `cel_audio_lip_sync` (`sample_rate`, `fps`, `duration_sec`)
- Decode a WAV, run Levinson-Durbin LPC lip-sync, and write `A/I/U/E/O` exposures directly into an X-Sheet column: `cel_audio_lipsync_wav` (`path`, `fps`, `column`)

## 3. Verify X-Sheet Alignment

- Always match `fps` in `cel_audio_lipsync_wav` to your project's playback `fps` (default `24.0`) so mouth shapes align with 1-based timeline frames.
- Inspect the resulting `Dialogue` (or custom) column with `cel_xsheet_get` (`column`).
- Adjust individual mouth holds or clear frames using `cel_xsheet_set_cell` and `cel_xsheet_clear_cell`.
