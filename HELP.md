# CelCraft Help & Workstation Manual

**Version 1.6.0** — Digital ink-and-paint and classical 2D animation workstation in pure, safe Rust.
Designed as a modern, clean-room replacement for OpenToonz and the legacy a well-known Japanese feature studio / Toonz Harlequin toolchain.

---

## 1. What CelCraft Is & Does

CelCraft is a 3-tier Rust animation workstation built on the **ArtCraft** containment architecture:

- **L1 Core Engines (`cel-core`, `cel-tlv`, `cel-dsp`, `cel-audio`, `cel-render`, `cel-cutout`, `cel-ink`)**: Immutable, deterministic domain engines with `#![forbid(unsafe_code)]` everywhere except `cel-ink` (the Windows Ink `WM_POINTER` pressure shim). Zero network sockets.
- **L2 CLI & MCP Server (`cel-mcp`)**: Single native binary serving human/JSON CLI subcommands (`cel-mcp <cmd> --json`) and a pure-stdio MCP `2026-07-28` JSON-RPC server (`cel-mcp mcp`) with 76 tools and bundled skill resources.
- **L3 Desktop Workstation (`cel-ui`)**: Native `eframe`/`egui` 0.37 studio featuring a Stage Viewport, Palette Studio, virtualized Spreadsheet X-Sheet, Stylus Radial HUD, and local-first AI Chat Dock (`Ctrl+J`).

---

## 2. Get Started (5-Step First-Run Tour)

**Fastest look:** open the **Demos** tab and press **Load & Play Demo** on Meadow Kite, Neon Alley Cat or Cockpit Target Lock. Each loads a complete project you can scrub, repaint and render: a background plate, a cel on twos on its own layer (24 drawings, two seconds for Meadow Kite; 12 drawings, one second for the other two), camera keyframes, post-FX and particles.

1. **Launch with Demo State**: Open `cel-ui` (or run `cargo run -p cel-ui`). CelCraft boots in ~72 ms with a 24-frame, 1920x1080 @ 24 fps workspace, default ink/paint palette, and pastoral meadow background.
2. **Create or Seed a Project**: Use **File -> New... (`Ctrl+N`)** for a blank project, or **File -> Seed Preset** (`Pastoral`, `Neo-Tokyo Alley`, `OVA Mecha Cockpit`) to load a deterministic production scene.
3. **Ink & Paint on the Stage**: Select **Pen** (or right-click / stylus button for the Radial HUD) to draw 1-pixel ink contours onto the stage. Switch to **Bucket** to flood-fill enclosed regions with the active Palette Studio swatch.
4. **Time Exposures in the X-Sheet**: Click any cell in the Exposure Sheet (`Col_A`, `Dialogue`, etc.) and press **`K`** (Keyframe), **`H`** (Toggle Hold), **`+`/`-`** (Extend/Reduce hold), or **`Delete`** (Clear). Press **Play** to scrub at project fps.
5. **Render & Export**: Use **File -> Export OpenEXR 16F** or **File -> Export ProRes 4444**, or press **`Ctrl+E`** to render a full PNG/MP4/GIF animation sequence to `Documents\CelCraft\render` (EXR frames and the ProRes master also go under `Documents\CelCraft`). The CLI writes wherever `--out` / `--path` points.

---

## 3. Functions & Core Modules

| Module / Crate | Core Capabilities |
| :--- | :--- |
| **`cel-tlv`** | 32-bit packed dual-channel raster (`12-bit ink \| 12-bit paint \| 8-bit tone`), anti-aliasing aware scanline flood fill, directional autogap barriers, non-destructive quadratic Bézier vector tape, legacy `.tlv` binary decoder. |
| **`cel-dsp`** | Acme/Oxberry 3-peg hole registration and affine bilinear warp, $O(1)$ Summed-Area Table (SAT) Sauvola adaptive binarization for paper pencil scans, block optical flow paint seed propagation. |
| **`cel-audio`** | Levinson-Durbin LPC formant estimation mapping dialogue to 5-shape anime mouth tracks (`A/I/U/E/O`), CPAL worker-thread WAV playback, timeline waveform peak extraction. |
| **`cel-render`** | CPU Evaluator DAG, 2.5D surface normal map synthesis from Euclidean Distance Transforms with rim lighting, multiplane 3D camera parallax & bokeh, 16-bit float OpenEXR export, ProRes 4444 (`yuva444p10le`) FFmpeg stdin pipe, Dx12 compute over-blend & parallax with CPU parity fallback. |
| **`cel-cutout`** | Character figure masking from stills via `foreground-v1` (corner-color mask), `isnet` (SkyTNT ISNet ONNX), and `toonout` (BiRefNet ToonOut ONNX with DirectML), plus 1-pixel contour tracing. |
| **`cel-core`** | Document AST (`Project`, `Shot`, `Plate`, `CharacterMatte`), `.celcraft` base64-RLE persistence, `.tnz` import/export, `XSheet` matrix, BLAKE3 canvas content-addressing, and universal `Command::dispatch` bus. |

---

## 4. Usage (GUI, CLI & MCP)

### Desktop GUI (`cel-ui`)
- **Top Menu Bar**: 8-menu Bookend Standard (`File`, `Edit`, `View`, `Insert`, `Modify`, `Commands`, `Window`, `Help`) with `switch_on_hover` navigation.
- **Command Palette (`Ctrl+Shift+P`)**: Fuzzy-search and execute engine commands, tool selections, and presets.
- **Local AI Chat Dock (`Ctrl+J`)**: Offline studio assistant for inspecting project state, browsing bundled skills, and generating CLI/MCP snippets.
- **Headless Smoke Check**: `cargo run -p cel-ui -- --smoke` verifies command dispatch and tofu-free UI labels without opening a window.

### CLI (`cel-mcp <subcommand> --json`)
```powershell
# Inspect engine health and memory metrics
cel-mcp status --json

# Seed a preset, draw ink, fill paint, and save
cel-mcp demo-scene --preset pastoral --json

# Bundled demos: a painted plate + an ink-and-paint cel on twos, with camera and post-FX
cel-mcp list-demos --json
cel-mcp load-demo --demo alley-cat --save demo-output/alley-cat.celcraft --json
cel-mcp render-animation --demo cockpit-lock --out demo-output/demos/cockpit-lock --json
cel-mcp draw-stroke --frame 1 --x0 100 --y0 100 --x1 240 --y1 100 --ink-style 1 --save shot01.celcraft --json
cel-mcp paint-fill --frame 1 --x 150 --y 120 --paint-style 2 --json

# Generate demo dialogue WAV and write LPC lip-sync to X-Sheet
cel-mcp write-demo-wav --path demo-output/dialogue.wav --seconds 2.0 --json
cel-mcp audio-lipsync-wav --path demo-output/dialogue.wav --fps 24 --column Dialogue --json

# Render real PNG frames + MP4/GIF (requires ffmpeg on PATH)
cel-mcp render-animation --width 640 --height 360 --frames 48 --fps 24 --out demo-output/render --json
```

### MCP `stdio` Server (`cel-mcp mcp`)
Launch `cel-mcp mcp` over stdio (JSON-RPC `2026-07-28`). Key tool groups:
- **Project & X-Sheet**: `cel_status`, `cel_project_new`, `cel_open_project`, `cel_save_project`, `cel_project_json`, `cel_xsheet_get`, `cel_xsheet_set_cell`, `cel_xsheet_clear_cell`, `cel_cas_index`
- **Ink, Paint & Palette**: `cel_palette_list`, `cel_palette_set`, `cel_palette_isolate_swatch`, `cel_draw_stroke`, `cel_paint_fill`, `cel_flood_fill`, `cel_autogap_bridge`, `cel_vector_tape_add`, `cel_optical_flow_propagate`
- **Scan, Cutout & Legacy**: `cel_peg_align`, `cel_binarize_scan`, `cel_scan_ingest_batch`, `cel_import_plate`, `cel_cutout_character`, `cel_trace_contour`, `cel_import_tnz`, `cel_export_tnz`, `cel_import_tlv`
- **Audio & Render**: `cel_write_demo_wav`, `cel_audio_waveform`, `cel_audio_lip_sync`, `cel_audio_lipsync_wav`, `cel_play_audio`, `cel_stop_audio`, `cel_configure_multiplane_camera`, `cel_normal_map_synthesize`, `cel_stage_preview`, `cel_render_frame`, `cel_render_animation`, `cel_export_exr`, `cel_export_prores`
- **Bundled Skills**: `resources/list`, `resources/read`, and `celcraft_skill_read`

---

## 5. Tips & Tricks

- **Audit Leaks with Isolate Swatch**: Use `Modify -> Isolate Active Swatch (Audit Mode)` or `cel_palette_isolate_swatch` to highlight a single paint index (`1..4095`) and spot pinholes or unclosed ink gaps before rendering.
- **Non-Destructive Fill Containment**: Place quadratic Bézier guides with `cel_vector_tape_add` to close open garment/hair silhouettes without polluting the permanent ink channel.
- **Content-Addressed Deduplication**: Run `cel_cas_index` to compute BLAKE3 hashes across all project canvases and identify identical held cels.
- **Fast Demo Verification**: Run `just demo` or `pwsh -NoProfile -File demo-pipeline.ps1` to exercise the full 19-step pipeline with JSON receipts.
- **Preview vs. Delivery Resolution**: The stage preview renders at `560x315`, while `draw-stroke` and `paint-fill` operate at full project resolution (e.g. `1920x1080`).

---

## 6. Common Pitfalls & Safety

- **`cel_render_frame` is Metadata-Only**: `cel_render_frame` evaluates the DAG and returns JSON (`metadata_only`) without writing pixels. Always use `cel_render_animation`, `cel_export_exr`, or `cel_export_prores` when you need image/video files on disk.
- **1-Based X-Sheet Frames & 12-Bit Swatch Limits**: Timeline frames are **1-based** (`frame >= 1`). Palette indices are 12-bit (`1..4095`); index `0` is reserved for transparent/unpainted.
- **Process-Global State in CLI**: Each `cel-mcp` CLI invocation starts a fresh in-memory project unless you pass `--save` or chain commands inside a persistent `cel-mcp mcp` stdio session.
- **Test Serialization**: Workspace tests share process-global `RwLock<Project>` state; run `cargo test --workspace --offline -- --test-threads=1` to avoid cross-test interference.
- **ONNX Cutout Weights**: `isnet` and `toonout` runners require local model weights (`isnetis.onnx` / `birefnet-toonout-fp16.onnx`) in `%LOCALAPPDATA%\CelCraft\models\`. If absent, use `foreground` (weight-free).
- **Audio Lip-Sync Assumptions**: `cel_audio_lipsync_wav` expects PCM WAV input; match `--fps` to your project frame rate (e.g. `24.0`) so mouth exposures align with X-sheet frames.
- **Zero-Socket & Safe-Rust Guarantee**: CelCraft opens **0 network sockets**. Only `cel-ink` uses `unsafe` for Windows `WM_POINTER` pen pressure; all other crates enforce `#![forbid(unsafe_code)]`.

---

## 7. Planned Extensions

Tracking the remaining milestones from `docs/TIERED_PLAN.md`:
- **Tier 8.6 (In Progress)**: Full GPU/CPU parity for remaining post-process stages (bokeh stays on CPU; Dx12 compute already handles over-blend and multiplane parallax).
- **Tier 8.7–8.9**: Snapshot history browser, full dockable/collapsible side panels (beyond status-line toggles), and interactive timeline scrubbing.
- **Tier 8.12 (Remaining)**: Click-prompted SAM interactive segmentation alongside `foreground-v1`, `isnet`, and `toonout`.

---

## 8. Other Crafts (Storytold Ecosystem)

CelCraft is part of the Pure-Rust Craft workstation family. **Never modify upstream Storytold repos**; use documented file and CLI/MCP handoffs:

| Craft App | Role & Handoff to/from CelCraft |
| :--- | :--- |
| **`filmcraft`** | Non-linear video & audio editor. Receives CelCraft's rendered **OpenEXR 16F** sequences and **ProRes 4444** `.mov` masters for final editorial cut and grading. |
| **`photocraft`** | Raster image editor & retouching suite. Supplies cleaned background plates (`.png`) imported via `cel_import_plate` or `cel_cutout_character`. |
| **`cadcraft`** | 2D/3D technical drafting workstation. Produces perspective grids and mechanical reference plates for mecha/architectural layouts. |
| **`deckcraft`** | Presentation & storyboard deck studio. Exports pitch/animatic frames and receives rendered CelCraft stills. |
| **`gaincraft`** | Audio & DSP workstation. Prepares clean dialogue WAV stems for `cel_audio_lipsync_wav` and `cel_audio_waveform`. |
| **`assetcraft`** | 3D/2D asset & texture manager. Catalogs `.celcraft` projects, `.tlv`/`.tnz` levels, and exported EXR/ProRes deliverables. |
