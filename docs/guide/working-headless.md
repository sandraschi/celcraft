# Working headless (CLI and MCP)

`cel-mcp` is both a scriptable JSON CLI and an 88-tool MCP `2026-07-28` stdio server sharing the exact same engine as `cel-ui`.

## CLI workflows (`cel-mcp <cmd> --json`)

```powershell
# Engine health & bundled demos
cel-mcp status --json
cel-mcp list-demos --json
cel-mcp load-demo --demo alley-cat --save demo-output/alley-cat.celcraft --json
cel-mcp render-animation --demo cockpit-lock --out demo-output/demos/cockpit-lock --json

# Draw, paint, lip-sync and render
cel-mcp demo-scene --preset pastoral --json
cel-mcp draw-stroke --frame 1 --x0 100 --y0 100 --x1 240 --y1 100 --ink-style 1 --save shot01.celcraft --json
cel-mcp paint-fill --frame 1 --x 150 --y 120 --paint-style 2 --json
cel-mcp write-demo-wav --path demo-output/dialogue.wav --seconds 2.0 --json
cel-mcp audio-lipsync-wav --path demo-output/dialogue.wav --fps 24 --column Dialogue --json
cel-mcp render-animation --width 640 --height 360 --frames 48 --fps 24 --out demo-output/render --json
```

*Important:* each `cel-mcp` CLI invocation starts a fresh in-memory project unless you pass `--save` or run inside a persistent `cel-mcp mcp` session.

## MCP stdio server (88 tools)

Run `cel-mcp mcp` over stdio (zero network sockets). Tool groups cover project & X-sheet management (`cel_project_*`, `cel_xsheet_*`), ink/paint/palette (`cel_draw_stroke`, `cel_paint_fill`, `cel_vector_tape_add`), scan/cutout/interop (`cel_binarize_scan`, `cel_cutout_character`, `cel_import_tlv`), audio & render (`cel_audio_lipsync_wav`, `cel_render_animation`, `cel_export_exr`, `cel_export_prores`), and bundled skills (`celcraft_skill_read`).
