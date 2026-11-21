# CelCraft

Digital ink-and-paint and classical 2D animation workstation in pure, safe Rust, designed as a clean-room replacement for OpenToonz and the legacy Toonz Harlequin toolchain.

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust 1.90+](https://img.shields.io/badge/rust-1.90%2B-orange?logo=rust)
![MCP stdio](https://img.shields.io/badge/MCP-stdio-purple)
![ArtCraft harness](https://img.shields.io/badge/ArtCraft-harness-green)

## What You Can Do

**How it runs:** Native `egui` desktop workstation (`cel-ui`), CLI (`cel-mcp <cmd> --json`), and pure-stdio MCP `2024-11-05` server (`cel-mcp mcp`) sharing one deterministic Rust engine (`cel-core`). Zero network sockets; runs offline on your machine.

- **Ink & Paint on the Stage:** Draw 1-pixel or pressure-scaled ink contours with **Pen**, **Eraser**, **Tape** (solid fill barrier), **Bucket** flood fill, and **Picker**, or right-click for the **Stylus Radial HUD**.
- **Exposure Sheet (X-Sheet):** Time animation frames with `K` (Keyframe), `H` (Hold), `+`/`-` (extend/reduce), `Delete` (clear), and asymmetrical onion skinning.
- **Palette Studio:** Manage indexed `.tlv`-style ink and paint LUTs with live swatch recoloring and **Isolate Swatch** leak/pinhole auditing.
- **Plates & Character Cutouts:** Import background plates (`import-plate`), separate character figures with `foreground-v1` (or optional cached `isnet` / `toonout` ONNX weights), and trace 1-pixel contours.
- **Audio Lip-Sync & Master Delivery:** Load WAV dialogue with CPAL playback and waveform-driven X-sheet lip-sync, then export PNG sequences, MP4/GIF, OpenEXR 16F, or ProRes 4444.
- **AI Chat Dock & Bundled Skills:** Press `Ctrl+J` for the local-first AI Chat Dock, `Ctrl+Shift+P` for the **Command Palette**, and expose 52 MCP tools plus bundled skill resources (`resources/list`, `resources/read`, `celcraft_skill_read`).
- **Standard Craft Menus & Help:** 8-menu top bar (`File`, `Edit`, `View`, `Insert`, `Modify`, `Commands`, `Window`, `Help`) with `F1` shortcuts, docs links, licenses, and about dialogs.

## Install

1. Download **`celcraft-1.6.0-setup.exe`** from the [latest release](https://github.com/sandraschi/celcraft/releases/latest).
2. Run the installer (if Windows SmartScreen appears on an unsigned build, choose **More info > Run anyway**).
3. Launch **CelCraft** from the Start menu.

**Only want the MCP tools in Claude Desktop?** Download `celcraft-1.6.0.mcpb` from the same release and open it with Claude Desktop (this registers the MCP server only and does **not** install the desktop app):

> Install the celcraft MCP extension: download `celcraft-1.6.0.mcpb` from https://github.com/sandraschi/celcraft/releases/latest and open it with Claude Desktop.

**From a local checkout (Windows app and CLI):**

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-craft.ps1
```

Installs the Windows app and the CLI (Start Menu shortcut, CLI on the user PATH). `-RegisterClients` also registers the MCP exe with the IDEs that are installed. `-Clients cursor,claude-desktop` limits that list. `-Mcpb` installs the Claude Desktop extension bundle.

For source builds, `just` recipes (`just demo`, `cargo test --workspace -- --test-threads=1`), and contributor setup, see [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

## Example Prompts

> "Seed the Ghibli pastoral preset, draw an ink stroke on frame 1, and flood-fill the character cel."

> "Import `dialogue.wav`, generate X-sheet lip-sync exposures at 24 fps, and render an animation sequence."

> "List the bundled CelCraft skills and show the current X-sheet exposure status."

## Workspace Layout

```text
crates/
|-- cel-tlv/        # L1: 32-bit packed raster, ink-over-paint blend, autogap barriers, vector tape
|-- cel-dsp/        # L1: Acme/Oxberry peg geometry, Sauvola binarization, SAT, optical flow
|-- cel-audio/      # L1: LPC lip-sync, CPAL playback, WAV I/O, waveform peaks
|-- cel-render/     # L1: CPU DAG, normal maps, EXR, ProRes, Dx12 over-blend and parallax
|-- cel-core/       # L1: Document AST, palette, X-sheet, animation renderer, Command::dispatch
|-- cel-cutout/     # L1: foreground-v1 mask, optional cached ISNet / ToonOut ONNX
|-- cel-mcp/        # L2: CLI (clap + --json) + MCP stdio server (52 tools)
|-- cel-ink/        # Windows Ink shim: WM_POINTER pen pressure (only unsafe crate)
`-- cel-ui/         # L3: egui workstation: paint, timeline, save/open, render
installer/          # NSIS current-user installer ($LOCALAPPDATA\Programs\CelCraft)
```

## Documentation

| Doc | Contents |
|-----|----------|
| [Help Manual](HELP.md) | Workstation tour, X-sheet & stylus controls, shortcuts, troubleshooting |
| [Architecture](docs/ARCHITECTURE.md) | 3-tier containment, `.tlv` raster model, Dx12/CPU render pipeline |
| [PRD](docs/PRD.md) | Product requirements and OpenToonz parity scope |
| [Tiered Plan](docs/TIERED_PLAN.md) | Implemented tiers (7, 8.1-8.12) and roadmap |
| [Handover](docs/HANDOVER.md) | Current status, verified checks, and next steps |
| [Docs Folder](docs/) | Full specifications and design notes |

## Requirements

- Windows 10/11 64-bit (primary desktop target; Windows Ink stylus optional)
- Optional: `ffmpeg` on `PATH` for MP4/GIF/ProRes 4444 assembly
- Optional: cached ONNX weights in `%LOCALAPPDATA%\CelCraft\models\` for `isnet` / `toonout` cutout runners

## License

MIT OR Apache-2.0. Adapted from the Storytold ArtCraft pattern ([storytold/artcraft](https://github.com/storytold/artcraft)).
