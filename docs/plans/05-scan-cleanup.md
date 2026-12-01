# Plan 05: scan and cleanup

**Goal:** paper drawings in, registered and cleaned painted-raster drawings out, with a previewed settings panel.

**Manual chapters:** "Scanning Paper Drawings", "Cleaning-up Scanned Drawings". **Depends on:** plans 00 and 02. **Size:** 2 to 3 sessions.

## Current state

- `cel-dsp`: adaptive binarisation over a summed-area table (`BinarizeScan`), three-peg registration geometry and an affine warp (`PegAlign` computes a matrix on synthetic input).
- `ImportScan` and `IngestScanBatch` turn images into ink with binarisation; no registration, no settings, no preview. `scene::import_scan_cel(path, w, h)`.
- The menu item for peg alignment is shown disabled since v2.4.0.

## What the target does (from the manual; details **UNVERIFIED** until read)

Cleanup settings have three groups:
1. **Cleanup:** autocentre on or off, pegbar holes position (bottom, top, left, right), field guide, rotate (0, 90, 180, 270), flip, save-in folder.
2. **Processing:** line processing none, greyscale or colour; antialias standard, none or morphological; sharpness; despeckling; MLAA intensity; for colour: per-colour brightness, contrast, threshold, hue range.
3. **Camera:** the cleanup camera size and resolution, closest field, offset.
Plus: preview cleanup, camera test, save and load settings (`.cln` files), cleanup of a selection or a whole level, and the result is a painted-raster level with a cleanup palette.

## Steps

1. **Read the two chapters** and replace the list above with the real parameter names and ranges. Run `tcleanup.exe` on a scan with a saved settings file to learn its inputs (plan 00 step 1 gives the usage text).
2. **`CleanupSettings` struct** in `cel-core/src/cleanup.rs`, serde, saved per level and as loadable files in the per-user data folder. Read the target's `.cln` if its format is simple (**UNVERIFIED**).
3. **Autocentre.** Detect the three peg holes: threshold, connected components, shape filter (round centre hole, two slots for the common pegbar), fit the affine from detected to field-guide positions, warp with bilinear sampling. Use `cel-dsp`'s existing geometry; add detection. Search crates.io for connected-components and contour code before writing it (`imageproc` is the obvious candidate; check its licence against `deny.toml`).
4. **Line processing.** Greyscale: binarise with the existing adaptive method, then map grey to the tone channel so lines stay antialiased (today's import is hard-edged; this is the visible quality gap). Despeckle: remove components under n pixels. Colour: classify pixels to the cleanup palette's colours by hue distance, one ink style per colour.
5. **Commands:** `CleanupPreview { path, settings } -> image`, `CleanupLevel { level, settings }`, `CleanupSettingsSave/Load`, and `ImportScan` takes settings.
6. **UI:** a Cleanup Settings panel with the three groups, a live preview on the stage (original, processed, split view), a field-guide overlay, "Cleanup" and "Cleanup selection" actions. Re-enable the menu item.
7. **Scanner input** (TWAIN) is out of scope; "scan" means image files from a folder, watched or batch.
8. **Oracle:** run `tcleanup` and CelCraft on the same scans with equivalent settings; compare registration (hole centres within 1 px) and line masks (overlap ratio, not exact equality).

## Tests to write first

`three_peg_holes_are_found_on_a_synthetic_sheet`, `a_rotated_and_shifted_sheet_registers_to_within_one_pixel`, `despeckle_removes_dots_under_the_size_and_keeps_lines`, `greyscale_cleanup_keeps_antialiased_edges_in_the_tone_channel`, `colour_cleanup_assigns_red_and_blue_pencil_to_two_ink_styles`, `cleanup_settings_round_trip`, and an ignored oracle test `cleanup_matches_the_reference_within_tolerance`.

## Test material

Synthetic sheets generated in the test (holes plus a drawing, rotated and shifted). For real paper: ask Sandra for a few scans or photographs of pencil drawings on punched paper; none are in the repo. Until then, print-free option: render a CelCraft drawing, add holes, noise, rotation and paper tint in code.

## Acceptance

A folder of 12 scans of one shot becomes a 12-drawing level, registered so that flipping between drawings shows no jitter on a static mark, lines antialiased, ready to fill.

## Traps

- Photographs are not scans: perspective and uneven light. Registration from three points is affine only; say so in the panel.
- Large scans (A4 at 300 dpi is about 8.7 megapixels) through the adaptive binarisation must stay under a second; measure.
