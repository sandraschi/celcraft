# Getting started

This chapter takes you from installing CelCraft to playing a bundled animation demo, repainting a cel and exporting your first MP4 or GIF.

## Install CelCraft

- **Windows installer (recommended)**: download the per-user `setup.exe` from GitHub Releases (no administrator rights needed).
- **Scripted install from a checkout (Windows)**: run `scripts/install-craft.ps1` (add `-RegisterClients` to wire `cel-mcp` into installed IDEs, or `-Mcpb` for Claude Desktop).

## Try a bundled demo first

![CelCraft workstation showing Meadow Kite demo](../images/workstation-dark-meadow-kite.png)

Three full projects are bundled inside the binaries: **`meadow-kite`** (2-second loop, 24 drawings), **`alley-cat`** (1-second loop, 12 drawings) and **`cockpit-lock`** (1-second loop, 12 drawings).

1. Launch `cel-ui` (boots in ~72 ms).
2. Open the **Demos** tab and click **Load & Play Demo** on **Meadow Kite** or **Neon Alley Cat**.
3. Scrub the timeline, pick a swatch in the Palette Studio, and repaint a region live on the stage.
4. Press `Ctrl+E` to render PNG frames + MP4/GIF (with `ffmpeg` on `PATH`) into `Documents\CelCraft\render`.

## Create your own shot in 5 steps

1. Choose **File -> New... (`Ctrl+N`)** for a blank project, or **File -> Seed Preset** (`Pastoral`, `Neo-Tokyo Alley`, `OVA Mecha Cockpit`).
2. Select **Pen** (or right-click / stylus button for the Radial HUD) and draw enclosed ink contours on the stage.
3. Switch to **Bucket** and click inside a closed shape to flood-fill it with the active Palette Studio swatch.
4. In the X-sheet below, press `K` (Keyframe), `H` (Toggle Hold), `+`/`-` (Extend/Reduce hold) or `Delete` (Clear).
5. Save as `.celcraft` via **File -> Save As...**, and export via `Ctrl+E`, **File -> Export OpenEXR 16F**, or **File -> Export ProRes 4444**.
