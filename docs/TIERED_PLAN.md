# CelCraft - Tiered Execution Plan (Tiers 1-8)

**Document Version:** 1.6.0
**Date:** 2026-11-13
**Status:** Active
**Execution Model:** 8-Tier ArtCraft Incremental Delivery
**Fleet Standard:** [`standards/rust-artcraft/CONTAINMENT_AND_CRATES.md`](../../standards/rust-artcraft/CONTAINMENT_AND_CRATES.md) section 1 Layer 4

---

## 1. Overview of Tiered Methodology

Following the fleet's **Pure-Rust ArtCraft Containment Standard**, CelCraft avoids giant, unverified monolithic builds. Instead, it advances through eight explicit, verifiable tiers where each tier delivers functional, tested, zero-panic Rust code.

```text
[ Tier 1: Core Harness & Deterministic Oracles ]  --> v0.1.0
      |
      v
[ Tier 2: Real Geometry, Fill & Binarization ]    --> v0.2.0
      |
      v
[ Tier 3: Render DAG & Audio Lip-Sync ]          --> v0.3.0
      |
      v
[ Tier 4: Desktop Workstation UI & Packaging ]    --> v1.0.0
      |
      v
[ Tier 5: Studio Interop, Ingest & 3D Camera ]    --> v1.1.0
      |
      v
[ Tier 6: Persistence & Paint ]                   --> v1.4.0
      |
      v
[ Tier 7: Audio & Master Delivery ]               --> v1.5.2
      |
      v
[ Tier 8: Scene workstation, then GPU ]            --> v1.6.0 (8.1-8.5)
```

---

## 2. Tier Breakdown & Milestone Gates

### Tier 1: Core Harness, Bitfield Canvas & Deterministic Oracles (`v0.1.0`)
*Focus: Crate workspace boundaries, lint gates, 32-bit packed pixel format, AST/X-Sheet models, Command bus dispatch, CLI/MCP stdio driver, and deterministic demo oracles.*

- [x] **Milestone 1.1: Workspace & Containment Setup**
  - Initialize Cargo virtual workspace with 7 member crates (`cel-core`, `cel-tlv`, `cel-dsp`, `cel-render`, `cel-audio`, `cel-mcp`, `cel-ui`).
  - Configure root `Cargo.toml` with `resolver = "2"` and strict clippy deny walls: `unwrap_used`, `expect_used`, `panic`, `unimplemented`, `todo`.
  - Add `justfile` for `check`, `test`, `fmt-check`, `clippy`, and `run-mcp`.
  - Add root `AGENTS.md` with Fleet Context block.
- [x] **Milestone 1.2: Dual-Channel Pixel Engine (`cel-tlv`)**
  - Implement `PackedPixel` (32-bit bitfield: `ink_style` 12b, `paint_style` 12b, `ink_tone` 8b, `flags` 4b).
  - Implement ink-over-paint linear blending equation with dynamic palette lookup.
  - Implement `TlvCanvas` raster buffer with safe bounded pixel access.
- [x] **Milestone 1.3: Core Document, Palette & Matrix (`cel-core`)**
  - Define `Palette` with up to 4095 RGBA swatches.
  - Define `XSheet` exposure matrix (frames $\times$ columns) with holds and keyframes.
  - Define universal `Command` enum and async `dispatch(cmd)` dispatcher.
  - Provide deterministic `Demo` scenes (e.g., Ghibli pastoral test, Cyberpunk neon test, Retro 80s OVA test).
- [x] **Milestone 1.4: Headless CLI & MCP Stdio Server (`cel-mcp`)**
  - Implement `clap` CLI with `--json` output across all commands (`status`, `project-new`, `palette-list`, `palette-set`, `xsheet-get`, `xsheet-set-cell`, `canvas-info`, `demo-scene`).
  - Implement pure-stdio JSON-RPC MCP 2026-07-28 server over `dispatch()`.
  - Ensure zero log pollution on `stdout` (`eprintln!` on `stderr` only).
- [x] **Milestone 1.5: UI Shell & Parity Baseline (`cel-ui`)**
  - Implement minimal `eframe`/`egui` workstation shell calling `cel_core::dispatch` in-process.
  - Provide headless `--smoke` run flag for automated testing.
- **Tier 1 Verification Gate:**
  - `cargo check --workspace` clean.
  - `cargo test --workspace` all tests green.
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings` zero warnings.
  - `cargo fmt --all --check` clean.
  - MCP stdio probe (`initialize`, `tools/list`, `tools/call`) passes with valid JSON-RPC stdout.

---

### Tier 2: Real Geometry, Directional Autogap & DSP Binarization (`v0.2.0`)
*Focus: Scanline flood fill engine, tangent autogap containment, Acme/Oxberry computer vision registration, and Sauvola adaptive binarization with Integral Images.*

- [x] **Milestone 2.1: Directional Autogap Containment Engine (`cel-tlv`)**
  - Topological skeleton extraction and endpoint backtracking ($k=5$).
  - Tangent departure vector $\vec{v}_{\text{dep}}$ calculation and cone projection validation.
  - Virtual 1-bit Bresenham barrier mask generation.
- [x] **Milestone 2.2: Scanline Flood Fill Engine (`cel-tlv`)**
  - Queue-based SIMD scanline fill algorithm.
  - Ink-edge coverage bleed (`ink_tone < 180`) and barrier halt rules.
  - Dynamic Vector Tape Bezier segment rasterization into barrier masks.
- [x] **Milestone 2.3: GTS Scan Alignment & Peg Registration (`cel-dsp`)**
  - Acme/Oxberry peg hole contour detection (center circle moments + outer slot aspect ratios).
  - Rigid affine registration matrix calculation and backward bilinear warping.
- [x] **Milestone 2.4: Sauvola Adaptive Binarization (`cel-dsp`)**
  - Summed-Area Table (SAT / Integral Image) calculation in $O(1)$ constant time per pixel.
  - Local thresholding $T(x,y) = m(x,y) \cdot [1 + k \cdot (\frac{s(x,y)}{R} - 1)]$.
- **Tier 2 Verification Gate:**
  - Synthetic and scanned cel image fixtures verify $< 0.1 \text{ px}$ peg registration precision.
  - Unclosed line drawings fill without leakage under autogap criteria.
  - Binarization matches reference Sauvola outputs at $> 60 \text{ Mpx/sec}$.

---

### Tier 3: GPU Render DAG, Optical Flow & Audio Lip-Sync (`v0.3.0`)
*Focus: Evaluator DAG in wgpu, 2.5D normal map synthesis, OpenEXR 16F export, Apple ProRes FFmpeg pipe, optical flow propagation, and CPAL LPC lip-sync.*

- [x] **Milestone 3.1: wgpu Evaluator DAG & Shader Pipeline (`cel-render`)**
  - Node graph evaluation: Level composites, palette LUT resolution, camera parallax transforms.
  - WGSL compute shaders for real-time 4K rendering.
- [x] **Milestone 3.2: 2.5D Normal Map Synthesis (`cel-render`)**
  - Euclidean Distance Transform (EDT) and Sobel gradient field on filled paint regions.
  - Dynamic unit normal generation for 3D rim lighting and ambient occlusion.
- [x] **Milestone 3.3: High-End Feature Film Export (`cel-render`)**
  - Pure-Rust OpenEXR 16-bit float ZIP compression via `exr` crate.
  - High-throughput uncompressed 10-bit raw (`yuva444p10le`) streaming to FFmpeg for Apple ProRes 4444.
- [x] **Milestone 3.4: Audio Engine & LPC Lip-Sync (`cel-audio`)**
  - CPAL sample-accurate playback and Hann-windowed scrub micro-bursts.
  - Linear Predictive Coding (LPC) formant tracks ($F_1, F_2$) and Zero Crossing Rate (ZCR).
  - Automated exposure insertion for 5 standard anime mouth shapes (A, I, U, E, O).
- [x] **Milestone 3.5: Optical Flow Palette Propagation (`cel-dsp`)**
  - Dense motion vector estimation between keyframes for automatic fill propagation.
- **Tier 3 Verification Gate:**
  - Bit-exact OpenEXR frame export verified against reference viewers.
  - Sample dialogue audio produces correct anime mouth shape exposures on X-sheet.
  - Normal map shader renders 60 FPS rim lighting over 2D cels.

---

### Tier 4: Desktop Workstation UI, Parity & Production Packaging (`v1.0.0`)
*Focus: Full egui workstation experience, spreadsheet X-sheet ergonomics, stylus radial HUD, egui_kittest snapshot regression suite, and NSIS installer.*

- [x] **Milestone 4.1: Spreadsheet Exposure Sheet (`cel-ui`)**
  - Virtualized spreadsheet grid handling thousands of frames and hundreds of columns.
  - Non-modal hotkeys: `+`/`-` duration hold, `K` keyframe, `H` hold, `Delete` clear exposure.
  - Ruler-integrated onion skinning handles with asymmetrical forward/backward ghosting.
- [x] **Milestone 4.2: Stage Viewport & Tooling (`cel-ui`)**
  - Low-latency canvas viewport with smooth pan/zoom and high-DPI stylus support.
  - Stylus Radial HUD: Non-modal tool selector under pen tip.
  - Palette Studio: Real-time swatch recoloring, "Isolate Swatch" debug mode.
- [x] **Milestone 4.3: Visual Regression & Snapshot Testing**
  - `egui_kittest` golden PNG widget snapshots in `cargo test`.
  - Tofu (`o`) glyph guard scanning source code for missing font characters.
- [x] **Milestone 4.4: Installer & Release Packaging**
  - Hand-written current-user NSIS installer (`installer/installer.nsi`) without admin UAC requirements.
  - Benchmark matrix (cold boot, memory footprint, binary size) documented in `README.md`.
- **Tier 4 Verification Gate:**
  - Full end-to-end user workflow (scan cel $\to$ align $\to$ ink $\to$ autogap fill $\to$ X-sheet expose $\to$ lip-sync $\to$ render OpenEXR) executed cleanly without external tools.
  - All 6 merge gates green.

---

### Tier 5: Studio Interoperability, Legacy Migration & 3D Multiplane Camera (`v1.1.0`)
*Focus: Legacy OpenToonz binary level and palette decoder (`.tlv`), `.tnz` scene tree migration, 3D multiplane camera rig with depth-of-field bokeh, automated scanner ingestion directory daemon, and layered format ingestion.*

- [x] **Milestone 5.1: Legacy OpenToonz Binary Level & Palette Decoder (`cel-tlv`, `cel-core`)**
  - Binary parser for `.tlv` / `.pli` headers, color palette chunks (`TPalette`), and RLE run-length pixel streams into `PackedPixel` buffers.
  - Round-trip fidelity validation against reference Toonz levels.
- [x] **Milestone 5.2: OpenToonz `.tnz` Scene Tree Migration (`cel-core`)**
  - Robust XML/tab-delimited parser for `.tnz` scene files, reconstructing project settings, X-sheet column hierarchies, peg associations, and cell exposures.
- [x] **Milestone 5.3: 3D Multiplane Camera Rig & Depth-of-Field (`cel-render`, `cel-ui`)**
  - Multiplane camera math: 3D position $(x, y, z)$, field-of-view, keyframed pan/tilt/zoom with ease curves.
  - Per-level $z$-depth plane positioning with perspective projection and synthetic depth-of-field (DoF) convolution blur.
- [x] **Milestone 5.4: Automated Scanner Directory Watcher (`cel-mcp`, `cel-dsp`)**
  - Headless batch watcher daemon monitoring incoming scan folders.
  - Auto-invokes Acme/Oxberry peg hole registration, executes $O(1)$ Sauvola binarization, and packs results into sequential level frames.
- [x] **Milestone 5.5: Multi-layer Image & Cel Ingest (`cel-core`, `cel-tlv`)**
  - Multi-layer slice/layer importer parsing transparent layered frames into level columns with automatic ink/paint separation.
- [x] **Milestone 5.6: Command Dispatch, CLI, MCP & UI Integration**
  - Expose `ImportTnz`, `ImportTlv`, `ConfigureCamera`, `IngestScanBatch` variants on `Command::dispatch`.
  - Add CLI subcommands with `--json` output and matching MCP stdio tool schemas.
  - Add camera and multiplane viewport controls to `cel-ui`.
- **Tier 5 Verification Gate:**
  - Automated ingest of synthetic `.tnz` and `.tlv` assets verifying bit-exact frame and palette reproduction.
  - Multiplane camera renders foreground/background parallax with depth-of-field blur.
  - Headless scan batch watcher processes 10 frames in $< 500 \text{ ms}$.
  - All workspace tests and clippy gates green.

---

### Tier 6: Persistence & Paint (`v1.4.0`)
*Focus: a project file format, real ink painting, undo/redo, and making the desktop UI's file/edit actions genuine.*

- [x] **Milestone 6.1: Project file format (`cel-core`, `cel-mcp`)**
  - `SaveProject` / `OpenProject` / `ProjectJson` / `LoadProjectJson` commands; `.celcraft` JSON round-trips palette, X-sheet, and paint layers.
  - CLI `save-project` / `open-project`; MCP `cel_save_project` / `cel_open_project` / `cel_project_json`.
- [x] **Milestone 6.2: Ink painting (`cel-core`, `cel-mcp`, `cel-ui`)**
  - `DrawStroke` command writes a straight ink stroke into a frame's `paint_<frame>` canvas at project resolution.
  - CLI `draw-stroke`; MCP `cel_draw_stroke`; Pen tool in the Stage previews and dispatches each segment.
- [x] **Milestone 6.3: Undo / redo (`cel-ui`)**
  - Project JSON + preview canvas snapshots, 20 deep; Ctrl+Z / Ctrl+Y and Edit menu.
- [x] **Milestone 6.4: X-sheet writes (`cel-ui`)**
  - Grid cell clicks, the Modify menu, and `K` / `H` / `+` / `-` / `Delete` dispatch `XSheetSetCell` / `XSheetClearCell`.
- [x] **Milestone 6.5: UI export (`cel-ui`)**
  - File > Render Animation writes PNG + MP4/GIF to `demo-output/ui-render`.
- **Tier 6 Verification Gate:**
  - Save/open round-trip test passes (palette + X-sheet + paint canvas count preserved).
  - Draw-stroke test creates `paint_<frame>` at project resolution.
  - Workspace tests, clippy `-D warnings`, and fmt all green; smoke test green.

**Known limitation carried forward:** Open Project rebuilds the stage preview from the character cel (Tier 8.2). Tape, Picker, and Eraser on the Stage only change the tool label. The Window menu does not hide panels.

---

### Tier 7: Audio & Master Delivery (`v1.5.2`)
*Focus: full parity with the Toonz/OpenToonz delivery pipeline. These are required features, not optional extras.*

- [x] **Milestone 7.1: CPAL playback engine (`cel-audio`)**
  - Play/stop on a dedicated worker thread (device handle never crosses the command bus), linear resampling to the device rate, f32/i16/u16 output formats.
  - Jog/shuttle scrubbing moved to Tier 8 (deferred, not dropped).
- [x] **Milestone 7.2: Waveform cache (`cel-audio`, `cel-ui`)**
  - Peak/RMS buckets; timeline overlay drawn from `AudioWaveform` output.
- [x] **Milestone 7.3: ProRes 4444 streaming (`cel-render`, `cel-mcp`)**
  - FFmpeg stdin pipe carries `yuva444p10le` frames with no temp writes.
  - Verified: 120-frame / 5 s ProRes master with a valid moov atom (ffprobe).
- [x] **Milestone 7.4: OpenEXR write command (`cel-render`, `cel-core`)**
  - `export-exr` wired through the command bus, CLI, MCP and UI.
  - Verified: 3.1 MB 16F master frame at 640x360.
- [x] **Milestone 7.5: BLAKE3 content-addressable storage (`cel-core`)**
  - `cas-index` hashes every canvas and reports duplicate groups.
  - Verified: two identical stroke canvases collapse to one unique hash.
- [x] **Milestone 7.6: Dialogue ingest in the workstation**
  - Import/generate a WAV, run LPC lip-sync, insert A/I/U/E/O exposures into the X-sheet.
  - Verified: 120 exposures written into the `Dialogue` column for the 5 s short.
- [x] **Milestone 7.7: Delivery hardening (`v1.5.1`)**
  - Found by rendering a 120-frame short: an undrained FFmpeg stderr pipe deadlocked the encoder once the log buffer filled. 24-frame exports passed by luck; long ones wrote a moov-less `.mov`.
  - Fix: stderr drained on a thread, tail surfaced on failure. Long-sequence ProRes verified.
- [x] **Milestone 7.8: Workstation completeness (`v1.5.2`)**
  - Every menu entry dispatches: fixture-backed TNZ/TLV import, engine-backed Cut/Copy/Paste/Select All, dispatching command palette, working `Ctrl+N/S/E/0` and `Ctrl+X/C/V/A`.
  - Detailed Help: versioned About, accurate shortcut sheet, corrected docs blurbs, complete crate credits.
- [x] **Milestone 7.9: Asset and fixture baseline (`v1.5.2`)**
  - Deterministic `assets/fixtures/sample.tnz` and `sample.tlv`, both imported through the engine.
  - Three fal.ai anime reference plates (Ghibli meadow, Neo-Tokyo alley, OVA cockpit); key in the OS keychain, never in the repo. $0.60 of a $5.00 budget.
- [x] **Milestone 7.10: First short film**
  - `demo-output/short/`: 120 PNG frames, `short_with_dialogue.mp4` (h264 + AAC, 5.000 s), `lipsync.json`, ProRes master, EXR master frame.

**Tier 7 Verification Gate:** a project with a WAV plays it (fire-and-forget), shows waveform peaks, writes lip-sync exposures, exports ProRes 4444 through the pipe, writes a valid EXR, and deduplicates identical frames by hash.

**Evidence recorded 2026-11-13:** `cel-mcp status` reports Tier 7 at v1.5.2; MCP advertises 37 tools; ffprobe confirms the 120-frame ProRes master; `--smoke` is green through Tier 7; 36 workspace tests pass with clippy `-D warnings` and fmt clean.

---

### Tier 8: Scene workstation, then GPU (8.1-8.5 in v1.6.0)
*Focus: file I/O and a real cel first. GPU, snapshots, docking, and scrub follow.*

- [x] **Milestone 8.1: Native file dialog (`cel-ui`)**
  - `rfd` save/open. Open Recent lists up to 8 paths from `demo-output/recent-projects.txt`.
  - `Ctrl+S` still writes the current path. `Ctrl+O` opens the dialog.
- [x] **Milestone 8.2: Rebuild preview paint from an opened project (`cel-ui`)**
  - `StagePreview` loads the character cel into the 560x315 stage. Bin sampling keeps ink that would otherwise fall between nearest-neighbor samples.
- [x] **Milestone 8.3: Compact project format (`cel-core`)**
  - Canvases serialize as base64 RLE. Legacy files with a `pixels` array still deserialize.
- [x] **Milestone 8.4: Layer system and separate paint channel (`cel-core`, `cel-ui`)**
  - Pen writes ink as 1-pixel links between pointer samples (a curve is that chain; width stays 1 pixel). On Windows, `cel-ink` maps `WM_POINTER` pressure from any active digitizer to ink coverage. A mouse or a capacitive screen stays solid. Bucket fills the paint channel (`PaintFill`). The stage composites plate, then cel, over the procedural meadow where the plate is transparent.
- [x] **Milestone 8.5: Scene and character system (`cel-core`, `cel-ui`)**
  - `ImportPlate` stores a PNG plate, long edge at most 640, as RLE.
  - Character cels are `paint_<level frame>`. A `Col_A` hold shows that drawing.
  - Projects carry one shot, `Shot 01` (frame range, character column, background column). There is no multi-shot editor yet.
- [ ] **Milestone 8.6: wgpu compute evaluator DAG (`cel-render`)**
  - [x] Over-composite of the plate and the character cel runs as a wgpu compute shader. The integer blend matches the CPU path (`gpu_over_matches_the_cpu_blend`). This machine reported NVIDIA GeForce RTX 4090 / Dx12. No adapter returns the CPU buffer and records the reason. `render-animation` reports `composite_device` and `composite_detail`. The compute backend in this crate is dx12.
  - [x] Multiplane parallax resample runs as a wgpu compute shader. Nearest neighbour, fixed point Q=64, matches the CPU buffer (`gpu_parallax_matches_the_cpu_and_foreground_shifts_more`). A foreground layer pans farther than a background layer. This machine reported NVIDIA GeForce RTX 4090 / Dx12. No adapter returns the CPU resample. `ConfigureMultiplaneCamera` reports `parallax_device` and `parallax_matches_cpu`.
  - [ ] Bokeh blur stays the CPU box filter. Normal-map lighting and the rest of the evaluator DAG stay on the CPU.
- [ ] **Milestone 8.7: `egui_kittest` golden snapshots (`cel-ui`)**
  - Widget-level PNG regression tests alongside `--smoke`.
- [ ] **Milestone 8.8: Window panel docking (`cel-ui`)**
  - `Window` menu shows/hides panels; layout persistence.
- [ ] **Milestone 8.9: Audio scrub/seek (`cel-audio`, `cel-ui`)**
  - Deferred from Milestone 7.1: jog/shuttle scrubbing with Hann-windowed micro-bursts, and timeline seek in sync with playback.
- [x] **Milestone 8.10: Weight-free character cutout (`cel-cutout`, `cel-core`, `cel-ui`)**
  - `CutoutCharacter` is a `Command`, with `cutout-character` and `cel_cutout_character`. The still is stored as the plate. The matte sits beside it. Runner name: `foreground-v1`.
  - The four corners estimate the background. The largest connected region that differs is the figure. A flat field returns an error.
  - The stage keeps the figure and fades the field (about a quarter of the plate strength). `TraceContour` writes the boundary as 1-pixel ink. File menu: Cut Character from Still, Trace Character Outline.
  - The mask round-trips in the project file. Tests use a red blob on a blue field. No weights are downloaded.
  - Out of this milestone: a separate face layer, a separate body layer, tracking a character through a shot, and any cloud call.
- [x] **Milestone 8.11: ISNet ONNX on CPU (`cel-cutout`)**
  - Same `CutoutCharacter` command. `runner=isnet` records `isnet-onnx`. The graph is SkyTNT `isnetis.onnx` (1024 square, RGB 0..1, letterboxed) run with `tract`.
  - Weights live at `%LOCALAPPDATA%\CelCraft\models\isnetis.onnx`, or `CELCRAFT_ISNET_ONNX`. They are not committed and not shipped in the installer. The app does not download them.
  - Checked on one character still: the figures were the mask and the painted background stayed out. A landscape with no character returned an empty figure. A debug run took about a minute.
- [ ] **Milestone 8.12: ToonOut and SAM**
  - [x] ToonOut is the same `CutoutCharacter` command. `runner=toonout` records `toonout-onnx`. The graph is `birefnet-toonout-fp16.onnx` (stretch to a 1024 square, ImageNet mean and std, sigmoid mask, threshold 0.5) run with `ort` 2.0.0-rc.15. DirectML is tried first. If that session does not load, the CPU provider is used. The command JSON reports `cutout_device` as `directml` or `cpu`.
  - Weights live at `%LOCALAPPDATA%\CelCraft\models\birefnet-toonout-fp16.onnx`, or `CELCRAFT_TOONOUT_ONNX`. They are not committed and not shipped in the installer. The app does not download them. File menu: Cut Character (ToonOut).
  - Checked on the same character collage as ISNet. The plate was 640x558. `cutout_device` was `directml`. 279946 of 357120 pixels were the figure. A warm debug run took about 20 seconds (about 28 seconds the first time, including the session load). The mask kept most of the painted plate and left the letterbox out. It was not a tight cut of the three figures.
  - [ ] A click-prompted SAM is the correction when the automatic mask grabs the wrong region.

**Tier 8 Verification Gate:** a short with an imported background plate and a character level (driven by X-sheet exposures) saves, reopens with its preview intact, plays with scrubbable audio, and exports ProRes; GPU and CPU renders match within tolerance; golden snapshots pass. Milestone 8.10, checked on a flat-color blob: the mask covers the figure, the corners stay empty, the outline becomes ink, and the mask survives save/open.

**Carried gap:** 8.1-8.5, the weight-free cutout (8.10), and ISNet ONNX (8.11) shipped in 1.6.0. The 8.6 over-blend and the parallax resample match the CPU pixels on Dx12 (RTX 4090 here) and fall back to the CPU when no adapter is present. Bokeh, snapshots, docking, and scrub remain. ToonOut runs (DirectML on this machine, CPU if that session does not load). SAM is still 8.12. There is no multi-shot editor.

---

### Tier 9: A drawing room you can finish a cel in (`v1.7.0`)
*Focus: the workstation can draw, correct, pick, and close a line. A short snippet still needs this before more GPU or SAM.*

- [x] **Milestone 9.1: Brush, eraser, picker, tape bridge (`cel-tlv`, `cel-core`, `cel-ui`)**
  - `draw_brush_line` / `erase_brush_line`. Radius 0 is one pixel. Radius is clamped to 64. Ink does not wipe paint. Erase clears both channels.
  - `DrawStroke` gains `radius`. `EraseStroke` and `SampleCel` are commands, CLI subcommands (`erase-stroke`, `sample-cel`), and MCP tools (`cel_erase_stroke`, `cel_sample_cel`).
  - The stage Pen, Eraser, and Tape use the toolbox radius (default 3). The project cel gets that radius scaled by `project_width / 560`. Tape forces tone 255 so flood fill treats the bridge as ink. Picker reads the project cel and copies a non-zero ink or paint style. Bucket fills with the picked paint style.
  - A pen also scales the radius. See 9.2.
- [x] **Milestone 9.2: Pressure width and a lazy stabilizer**
  - `radius_from_force`: a mouse keeps the slider. Radius 0 stays one pixel. A pen on a wider brush scales the slider and keeps at least one pixel of radius. Coverage still follows force.
  - `lazy_follow` at 0.42 on Pen and Eraser. The stroke catches up to the lift point. Tape stays on the pointer.
- [x] **Milestone 9.3: New Drawing is a real level frame**
  - `NewDrawing` appends an empty `paint_<n>` and exposes it on `Col_A` at the playhead. `DrawStroke`, `EraseStroke`, `SampleCel`, and `PaintFill` write `scene::cel_key`, so the stroke lands on that drawing.
- [x] **Milestone 9.4: File dialogs for the canned ingest commands**
  - Import Dialogue opens a WAV and runs `AudioLipSyncWav`. Import Scanned Peg Sheet opens one image. Ingest Scanner Batch opens many. Both run Sauvola into the exposed cel (`ImportScan`). Peg holes are not detected. Flood Fill Region Under Ink fills the last stage click.

**Tier 9 Verification Gate:** on a blank project, a radius-3 stroke, an erase through its middle, a picker click, and a tape bridge survive save/open. Bucket fill stops on the tape. `cargo test -p cel-tlv -p cel-core -- --test-threads=1` covers the disc.

---

### Tier 10: The timeline composites the shot (`v1.8.0`)
*Focus: playhead, plate, cel, and sound are one picture at project resolution.*

- [x] **Milestone 10.1: Delivery uses the parallax resample**
  - The project stores the multiplane camera. Pan or dolly resamples the plate at twice the focal distance and the cel at half, through the existing Dx12/CPU parallax. A new project has a zero pan, so delivery stays put.
- [x] **Milestone 10.2: Audio seek**
  - `SeekAudio` plays a WAV from the playhead. Dragging the frame slider scrubs a short faded window. Play starts at the playhead. Pause calls stop.
- [x] **Milestone 10.3: Dialogue in the movie**
  - Lip-sync stores `dialogue_path`. `render-animation` reports it. The CLI muxes that WAV into `animation_dialogue.mp4` when the file is on disk. A project with no WAV still writes a silent movie.
- [x] **Milestone 10.4: Exports at project resolution**
  - File export, Render Animation, and Ctrl+E use `project_w` x `project_h`. The stage texture stays 560x315.
- [x] **Milestone 10.5: Shot list**
  - Add, rename, and select a shot. The active shot's character column is what `cel_key` reads. `Shot 01` remains the default.
  - MCP tools: `cel_seek_audio`, `cel_add_shot`, `cel_rename_shot`, `cel_select_shot`, `cel_list_shots`. The server lists 52 tools.
- [x] **Milestone 10.6: Bokeh stays on the CPU**
  - Aperture above 0.5 runs the existing box filter on the plate and the cel, capped at 4 pixels. There is no Dx12 bokeh shader. A new project uses aperture 0, so the picture stays sharp until the slider moves.

**Tier 10 Verification Gate:** one shot with a plate, a drawn cel, and a WAV plays in sync, seeks, and exports ProRes at project resolution with the dialogue audible.

---

### Tier 11: A brush an anime artist will keep using (`v1.9.0`)
*Focus: open brush tech. Clip Studio stays an export source (PNG, PSD, image sequence). Do not reverse `.clip`.*

- [x] **Milestone 11.1: Soft round brush**
  - Spacing, opacity, and radial smoothstep falloff (`hardness`) inside the disc (`SoftBrush` / `draw_soft_brush_line` / `DrawSoftStroke` / `cel_draw_soft_stroke` + Toolbox sliders). Pure Rust, no new license.
- [ ] **Milestone 11.2: libmypaint behind a feature flag**
  - ISC license, the brush OpenToonz already ships. Deferred until C toolchain/vendoring can compile cleanly under `--all-features`.
- [x] **Milestone 11.3: Drawing round-trip**
  - `ExportTlv` / `export-tlv` / `cel_export_tlv` and `ImportTlvFile` / `import-tlv-file` / `cel_import_tlv_file` + native `rfd` File menu dialogs round-trip `paint_<frame>` cels and palettes.

**Tier 11 Verification Gate:** soft stroke radial falloff + spacing tested in `cel-tlv` and `cel-core`; `.tlv` export/import round-trip verified in `test_tier11_soft_brush_and_tlv_roundtrip`.

---

### Tier 12: Finish the workstation that 8.6-8.9 and 8.12 already named (`v1.9.0` / `v1.10.0`)
*These do not unblock drawing. They close the parity list.*

- [ ] **Milestone 12.1: `egui_kittest` golden snapshots** (was 8.7; headless `egui::Context::run_ui` layout test added in 1.9.0; PNG golden comparison remains planned)
- [x] **Milestone 12.2: Panel show/hide and docking** (was 8.8; Window menu checkboxes for Toolbox, Palette Studio, Stage Viewport, X-Sheet, AI Chat Dock + Reset Layout + Ctrl+wheel zoom shipped in 1.9.0)
- [ ] **Milestone 12.3: Click-prompted SAM** (rest of 8.12). Weights stay in the user cache. The app does not download them.
- [x] **Milestone 12.4: Remaining evaluator nodes**
  - Normal maps on the Dx12/CPU split (`synthesize_normal_map_auto` + `NORMAL_SHADER` WGSL compute shader matching CPU within `1e-4`), shipped in 1.9.0. The over-blend and parallax stay as they are.

**Tier 12 Verification Gate:** snapshots pass, the Window menu hides a panel, and a click on a bad cutout mask corrects the figure. SAM stays optional and absent from the installer.
