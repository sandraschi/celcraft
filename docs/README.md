# CelCraft - Project Documentation Hub

**Location:** `D:\Dev\repos\celcraft\`
**Version:** 1.5.0 (Tier 7 complete)
**Architecture:** Pure-Rust ArtCraft workspace (`Cargo.toml` at root; no ports)
**Parent Standard:** [`standards/RUST_ARTCRAFT_STANDARD.md`](../mcp-central-docs/standards/RUST_ARTCRAFT_STANDARD.md)
**Created:** 2026-11-11

---

## 1. Executive Summary

CelCraft is a clean-room, native Rust (`forbid(unsafe_code)`) digital ink-and-paint and classical animation workstation aimed at the traditional scanned-cel and paperless frame-by-frame workflow that OpenToonz and the legacy Toonz Harlequin toolchain served.

Current capability, stated plainly:

- A headless engine (raster, autogap fill, binarize, peg warp, normal maps, optical flow, LPC lip-sync, `.tlv`/`.tnz`, multiplane math), a CLI with `--json`, and a 29-tool MCP stdio server.
- `.celcraft` project persistence, ink painting, undo/redo, and PNG/MP4 animation export.
- An `egui` workstation whose menus, Stage, timeline and Pen are wired to the engine.

Known gaps are listed in [README.md](../README.md#status-what-is-real-what-is-a-shell-v140) and [HANDOVER.md](../HANDOVER.md). Remaining gaps are planned Tier 8 (GPU parity + workstation hardening); they are required scope, not dropped. Tier 7 (audio + master delivery) shipped in 1.5.0.

---

## 2. Document Stack

| Document | Purpose |
|---|---|
| **[PRD.md](./PRD.md)** | Product requirements, personas, functional/non-functional requirements, and an implementation-status matrix |
| **[TIERED_PLAN.md](./TIERED_PLAN.md)** | Tier 1 through Tier 6 milestones and verification gates |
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
|   |-- cel-audio/          # L1: LPC formant lip-sync DSP (no audio device yet)
|   |-- cel-mcp/            # L2: CLI (clap + --json) + MCP stdio server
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
