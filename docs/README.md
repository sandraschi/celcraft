# CelCraft — Project Documentation Hub

**Location:** `d:\Dev\repos\celcraft\`
**Fleet Status:** Active / Tier 1 In Progress
**Architecture:** Pure-Rust ArtCraft Architecture (`Cargo.toml` at workspace root)
**Parent Standard:** [`standards/RUST_ARTCRAFT_STANDARD.md`](../../standards/RUST_ARTCRAFT_STANDARD.md)
**Creation Date:** 2026-11-11

---

## 1. Executive Summary

CelCraft is a clean-room, native Rust (`forbid(unsafe_code)`) digital ink-and-paint and classical animation workstation designed to replace **OpenToonz** and the legacy Studio Ghibli / Toonz Harlequin toolchain.

Unlike vector-based Flash/Animate clones, CelCraft targets traditional scanned-cel, paperless frame-by-frame, and feature-film animation pipelines with:
- A headless core engine decoupled from the immediate-mode UI (`egui`).
- A dual-channel 32-bit packed raster canvas (`.tlv` paradigm) separating ink contours from flood-filled paint, backed by dynamic Palette Lookup Tables (LUTs).
- Native agent and automation readiness via an embedded FastMCP / JSON-RPC stdio driver.

---

## 2. Document Stack

| Document | Purpose |
|---|---|
| **[PRD.md](./PRD.md)** | Product Requirements Document: personas, functional requirements, non-functional requirements, and acceptance criteria |
| **[TIERED_PLAN.md](./TIERED_PLAN.md)** | Tier 1 through Tier 4 execution milestones, deliverables, and Definition of Done |
| **[ARCHITECTURE.md](./ARCHITECTURE.md)** | In-depth technical architecture: memory layout, bitfield packing, autogap geometry, Sauvola SAT, and render DAG |
| **[HANDOVER.md](./HANDOVER.md)** | Rolling session handover log: current state, blockers, and next steps |

---

## 3. Workspace Crate Layout

```text
celcraft/
├── Cargo.toml                  # Virtual workspace + clippy deny gates
├── Cargo.lock                  # Committed binary workspace lockfile
├── justfile                    # check / test / fmt-check / run-mcp / run-cli / run-app
├── AGENTS.md                   # Per-repo navigation & ArtCraft containment rules
└── crates/
    ├── cel-core/               # L1: AST, X-sheet, palettes, Command bus & dispatch
    ├── cel-tlv/                # 32-bit packed raster buffer, SIMD scanlines, autogap barriers
    ├── cel-dsp/                # Acme/Oxberry peg alignment, Sauvola binarization, SAT
    ├── cel-render/             # wgpu evaluator DAG, RGBA palette LUT lookup, OpenEXR/ProRes
    ├── cel-audio/              # CPAL audio engine, vertical waveform cache, LPC lip-sync
    ├── cel-mcp/                # L2: CLI-first binary (clap + --json) + MCP 2024-11-05 stdio
    └── cel-ui/                 # L3: Native GPU desktop workstation (egui / eframe)
```

---

## 4. Quick Start

```powershell
# Navigate to repo
cd d:\Dev\repos\celcraft

# Run full test suite
cargo test --workspace

# Run clippy gate (zero warnings, deny unwrap/panic)
cargo clippy --workspace --all-targets --all-features -- -D warnings

# Run CLI status command
cargo run -p cel-mcp -- status --json

# Run MCP stdio server
cargo run -p cel-mcp -- mcp
```
