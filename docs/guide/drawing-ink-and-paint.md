# Drawing, ink, paint and palettes

CelCraft uses a 32-bit packed dual-channel indexed raster canvas (`cel-tlv` paradigm: `12-bit ink | 12-bit paint | 8-bit tone`) backed by dynamic palette lookup tables. Changing a swatch recolors every cel that uses it immediately.

## Stage navigation and drawing tools

- **Stage controls**: middle-mouse drag to pan, `Ctrl + Mouse Wheel` to zoom (`0.25x` to `8.0x`), plus canvas rotation.
- **Brushes & stylus**: hard and soft round brushes, tapered Bezier ink, variable brush radius, hardness and opacity, **Windows Ink** pen-pressure radius scaling (`cel-ink`), and a `0.42` lazy stabilizer for smooth linework.
- **Eraser, Picker & Select**: `EraseStroke`, `SampleCel` eyedropper, and marquee `Select` region transform (`TransformCel`).

## Flood fill, vector tape and audit mode

- **Anti-aliasing aware Bucket fill**: flood-fills the paint channel without damaging ink contours, with directional autogap bridging.
- **Non-destructive Vector Tape**: place quadratic Bezier tape barriers (`cel_vector_tape_add`) to seal open hair or garment silhouettes for filling without polluting the permanent ink channel.
- **Isolate Swatch (Audit Mode)**: choose **Modify -> Isolate Active Swatch** (`cel_palette_isolate_swatch`) to highlight a single paint index (`1..4095`) and spot pinholes or leaks before final render.
- **Palette limits**: palette indices are 12-bit (`1..4095`); index `0` is always transparent/unpainted.
