# CelCraft roadmap

**Written:** 2026-12-01, after v2.5.0. **Status of this file:** a proposal agreed in outline with Sandra, not a record of work done. The executable detail is in `docs/plans/` (start at `docs/plans/README.md`). What exists today is in `docs/gaps.md`; the beta checklist is `docs/STORYTOLD_BETA_TODO.md`.

## Where CelCraft stands

A working raster ink-and-paint core (palette-indexed dual-channel cels, flood fill with autogap, cel shadow), an exposure sheet, a depth-layered camera stand with a fixed effect chain, PNG/EXR/ProRes delivery, three bundled demos, and a command bus that makes every feature reachable from CLI and MCP. Windows releases; Linux and macOS build and pass headless tests in CI.

It is not yet a tool a traditional animator could finish a cut in, and it cannot open a real scene made in the target application.

## Direction

Hand-drawn **raster** cel animation: scan or draw, clean, paint, time, composite, render. Parity with the target application's raster workflow first. Vector levels, mesh deformation and a render farm are deferred (see `docs/plans/11-deferred.md`). This also keeps CelCraft distinct from the first-party animation craft.

## Tracks, in order

### 1. People in the demos

The kite line runs to a hand below the frame. The first human is a girl flying the kite: standing in the meadow, arm working the line, hair, skirt and ribbon moved by the same gusts as the kite. Original character, soft pastoral hand-painted look, drawn by code through the same ink and fill calls as the kite. Detail: `docs/plans/10-demo-characters.md`.

Open decision: code-drawn (no cost, simple look), generated drawings (cost, adds to the generated-asset question), or hand-drawn in the app (best story, needs track 2).

### 2. More useful

1. Fix what the first window pass found: clipped camera and effect rows, overlapping chat buttons, UI scale; verify save and reopen, shortcuts, Ctrl+wheel zoom.
2. Levels and columns as first-class objects; a layer panel; more than one editable column.
3. X-sheet: drag-fill, cycles, reverse, insert and delete frames, column operations.
4. Lasso and fill-all-frames; vector tape on project cels.
5. Scan cleanup with controls and peg-hole registration.
6. Cheaper undo.

### 3. More beautiful

Textured brushes and a pressure curve; per-layer effects and light wrap; camera rotation; hand-painted or openly licensed plates in place of the generated ones.

### 4. Parity with the target application

| Area | Target has | CelCraft today | Plan |
|---|---|---|---|
| Real scene and level files | `.tnz`, `.tlv`, `.tpl`, `.pli` | Own subset, tested on hand-written fixtures only | 01 |
| Levels and columns | Level cast, typed columns | One editable column, canvases keyed by drawing number | 02 |
| X-sheet and timeline | Full cell and column editing, sub-sheets | Set, clear, hold, copy, paste | 03 |
| Drawing and painting | Brushes, fill modes, style editor, studio palette | Round brushes, flood fill, flat swatches | 04 |
| Scan and cleanup | Cleanup settings, autocentre, line processing | Binarise only | 05 |
| Stage schematic | Pegbars, parenting, motion paths, several cameras | Depth layers, one camera | 06 |
| Function editor | Curves and expressions per channel | Camera keyframes with easing | 06 |
| Effect schematic | Node graph, many effects | Fixed chain of about eight | 07 |
| Shell | Rooms per task, flipbook, shortcuts | One workstation plus tabs | 08 |
| Vector levels, mesh deform, skeleton, scripting, farm | Yes | No | 11 (deferred) |

Raster-workflow parity (plans 00 to 08) is on the order of 20 to 30 working sessions. Full parity including the deferred items is several times that.

## How parity is pursued

Not by reading a feature list. By an oracle: the reference application is installed on the development machine with headless render, convert and cleanup tools. Every parity claim is a test that opens a real file, or renders a real scene, and compares against what the reference produces. Detail: `docs/plans/00-oracle-harness.md`.

## Not in this roadmap without a new decision

The collision question with the first-party animation craft; replacing the generated plates; any release; any paid generation.
