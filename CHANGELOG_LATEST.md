# CelCraft v2.1.0 (2026-11-27)

## Highlights (Tier 14 and Tier 15)
- **Procedural Shinkai atmospheric particles (Tier 14):** Frame-coherent `Rain`, `Snow`, `CherryBlossoms`, and `DustMotes` (`ConfigureParticles` / `cel_configure_particles`), rendered live on the Stage Viewport and in delivery.
- **Live Stage Post-FX & Layer controls (Tier 14):** Tweaking Bloom, Sun Shafts, Grade Preset, Grain, or Atmosphere updates the interactive Stage Viewport immediately; added `Add Plate Layer...` dialog.
- **Keyframe inbetweening (Tier 15):** `GenerateInbetweens` (`cel_generate_inbetweens`) interpolates motion/scale between keyframes and exposes intermediate drawings on the X-sheet.
- **Click-prompted cutout refinement (Tier 15):** Pure-Rust, zero-weights `RefineCutout` (`cel_refine_cutout`) adds or carves regions from any cutout mask using positive/negative seed clicks.
- **Studio interop (Tier 15):** Horizontal transparent PNG sprite-sheet export (`ExportSpriteSheet` / `cel_export_sprite_sheet`) and GIMP/Krita/Clip Studio `.gpl` palette export/import (`ExportPaletteGpl` / `ImportPaletteGpl`), plus File menu dialogs.
- **MCP surface:** 68 stdio JSON-RPC (`2026-07-28`) tools.
- **Verification:** 77 passed / 0 failed / 2 ignored (79 total) on parallel `cargo test --workspace`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, app/CLI/MCP smoke green.
