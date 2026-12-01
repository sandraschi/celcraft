# CelCraft v2.4.0 (2026-12-01)

## Highlights (real demos, a stage that matches the render, and a workstation that mirrors the engine)
- **Three real bundled demos:** Meadow Kite, Neon Alley Cat and Cockpit Target Lock replace the five earlier "demos", which only seeded a palette and drew one arch. Each is a full project: a 1280x720 painted plate, a 12-drawing ink-and-paint cel on twos on its own layer, camera keyframes, post-FX and particles. They are embedded in the binaries and load from the Demos tab, `cel-mcp load-demo`, `render-animation --demo` and the MCP tool `cel_load_demo`.
- **Camera View:** `View -> Camera View` shows the engine's delivery composite on the stage (layers, camera move, blend, particles, post-FX), read-only. Layered projects open in it; turn it off to draw.
- **The workstation reads the project back from the engine:** New, Seed Preset, Open, demo load, undo and redo all refresh name, size, timeline, palette, exposures, FX and camera. Palette Studio shows the project palette and a recolour reaches the engine.
- **Engine fixes:** a camera pan no longer shrinks far layers; pan is in project pixels at any render size; the placeholder meadow renders only for a blank project; plates keep up to 1280 px with bilinear scaling; JPEG, TIFF, WebP and BMP plates and scans decode; autogap works on project cels (`paint-fill --use-autogap`).
- **Menus:** Commands menu entries that used to fire a fixed engine call on synthetic input now act on the project. Optical-flow seed propagation and peg-hole alignment are shown disabled because they are not built for project cels.
- **Verification:** 104 passed / 0 failed / 2 ignored on `cargo test --workspace -- --test-threads=1`, clippy `-D warnings` clean, app/CLI/MCP smoke green, all three demos rendered at 1280x720 and inspected. 76 MCP tools.

## Known limits
- The new stage, Camera View and menu wiring are covered by headless tests; they were not checked by eye in the window before this release, and the installer was not tried on a clean machine.
- Renders in the release session ran on the CPU path. Camera View costs about 0.2 s per frame on CPU the first time round a loop, then plays from cache.
- Exports and the depot, kanban and recent-project files still go to `demo-output/` relative to the working directory.
- Demo plates are generated stills and the demo cels are drawn by code.

Full list: `CHANGELOG.md`, section 2.4.0.
