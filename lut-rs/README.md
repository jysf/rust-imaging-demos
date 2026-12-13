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

`gpu.html` uses the same module. It exports the table with `Lut3d::to_rgba_f32` or
`to_rgba_f16_bits`, uploads it as a WebGL2 3D texture, and grades the image (or a video or
webcam, live) in a fragment shader written from the addressing lut-rs documents. lut-rs
grades the same pixels on the CPU with `apply_f32`, and the page compares every value with
the tolerance lut-rs publishes for a shader (DEC-008), with an error heatmap. The
hardware-filtered path is there too, to show why lut-rs recommends against it.

Both pages have an "Open-source LUTs" picker (`open-luts.js`): real `.cube` files that are
redistributable under their licences, fetched from their projects' GitHub repos when picked,
so nothing is copied here. It covers creative looks (Kdenlive, OBS), a tiny LogC to Rec.709
camera LUT, a tone mapper, and parser test files with shapers and odd domains.

`inspect.html` shows one LUT in depth: its origin and licence, the header lut-rs parsed,
each table's size, domain, value range and distance from the identity, the strict and
lenient results, response curves through `Cube::eval`, a hue and lightness grid before and
after `apply_u8`, and whether `to_rgba_f32` and `to_rgba_f16_bits` can export it. Every page
takes `?lut=<id>` to open one of the open-source LUTs directly.

Build and run it from the repo root; see the [README](../README.md).
