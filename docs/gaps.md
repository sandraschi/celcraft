# CelCraft gaps (2026-12-01)

What a user coming from a traditional ink-and-paint package would miss, and what in CelCraft is thinner than its menu suggests. Each line was checked against the code on the date above. Status words: **missing** (not there), **partial** (works in a narrow way), **engine only** (a routine exists but does not act on project cels).

## Drawing and painting

| Area | Status | Detail |
|---|---|---|
| Vector levels | missing | Cels are raster (`TlvCanvas`). Bezier ink is rasterised when drawn; there is no editable vector stroke. |
| Brush engine | partial | Hard and soft round brushes, tapered Bezier ink, eraser, picker. No textured brushes, no pressure curve editor. |
| Fill | partial | Flood fill with autogap bridging on the cel. No "fill all frames", no fill of a lasso region, no tone-aware fill thresholds in the UI. |
| Vector tape / gap guides | engine only | `VectorTapeAdd` writes to a test barrier mask, not to a project cel. |
| Paint seed propagation across frames | engine only | Optical-flow propagation runs on a synthetic canvas. Disabled in the menu. |
| Selection | partial | Rectangular marquee with move, scale, rotate. No lasso, no magic wand. |

## Scanning

| Area | Status | Detail |
|---|---|---|
| Scan import | partial | Single and batch import with Sauvola binarisation into ink. |
| Peg-hole registration | engine only | `PegAlign` computes a matrix; scans are not registered on import. Disabled in the menu. |
| Line cleanup settings | missing | No per-scan threshold, despeckle or line-thickness controls in the UI. |

## Timeline and X-sheet

| Area | Status | Detail |
|---|---|---|
| Exposure sheet | partial | Set, clear, hold, copy, paste per cell. No drag-fill, no cycle or reverse helpers. |
| Columns | partial | Columns come from the project. Only one character column is the "active cel" the stage edits; the layer stack can show others. |
| Inbetweening | partial | `GenerateInbetweens` blends two drawings; no shape matching. |
| Audio | partial | WAV import, waveform, LPC lip-sync to mouth exposures, scrub. One dialogue track. |

## Camera, layers, effects

| Area | Status | Detail |
|---|---|---|
| Layer stack | partial | Plate and cel-column layers with depth, opacity, blend mode. No layer panel for reordering by drag; layers are added through commands. |
| Camera | partial | Pan, dolly, focal distance, aperture, keyframes with easing. No rotation, no camera path display on the stage. |
| Stage vs render | partial | Camera View shows the real composite, read-only, at up to 960 px. Drawing happens in a flat view. |
| Effects | partial | Bloom, sun shafts, rim light, four grades, grain, four particle kinds. No node graph, no per-layer effects. |

## Files and delivery

| Area | Status | Detail |
|---|---|---|
| `.tnz` / `.tlv` interop | partial | Clean-room `TLV14B1a` (LZO1X) reader/writer, `.tpl` palette reader/writer, `.tnz` v71.0 scene parser/exporter, and `OpenScene` end-to-end loader. Verified against real `opentoonz_sample` files (all 24 frames across 4 `.tlv` files decode cleanly; `dwanko_run.tnz` opens and renders; Tahoma2D `tcomposer.exe` opens and renders a CelCraft-written `.tlv` + `.tpl` + `.tnz` scene). `.pli` vector columns are skipped with warnings; full pixel-level camera/FX parity with reference renders is still open. |
| Plates | partial | Reduced to 1280 px on import because the plate is stored inside the project file. |
| Render | partial | PNG sequence, EXR, ProRes 4444 through FFmpeg, MP4/GIF preview. No render queue UI, no alpha-only pass. |
| Undo | partial | Whole-project snapshots, 20 deep. |
| Platforms | partial | Developed and released on Windows. macOS and Linux build in CI (see the CI status); no release artifacts for them yet. |

## Things that are solid

Dual-channel ink/paint raster with palette indirection, flood fill with autogap, cel shadow pass, the command bus (every feature reachable from CLI and MCP), the layered delivery composite with rest-pose parallax, the three bundled demos, and 100+ tests that exercise real pixels.
