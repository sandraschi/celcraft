# cel-ui app icon

Original CelCraft mark: indigo animation cel, cream C-ring, two coral
peg-bar holes. Drawn for this repo, no third-party artwork.

| File | Role | How it is made |
|---|---|---|
| `celcraft-icon.svg` | Source of truth | Hand-written, edit this to change the mark |
| `icon-256.png` | Runtime window/taskbar icon | `python gen-cel-icon.py`, embedded via `app_icon()` in `src/main.rs` |
| `../windows/app.ico` | Explorer exe icon (16/32/48/256) | `python gen-cel-icon.py`, linked via `../windows/app.rc` |

After editing the SVG, re-run `gen-cel-icon.py` from this directory and move
the fresh `app.ico` into `../windows/` (the script writes both files beside
itself; the `.ico` lives in `windows/` so the `.rc` reference stays short).
`bundled_window_icon_decodes` in `src/main.rs` fails CI if the PNG stops
decoding.
