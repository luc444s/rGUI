# Compiled typography

Build a font ahead of time:

```sh
cargo run --release -p rgui-fontc -- \
  examples/font-demo/assets/Quicksand-Regular.ttf \
  --sizes 12,14,16 --charset latin --alpha 4 \
  --range 2600-2605 --chars '¡¿€' --replacement '?' \
  --output /tmp/labels.rfont
cargo run --release -p font-demo
bash benchmarks/font.sh
```

`ascii` includes U+0020–007E; `latin1` adds U+00A0–00FF; `latin` adds
Latin Extended-A/B, U+2000–206F punctuation and U+20A0–20CF currency.
`--range HEX-HEX` and `--chars TEXT` can be repeated and combined in any
order with `--charset`. Characters not present in the source font are
omitted; the replacement **must** be present. `--kerning` generates sparse
pair metrics from the font's available kerning data, at an O(n²) compile-time
cost; it does not implement OpenType shaping or GPOS substitutions.
TTF/OTF outlines supported by fontdue/ttf-parser work; invalid, unsupported,
collection and bitmap font containers are rejected.

Embed with a `build.rs` as in `examples/font-demo/build.rs`; compilation uses
`rgui-fontc` as a **build-dependency**, not a runtime dependency:

```rust
use rgui_draw::font::Font;
static BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/demo.rfont"));
let font = Font::from_bytes(BYTES)?;
let strike = font.strike(16).expect("compile 16 physical pixels");
// For a Wayland App: app.add_compiled_text(strike, 20, 50, "Español", color);
// Or on an existing Canvas: canvas.draw_text(&strike, "Español", 20, 50, color);
let (width, height) = strike.measure("Español");
```

`Canvas::draw_text` takes a **baseline** y-coordinate; `measure` returns
maximum line advance and number of lines times line height, not exact ink
bounds. `Strike::ink_bounds` returns the tight glyph-ink rectangle used for
optical centering and trimmed retained-text clipping bounds. The window API currently requires a `'static` strike for retained
labels. Use `include_bytes!` to meet that lifetime. `Font` and `Strike`
borrow the original bytes without copying. Validation is performed once.
Lookup uses binary search over sorted codepoints; text is iterated directly
as UTF-8. Rendering does integer source-over into premultiplied Wayland
ARGB8888. The unchanged legacy `Canvas::text` and `App::add_text` remain
available for comparison.

Pass the required **physical** pixel size to `strike` (typically logical
size multiplied by the compositor's integer output scale). On the hybrid path
call `App::set_compiled_text_scale(scale)` before rendering to create an
appropriately sized localized SHM buffer; use `App::output_scale()` to obtain
the largest scale advertised at startup. The demo does this automatically for
1× and 2× outputs, compiling native strikes at both resolutions.
The current App does **not** automatically track output enter/leave or fractional Wayland
scaling; callers must select a precompiled strike and call
`App::set_text_strike(id, strike)` when the scale changes. Arbitrary sizes return `None`, not blurry
upscaled bitmaps. Complex shaping, bidi, combining marks, contextual
substitutions and emoji sequences are unsupported. Missing scalars use the
replacement glyph. A future file manager must retain original non-UTF-8
filesystem names as raw OS strings separately from any lossy display string.

The existing hybrid renderer retains one localized SHM plane for all content
labels by default, or up to eight opt-in non-overlapping dashboard regions
with `App::set_hybrid_regions`, plus one for the client-side title. It uses buffer-release events before
reuse; solid backgrounds and independent uniform rectangles use single-pixel
buffers. A changed label invalidates its bounds, but the **aggregate text
plane (or affected dashboard region)** still repaints in full. A
background-only change does not redraw unchanged content planes. Many
widely separated labels can therefore increase SHM usage; no per-glyph
Wayland surfaces are allocated.

Demo font: **Quicksand Regular**, © 2011 The Quicksand Project Authors,
licensed under SIL Open Font License 1.1. The original TTF and complete
license/copyright text are at `examples/font-demo/assets/`; compiled data
derived from it must be distributed with its font license.

Binary specification: [rfont.md](rfont.md).
