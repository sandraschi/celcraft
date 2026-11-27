# CelCraft v2.3.0 (2026-11-27)

## Highlights (Studio UI Overhaul)
- **5 High-Contrast Skins:** `Dark Studio`, `Light Paper`, `Shinkai Twilight`, `Ghibli Cream`, and `Cyberpunk Slate` with top-bar quick switcher and high-contrast light-mode typography.
- **Horizontal Workspace Tabs & Hidable Sidebars:** Top horizontal tab bar (`Workstation`, `Kanban`, `Asset Depot`, `Demos`, `LLM`, `Settings`, `Help`), hidable left Toolbox/Palette sidebar (`<< Tools` / `Ctrl+B`), and hidable right AI Chat sidebar (`Chat >>` / `Ctrl+J`, open by default).
- **Production Shot Kanban:** 5-column shot tracker with Add/Move/Filter/Delete and JSON persistence.
- **Asset Depot (Full CRUD):** Create, Search/Filter, Edit, Delete, and one-click `Load into Stage` for plates, `.tlv`, and `.gpl` assets.
- **5 Playable Demos + LLM + Settings + Human-Readable Help:** One-click Shinkai/Ghibli/Cyberpunk/OVA demos that load Post-FX, particles, Bezier cel art, and camera keyframes; dedicated LLM & Settings tabs; plain-English tabbed User Guide.
- **Verification:** 84 passed / 0 failed / 2 ignored (86 total) on parallel `cargo test --workspace`, `cargo clippy --workspace --all-targets --all-features -- -D warnings` clean, app/CLI/MCP smoke green.
