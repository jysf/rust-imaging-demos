#!/bin/sh
# Builds every demo to wasm32 and assembles the site in _site/, the folder GitHub Pages
# publishes. Serve it locally with `python3 -m http.server -d _site 8765`.
set -eu
cd "$(dirname "$0")"
# Put rustup's proxies first, so its toolchain and wasm32 target are used: a Homebrew
# cargo or rustc earlier on PATH has no wasm32 standard library.
PATH="$HOME/.cargo/bin:$PATH"

cargo build --release --target wasm32-unknown-unknown --locked
out=target/wasm32-unknown-unknown/release

rm -rf _site
mkdir -p _site
cp site/index.html _site/

# lut-rs
mkdir -p _site/lut-rs
cp lut-rs/index.html lut-rs/gpu.html lut-rs/inspect.html lut-rs/open-luts.js _site/lut-rs/
cp "$out/lut_rs_web_demo.wasm" _site/lut-rs/

# Optional: shrink each module if binaryen is installed.
if command -v wasm-opt >/dev/null 2>&1; then
  for f in _site/*/*.wasm; do
    wasm-opt -O3 --enable-bulk-memory --enable-nontrapping-float-to-int "$f" -o "$f"
  done
fi
ls -l _site/*/*.wasm
