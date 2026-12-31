# CelCraft User Guide

Welcome to CelCraft, a pure-Rust digital ink-and-paint and classical 2D animation workstation. Draw and ink on a dual-channel indexed raster canvas, time exposures on an X-sheet, add multiplane camera moves, weather particles and LPC lip-sync, and export PNG, MP4, GIF, OpenEXR 16F or ProRes 4444.

![CelCraft workstation showing Neon Alley Cat demo with X-sheet and palette](../images/workstation-dark-alley-cat.png)

## Start here

1. [Getting started](getting-started.md): install CelCraft, open the three bundled animation demos (`meadow-kite`, `alley-cat`, `cockpit-lock`) and render your first MP4/GIF.
2. [Drawing, ink, paint and palettes](drawing-ink-and-paint.md): dual-channel ink/paint canvas (`.tlv` paradigm), brushes, Windows Ink pressure, lazy stabilizer, bucket flood fill, vector tape barriers and Isolate Swatch audit mode.

## Timing, scanning and rendering

3. [X-sheet, multi-shot and lip-sync audio](xsheet-and-audio.md): exposure sheet keys (`K`, `H`, `+`, `-`), multi-shot management, CPAL audio playback, waveform peaks and WAV-to-X-sheet LPC lip-sync.
4. [Scans, background plates and character cutout](scans-plates-and-cutout.md): Sauvola scan binarization, 3-peg alignment, plate import, character cutout (`foreground-v1`, `isnet`, `toonout`), contour tracing and `.tlv`/`.tnz` interop.
5. [Camera, normal maps, post-FX and delivery](camera-fx-and-delivery.md): multiplane 3D camera parallax & bokeh, GPU 2.5D rim lighting, atmospheric particles, PNG/MP4/GIF, OpenEXR 16F and ProRes 4444 export.

## Automation and help

6. [Working headless (CLI and MCP)](working-headless.md): `cel-mcp` JSON subcommands, 88-tool stdio MCP server and bundled demos pipeline.
7. [Troubleshooting, safety and shortcuts](troubleshooting-and-faq.md): `render-frame` metadata-only note, 1-based frames, ONNX cutout weights, CLI state rules and keyboard shortcuts.

## About this guide

- Every chapter here focuses on practical animation tasks. Technical specs, plans and parity checklists stay in `docs/`.
- The same chapters also build the offline PDF and EPUB 3 Owner's Manual in `docs/booklet/`.
