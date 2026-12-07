#!/bin/sh
# Builds the browser version into web/pkg/.
#   rustup target add wasm32-unknown-unknown                          (once)
#   cargo install wasm-bindgen-cli --version <same as Cargo.lock> --locked  (once)
#   sh web/build.sh            (Windows PowerShell: web/build.ps1)
# Then serve the web/ folder with any static server, for example:
#   python3 -m http.server -d web 8000
set -e
cd "$(dirname "$0")/.."
cargo build -p sp-app --profile web --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir web/pkg --out-name skiphys \
  target/wasm32-unknown-unknown/web/skiphys-viewer.wasm
# Optional: shrink with Binaryen's wasm-opt when it is installed.
if command -v wasm-opt >/dev/null 2>&1; then
  wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
    --enable-mutable-globals --enable-reference-types --enable-multivalue \
    -o web/pkg/skiphys_bg.wasm web/pkg/skiphys_bg.wasm
fi
ls -l web/pkg
