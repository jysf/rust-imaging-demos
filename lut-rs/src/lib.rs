//! The browser demo of lut-rs, as a `cdylib` for `wasm32-unknown-unknown`.
//!
//! There is no bindings crate: the module exports plain `extern "C"` functions that pass
//! numbers, and JavaScript reads and writes the module's linear memory at the pointers they
//! return. The buffers live in one `State` behind a `thread_local!` (wasm32 has one thread),
//! so no `static mut` and no `unsafe` block is needed. A pointer stays valid until the next
//! call that resizes the same buffer; the page re-reads every pointer before it uses one.

use std::cell::RefCell;
use std::fmt::Write as _;

use lut_rs::{
    Apply, Body, Cube, Dialect, Domain, Interp, Layout, Lut3d, ParseOptions, Precision, Strength,
    WriteOptions, parse, write,
};

#[derive(Default)]
struct State {
    /// `.cube` text: written by the page before `load_text`, or by `preset`.
    text: Vec<u8>,
    /// RGBA8 pixels, applied in place by `apply`.
    pixels: Vec<u8>,
    /// The loaded cube, if any.
    cube: Option<Cube>,
    /// The last result for the page: a JSON summary, or an error message.
    msg: String,
    /// The last `probe` result.
    probe: [f32; 3],
    /// RGBA `f32` pixels, applied in place by `apply_float` (the GPU page's CPU reference).
    fpix: Vec<f32>,
    /// The last GPU export: RGBA `f32` values, or RGBA binary16 bits.
    gpu: GpuTable,
}

#[derive(Default)]
enum GpuTable {
    #[default]
    None,
    F32(Vec<f32>),
    F16(Vec<u16>),
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

fn interp_of(code: u32) -> Interp {
    if code == 0 {
        Interp::Trilinear
    } else {
        Interp::Tetrahedral
    }
}

// ---- buffers ---------------------------------------------------------------------------

/// Resizes the text buffer to `len` bytes and returns its address, for the page to fill.
#[unsafe(no_mangle)]
pub extern "C" fn text_buf(len: usize) -> *mut u8 {
    with(|s| {
        s.text.clear();
        s.text.resize(len, 0);
        s.text.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn text_ptr() -> *const u8 {
    with(|s| s.text.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn text_len() -> usize {
    with(|s| s.text.len())
}

/// Resizes the pixel buffer to `len` bytes and returns its address, for the page to fill.
#[unsafe(no_mangle)]
pub extern "C" fn pixel_buf(len: usize) -> *mut u8 {
    with(|s| {
        s.pixels.resize(len, 0);
        s.pixels.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn msg_ptr() -> *const u8 {
    with(|s| s.msg.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn msg_len() -> usize {
    with(|s| s.msg.len())
}

#[unsafe(no_mangle)]
pub extern "C" fn probe_ptr() -> *const f32 {
    with(|s| s.probe.as_ptr())
}

// ---- the library calls -------------------------------------------------------------------

/// Parses the text buffer. Returns 0 and a JSON summary in `msg`, or 1 and the typed error's
/// message (with its line and column) in `msg`.
#[unsafe(no_mangle)]
pub extern "C" fn load_text(strict: u32) -> u32 {
    with(|s| {
        let opts = ParseOptions {
            strict: strict != 0,
            ..ParseOptions::default()
        };
        match parse(&s.text, &opts) {
            Ok(parsed) => {
                let warnings: Vec<String> = parsed.warnings.iter().map(|w| w.to_string()).collect();
                s.msg = summary(&parsed.cube, &warnings);
                s.cube = Some(parsed.cube);
                0
            }
            Err(e) => {
                s.msg = e.to_string();
                1
            }
        }
    })
}

/// Bakes preset `id` at `size`³, writes it as `.cube` text into the text buffer, then reads
/// that text back with `parse` and loads the result, so every preset goes through the writer
/// and the reader. Returns as `load_text` does.
#[unsafe(no_mangle)]
pub extern "C" fn preset(id: u32, size: u32) -> u32 {
    let size = u16::try_from(size).unwrap_or(33);
    let (name, f) = preset_fn(id);
    let baked = Lut3d::bake(size, Domain::UNIT, f);
    let lut = match baked {
        Ok(lut) => lut,
        Err(e) => return with(|s| fail(s, e.to_string())),
    };
    let mut cube = Cube::new(Body::D3(lut));
    cube.title = Some(name.to_string());
    cube.comments
        .push(" baked in the browser by lut-rs (wasm32)".to_string());
    let opts = WriteOptions {
        dialect: Dialect::Adobe,
        precision: Precision::Fixed(6),
    };
    match write(&cube, &opts) {
        Ok(text) => {
            with(|s| s.text = text.into_bytes());
            load_text(0)
        }
        Err(e) => with(|s| fail(s, e.to_string())),
    }
}

fn fail(s: &mut State, message: String) -> u32 {
    s.msg = message;
    1
}

/// Applies the loaded cube to the RGBA8 pixel buffer in place. Returns 0, or 1 with a
/// message (no cube, or the library's `ApplyError`).
#[unsafe(no_mangle)]
pub extern "C" fn apply(interp: u32, strength: f32) -> u32 {
    with(|s| {
        let Some(cube) = s.cube.as_ref() else {
            return fail_msg(&mut s.msg, "no cube loaded");
        };
        let opts = Apply {
            interp: interp_of(interp),
            strength: Strength::Uniform(strength),
        };
        match cube.apply_u8(&mut s.pixels, Layout::Rgba, &opts) {
            Ok(()) => 0,
            Err(e) => fail_msg(&mut s.msg, &e.to_string()),
        }
    })
}

fn fail_msg(msg: &mut String, text: &str) -> u32 {
    msg.clear();
    msg.push_str(text);
    1
}

/// Evaluates the loaded cube at one colour; the result is at `probe_ptr`.
#[unsafe(no_mangle)]
pub extern "C" fn probe(r: f32, g: f32, b: f32, interp: u32) {
    with(|s| {
        s.probe = match s.cube.as_ref() {
            Some(cube) => cube.eval([r, g, b], interp_of(interp)),
            None => [r, g, b],
        };
    })
}

// ---- the GPU page ------------------------------------------------------------------------

/// Resizes the float pixel buffer to `len` values and returns its address.
#[unsafe(no_mangle)]
pub extern "C" fn fpix_buf(len: usize) -> *mut f32 {
    with(|s| {
        s.fpix.resize(len, 0.0);
        s.fpix.as_mut_ptr()
    })
}

/// Applies the loaded cube to the RGBA `f32` buffer in place, at full strength: the CPU
/// reference the GPU result is compared with. Returns 0, or 1 with a message.
#[unsafe(no_mangle)]
pub extern "C" fn apply_float(interp: u32) -> u32 {
    with(|s| {
        let Some(cube) = s.cube.as_ref() else {
            return fail_msg(&mut s.msg, "no cube loaded");
        };
        let opts = Apply {
            interp: interp_of(interp),
            strength: Strength::Uniform(1.0),
        };
        match cube.apply_f32(&mut s.fpix, Layout::Rgba, &opts) {
            Ok(()) => 0,
            Err(e) => fail_msg(&mut s.msg, &e.to_string()),
        }
    })
}

/// Exports the loaded cube's 3D table for the GPU: `kind` 0 is `to_rgba_f32`, 1 is
/// `to_rgba_f16_bits` (an error on overflow), 2 is `to_rgba_f16_bits_saturating`. Returns 0
/// with `{"size":N,"lo":[..],"hi":[..]}` in `msg` and the buffer at `gpu_ptr`, or 1 with a
/// message: a 1D cube has no 3D table, and v0.1 does not export a cube's 1D shaper.
#[unsafe(no_mangle)]
pub extern "C" fn gpu_export(kind: u32) -> u32 {
    with(|s| {
        let lut = match s.cube.as_ref().map(|c| &c.body) {
            None => return fail_msg(&mut s.msg, "no cube loaded"),
            Some(Body::D1(_)) => {
                return fail_msg(&mut s.msg, "a 1D cube has no 3D table to export");
            }
            Some(Body::Shaped { .. }) => {
                return fail_msg(
                    &mut s.msg,
                    "this cube has a 1D shaper: lut-rs v0.1 exports the 3D table only, and a \
                     shader would have to apply the shaper first",
                );
            }
            Some(Body::D3(lut)) => lut,
        };
        let table = match kind {
            0 => GpuTable::F32(lut.to_rgba_f32()),
            1 => match lut.to_rgba_f16_bits() {
                Ok(bits) => GpuTable::F16(bits),
                Err(e) => return fail_msg(&mut s.msg, &e.to_string()),
            },
            _ => GpuTable::F16(lut.to_rgba_f16_bits_saturating()),
        };
        let (lo, hi) = (lut.domain().lo(), lut.domain().hi());
        let mut msg = String::new();
        let _ = write!(
            msg,
            "{{\"size\":{},\"lo\":[{},{},{}],\"hi\":[{},{},{}]}}",
            lut.size(),
            lo[0],
            lo[1],
            lo[2],
            hi[0],
            hi[1],
            hi[2]
        );
        s.msg = msg;
        s.gpu = table;
        0
    })
}

/// The address of the last GPU export, as bytes.
#[unsafe(no_mangle)]
pub extern "C" fn gpu_ptr() -> *const u8 {
    with(|s| match &s.gpu {
        GpuTable::None => core::ptr::null(),
        GpuTable::F32(v) => v.as_ptr().cast(),
        GpuTable::F16(v) => v.as_ptr().cast(),
    })
}

// ---- the inspector ------------------------------------------------------------------------

/// Writes everything the inspector shows about the loaded cube to `msg` as JSON: the header
/// fields, and for each table its size, domain, value range, how many values fall outside
/// [0, 1], and its largest distance from the identity. Returns 0, or 1 if no cube is loaded.
#[unsafe(no_mangle)]
pub extern "C" fn details() -> u32 {
    with(|s| {
        let Some(cube) = s.cube.as_ref() else {
            return fail_msg(&mut s.msg, "no cube loaded");
        };
        let mut out = String::from("{\"title\":");
        match &cube.title {
            Some(t) => json_str(&mut out, t),
            None => out.push_str("null"),
        }
        out.push_str(",\"comments\":[");
        for (i, c) in cube.comments.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            json_str(&mut out, c);
        }
        out.push_str("],\"extra\":[");
        for (i, (k, v)) in cube.extra.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('[');
            json_str(&mut out, k);
            out.push(',');
            json_str(&mut out, v);
            out.push(']');
        }
        out.push_str("],\"dialect\":");
        json_str(&mut out, &format!("{:?}", cube.dialect));
        let _ = write!(
            out,
            ",\"videoRange\":[{},{}],\"encoding\":[",
            cube.video_range.input, cube.video_range.output
        );
        json_str(&mut out, &cube.encoding.input.to_string());
        out.push(',');
        json_str(&mut out, &cube.encoding.output.to_string());
        out.push_str("],");
        match &cube.body {
            Body::D1(l) => {
                out.push_str("\"kind\":\"1D\",\"shaper\":null,\"lut\":");
                table_json(&mut out, l.size(), 1, l.domain(), l.table());
            }
            Body::D3(l) => {
                out.push_str("\"kind\":\"3D\",\"shaper\":null,\"lut\":");
                table_json(&mut out, u32::from(l.size()), 3, l.domain(), l.table());
            }
            Body::Shaped { shaper, lut } => {
                out.push_str("\"kind\":\"shaper + 3D\",\"shaper\":");
                table_json(&mut out, shaper.size(), 1, shaper.domain(), shaper.table());
                out.push_str(",\"lut\":");
                table_json(
                    &mut out,
                    u32::from(lut.size()),
                    3,
                    lut.domain(),
                    lut.table(),
                );
            }
        }
        out.push('}');
        s.msg = out;
        0
    })
}

/// One table as JSON. `dims` is 1 for a 1D table (entry `i` sits at node `i` on every
/// channel) or 3 for a 3D table (red fastest). The identity at a node is the node's position
/// in the domain, so `maxFromIdentity` is 0 for an identity table.
fn table_json(out: &mut String, size: u32, dims: u32, domain: Domain, table: &[[f32; 3]]) {
    let (lo, hi) = (domain.lo(), domain.hi());
    let n = size.max(2) as usize;
    let step = |c: usize, i: usize| lo[c] + (hi[c] - lo[c]) * (i as f32) / ((n - 1) as f32);
    let (mut min, mut max) = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut below, mut above, mut from_identity) = (0_usize, 0_usize, 0.0_f32);
    for (k, entry) in table.iter().enumerate() {
        let idx = if dims == 1 {
            [k, k, k]
        } else {
            [k % n, (k / n) % n, k / (n * n)]
        };
        for c in 0..3 {
            let v = entry[c];
            min = min.min(v);
            max = max.max(v);
            if v < 0.0 {
                below += 1;
            }
            if v > 1.0 {
                above += 1;
            }
            from_identity = from_identity.max((v - step(c, idx[c])).abs());
        }
    }
    let _ = write!(
        out,
        "{{\"size\":{size},\"entries\":{},\"lo\":[{},{},{}],\"hi\":[{},{},{}],\"min\":{min},\"max\":{max},\
         \"below0\":{below},\"above1\":{above},\"maxFromIdentity\":{from_identity}}}",
        table.len(),
        lo[0],
        lo[1],
        lo[2],
        hi[0],
        hi[1],
        hi[2]
    );
}

// ---- the summary -------------------------------------------------------------------------

fn summary(cube: &Cube, warnings: &[String]) -> String {
    let (kind, size, shaper) = match &cube.body {
        Body::D1(l) => ("1D", l.size(), None),
        Body::D3(l) => ("3D", u32::from(l.size()), None),
        Body::Shaped { shaper, lut } => ("shaper + 3D", u32::from(lut.size()), Some(shaper.size())),
    };
    let mut out = String::from("{");
    let _ = write!(out, "\"kind\":\"{kind}\",\"size\":{size},");
    match shaper {
        Some(n) => {
            let _ = write!(out, "\"shaper\":{n},");
        }
        None => out.push_str("\"shaper\":null,"),
    }
    out.push_str("\"title\":");
    match &cube.title {
        Some(t) => json_str(&mut out, t),
        None => out.push_str("null"),
    }
    out.push_str(",\"dialect\":");
    json_str(&mut out, &format!("{:?}", cube.dialect));
    out.push_str(",\"encoding\":");
    json_str(
        &mut out,
        &format!("{} → {}", cube.encoding.input, cube.encoding.output),
    );
    out.push_str(",\"warnings\":[");
    for (i, w) in warnings.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        json_str(&mut out, w);
    }
    out.push_str("]}");
    out
}

fn json_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

// ---- the presets -------------------------------------------------------------------------
// Demo looks, not reference transforms. They use `powf` and friends freely: the numeric
// contract (DEC-006) binds the library's evaluation, not how a caller builds a table.

type Look = fn([f32; 3]) -> [f32; 3];

fn preset_fn(id: u32) -> (&'static str, Look) {
    match id {
        1 => ("Invert", |[r, g, b]| [1.0 - r, 1.0 - g, 1.0 - b]),
        2 => ("Teal & orange", teal_orange),
        3 => ("Silver B&W", silver_bw),
        4 => ("Cross process", cross_process),
        5 => ("Faded film", faded_film),
        6 => ("Hue shift +40", |c| hue_rotate(c, 40.0)),
        7 => ("Bleach bypass", bleach_bypass),
        _ => ("Identity", |c| c),
    }
}

fn luma([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn clamp01(c: [f32; 3]) -> [f32; 3] {
    c.map(|v| v.clamp(0.0, 1.0))
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// A smoothstep S-curve, mixed with the identity by `amount`.
fn s_curve(x: f32, amount: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    mix(x, x * x * (3.0 - 2.0 * x), amount)
}

fn saturate(c: [f32; 3], amount: f32) -> [f32; 3] {
    let l = luma(c);
    c.map(|v| l + (v - l) * amount)
}

fn teal_orange(c: [f32; 3]) -> [f32; 3] {
    let l = luma(c);
    let shadow = [-0.07, 0.02, 0.09];
    let high = [0.09, 0.03, -0.08];
    let tinted = [0, 1, 2].map(|i| c[i] + (1.0 - l) * shadow[i] + l * high[i]);
    clamp01(saturate(tinted, 1.15).map(|v| s_curve(v, 0.5)))
}

fn silver_bw(c: [f32; 3]) -> [f32; 3] {
    let l = s_curve(luma(c), 0.6);
    clamp01([l * 1.01, l, l * 0.98])
}

fn cross_process([r, g, b]: [f32; 3]) -> [f32; 3] {
    clamp01([s_curve(r, 0.9), s_curve(g, 0.4) * 1.04, 0.18 + 0.62 * b])
}

fn faded_film(c: [f32; 3]) -> [f32; 3] {
    let c = saturate(c, 0.7);
    let lifted = c.map(|v| 0.07 + 0.86 * v.clamp(0.0, 1.0).powf(1.08));
    clamp01([lifted[0] * 1.03, lifted[1] * 1.01, lifted[2] * 0.95])
}

/// Rotates the colour around the grey axis (Rodrigues' formula about (1,1,1)/√3).
fn hue_rotate([r, g, b]: [f32; 3], degrees: f32) -> [f32; 3] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let k = (1.0 - cos) / 3.0;
    let s = sin / 3.0_f32.sqrt();
    clamp01([
        r * (cos + k) + g * (k - s) + b * (k + s),
        r * (k + s) + g * (cos + k) + b * (k - s),
        r * (k - s) + g * (k + s) + b * (cos + k),
    ])
}

fn bleach_bypass(c: [f32; 3]) -> [f32; 3] {
    let l = luma(c);
    let grey = [l, l, l];
    let mixed = [0, 1, 2].map(|i| mix(c[i], grey[i], 0.55));
    clamp01(mixed.map(|v| s_curve(v, 0.85)))
}
