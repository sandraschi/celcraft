# CelCraft v2.2.0 (2026-11-27)

## Highlights (Tier 16 and Tier 17)
- **Tapered cubic Bezier vector ink (Tier 16):** `DrawBezierInk` (`draw-bezier-ink` / `cel_draw_bezier_ink`) draws smooth tapered anime hair and contour curves directly into `TlvCanvas`.
- **Automatic anime cel-shadow (Tier 16):** `AutoCelShadow` (`auto-cel-shadow` / `cel_auto_cel_shadow`) generates cel-shading shadow bands inside painted regions along a 2D light offset while preserving ink contours.
- **Real character-cel onion skinning (Tier 17):** `OnionSkinPreview` (`cel_onion_skin_preview`) wired into `cel-ui` for red-tinted past and cyan-tinted future ghosting of actual drawn cels.
- **Storyboard contact sheets & batch shot render (Tier 17):** `ExportStoryboard` (`cel_export_storyboard` + File menu dialog) exports multi-panel director contact sheets, and `RenderAllShots` (`cel_render_all_shots`) batch-renders all project shots into per-shot folders.
- **MCP surface:** 73 stdio JSON-RPC (`2026-07-28`) tools.
- **Verification:** 81 passed / 0 failed / 2 ignored (83 total) on parallel `cargo test --workspace`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, app/CLI/MCP smoke green.
