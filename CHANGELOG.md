# Changelog

All notable changes to CelCraft will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-11-11
### Added
- **Directional Autogap Containment Engine (`cel-tlv`):**
  - Endpoint terminal detection using $N_8$ connectivity.
  - Tangent departure vector ($\vec{v}_{\text{dep}}$) calculation via $k$-step skeleton backtracking.
  - Collinear convergence pairing (distance threshold, forward cone projection, opposing arrival angle).
  - Virtual 1-bit `BarrierMask` rasterization using Bresenham segments.
- **Anti-Aliasing Aware Scanline Flood Fill (`cel-tlv`):**
  - Queue-based scanline flood fill bleeding underneath semi-transparent edge pixels (`ink_tone < 180`) to eliminate white fringing.
  - Halts upon solid ink cores (`ink_tone >= 180`) and virtual barrier mask pixels.
- **Dynamic Vector Tape (`cel-tlv`):**
  - Non-destructive quadratic Bézier guide segments projected into `BarrierMask` to guide fills without modifying raw raster linework.
- **Acme/Oxberry Peg Hole Registration & Affine Warping (`cel-dsp`):**
  - Rigid affine transformation matrix derivation $[a, b, tx, c, d, ty]$ from peg hole centroids.
  - Backward bilinear interpolation warping (`warp_affine_bilinear`) with sub-pixel sampling.
- **Sauvola Adaptive Binarization (`cel-dsp`):**
  - Constant-time $O(1)$ local thresholding via Summed-Area Tables (SAT / Integral Images).
- **Universal Command Bus & MCP Surface (`cel-core`, `cel-mcp`):**
  - Added `cel_autogap_bridge`, `cel_flood_fill`, `cel_vector_tape_add`, `cel_peg_align`, and `cel_binarize_scan`.
  - Added corresponding CLI subcommands with `--json` support and pure-stdio MCP JSON-RPC handlers.
- **Desktop UI (`cel-ui`):**
  - Integrated Toolbox (Pen, Bucket, Tape), Autogap toggle, and Tier 2 in-process smoke verification.

## [0.1.0] - 2026-11-11
### Added
- Pure-Rust workspace initialization with 7 crates (`cel-core`, `cel-tlv`, `cel-dsp`, `cel-render`, `cel-audio`, `cel-mcp`, `cel-ui`).
- Dual-channel 32-bit `PackedPixel` format (`ink_style`, `paint_style`, `ink_tone`, `flags`) and ink-over-paint color blending in `cel-tlv`.
- `TlvCanvas` raster buffer with safe bounds-checked pixel manipulation.
- Document AST, `Palette` LUT (up to 4095 swatches), `XSheet` exposure matrix, and `Project` model in `cel-core`.
- Universal `Command` enum and `dispatch()` async bus with deterministic demo oracles (Ghibli, Cyberpunk, 80s OVA) in `cel-core`.
- Acme/Oxberry peg alignment geometry and constant-time ($O(1)$) Sauvola binarization with Integral Images (SAT) in `cel-dsp`.
- Evaluator DAG node types and export pipeline definitions in `cel-render`.
- 5-shape anime phoneme mapping (A, I, U, E, O) and LPC lip-sync representations in `cel-audio`.
- CLI-first binary with `--json` output across all commands in `cel-mcp`.
- Pure stdio MCP JSON-RPC 2024-11-05 server over `Command::dispatch` in `cel-mcp`.
- Native `egui`/`eframe` workstation desktop application shell with `--smoke` headless verification in `cel-ui`.
- Comprehensive documentation stack in `mcp-central-docs/projects/celcraft/` (PRD, Tiered Plan, Architecture, Handover).
