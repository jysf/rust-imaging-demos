# lut-rs web demo

`lut-rs` compiled to `wasm32-unknown-unknown` and driven from a static page: pick a look,
compare before and after, change interpolation and strength, hover to probe `Cube::eval`,
and drop in your own image or `.cube` file (lenient or strict parsing, with the library's
warnings and typed errors shown as-is).

Each look is baked with `Lut3d::bake`, written with `write`, and read back with `parse`
before it is applied, so the demo goes through the reader, the writer, evaluation and
`Cube::apply_u8`. The generated `.cube` can be downloaded.

There is no `wasm-bindgen` and no JS glue: `src/lib.rs` exports plain `extern "C"`
functions, and the page reads and writes the module's memory directly. The only
dependency is `lut-rs`, pinned to a commit in `Cargo.toml`.

Build and run it from the repo root; see the [README](../README.md).
