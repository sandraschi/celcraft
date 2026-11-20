---
name: celcraft-ink-paint
description: Dual-channel .tlv ink-and-paint, directional autogap, vector tape, Sauvola scan binarization, and 2.5D normal map lighting in CelCraft.
---

# CelCraft Ink, Paint & Scan Cleanup

Use this skill when working with CelCraft's 32-bit packed dual-channel canvas (`12-bit ink | 12-bit paint | 8-bit tone`), palette LUTs, or scanned paper cels.

## 1. Palette Management & Swatch Audit

- List active swatches: `cel_palette_list`
- Add or recolor a swatch (`index` in `1..4095`; `0` is transparent): `cel_palette_set` (`index`, `name`, `r`, `g`, `b`, `a`, optional `tag`)
- Isolate a single swatch to audit leaks/pinholes (omit `index` to clear): `cel_palette_isolate_swatch` (`index`)
- Inspect 32-bit canvas memory footprint: `cel_canvas_info` (`width`, `height`)

## 2. Ink Strokes, Vector Tape & Autogap Flood Fill

- Draw a 1-pixel ink stroke on `paint_<frame>`: `cel_draw_stroke` (`frame`, `x0`, `y0`, `x1`, `y1`, `ink_style`, `ink_tone`)
- Flood-fill the paint channel of `paint_<frame>` (ink cores stop the fill): `cel_paint_fill` (`frame`, `x`, `y`, `paint_style`)
- Run engine autogap barrier detection: `cel_autogap_bridge` (`max_gap_distance`, `cone_angle_deg`)
- Run AA-aware scanline flood fill with autogap containment: `cel_flood_fill` (`seed_x`, `seed_y`, `paint_style`, `use_autogap`)
- Place a non-destructive quadratic Bézier barrier without altering ink pixels: `cel_vector_tape_add` (`x0`, `y0`, `x1`, `y1`, `x2`, `y2`)
- Propagate paint seeds across adjacent frames via block optical flow: `cel_optical_flow_propagate` (`seed_x`, `seed_y`, `shift_x`, `shift_y`)

## 3. Paper Scan Ingest & 2.5D Rim Lighting

- Compute Acme/Oxberry 3-peg affine registration: `cel_peg_align` (`center_x`, `center_y`, `angle_deg`)
- Binarize a scanned pencil line drawing using $O(1)$ Sauvola SAT: `cel_binarize_scan` (`width`, `height`, `window_radius`, `k`)
- Batch-ingest scanned cels with peg deskew + Sauvola binarization: `cel_scan_ingest_batch` (`level_name`, `width`, `height`, `frame_count`)
- Synthesize 2.5D surface normal maps and rim lighting from flat mattes: `cel_normal_map_synthesize` (`width`, `height`, `lx`, `ly`, `lz`, `ambient`)
