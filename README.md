# rust-imaging-demos

Browser demos of pure-Rust imaging libraries, compiled to WebAssembly and published with
GitHub Pages at <https://jysf.github.io/rust-imaging-demos/>.

| Demo | Folder | Library |
|---|---|---|
| Apply `.cube` LUTs to your own image | [`lut-rs/index.html`](lut-rs/index.html) | [lut-rs](https://github.com/jysf/lut-rs) |
| CPU vs GPU: the table on WebGL2, checked against the CPU | [`lut-rs/gpu.html`](lut-rs/gpu.html) | [lut-rs](https://github.com/jysf/lut-rs) |
| Inspect one `.cube` in depth | [`lut-rs/inspect.html`](lut-rs/inspect.html) | [lut-rs](https://github.com/jysf/lut-rs) |

The [irradiance demo](https://github.com/jysf/irradiance-demo) is still its own repo; the
landing page links to it.

## Layout

- `Cargo.toml`: one Cargo workspace for every demo crate.
- `<demo>/`: the demo's crate (`Cargo.toml`, `src/`) and its page (`index.html`).
- `site/index.html`: the landing page.
- `build.sh`: builds every crate to `wasm32-unknown-unknown` and assembles `_site/`.
- `.github/workflows/pages.yml`: runs `build.sh` and publishes `_site/` on every push to
  `main`; on pull requests it only builds.

## Build and run

Needs rustup with the wasm32 target; `wasm-opt` (binaryen) is optional.

```bash
rustup target add wasm32-unknown-unknown
./build.sh
python3 -m http.server -d _site 8765    # then open http://localhost:8765
```

`build.sh` puts rustup's `cargo` first on `PATH`, because a Homebrew `cargo` has no wasm32
standard library.

## Library versions

Each demo pins its library to a commit (`rev` in the demo's `Cargo.toml`, recorded in
`Cargo.lock`), so a change to a library's `main` never breaks the published site. To move
a demo forward, change `rev`, run `./build.sh`, check the page, and commit.

## Adding a demo

1. Add a crate folder with `crate-type = ["cdylib"]` and add it to `members` in `Cargo.toml`.
2. Add its `index.html`, loading its `.wasm` by a relative path.
3. Copy it into `_site/<demo>/` in `build.sh`.
4. Add a card to `site/index.html`.

## License

MIT OR Apache-2.0.
