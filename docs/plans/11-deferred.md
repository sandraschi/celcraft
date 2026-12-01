# Plan 11: deferred (not scheduled)

These are what separates "raster workflow parity" from "everything the target does". None is planned in detail. Each entry says what it is, why it waits, and what would have to be true to start. Do not begin any of them without Sandra's decision.

| Item | What the target has | Why deferred | Rough size |
|---|---|---|---|
| **Vector levels** | Editable strokes with variable thickness, their own file format, vector brush, control point editor, pinch, pump, magnet, bender, iron, cutter, join; vector fill by region; automatic vector inbetweening; raster to vector conversion | A second drawing engine beside the raster one. Also the area closest to the first-party animation craft, so it bears on the collision question. `docs/target-app-parity.md` lists it as a non-goal | 10+ sessions |
| **Mesh deformation ("Plastic")** | Build a mesh over a level, skeleton with vertices, rigidity painting, deform animation, several skeletons, expressions | Needs a triangulator, an as-rigid-as-possible solver and GPU-side warping. High value for cut-out animation, none for hand-drawn | 6 to 8 sessions |
| **Cut-out skeleton and hooks** | Skeleton tool with inverse kinematics over parented columns; hooks as attachment points | Depends on plan 06's stage tree. The smallest of the deferred items and the natural next step after 06 | 2 to 3 sessions |
| **Scripting** | A script console and script files with an object model for scenes, levels, rendering | CelCraft's automation surface is the CLI and MCP command bus; a second scripting runtime duplicates it | - |
| **Render farm** | Controller and server processes, batch task lists, dependencies | A render queue panel (plan 08) covers one machine. A farm is infrastructure, not animation | 3 sessions for a local queue |
| **Version control integration** | Lock, get, put scene files against a repository server | Out of scope for a local-first app | - |
| **Stop-motion and camera capture** | Webcam and DSLR capture into levels, live view, calibration | Hardware dependent; needs device access the project does not have | - |
| **Tracker tool** | Track regions across a frame sequence | Niche for hand-drawn work | - |
| **Type tool** | Vector text with fonts | Follows vector levels | - |
| **Full particle system** | The target's particle effect parameter set | Plan 07 maps the four built-in kinds; the full system is its own project | 3 sessions |
| **Printing the X-sheet on paper** | Formatted print | Plan 03 does HTML or PDF export; real print layout later | - |
| **Photoshop and other imports** | Layered file import as columns | `layered_ingest.rs` has a start (layer slices); format reading needs a crate search and licence check | 1 to 2 sessions |
| **Macro effects and plugins** | User-built effect groups, plugin effects | Macros are in plan 07; binary plugins are out | - |

## Suggested order if the deferral is lifted

Cut-out skeleton and hooks, layered import, local render queue, mesh deformation, full particles, vector levels last.

## What "full parity" would mean, honestly

Plans 00 to 08 bring CelCraft to the point where the target's raster workflow chapters are covered. This file is the rest of the manual. Counting sessions, the deferred list is at least as large again as plans 00 to 08 together, dominated by vector levels.
