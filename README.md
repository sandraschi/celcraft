# CelCraft

**2D animation for hand-drawn cartoons and anime.** Draw, ink and paint, time it on an X-sheet, add camera moves, weather and lip-sync, and export MP4 or GIF.

**[Download for Windows](https://github.com/sandraschi/celcraft/releases/latest)** (free, open source, no account; the `setup.exe` needs no admin rights)

![CelCraft workstation: a cartoon cat walks through a rainy neon alley, drawing tools and palette on the left, X-sheet below](docs/images/workstation-dark-alley-cat.png)

*The built-in Neon Alley Cat demo. [More pictures](#screenshots).*

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust 1.90+](https://img.shields.io/badge/rust-1.90%2B-orange?logo=rust)
![MCP stdio](https://img.shields.io/badge/MCP-stdio-purple)
![ArtCraft harness](https://img.shields.io/badge/ArtCraft-harness-green)

> **User Guide & Owner's Manual**: Start with the task-oriented [**User Guide**](docs/guide/index.md), or download the offline [**EPUB 3 e-book**](https://github.com/sandraschi/celcraft/releases/download/v2.7.0/celcraft-manual-v2.7.0.epub) (Apple Books, Kindle, Kobo, Calibre) or [**Print-Ready A5 PDF**](https://github.com/sandraschi/celcraft/releases/download/v2.7.0/celcraft-manual-v2.7.0.pdf) ([source files](docs/booklet/)).

## Install

Tell Claude, Cursor, Antigravity, or OpenCode: **Install celcraft from github sandraschi.**

Or from a local checkout:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-craft.ps1
```

Installs the Windows app and the CLI (Start Menu shortcut, CLI on the user PATH). `-RegisterClients` also registers the MCP exe with the IDEs that are installed. `-Clients cursor,claude-desktop` limits that list. `-Mcpb` installs the Claude Desktop extension bundle.

**Version 2.7.0** | Digital ink-and-paint and classical animation workstation in pure, safe Rust.

Designed as a modern, clean-room replacement for OpenToonz and the legacy a well-known Japanese feature studio / Toonz Harlequin toolchain.

---

## Status: what is real, what is a shell (v2.3.0)

This repo is explicit about the gap between the engine and the desktop UI (`Implemented`, `Partial`, `Planned`).

| Area | State |
| :--- | :--- |
| Rust engine (ink/paint raster, hard + soft round brush, tapered Bezier ink, auto cel-shadow, eraser/picker, region transform, keyframe inbetweening, autogap fill, Sauvola binarize, peg warp, CPU/GPU normal maps, wgpu post-FX, procedural atmospheric particles, optical flow, LPC lip-sync, `.tlv`/`.tnz`/`.gpl`/sprite-sheet/storyboard interop, multi-layer Z-stack, keyframed camera & batch multi-shot render) | **Implemented**, unit-tested (117 workspace tests on 2026-12-01), zero unsafe |
| CLI (`cel-mcp <cmd> --json`) and MCP stdio server (88 tools) | **Implemented**; commands run engine code and return JSON |
| `render-animation` | **Implemented**: writes PNG frames at project resolution, assembles MP4/GIF with ffmpeg, muxes project dialogue WAV into `animation_dialogue.mp4` |
| Audio & master delivery | **Implemented (Tier 7 + Tier 10):** CPAL playback (worker thread) with timeline seek/scrub (`SeekAudio`), WAV waveform peaks, WAV-to-X-sheet lip-sync, OpenEXR 16F write, ProRes 4444 FFmpeg stream, BLAKE3 canvas index. |
| `render-frame` | **Partial (metadata only).** Computes the DAG and returns JSON; writes no pixels (the result says `metadata_only`). Use `export-exr` / `render-animation` for pixels. |
| Project files & drawing room | **Implemented (Tier 8 + Tier 9).** `.celcraft` save/open with base64 RLE canvases (legacy `pixels` arrays still open). `draw-stroke` (with brush radius), `erase-stroke`, `sample-cel`, `paint-fill`, `new-drawing`, and `import-scan` (Sauvola). |
| Background plate, character cel & multi-shot | **Implemented (Tier 8.5 + Tier 10.5).** Plate import (`import-plate`: PNG, JPEG, BMP, TIFF, WebP) stores a plate at up to 1280px on its long edge and scales it with bilinear filtering. X-sheet hold on the active shot's character column (`Col_A` default) selects the level frame. Shots can be added, renamed, and selected (`Shot 01` default). |
| Character cutout | **Partial.** `cutout-character` stores the still as the plate and a figure mask beside it. Default runner `foreground-v1` uses corner color; `--runner isnet` runs SkyTNT ISNet (`isnet-onnx`); `--runner toonout` runs BiRefNet ToonOut (`toonout-onnx`, DirectML first). `trace-contour` writes 1-pixel ink. Click-prompted SAM is **Planned** (Tier 12). |
| Desktop UI (`cel-ui`) | **Implemented (wired workstation).** Native-res stage (1:1 up to 1920x1080) with middle-mouse pan, `Ctrl + wheel` zoom (0.25x..8.0x), canvas rotation, `Select` marquee transform (`TransformCel`), live Post-FX & Camera Keyframe controls, File Open / Save As / Open Recent, `.tlv` Export/Import dialogs, Welcome Screen, Help menu + Ctrl+J Chat Dock, Seed Presets, Stage Pen/Eraser/Tape (toolbox radius, hardness, opacity, pressure radius scaling on Windows Ink, 0.42 lazy stabilizer), Picker, Bucket, native file dialogs for dialogue WAV and Sauvola scan ingest, `NewDrawing`, `K`/`H`/`+`/`-`/`Delete` X-sheet keys, timeline seek/scrub, multi-shot controls, and real `Window` menu panel show/hide + Reset Layout. `egui_kittest` golden PNG snapshots and click-prompted SAM are **Planned**. |
| Delivery | **Implemented (Tier 8.6 + Tier 10 + Tier 13).** PNG, EXR, and ProRes composite either the depth-sorted multi-layer Z-stack (`Normal`/`Multiply`/`Screen`/`Add`/`Overlay`) or legacy plate+cel at project resolution (black under a plate, paper under bare drawings; only a blank project renders the placeholder meadow), with keyframed camera parallax + bokeh, live GPU 2.5D normal-map character rim lighting, and wgpu post-FX (bloom, sun shafts, color-grade presets, film grain). |

### See a real animation now

Three demos are bundled inside the binaries: `meadow-kite`, `alley-cat` and `cockpit-lock`. Each is a full project: a painted 1280x720 background plate, an ink-and-paint cel held on twos on its own layer, camera keyframes, post-FX and particles. Meadow Kite is a two-second loop (24 drawings): a girl in a straw hat, seen from behind, flies an ornate kite (sunburst medallion, studded border, finials, streamers, a bowed tail) that climbs on a gust, stalls, drops and is hauled back up. Her raised arm follows the line, and her hair, skirt and ribbons move in the same wind. She is a second cel level in her own column, in front of the kite. Neon Alley Cat and Cockpit Target Lock are one-second loops (12 drawings). In the app they are on the Demos tab. From the shell (`ffmpeg` on `PATH` for the MP4/GIF):

```powershell
just demos       # all three -> demo-output/demos/<name>/frame_*.png + animation.mp4 + animation.gif
just demo        # meadow-kite only
just demo-open   # plays the meadow-kite MP4
cargo run -p cel-mcp -- list-demos --json
cargo run -p cel-mcp -- load-demo --demo alley-cat --save demo-output/alley-cat.celcraft --json
```

What the demos are not: the plates are fal.ai generated stills, the cels are drawn by code in `crates/cel-core/src/demos.rs` (kite, cat, HUD), and the plates are stored at 1280x720, so a 1080p render of a demo upscales the background 1.5x.

A blank project still renders a placeholder (a bouncing ball on a flat meadow) so a first render is not an empty file: `just demo-placeholder`.

### See the engine run the whole pipeline

```powershell
pwsh -NoProfile -File demo-pipeline.ps1   # 19 steps, one JSON receipt per step in demo-output/pastoral/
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
- **Tier 8.1-8.5: DONE in 1.6.0.** File dialog and recent projects, preview rebuild, compact RLE, paint-channel fill, background plate, X-sheet character cel, one default shot.
- **Tier 8.6, started.** The plate/cel over-blend and the multiplane parallax resample are wgpu compute shaders and match the CPU pixels (RTX 4090, Dx12, on this machine). Bokeh stays on the CPU. Snapshots, docking, and scrub are 8.7-8.9.
- **Tier 8.10: DONE in 1.6.0, weight-free.** `CutoutCharacter` and `TraceContour` (CLI, MCP, File menu). Runner name `foreground-v1`. A plain field and one figure separate. A crowd, or a figure that fills every corner, does not.
- **Tier 8.11: ISNet ONNX is in.** Same command, `--runner isnet`. Weights stay in the user cache and are not in git or the installer. A debug run on one character still took about a minute.
- **Tier 8.12, started.** `--runner toonout` runs BiRefNet ToonOut through ONNX Runtime. DirectML loaded on this machine (`cutout_device` `directml`). Weights stay in the user cache. On one collage still the mask kept the painted plate, not a tight figure. A click-prompted SAM is moved to Tier 12.
- **Tier 9 (Drawing room): DONE in 1.8.0.** Variable brush radius, `EraseStroke`, `SampleCel` picker, solid-ink Tape bridge, pen-pressure radius scaling, lazy stabilizer (0.42), real `NewDrawing` level frames, native file dialogs for dialogue WAV and Sauvola scan ingest (`ImportScan`).
- **Tier 10 (Timeline composite): DONE in 1.8.0.** Delivery parallax + CPU bokeh, timeline audio seek/scrub, dialogue WAV muxing, project-resolution exports, multi-shot list, 52 MCP tools.
- **Tier 11 (Soft brush & OpenToonz TLV round-trip): DONE in 1.9.0** (11.1 soft round brush, 11.3 `.tlv` file round-trip; optional `libmypaint` C feature flag remains **Planned**).
- **Tier 12 (Panel show/hide, headless UI test, GPU normal maps): PARTIAL in 1.9.0** (12.2 panel show/hide + Ctrl+wheel zoom and 12.4 GPU normal maps done; `egui_kittest` golden PNGs and click-prompted SAM remain **Planned**).

---

## Workspace Structure

```text
crates/
|-- cel-tlv/        # L1: 32-bit packed raster, ink-over-paint blend, autogap barriers, vector tape
|-- cel-dsp/        # L1: Acme/Oxberry peg geometry, Sauvola binarization, SAT, optical flow
|-- cel-audio/      # L1: LPC lip-sync, CPAL playback, WAV I/O, waveform peaks
|-- cel-render/     # L1: CPU DAG, normal maps, EXR, ProRes, Dx12 over-blend and parallax
|-- cel-core/       # L1: Document AST, palette, X-sheet, animation renderer, Command::dispatch
|-- cel-cutout/     # L1: foreground-v1 mask, ISNet ONNX, and ToonOut ONNX when the weights are cached
|-- cel-mcp/        # L2: CLI (clap + --json) + MCP stdio server (88 tools)
|-- cel-ink/        # Windows Ink shim: WM_POINTER pen pressure (the only unsafe crate)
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
- **Commit behaviour:** a cell click, the Modify menu, and the `K` / `H` / `+` / `-` / `Delete` keys all write `XSheetSetCell` / `XSheetClearCell`. The menu titles `F7`, `F5`, and `T` are not bound keys. New Drawing only raises the local frame count.

### Stage Viewport & Stylus Radial HUD
- **Pen tool**: a drag is a chain of brush segments, one from each pointer sample to the next, at the toolbox radius, hardness and opacity (Windows Ink pressure scales coverage). A very fast flick can show a flat chord where the samples were far apart. The stage canvas is the project size up to 1920 on the long edge; each segment is drawn there and dispatched to the engine at project resolution with the radius scaled to match, and persisted on save.
- **Bucket tool**: the engine fills the project cel and the stage is rebuilt from the result. With `Modify -> Autogap on Bucket Fills` on, gaps in the cel's linework are bridged first so paint cannot escape through them.
- **Camera View** (`View -> Camera View`): the stage shows the engine's delivery composite of the frame (layers, camera move, blend modes, particles, post-FX) at up to 960 px, read-only. Off is the flat drawing view: the active cel in the project palette over the plate. Layered projects, including the demos, open in Camera View.
- **Pressure**: changes how solid that pixel is, not its width. Width stays 1 pixel. On Windows this applies to any tablet whose active digitizer shows up as a Windows Ink pen (`WM_POINTER` via `cel-ink`). A Pocket 3 MPP pen is one of those. A mouse, a finger, or a capacitive screen such as the Pocket 4 draws the same curve in solid ink. Tilt, barrel buttons, and hover are unread.
- **Cutout**: File, Cut Character from Still uses the local mask. Cut Character (ISNet) uses the cached SkyTNT ONNX. Cut Character (ToonOut) uses the cached BiRefNet ONNX. The field drops back and the figure stays. Trace Character Outline writes that boundary as 1-pixel ink.
- **Seed presets:** File, Seed Preset loads Pastoral Meadow (`pastoral`), Neo-Tokyo Alley (`cyberpunk`), or OVA Mecha Cockpit (`retro80s`).
- **Menu actions and what they touch (checked against the code 2026-12-01):** Import Dialogue Audio Track, Import Scanned Peg Sheet, Ingest Scanner Batch and Lip-Sync Dialogue WAV open a file dialog and work on the project. Flood Fill Region Under Ink repeats the last bucket click. The Commands menu items that used to fire a fixed engine call on synthetic input are rewired: rim light toggles real rim lighting on cel layers, Import Scan as Ink is the Sauvola scan import, Render Current Frame writes an EXR. Two are shown disabled because the engine routines behind them only run on a test canvas, not on project cels: Propagate Paint Seeds (optical flow) and Align Peg Holes. Vector tape guides are likewise not wired to project cels; the Tape tool draws a hard ink guide. File, ProRes pipe config is metadata. File, Export EXR and Export ProRes 4444 write a preview-resolution frame or movie. `Ctrl+E` runs Render Animation into `demo-output/ui-render`. The shortcuts sheet still labels that key as an EXR/ProRes export.
- **Play / Pause and the frame slider** drive the timeline at the project fps.
- **Right-Click / Stylus Secondary Button**: Open Stylus Radial HUD directly under pointer for instant tool selection (Pen, Bucket, Tape, Picker, Eraser).
- **Palette Studio**: Shows the project's own palette, read from the engine. Recoloring a swatch writes it to the engine palette, so the stage, renders and saves all change. Swatch table with **"Isolate Swatch"** audit mode for leak and pinhole inspection.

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
# Render the three bundled demos (PNG + MP4/GIF)
just demos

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

# Run MCP 2026-07-28 server over stdio
cargo run -p cel-mcp -- mcp

# Run headless UI smoke check
cargo run -p cel-ui -- --smoke
```

## The Craft App Standard & Lineage

CelCraft implements the **Pure-Rust ArtCraft** 3-tier containment harness:
- **L1 Core (`cel-core`, `cel-ink`, `cel-render`, `cel-audio`, `cel-dsp`, `cel-tlv`, `cel-cutout`)**: Zero-unsafe, zero-panic domain engines with deterministic JSON output.
- **L2 CLI + MCP (`cel-mcp`)**: Single native binary serving both human CLI subcommands and the JSON-RPC `2026-07-28` MCP stdio server (`mcp`).
- **L3 Desktop App (`cel-ui`)**: Native GPU-rendered `eframe`/`egui` workstation invoking L1 directly in-process.

Adapted from the Storytold ArtCraft pattern ([storytold/artcraft](https://github.com/storytold/artcraft)): one workspace, one command bus, headless-first CLI + MCP + native GUI.

## Screenshots

Window captures from 2026-12-01. The welcome screen and both Meadow Kite shots are from the build after v2.5.0 (ornate kite, two-second loop); the Neon Alley Cat shot is from v2.5.0.

![Workstation, dark skin, Meadow Kite demo](docs/images/workstation-dark-meadow-kite.png)

![Workstation, light skin, Meadow Kite demo](docs/images/workstation-light-meadow-kite.png)

![Workstation, dark skin, Neon Alley Cat demo](docs/images/workstation-dark-alley-cat.png)

![Welcome screen](docs/images/welcome-dark.png)

## Where the workstation keeps files

The desktop app no longer writes into `demo-output/` next to wherever it was started. Projects, the recent list, the kanban board and the asset depot live in the per-user data folder (`%LOCALAPPDATA%\CelCraft` on Windows, `~/Library/Application Support/CelCraft` on macOS, `~/.local/share/CelCraft` on Linux; override with `CELCRAFT_HOME`). Exports (EXR, ProRes, render folders) go to `Documents/CelCraft`. State saved by older versions under `demo-output/` is still read. The CLI is unchanged: it writes where `--out` / `--path` says.

## Platforms

Developed and released on Windows. Linux and macOS are built and tested by CI (`.github/workflows/ci.yml`); there are no release downloads for them yet. See `docs/STORYTOLD_BETA_TODO.md` for the open items and `docs/gaps.md` for what is thin or missing.

## License

MIT OR Apache-2.0, at your option: [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE). Third-party notices are in [NOTICE](NOTICE); every bundled asset and its origin is listed in [ATTRIBUTION.md](ATTRIBUTION.md), including the three demo background plates, which are machine-generated. Names of old presets and how they map to the current ones: [docs/feature-names.md](docs/feature-names.md).
