# CelCraft - Project Documentation Hub

## Install

Tell Cursor, Claude, Antigravity, or OpenCode: **Install this.**

Run this from the repository root:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-craft.ps1
```

Installs the Windows app, the CLI, and the MCP bundle.

**Location:** `D:\Dev\repos\celcraft\`
**Version:** 1.6.0 (Tier 8.1-8.5, weight-free cutout 8.10, ISNet ONNX 8.11, ToonOut on DirectML, Dx12 over-blend and parallax in 8.6)
**Architecture:** Pure-Rust ArtCraft workspace (`Cargo.toml` at root; no ports)
**Parent Standard:** [`standards/RUST_ARTCRAFT_STANDARD.md`](../mcp-central-docs/standards/RUST_ARTCRAFT_STANDARD.md)
**Created:** 2026-11-11

---

## 1. Executive Summary

CelCraft is a clean-room, native Rust (`forbid(unsafe_code)`) digital ink-and-paint and classical animation workstation aimed at the traditional scanned-cel and paperless frame-by-frame workflow that OpenToonz and the legacy Toonz Harlequin toolchain served.

Current capability, stated plainly:

- A headless engine (raster, autogap fill, binarize, peg warp, normal maps, optical flow, LPC lip-sync, `.tlv`/`.tnz`, multiplane math, weight-free figure mask, ISNet and ToonOut when the ONNX is cached, a Dx12 over-blend and a Dx12 parallax resample that match the CPU), a CLI with `--json`, and a 42-tool MCP stdio server.
- `.celcraft` project persistence, ink painting, undo/redo, and PNG/MP4 animation export.
- An `egui` workstation whose menus, Stage, timeline and Pen are wired to the engine.

Known gaps are listed in [README.md](../README.md) and [HANDOVER.md](../HANDOVER.md). Remaining gaps are the rest of Tier 8: bokeh on the GPU, snapshots, docking, and scrub (8.6-8.9), plus a click-prompted SAM (the rest of 8.12). They are required scope, not dropped. Tier 7 shipped in 1.5.0. Tier 8.1-8.5, the weight-free cutout, ISNet ONNX, ToonOut, the Dx12 over-blend, and the Dx12 parallax resample shipped in 1.6.0.

---

## 2. Document Stack

| Document | Purpose |
|---|---|
| **[PRD.md](./PRD.md)** | Product requirements, personas, functional/non-functional requirements, and an implementation-status matrix |
| **[TIERED_PLAN.md](./TIERED_PLAN.md)** | Tier 1 through Tier 8 milestones and verification gates |
| **[ARCHITECTURE.md](./ARCHITECTURE.md)** | Memory layout, bitfield packing, autogap geometry, Sauvola SAT, render DAG, and crate responsibilities |
| **[../HANDOVER.md](../HANDOVER.md)** | Canonical rolling handover: current state, what is not real, next steps |
| **[../CHANGELOG.md](../CHANGELOG.md)** | Release history |

`docs/HANDOVER.md` is a pointer to the root file, not a second copy.

---

## 3. Workspace Crate Layout

```text
celcraft/
|-- Cargo.toml              # Virtual workspace + clippy deny gates
|-- justfile                # gates / test / demo / app / cli
|-- crates/
|   |-- cel-core/           # L1: AST, palette, X-sheet, animation renderer, Command bus
|   |-- cel-tlv/            # L1: packed raster, fill, autogap barriers, vector tape
|   |-- cel-dsp/            # L1: peg alignment, Sauvola binarization, SAT, optical flow
|   |-- cel-render/         # L1: CPU evaluator DAG, normal maps, EXR exporter, ProRes config
|   |-- cel-audio/          # L1: LPC formant lip-sync, CPAL playback, WAV I/O
|   |-- cel-cutout/         # L1: foreground-v1 mask, plus ISNet and ToonOut ONNX from the user cache
|   |-- cel-ink/            # Windows Ink pressure shim (the only unsafe crate)
|   |-- cel-mcp/            # L2: CLI (clap + --json) + MCP stdio server (42 tools)
|   `-- cel-ui/             # L3: egui workstation (paint, timeline, save/open, render)
|-- installer/
|   `-- installer.nsi       # NSIS current-user installer
`-- docs/                   # this hub
```

---

## 4. Quick Start

```powershell
cd D:\Dev\repos\celcraft

just gates                                  # tests (serialized) + clippy + fmt
cargo run -p cel-mcp -- status --json       # engine status
cargo run -p cel-mcp -- demo-scene --preset ghibli --json
just demo                                   # 48 PNG frames + animation.mp4/gif
cargo run --release -p cel-ui               # desktop workstation
```

Note: the test suite shares process-global state and is run with `--test-threads=1` by `just gates`.
