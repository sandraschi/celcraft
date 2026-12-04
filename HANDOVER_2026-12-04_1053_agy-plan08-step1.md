# Handover 2026-12-04 10:53 - Agy - Plan 08 Step 1 (layout, scale, contrast, drawing view)

Continues `HANDOVER_2026-12-01_2305_claude-window-release-kite.md`.

**Clean-room status:** Clean session (never read OpenToonz/Tahoma2D source code or sealed commit `b392e70`).

## State

- `master` holds everything; `v2.5.0` remains the latest published release.
- Local gate `cargo xtask ci` green (all 7 steps: fmt, clippy, test, assets, layers, wasm, deny).
- Measured workspace tests: **129 passed, 0 failed, 2 ignored** (131 total; `cel-ui` 26/26).

## Done in this session

1. **Plan 08 Step 1.1 (overflow fix):** Extracted `CelApp::render_camera_fx_group` in `crates/cel-ui/src/app.rs` with compact 76 px sliders and wrapped sub-rows for Camera, Post-FX, and Atmosphere. Verified by `no_widget_overflows_at_1280_1600_1920`.
2. **Plan 08 Step 1.2 (Chat Dock overlap):** Moved `Expand`/`Restore`, `Clear`, `Copy MD`, and `Export .md` onto their own `horizontal_wrapped` row below the panel title in `crates/cel-ui/src/chat_dock.rs`, and routed `Export .md` through `paths::export_folder("chats")`.
3. **Plan 08 Step 1.3 (UI scale + Ctrl+wheel routing):** Added `View > UI Scale` presets (`85%` to `140%`), persisted `AppSettings` (`ui_scale`, `skin`, `backdrop`, `show_background_while_drawing`) to `settings.json` under `paths::data_dir()` (`ui_scale_persists_across_restart`), and routed `Ctrl + mouse wheel` to canvas zoom over the stage and UI scale zoom elsewhere (`ctrl_wheel_over_the_stage_zooms_the_canvas_and_elsewhere_the_ui`).
4. **Plan 08 Step 1.4 (Drawing view background toggle):** Added `View > Show Background While Drawing` (default `false`: drawing view shows active cel on clean animation paper unless enabled), verified by `drawing_view_respects_show_background_toggle`.
5. **Plan 08 Step 1.6 (9-skin 7:1 contrast):** Normalized `SkinPalette::for_skin` accents against both `panel_bg` and `card_fill` in `crates/cel-ui/src/skins.rs`, verified across all 9 `SkinId`s by `every_skin_meets_text_contrast`.
6. **Repo hygiene:** Removed ~35 stale untracked `.bak` files from 2026-12-01.

## Not done / Next

- **Plan 08 Step 1.5:** Hand-driving the live window (needs Sandra's yes on D4).
- **Plan 08 Step 1.7:** Splitting `crates/cel-ui/src/app.rs` (~4,500 lines) into focused UI modules.
- **Plan 00 (`docs/plans/00-oracle-harness.md`):** Black-box oracle harness against installed Tahoma2D (`tcomposer.exe`, `tconverter.exe`, `tcleanup.exe`) and local sample scenes in `demo-output/oracle/`.
