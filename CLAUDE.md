# CLAUDE.md

Browser demos of pure-Rust imaging libraries (currently lut-rs), compiled to wasm32 and
published to GitHub Pages. See README.md for layout and commands.

- Build: `./build.sh` (writes `_site/`). Serve: `python3 -m http.server -d _site 8765`.
- Each demo crate uses raw `extern "C"` exports and no `wasm-bindgen`; JS reads the
  module's memory directly and must re-read typed-array views after memory grows.
- Libraries are pinned by git `rev`. Do not switch a pin to a path or a branch.
- Do not commit `_site/` or any `.wasm`; CI builds them.
