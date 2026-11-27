# CelCraft v2.0.0 (2026-11-27)

## Highlights (Tier 13 - Shinkai Compositor, Post-FX, and Native Stage)
- **Multi-layer Z-stack & keyframed camera:** Depth-sorted `SceneLayer` compositing (`Plate` and `CelColumn` layers with `z_depth`, `opacity`, and `Normal`/`Multiply`/`Screen`/`Add`/`Overlay` blend modes) plus keyframed multiplane camera splines (`Linear`, `EaseInOut`, `Cubic`) evaluated per frame in delivery.
- **wgpu Shinkai post-FX & live 2.5D rim lighting:** Separable bloom/halation, radial sun shafts, color-grade presets (`shinkai_golden_hour`, `shinkai_twilight`, `ghibli_pastoral`, `cyberpunk_neon`), film grain (`POSTFX_SHADER` on Dx12/CPU matching within 1/255), and live GPU 2.5D normal-map rim light wired into delivery character cels.
- **Native-res pan/zoom/rotate stage & Select/Transform:** Interactive stage now runs 1:1 native up to 1920x1080 (no more 560x315 proxy), with rotated GPU mesh rendering, middle-mouse pan, `Ctrl + wheel` zoom (`0.25x..8.0x`), `Select` marquee + `TransformCel` (move/scale/rotate), and live Post-FX / Camera Keyframe controls.
- **MCP surface:** 62 stdio JSON-RPC (`2026-07-28`) tools.
- **Verification:** 71 passed / 0 failed / 2 ignored (73 total) on parallel `cargo test --workspace`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, `cel-ui --smoke` green.
