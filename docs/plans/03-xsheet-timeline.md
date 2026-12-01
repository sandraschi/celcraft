# Plan 03: exposure sheet and timeline

**Goal:** the cell, column and frame operations an animator uses all day, with the target's names and shortcuts.

**Manual chapters:** "Working in Xsheet/Timeline" (Working with Cells, Working Globally with Frames, Using Sub-Xsheets, Creating a Soundtrack, Lip-syncing, Using Memos), "Printing Xsheets". **Depends on:** plan 02. **Size:** 3 sessions.

## Current state

- Engine: `XSheetSetCell`, `XSheetClearCell`, `XSheetGet`; `XSheet::set_exposure`, `clear_exposure`, `ensure_column`. A cell is `{ level_frame, is_hold }`; a hold repeats the drawing above.
- UI (`app.rs` around the "X-Sheet (Spreadsheet Workstation)" heading): a grid of buttons, one per cell; click toggles; keys `K` keyframe, `H` hold, `+` / `-` extend or reduce, `Delete` clear, arrows move; copy and paste of a cell; only three rows visible at the default window size (layout problem, plan 08).
- Audio: one dialogue WAV, waveform, LPC lip-sync writes mouth shapes into a `Dialogue` column.
- No selection of ranges, no insert or delete of frames, no cycles, no sub-sheets, no memos, no timeline mode.

## Model changes

- The target has no "hold" flag: a cell names a drawing, and a run of the same drawing is drawn as a line. Keep `is_hold` in the file for compatibility but treat it as display only; all new operations work on "which drawing is in this cell". Add `XSheet::drawing_at(col, frame)` and make the compositor use it.
- Selection: `CellRange { col0, col1, frame0, frame1 }` in the UI; engine commands take ranges.

## Operations to implement (each a `Command`, each with a test)

| Target operation | Command | Notes |
|---|---|---|
| Select cells, columns, frames | UI only | click, shift-click, drag; column header selects column; row number selects frame |
| Cut, copy, paste, paste into, delete, insert | `CellsCopy/Cut/Paste { range, mode }` | paste modes: insert (shift down) and overwrite; a preference in the target |
| Insert / remove frames globally | `FramesInsert { at, count }`, `FramesRemove` | shifts every column and camera keyframes |
| Step 1s, 2s, 3s, 4s | `CellsStep { range, step }` | re-exposes on ones, twos, threes |
| Each 2, 3, 4 | `CellsEach { range, each }` | keeps every n-th |
| Reverse, swing, random | `CellsReverse`, `CellsSwing`, `CellsRandom { seed }` | random must be seeded |
| Repeat (cycle) | `CellsRepeat { range, to_frame }` | the usual walk-cycle tool |
| Increase / decrease step | `CellsStretch { range, delta }` | the existing `+` / `-` keys become this |
| Time stretch | `CellsTimeStretch { range, new_len }` | nearest-drawing resample |
| Autoexpose / fill empty cells | `CellsFillHolds { range }` | |
| Duplicate drawing | `DrawingDuplicate { level, frame }` | makes the next cell an independent copy |
| Drag the smart tab | UI | drag the selection's bottom edge to extend the sequence or the hold |
| Reframe with empty inbetweens | later | |
| Memos (notes on the sheet) | `MemoAdd/Edit/Remove { frame, col, text, color }` | saved in the project, shown in grid |
| Column: clone, collapse, lock, camera stand toggle, preview toggle | from plan 02 plus `ColumnClone` | |
| Sub-sheets: collapse selection into a sub-sheet, open, explode | `SubSheetCollapse`, `SubSheetExplode` | needs `Level` kind `SubSheet { xsheet }`; recursion limit; do last |
| Sound column | `SoundColumnAdd { path, start_frame }` | several WAVs at offsets; mix on render (`cel-audio`) |
| Lip-sync apply | existing | also accept the target's lip-sync data file (`.dat` from the external tool) **UNVERIFIED format** |
| Print / export sheet | `ExportXSheetPdf` or HTML | search crates.io for a PDF writer first; HTML is acceptable as step one |

## UI steps

1. Replace the button grid with a virtualised table (egui `Grid` inside a `ScrollArea` with row culling, or `egui_extras::TableBuilder`; check it is already a dependency before adding). Rows = frames, sticky header, sticky frame-number column, current-frame highlight, play-range markers.
2. Range selection and the smart tab.
3. Right-click menu with the table's operations; the same in the Modify menu (Craft menu standard: every new tool needs a menu entry).
4. Shortcuts as in the target where they do not collide with the Craft standard; list them in Help > Shortcuts. **UNVERIFIED:** the target's default keys; read them from the manual's "Keyboard Shortcuts" chapter or the installed `tahomastuff` shortcut file.
5. Timeline mode (horizontal layers) is a second view of the same model; do it only after the sheet is complete.

## Tests to write first

`step_twos_turns_abcd_into_aabbccdd`, `each_two_keeps_first_of_every_pair`, `reverse_and_swing`, `repeat_cycles_a_range_up_to_a_frame`, `insert_frames_shifts_all_columns_and_camera_keys`, `paste_insert_shifts_down_and_paste_overwrite_does_not`, `random_is_reproducible_with_a_seed`, `time_stretch_to_half_length`, `collapse_then_explode_restores_the_columns`, `a_memo_survives_save_and_open`, `two_sound_columns_mix_at_their_offsets`. UI: `dragging_the_smart_tab_extends_a_hold`, `the_grid_culls_rows_outside_the_viewport` (render 2000 frames headless, assert frame time or widget count).

## Acceptance

Take one sample scene from plan 00; perform each table operation in CelCraft and in the reference GUI (needs D4, or do it once by hand and save the scenes as fixtures); the resulting scene files expose identical cells.

## Traps

- Frame numbers are 1-based in the UI and in `XSheet`; keep that.
- Camera keyframes and shots (`Project.shots`) reference frames; every frame-shifting command must move them.
- The UI's private `exposures` map must die here: read cells from the engine each frame through a cached `XSheetGet`, or the two will drift again.
