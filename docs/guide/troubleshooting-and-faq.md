# Troubleshooting, safety and shortcuts

## Common pitfalls and quick fixes

### `render-frame` did not write an image file
`cel_render_frame` evaluates the DAG and returns JSON metadata only (`metadata_only`). Use `cel_render_animation`, `cel_export_exr` or `cel_export_prores` whenever you need pixels on disk.

### Cutout `--runner isnet` or `toonout` says weights are missing
Download `isnetis.onnx` or `birefnet-toonout-fp16.onnx` into `%LOCALAPPDATA%\CelCraft\models\`, or use the default weight-free `foreground-v1` runner.

### MP4 / GIF / ProRes export fails
Install `ffmpeg` and ensure it is on your system `PATH`. PNG sequences and OpenEXR 16F exports work without `ffmpeg`.

### Frame numbers and palette index errors
- X-sheet frame numbers are **1-based** (`frame >= 1`).
- Palette swatch indices are 12-bit (`1..4095`); index `0` is transparent.

### Running workspace tests from source
Tests share process-global `RwLock<Project>` state; run `cargo test --workspace --offline -- --test-threads=1`.

---

## Keyboard and mouse shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + N` | New project |
| `Ctrl + E` | Render animation (PNG / MP4 / GIF) |
| `Ctrl + Shift + P` | Open Command Palette |
| `Ctrl + J` | Toggle local AI Chat Dock |
| `K` / `H` (in X-sheet) | Set Keyframe / Toggle Hold |
| `+` / `-` / `Delete` (in X-sheet) | Extend hold / Reduce hold / Clear cell |
| Middle-mouse drag | Pan stage |
| `Ctrl + Mouse Wheel` | Zoom stage (`0.25x` to `8.0x`) |
| Right-click / Stylus button | Open Stylus Radial HUD |
