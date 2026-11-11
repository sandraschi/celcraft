# CelCraft

**Digital ink-and-paint and classical animation workstation in pure, safe Rust.**

Designed as a modern, clean-room replacement for OpenToonz and the legacy Studio Ghibli / Toonz Harlequin toolchain.

---

## Architecture & Tenets

- **Separation of Concerns:** Headless core engine with functional, immutable frame states decoupled from the immediate-mode UI (`egui`).
- **Dual-Channel Indexed Raster Canvas (`.tlv` paradigm):** 32-bit packed word separating ink stroke contours from flood-filled paint areas, backed by dynamic palette Lookup Tables (LUTs).
- **Native Agent and Automation Readiness:** Built around command patterns and FastMCP / JSON-RPC stdio interfaces for programmatic control, batch processing, and autonomous pipeline workflows.
- **Pure Safe Rust:** `#![forbid(unsafe_code)]` with zero-panic clippy walls.

---

## Workspace Structure

```text
crates/
├── cel-tlv/        # L1: 32-bit packed raster buffer, ink-over-paint blend, autogap barriers
├── cel-dsp/        # L1: Acme/Oxberry peg alignment geometry, Sauvola adaptive binarization, SAT
├── cel-audio/      # L1: Audio playback, vertical waveform cache, LPC formant lip-sync (A/I/U/E/O)
├── cel-render/     # L1: Evaluator DAG abstractions, palette LUT resolver, OpenEXR/ProRes export
├── cel-core/       # L1: Document AST, palette models, X-sheet matrix, Command::dispatch bus
├── cel-mcp/        # L2: CLI-first binary (clap + --json) + MCP stdio server
└── cel-ui/         # L3: Native GPU desktop workstation (egui / eframe)
```

---

## Quick Start

```powershell
# Run workspace tests
cargo test --workspace

# Run clippy gates
cargo clippy --workspace --all-targets --all-features -- -D warnings

# Run CLI status command (human-readable or JSON)
cargo run -p cel-mcp -- status --json

# Run MCP 2024-11-05 server over stdio
cargo run -p cel-mcp -- mcp

# Run headless UI smoke check
cargo run -p cel-ui -- --smoke
```
