# X-sheet, multi-shot and lip-sync audio

Time your drawings on a classical vertical Exposure Sheet (X-sheet), manage multiple shots in one `.celcraft` file, and drive anime mouth charts automatically from dialogue WAV files.

## X-sheet timing controls

- Click any cell in the Exposure Sheet (`Col_A`, `Dialogue`, etc.) and use keyboard timing controls:
  - **`K`**: set Keyframe
  - **`H`**: toggle Hold
  - **`+` / `-`**: extend or reduce hold length
  - **`Delete`**: clear cell
  - **`NewDrawing`**: create a fresh level frame
- Frames in CelCraft are **1-based** (`frame >= 1`).
- Use `cel_cas_index` to compute BLAKE3 content hashes across project canvases and spot duplicate held cels.

## Multi-shot management

Add, rename and switch shots (`Shot 01` default) within one `.celcraft` project, and batch-render multiple shots cleanly.

## Audio playback and LPC lip-sync

- **CPAL audio playback**: load dialogue WAV files from the native file dialog, view extracted WAV waveform peaks, and scrub/seek audio in lockstep with the timeline.
- **WAV-to-X-sheet lip-sync (`cel-audio`)**: Levinson-Durbin LPC formant analysis maps spoken dialogue onto a 5-shape anime mouth track (`A / I / U / E / O`) directly into the `Dialogue` X-sheet column. Match `--fps` to your project frame rate (e.g. `24.0`).
- **Muxed delivery**: `render-animation` automatically muxes project dialogue WAV into `animation_dialogue.mp4`.
