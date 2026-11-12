# CelCraft tasks (pwsh-friendly: `just test`)
set windows-powershell

test:
    cargo test --workspace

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

# Build and stage dist/ (plain exes, installer, launcher zip, SHA256SUMS). Nothing is published.
release-dry:
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1

# Same, then tag, push the tag and upload to GitHub (clean, pushed trunk required).
release:
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 -Publish
