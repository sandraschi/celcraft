# Plan 04: drawing, painting and the palette

**Goal:** the raster drawing and painting tools of the target, acting on any column, with a style editor and shared palettes.

**Manual chapters:** "Drawing Animation Levels", "Editing Animation Levels", "Managing Palettes and Styles", "Painting Animation Levels". **Depends on:** plan 02. **Size:** 4 sessions.

## Current state

- Tools in the toolbox (`app.rs`): Pen, Bucket, Tape, Picker, Eraser, Select. Brush radius, hardness, opacity; pressure scales radius on Windows Ink (`cel-ink`); a 0.42 lazy stabiliser.
- Engine: `DrawStroke`, `DrawSoftStroke`, `DrawBezierInk`, `EraseStroke`, `PaintFill { use_autogap }`, `FloodFill`, `SampleCel`, `TransformCel` (rectangular region move, scale, rotate), `AutoCelShadow`, `AutogapBridge`, `VectorTapeAdd` (writes to a test barrier, not to project cels), `PaletteSetSwatch`, `PaletteIsolateSwatch`, `GenerateInbetweens`.
- Palette: `Palette { swatches: index, name, color, tag }`; `.gpl` import and export. One palette per project.
- Onion skin: backward and forward counts, fixed tint.
- Undo: whole-project snapshots, 20 deep.

## Work packages

### A. Fill tool modes (the paint room's core)
Target's fill has types **Normal, Rectangular, Freehand, Polyline** and modes **Lines, Areas, Lines & Areas**, plus options **Selective**, **Onion Skin** (fill by picking through to the next drawing), **Frame Range**, **Segment**, and **Fill Depth / Maximum Gap** (**UNVERIFIED** exact option names; check the "Painting Animation Levels" chapter).
- `PaintFill` gains `mode: Areas | Lines | LinesAndAreas`, `selective: bool`, `region: Option<Shape>` (rect, polygon), `frame_range: Option<(u32,u32)>`, `max_gap: u32` (wire the existing autogap distance).
- "Lines" recolours ink (ink style index) of the connected stroke under the cursor; needs connected-component over ink pixels in `cel-tlv/src/fill.rs`.
- Tests: `fill_lines_recolours_only_the_connected_stroke`, `rectangular_fill_paints_every_closed_area_inside`, `selective_fill_skips_painted_areas`, `frame_range_fill_repeats_at_the_same_point_on_each_drawing`, `max_gap_zero_leaks_and_max_gap_ten_does_not`.

### B. Tape and gap closing on project cels
`VectorTapeAdd` must write an ink line of a reserved "tape" style into the current cel (visible in a check mode, invisible in render) or a per-drawing barrier stored with the drawing. Add **Gap Check** and **Fill Check** display modes (target: "Checks"). Tests: `tape_closes_a_gap_for_fill_and_does_not_render`.

### C. Paint brush and style picker
Target's **Paint Brush** paints areas or lines with a brush without flood; **Style Picker** picks line or area style; **RGB Picker**. Add `PaintBrushStroke { mode }`; Picker gains a lines/areas switch.

### D. Raster brush engine
- Pressure curve editor (a 4-point curve mapping pressure to size), min and max size, smoothing value, **Pencil** mode (no antialiasing) versus smooth; brush presets saved under the per-user data folder.
- Textured or bristle brushes apply to full-colour levels in the target (it bundles MyPaint brushes; those files have their own licence, do not copy them). For painted levels the tone channel already gives antialiased ink. Scope here: curve, presets, pencil mode. Tests: `pressure_curve_maps_half_pressure_to_the_configured_size`.

### E. Geometric and type tools
Line, rectangle, ellipse, polyline, arc, regular polygon into ink (reuse `draw_bezier_ink` and `Cel::arc` logic from `demos.rs`; move those helpers into `cel-tlv` as public API). Type tool: later.

### F. Selection
Rectangular exists. Add freehand (lasso) and polyline selection, and for painted levels "select by style". Operations: move, scale, rotate, flip, cut, copy, paste across drawings and levels. `TransformCel` takes a mask instead of a rectangle. Tests: `lasso_selection_moves_only_pixels_inside`.

### G. Eraser modes
Normal, rectangular, freehand; lines only, areas only, both; selective by current style; frame range.

### H. Style editor and palettes
- `Palette` gains pages and a `StyleKind` (start: `Plain`; keep imported unknown kinds tagged, from plan 01).
- **Level palette** per level and a **Studio Palette** library folder under the per-user data folder; drag a studio palette onto a level; "link" so edits propagate (**UNVERIFIED** exact semantics).
- Style editor panel: wheel, RGB and HSV sliders, hex, old/new chips, **auto apply** toggle; **Color Model** viewer (load a reference image, pick styles from it).
- Palette operations: new style, new page, cut/copy/paste styles, merge styles, "remove unused styles", toggle link.
- Commands: `PaletteNewStyle`, `PaletteNewPage`, `PaletteMergeStyles`, `PaletteRemoveUnused`, `StudioPaletteSave/Load/List`.

### I. Onion skin and shift-and-trace
Fixed onion (specific frames) and relative onion (offsets), separate tints for before and after, opacity falloff; **Shift and Trace** (move the neighbouring drawings temporarily for inbetweening). UI state only, plus a preview command.

### J. Undo
Replace snapshots with per-command inverse records for cel edits: store the dirty rectangle's old pixels (RLE) per stroke. Keep snapshots for structural commands. Tests: `undo_of_a_stroke_restores_only_its_rectangle`, `one_hundred_strokes_use_less_memory_than_two_snapshots`.

## Order

A, B, F, G (what painters need), then H, then D, C, E, I, J. Each package: tests, engine, CLI/MCP, toolbox option bar, menu entry, docs.

## Acceptance

Paint one real scanned-and-cleaned drawing from the samples completely in the window using only the fill modes, tape and eraser; the saved level opens in the reference with the same styles per region (compare via `tconverter`).

## Traps

- Tool option bars need space the 1920 px layout does not have (plan 08 step 1 first).
- Anything that changes pixels must bump the UI's `paint_rev` so the stage texture refreshes, and must go through the engine so CLI and MCP see it.
- Recolouring a swatch already recolours every cel (palette indirection); do not "bake" colours anywhere.
