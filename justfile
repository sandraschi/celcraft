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

# Render the anime demo animation: real PNG frames + MP4/GIF (needs ffmpeg on PATH)
demo:
    cargo run -q -p cel-mcp -- render-animation --width 640 --height 360 --frames 48 --fps 24 --out demo-output\ghibli-animation --json

# Open the rendered demo video in the default player
demo-open:
    Invoke-Item demo-output\ghibli-animation\animation.mp4

# Build and stage dist/ (plain exes, installer, launcher zip, SHA256SUMS). Nothing is published.
release-dry:
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1

# Same, then tag, push the tag and upload to GitHub (clean, pushed trunk required).
release:
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Publish
