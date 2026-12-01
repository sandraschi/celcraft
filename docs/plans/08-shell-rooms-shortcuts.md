# Plan 08: the shell (layout defects, rooms, viewer, shortcuts)

**Goal:** fix what the first look at the window found, then give the workstation the target's working arrangement: task rooms, dockable panels, a flipbook, familiar shortcuts.

**Manual chapters:** "Interface Overview", "Using the Viewer", "Keyboard Shortcuts". **Depends on:** step 1 on nothing (do it before any other plan); the rest grows with plans 02 to 07. **Size:** 2 to 3 sessions.

## Step 1: defects seen on 2026-12-01 (do first)

Evidence: `docs/images/workstation-*.png`, `docs/STORYTOLD_BETA_TODO.md` P1.

1. **Camera and effect rows are cut off** at the right edge at 1920 px ("pas...", "gol..."). In `app.rs` near the labels "3D Multiplane Camera:", "Post-FX:", "Atmosphere:" the rows are single `ui.horizontal` strips. Make them `horizontal_wrapped` or move them into a collapsible side panel. Test: headless layout at 1280, 1600 and 1920 px wide asserts no widget rectangle exceeds the panel's right edge (use `egui::Context::run` and inspect response rects; there is a headless test to copy: `headless_panel_layout_and_toggles_render_cleanly`).
2. **Chat sidebar:** "Export .md" and "Copy MD" are drawn over the panel title (`chat_dock.rs` near the title label). Put the buttons on their own row.
3. **UI scale:** the default is large; at 1600 px the stage is clipped behind the sidebar, and the X-sheet shows three rows. Check what sets `pixels_per_point` or the text sizes (`skins.rs` `apply_visuals` sets body 14.5, heading 20). Add View > UI Scale presets, persist the choice, and make Ctrl+wheel zoom the UI when the pointer is not over the stage (over the stage it zooms the canvas; this is a standing requirement of Sandra's for every craft app).
4. **Stage with Camera View off still shows the plate under the cel.** Decide: drawing view should show the cel on paper with the plate dimmed or hidden by a toggle; make it explicit (View > Show Background While Drawing).
5. **Verify by hand in the window** (needs D4): File > Save As, Open, Open Recent; every shortcut listed in Help; Ctrl+wheel zoom; the Kanban, Asset Depot, LLM, Settings and Help tabs; bucket fill result. Record each as works or broken in the handover. These were not covered on 2026-12-01.
6. **Contrast rule:** `skins::legible` already fixes accent text in the light skin. Check the other eight skins the same way: for each `SkinId`, compute contrast of `text_primary` and every accent on `panel_bg` and `card_fill`; a test `every_skin_meets_text_contrast` with the 7:1 threshold. No light grey on white, ever.
7. **Split `app.rs`** (4400 lines) while touching it: toolbox, stage, x-sheet, menus, camera/effects, status bar into modules under `crates/cel-ui/src/`. Pure moves, one module per commit, tests green each time. Later plans add a lot of UI; this is the moment.

## Step 2: rooms

The target groups panels into task rooms; the default set is roughly **Cleanup, Drawing, Palette (or Paint), Animation, Xsheet, Timeline, Browser, FX, Render** (**UNVERIFIED** exact default list; read "Interface Overview"). CelCraft has tabs Workstation, Kanban, Asset Depot, Demos, LLM, Settings, Help.

- Keep the Craft menu standard (eight menus) and the existing tabs. Inside Workstation add a room bar: Drawing, Paint, Xsheet, Animation, FX, Cleanup, Render. A room is a saved panel layout.
- Panels become dockable: use `egui_dock` (search crates.io to confirm it is current and check its licence) instead of hand-placed side panels. Layout saved per room in the per-user data folder; Window > Reset Layout already exists and must reset rooms.
- Panel inventory to reach: Viewer, Toolbar, Tool Options, Level Strip, Style Editor, Level Palette, Studio Palette, Xsheet, Timeline, Function Editor, Schematic, FX Settings, Cleanup Settings, Scene Cast, File Browser, Flipbook, Color Model, Task list (render queue), History (undo list).

## Step 3: viewer and flipbook

- Viewer modes: camera view, drawing (table) view; overlays: field guide, safe area, camera frame, onion skin, checks (transparency, ink, paint, gap, fill, black or white background). The checks are what painters use to find holes; they are cheap and high value.
- Playback: loop, ping-pong, frame-rate indicator, play range markers, sound scrub.
- **Flipbook:** a separate viewer of rendered frames with compare (split wipe against another render), histogram, save. Uses the frames cache the Camera View already has.
- **Preview** (render current frame through the full graph) versus **Sub-camera preview**.

## Step 4: shortcuts and command palette

- A single table of commands (id, menu path, default shortcut) drives menus, the command palette (exists, Ctrl+Shift+P) and Help > Shortcuts. Today menu items are written inline.
- A "target-compatible" shortcut preset alongside the Craft default, switchable in Settings; users can rebind; stored per user. Take the target's defaults from its manual chapter or its shipped shortcut file under the stuff folder.

## Step 5: scene cast and file browser

A panel listing levels (from plan 02) with folders, and a file browser that previews levels and drags them into the sheet. Uses `rfd` dialogs already present for open and save.

## Tests

`no_widget_overflows_at_1280_1600_1920`, `every_skin_meets_text_contrast`, `ui_scale_persists_across_restart`, `ctrl_wheel_over_the_stage_zooms_the_canvas_and_elsewhere_the_ui`, `reset_layout_restores_every_room`, `every_menu_command_is_in_the_command_table`, `shortcut_presets_have_no_duplicate_bindings`.

## Acceptance

At 1280x720, 1600x900 and 1920x1080 nothing is clipped in any room, in the dark default and the light skin; screenshots retaken into `docs/images/` and listed in `ATTRIBUTION.md` (the gate fails on an unlisted image).

## Traps

- `tofu_guard.rs` lists UI strings to check for missing glyphs; new labels with symbols must be added there.
- egui immediate mode: panel state lives in `CelApp`; dock state must serialise without holding references.
- The naming gate applies to skin and room names too.
