# Handover: 2026-12-23 09:52 - agy - Plan 01 Bidirectional File Interop Round-Trip

**Clean-room status:** Clean session (`docs/CLEAN_ROOM.md`). No OpenToonz or Tahoma2D source code and no sealed commit (`b392e70`) were read. All `.tlv`, `.tpl`, and `.tnz` findings were derived via black-box observation of real `opentoonz_sample` files and Tahoma2D `tcomposer.exe` / `lzodecompress.exe` runs.

## What was completed

1. **Exact `.tnz` cell drawing mapping:**
   - Added `level_frames: Vec<u32>` to `TnzColumn` in `crates/cel-core/src/tnz_import.rs`.
   - Updated `crates/cel-core/src/open_scene.rs` to populate X-sheet rows using exact 1-based drawing numbers from `col.level_frames`.
2. **Tahoma2D-compatible v71.0 `.tnz` scene writer:**
   - Added `export_tnz_toonz_v71` in `crates/cel-core/src/tnz_import.rs` (re-exported from `crates/cel-core/src/lib.rs`) including `<pegbars>` (`Camera1` with `activeboth="yes"`, `Table`, `Col1`) and `<fxnodes>` (`Toonz_columnFx` -> `Toonz_xsheetFx` -> `Toonz_outputFx`).
3. **Compressed `TLV14B1a` LZO1X writer + Table 2:**
   - Updated `crates/cel-tlv/src/toonz_tlv.rs` (`lzo1x_encode_literals`, `write_level`) to emit LZO1X M3 (`dist = 4`) back-references for repeated 4-byte pixels (`comp_size < raw_size`) and Table 2 (`frame_count * 13` bytes after `icon_table_off`).
4. **Write-side oracle verification:**
   - Added `the_reference_opens_a_level_written_by_celcraft` (`#[ignore]`) in `crates/cel-core/tests/oracle.rs`.
   - Writes a 2-frame `64x48` `TLV14B1a` level (`CelTest.tlv`), sibling `.tpl` palette (`CelTest.tpl`), and v71.0 `.tnz` scene (`celcraft_roundtrip.tnz`), invokes Tahoma2D `tcomposer.exe`, and verifies `out.0001.png` (red center pixel) and `out.0002.png` (blue center pixel).
5. **Plan 01 Step 9 docs updated:**
   - Updated `docs/gaps.md`, `docs/target-app-parity.md`, `docs/plans/01-file-interop.md`, and `CHANGELOG.md`.

## Verification (measured 2026-12-23)

- `cargo test -p cel-core --test oracle -- --ignored`: **5 passed, 0 failed, 0 ignored** (21.06s):
  - `real_sample_tnz_and_tpl_parse_cleanly`
  - `reference_frames_exist_for_every_sample_scene`
  - `every_sample_tlv_decodes_all_frames_cleanly` (24 frames across 4 `.tlv` files)
  - `open_scene_loads_real_dwanko_run_and_renders_frames`
  - `the_reference_opens_a_level_written_by_celcraft`
- `cargo xtask ci`: **all 7 steps passed** (`fmt`, `clippy`, `test`, `assets`, `layers`, `wasm`, `deny`) - **156 passed, 0 failed, 8 ignored** across workspace test targets (5 ignored oracle tests, 2 ignored in `cel-core`, 1 ignored screenshot writer in `cel-ui`).

## What was deliberately NOT done

- Pixel-for-pixel visual diff between CelCraft's composite of `dwanko_run.tnz` and Tahoma2D's `tcomposer.exe` reference render (depends on Plan 02 multi-level/DPI placement and Plan 06 camera/pegbar evaluation).
- Release tagging / publishing (requires explicit approval from Sandra per D4).

## Next steps

- Start **Plan 02 (`docs/plans/02-levels-and-xsheet.md`)**: multi-level X-sheet model with per-level DPI, bounding-box placement, and letter-suffix frame IDs (`12a`) so real `.tnz` scenes composite at exact reference scale/position.
- Or continue **Plan 08 (`docs/plans/08-ui-polish.md`)** remaining UI polish items.
