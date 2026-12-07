# Builds the browser version into web/pkg/. See web/build.sh for one-time setup.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
cargo build -p sp-app --profile web --target wasm32-unknown-unknown
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
wasm-bindgen --target web --no-typescript --out-dir web/pkg --out-name skiphys `
  target/wasm32-unknown-unknown/web/skiphys-viewer.wasm
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
if (Get-Command wasm-opt -ErrorAction SilentlyContinue) {
  wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext `
    --enable-mutable-globals --enable-reference-types --enable-multivalue `
    -o web/pkg/skiphys_bg.wasm web/pkg/skiphys_bg.wasm
}
Get-ChildItem web/pkg
