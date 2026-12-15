$ErrorActionPreference = "Stop"
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

Write-Host "1. Building collage-wasm (wasm32-unknown-unknown)..." -ForegroundColor Cyan
cargo build -p collage-wasm --target wasm32-unknown-unknown --release

Write-Host "2. Generating wasm-bindgen bindings into static/pkg..." -ForegroundColor Cyan
wasm-bindgen `
  --target web `
  --no-typescript `
  --out-dir static/pkg `
  target/wasm32-unknown-unknown/release/collage_wasm.wasm

Write-Host "3. Building collage-server (release)..." -ForegroundColor Cyan
cargo build -p collage-server --release

Write-Host "Build complete! Run: cargo run -p collage-server --release" -ForegroundColor Green
