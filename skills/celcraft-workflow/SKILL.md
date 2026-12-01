---
name: celcraft-workflow
description: End-to-end CelCraft project, X-Sheet, cutout, and master render workflow using cel-mcp tools.
---

# CelCraft Production Workflow

Use this skill when driving CelCraft via MCP (`cel-mcp mcp`) or CLI (`cel-mcp <cmd> --json`) to set up projects, manage X-Sheet exposures, import plates/cutouts, and render deliverables.

## 1. Initialize or Load a Project

- Check engine health: `cel_status`
- Create a blank project: `cel_project_new` (`name`, `width`, `height`, `fps`)
- Or seed a deterministic preset: `cel_demo_scene` (`preset`: `pastoral`, `cyberpunk`, or `retro80s`)
- Open an existing `.celcraft` file: `cel_open_project` (`path`)
- Save changes at any checkpoint: `cel_save_project` (`path`)

## 2. Background Plates & Character Cutouts

- Import a PNG background plate (resampled to 640px long edge): `cel_import_plate` (`path`)
- Extract a character figure mask and store the still as plate: `cel_cutout_character` (`path`, `runner`: `foreground` | `isnet` | `toonout`)
- Trace the extracted figure boundary as 1-pixel ink on a frame: `cel_trace_contour` (`frame`)

## 3. X-Sheet Timing & Deduplication

- Inspect exposures: `cel_xsheet_get` (optional `column`)
- Assign a drawing or hold (1-based `frame`): `cel_xsheet_set_cell` (`column`, `frame`, `level_frame`, `is_hold`)
- Clear a cell: `cel_xsheet_clear_cell` (`column`, `frame`)
- Deduplicate held canvases with BLAKE3 hashing: `cel_cas_index`
- Interop with OpenToonz: `cel_import_tnz`, `cel_export_tnz`, `cel_import_tlv`

## 4. Stage Preview, Multiplane Camera & Master Delivery

- Preview composite at 560x315: `cel_stage_preview` (`frame`, `width`, `height`)
- Configure 3D multiplane camera & bokeh: `cel_configure_multiplane_camera` (`pos_x`, `pos_y`, `pos_z`, `focal_distance`, `aperture`)
- Evaluate DAG metadata only (writes no pixels): `cel_render_frame` (`frame`, `format`, `enable_normal_map`)
- Render real PNG frames + MP4/GIF: `cel_render_animation` (`output_dir`, `width`, `height`, `frame_count`, `fps`)
- Export 16-bit float OpenEXR: `cel_export_exr` (`path`, `frame`, `total_frames`, `width`, `height`)
- Stream ProRes 4444 `.mov` via FFmpeg stdin: `cel_export_prores` (`output_path`, `width`, `height`, `frame_count`, `fps`)
