# CelCraft tasks (pwsh-friendly: `just test`)
set windows-powershell

test:
    cargo test --workspace -- --test-threads=1

lint:
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    cargo fmt --all --check

# Merge gates: tests + clippy + fmt
gates: test lint

build:
    cargo build --release -p cel-mcp -p cel-ui

app:
    cargo run --release -p cel-ui

smoke:
    cargo run --release -p cel-ui -- --smoke

mcp:
    cargo run -p cel-mcp -- mcp

cli *ARGS:
    cargo run -p cel-mcp -- {{ARGS}}

# Render the bundled meadow-kite demo: PNG frames + MP4/GIF (needs ffmpeg on PATH)
demo:
    cargo run -q --release -p cel-mcp -- render-animation --demo meadow-kite --out demo-output\demos\meadow-kite --json

# Render all three bundled demos
demos:
    cargo run -q --release -p cel-mcp -- render-animation --demo meadow-kite --out demo-output\demos\meadow-kite --json
    cargo run -q --release -p cel-mcp -- render-animation --demo alley-cat --out demo-output\demos\alley-cat --json
    cargo run -q --release -p cel-mcp -- render-animation --demo cockpit-lock --out demo-output\demos\cockpit-lock --json

# Render what a blank project shows: the placeholder bouncing ball on a flat meadow
demo-placeholder:
    cargo run -q -p cel-mcp -- render-animation --width 640 --height 360 --frames 48 --fps 24 --out demo-output\pastoral-animation --json

# Open the rendered demo video in the default player
demo-open:
    Invoke-Item demo-output\demos\meadow-kite\animation.mp4

# Build and stage dist/ (plain exes, installer, launcher zip, SHA256SUMS). Nothing is published.
release-dry:
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1

# Same, then tag, push the tag and upload to GitHub (clean, pushed trunk required).
release:
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Publish
