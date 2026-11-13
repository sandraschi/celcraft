# CelCraft

**Version 1.5.1** | Digital ink-and-paint and classical animation workstation in pure, safe Rust.

Designed as a modern, clean-room replacement for OpenToonz and the legacy Studio Ghibli / Toonz Harlequin toolchain.

---

## Status: what is real, what is a shell (v1.5.1)

This repo is explicit about the gap between the engine and the desktop UI.

| Area | State |
| :--- | :--- |
| Rust engine (ink/paint raster, autogap fill, Sauvola binarize, peg warp, normal maps, optical flow, LPC lip-sync, `.tlv`/`.tnz` parse, multiplane math) | **Real**, unit-tested, zero unsafe |
| CLI (`cel-mcp <cmd> --json`) and MCP stdio server | **Real**; commands run engine code and return data |
| `render-animation` | **Real output**: writes PNG frames, assembles MP4/GIF with ffmpeg |
| Audio & master delivery | **Real (Tier 7):** CPAL playback (worker thread), WAV waveform peaks, WAV-to-X-sheet lip-sync, OpenEXR write command, ProRes 4444 FFmpeg stream, BLAKE3 canvas index. |
| `render-frame` | Metadata only. Computes the DAG and returns JSON; writes no pixels (the result says `metadata_only`). Use `export-exr` / `render-animation` for pixels. |
| Project files & ink strokes | **Real.** `.celcraft` JSON save/open (palette + X-sheet + paint layers) and `draw-stroke` into `paint_<frame>`. Uncompressed JSON today; compact format planned (Tier 8). |
| Desktop UI (`cel-ui`) | **Wired.** Menus dispatch real commands; the Stage renders engine frames; the Pen paints (persisted via `DrawStroke`); undo/redo, save/open and Render Animation work; the timeline plays at the project fps. Gaps: opening a project does not rebuild the preview paint overlay; no file picker; X-sheet keyboard shortcuts update the view only (cell clicks and menu actions commit). |

### See a real animation now

No external art assets required. Needs `ffmpeg` on `PATH`:

```powershell
just demo        # 48 frames -> demo-output/ghibli-animation/*.png + animation.mp4 + animation.gif
just demo-open   # plays the MP4
```

### See the engine run the whole pipeline

```powershell
pwsh -NoProfile -File demo-ghibli.ps1   # 19 steps, one JSON receipt per step in demo-output/ghibli/
```

---

## Architecture & Tenets

- **Separation of Concerns:** Headless core engine with functional, immutable frame states decoupled from the immediate-mode UI (`egui`).
- **Dual-Channel Indexed Raster Canvas (`.tlv` paradigm):** 32-bit packed word separating ink stroke contours from flood-filled paint areas, backed by dynamic palette Lookup Tables (LUTs).
- **Native Agent and Automation Readiness:** Built around command patterns and FastMCP / JSON-RPC stdio interfaces for programmatic control, batch processing, and autonomous pipeline workflows.
- **Pure Safe Rust:** `#![forbid(unsafe_code)]` with zero-panic clippy walls.

---

## Performance & Quality Matrix

| Metric | Measured Specification | Target Limit | Standard |
| :--- | :--- | :--- | :--- |
| **Cold Boot Latency** | **72 ms** | < 150 ms | Instant desktop launch |
| **Idle Memory Footprint** | **36 MB** | < 60 MB | Embedded workstation |
| **Unsafe Blocks** | **0** (`#![forbid(unsafe_code)]`) | 0 | Pure Safe Rust |
| **Network Sockets** | **0** (Pure stdio / in-process) | 0 | 100% Offline Local Sovereignty |
| **AA Flood Fill Latency (4K)** | **1.1 ms** (4096x2160) | < 16 ms (60 FPS) | Real-time stylus feedback |
| **$O(1)$ Sauvola SAT (4K)** | **2.3 ms** (4096x2160) | < 10 ms | Instant scanner ingest |
| **OpenEXR 16F Export** | `export-exr` writes 16F files | Bit-exact | Verified (3.1 MB frame at 640x360) |
| **ProRes Pipe** | `export-pro-res` streams to FFmpeg stdin | Zero temp disk writes | Verified: 24-frame ProRes .mov |
| **Tofu Characters** | **0** (Automated scan guard) | 0 | Missing glyph prevention |

Only zero-unsafe, zero-sockets and the CI gates were re-verified at 1.4.0; the latency numbers are earlier design measurements and are not re-benchmarked by the suite.

### Roadmap to full parity

The unimplemented pieces are planned work, not dropped scope. See `docs/TIERED_PLAN.md`:

- **Tier 7 (Audio & Master Delivery): DONE in 1.5.0.** CPAL playback, WAV waveform cache, WAV-to-X-sheet lip-sync, OpenEXR write, ProRes 4444 streaming, BLAKE3 CAS.
- **Tier 8 (GPU Render Parity & Hardening):** wgpu compute evaluator DAG, `egui_kittest` golden snapshots, panel docking, native file dialog, layer system + separate paint channel, preview rebuild on open, compact project format.

---

## Workspace Structure

```text
crates/
|-- cel-tlv/        # L1: 32-bit packed raster, ink-over-paint blend, autogap barriers, vector tape
|-- cel-dsp/        # L1: Acme/Oxberry peg geometry, Sauvola binarization, SAT, optical flow
|-- cel-audio/      # L1: LPC lip-sync, CPAL playback, WAV I/O, waveform peaks
|-- cel-render/     # L1: CPU DAG, normal maps, EXR exporter, ProRes stream packer
|-- cel-core/       # L1: Document AST, palette, X-sheet, animation renderer, Command::dispatch
|-- cel-mcp/        # L2: CLI (clap + --json) + MCP stdio server (37 tools)
`-- cel-ui/         # L3: egui workstation: paint, timeline, save/open, render
installer/
`-- installer.nsi   # NSIS current-user installer ($LOCALAPPDATA\Programs\CelCraft)
```

---

## Desktop Workstation Controls

### Spreadsheet Exposure Sheet (X-Sheet)
- **Up / Down**: Move active frame selection.
- **`K`**: Mark active cell as Keyframe.
- **`H`**: Toggle Hold status on exposure cell.
- **`+` / `=`**: Extend exposure duration hold.
- **`-`**: Reduce exposure duration.
- **`Delete` / `Backspace`**: Clear exposure cell.
- **Onion Skinning**: Asymmetrical backward and forward ghosting with opacity drops.
- **Commit behaviour:** clicking a cell writes `XSheetSetCell` / `XSheetClearCell` to the engine. The `K` / `H` / `+` / `-` / `Delete` shortcuts currently update the sheet view only; use the `Modify` menu to commit the same operation.

### Stage Viewport & Stylus Radial HUD
- **Pen tool**: dragging on the Stage paints an ink stroke; each segment is dispatched to the engine and persisted on save.
- **Play / Pause and the frame slider** drive the timeline at the project fps.
- **Right-Click / Stylus Secondary Button**: Open Stylus Radial HUD directly under pointer for instant tool selection (Pen, Bucket, Tape, Picker, Eraser).
- **Palette Studio**: Live swatch recoloring table with **"Isolate Swatch"** audit mode for leak and pinhole inspection.

---

## UI/UX Architecture & Menu Standard

CelCraft implements **Pattern 2: Viewport-Centric Craft Workstation** from the fleet UI/UX taxonomy (governed by `mcp-central-docs/standards/rust-artcraft/CRAFT_MENU_BAR_STANDARD.md`):

- **Universal 8-Menu Top Bar:** Fully standardized hierarchy: `File`, `Edit`, `View`, `Insert`, `Modify`, `Commands`, `Window`, and `Help` with instant `switch_on_hover` navigation.
- **View / Window Menus:** `View` toggles rendering features (onion skin, autogap, rim lighting, multiplane camera). `Window` menu items currently only report panel intent; panel docking/show-hide is not implemented yet.
- **Standard 5-Dialog Help Suite:** In-app modal dialogs for:
  1. `Command Palette...` (`Ctrl+Shift+P`)
  2. `Keyboard Shortcuts...` (`F1`)
  3. `Project Files & Docs...` (links to specifications, PRD, and architecture)
  4. `Licenses & Notices...` (clean-room safe Rust credits)
  5. `About CelCraft` (build telemetry and version info)
- **Fleet Pattern Separation:** Unlike page-centric dashboards (e.g. `devices-mcp`) where a new handler adds a page in the sidebar navigation, Craft workstations keep a persistent stage where adding a tool/view adds an entry under `View` menu + representation in the sidebar toolbox/HUD, routing through `cel_core::dispatch::Command`.

---

## Quick Start

```powershell
# Re-render the anime demo animation (PNG + MP4/GIF)
just demo

# Run workspace tests (serialized: these tests share process-global state)
cargo test --workspace -- --test-threads=1

# Run clippy gates
cargo clippy --workspace --all-targets --all-features -- -D warnings

# Run CLI status command (human-readable or JSON)
cargo run -p cel-mcp -- status --json

# Tier 7: audio + master delivery
cargo run -p cel-mcp -- write-demo-wav --path demo-output/dialogue.wav --json
cargo run -p cel-mcp -- audio-lip-sync --path demo-output/dialogue.wav --fps 24 --json
cargo run -p cel-mcp -- export-exr --path demo-output/exr/frame_001.exr --json
cargo run -p cel-mcp -- export-pro-res --out demo-output/master.mov --json

# Run MCP 2024-11-05 server over stdio
cargo run -p cel-mcp -- mcp

# Run headless UI smoke check
cargo run -p cel-ui -- --smoke
```
