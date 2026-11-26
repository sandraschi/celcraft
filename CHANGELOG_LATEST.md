# CelCraft v1.9.0 (2026-11-27)

## Highlights (Tier 11 and Tier 12)
- **Soft round brush (Tier 11.1):** Pure-Rust radial falloff (`hardness`), `opacity`, and stamp `spacing` in `cel-tlv`, wired through `DrawSoftStroke` / `draw-soft-stroke` / `cel_draw_soft_stroke` and Toolbox sliders in `cel-ui`.
- **OpenToonz `.tlv` round-trip (Tier 11.3):** File-based `ExportTlv` and `ImportTlvFile` commands, CLI subcommands, MCP tools (`cel_export_tlv`, `cel_import_tlv_file`), and native `rfd` File menu dialogs. MCP surface is now 55 tools.
- **Window panel show/hide & Ctrl+wheel zoom (Tier 12.2):** Real `Window` menu visibility checkboxes (`Toolbox`, `Palette Studio`, `Stage Viewport`, `Spreadsheet X-Sheet`, `AI Chat Dock`) with `Reset Panel Layout`, plus `Ctrl + mouse wheel` stage zoom.
- **GPU normal-map synthesis (Tier 12.4):** WGSL 3x3 Sobel compute shader on the Dx12/CPU split matching CPU normals within `1e-4`.
- **Verification:** 64 passed / 0 failed / 2 ignored (66 total) on parallel `cargo test --workspace`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, `cel-ui --smoke` green.
