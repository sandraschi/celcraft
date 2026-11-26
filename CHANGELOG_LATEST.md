# CelCraft v1.8.0 (2026-11-27)

## Highlights (Tiers 8, 9, and 10)
- **Scene workstation (Tier 8):** Native file dialogs, recent project list, base64 RLE project files, background plate import, X-sheet character cel lookup, weight-free/ISNet/ToonOut character cutouts, Dx12 wgpu compute over-blend and multiplane parallax, and Windows Ink (`WM_POINTER`) pen pressure.
- **Drawing room (Tier 9):** Variable brush radius (`DrawStroke`), `EraseStroke`, `SampleCel` picker, solid-ink Tape bridge, pen-pressure radius scaling, lazy stroke stabilizer (0.42), real `NewDrawing` level frame creation, and native file dialogs for dialogue WAV and Sauvola scan ingest (`ImportScan`).
- **Timeline composite (Tier 10):** Delivery parallax and CPU bokeh (aperture > 0.5, capped at 4 px), timeline audio seek and scrub (`SeekAudio`), dialogue WAV muxing into `animation_dialogue.mp4`, project-resolution exports, and multi-shot management (`AddShot`, `RenameShot`, `SelectShot`, `ListShots`).
- **MCP surface:** 52 stdio JSON-RPC (`2026-07-28`) tools plus bundled CelCraft skills and Welcome Screen.
- **Verification:** 61 passed / 0 failed / 2 ignored (63 total) on parallel `cargo test --workspace`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, `cel-ui --smoke` green.
