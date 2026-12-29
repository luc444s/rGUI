# rGUI 0.0.1

Minimal native Rust GUI experiment. No GPU or async runtime.
`rgui-draw::icon::IconOp` defines native icon geometry. `rgui-iconc` now
owns the existing SVG-subset compiler used by rfiles for its built-in
file/folder icons. An opt-in `rgui-icons` reader and `rgui-iconc` compiler now
support beta native-geometry RPACK v2 files with embedded metadata; archive import and full
FreeDesktop import are not implemented yet. See [icon compiler](docs/icon-compiler.md) and
[icon pack specification](docs/icon-packs-spec.md).
The original backend is Wayland (`rgui-wayland`); `rgui-x11` provides the same
retained API, fonts, dirty-region renderer and CPU-only drawing on X11 using
XCB and MIT-SHM when available, and `rgui-win32` provides the same API on
Windows using native `user32`/`gdi32` FFI and a CPU framebuffer.

## Built with rGUI

[rfiles](https://github.com/luc444s/rfiles), a lightweight native file manager,
is built on rGUI:

| Grid view (dark) | Grid view (light) |
|---|---|
| ![rfiles grid view in the dark theme](docs/screenshots/rfiles-grid-dark.png) | ![rfiles grid view in the light theme](docs/screenshots/rfiles-grid-light.png) |

## Win32 backend

```sh
cargo build --release -p rgui-win32 --example win32-demo --target x86_64-pc-windows-gnu
cargo build --release -p minimal-window --no-default-features --features win32 --target x86_64-pc-windows-gnu
```

`rgui-win32` creates one native window, rasterizes with `rgui-draw` into a
single reusable top-down BGRA framebuffer and presents dirty regions through
GDI. It uses direct local FFI to `user32`, `gdi32`, `kernel32` and `shell32`
with no extra crates, threads, timers or periodic redraw. See
[Win32 backend](docs/win32.md) for the API scope, input/clipboard mapping and
known limitations.

## X11 backend

```sh
cargo run --release -p minimal-window --no-default-features --features x11
cargo run --release -p app-example --no-default-features --features x11
cargo run --release -p rgui-x11 --example x11-demo
```

`rgui-x11` links directly to `libxcb`/`libxcb-shm` through minimal local FFI
bindings, reuses `rgui-core`/`rgui-draw`, paints damaged rectangles and
uploads them with MIT-SHM (memfd fd-passing on SHM 1.2, System V fallback,
then plain `XPutImage`). It creates one thread, no timers while idle and
honours `set_release_idle_buffers` through the `poll` timeout. Set
`RGUI_DISABLE_SHM=1` to force the CPU `XPutImage` fallback:
`RGUI_IDLE_RELEASE=1 cargo run --release -p rgui-x11 --example x11-demo` enables
the idle-release policy in the demo. See [X11 backend](docs/x11.md) for design,
limitations and measurements.

```sh
cargo test --workspace
cargo run --release -p minimal-window
cargo run --release -p rectangles
cargo run --release -p interactive
cargo run --release -p minimal-app
cargo run --release -p font-demo
cargo run --release -p app-example
cargo run --release -p rgui-fontc -- FONT.ttf --sizes 14 --output FONT.rfont
benchmarks/measure.sh minimal-window 10
benchmarks/measure.sh minimal-window 10 --shm
```

`minimal-window` uses a single-pixel buffer plus viewporter when both globals
exist **and the compositor provides server-side window decorations**;
otherwise a client-side title bar and controls use shared memory. This is
still a real `xdg_toplevel` in both modes. Set `RGUI_DISABLE_SINGLE_PIXEL=1`
to force SHM for comparisons. On resize the compositor chooses the logical
window dimensions. Clicking the colored rectangle in `interactive` changes
its color. Close using the compositor's normal close action.

`minimal-app` simulates a small interface: text in the content area, a button,
and a counter that changes when clicked. `App::add_text` / `set_text` use a
compact 5×7 bitmap font (ASCII + common Spanish accents), without font
libraries or continuous redraw. This is display text, not an editable input.
It opts into a single-pixel background and button with localized SHM for
title and content text. To force the full-window raster fallback:

```sh
RGUI_DISABLE_HYBRID=1 cargo run --release -p minimal-app
```

`app-example` is a borderless, title-free interactive component gallery:
cards, rounded and circular buttons, switches, selectable rows, sidebar
navigation and precompiled antialiased text. Its close button is **inside**
the window at the upper-right; it has no window-manager title bar. It uses
five shared SHM regions for its content at native output scale, not a
surface per widget. Colors and labels update on clicks without animations
or a rendering timer. The broad UI occupies substantially more SHM than the
small `font-demo`. The font and its OFL license are in
`examples/font-demo/assets/`.

Set `RGUI_INDEPENDENT=1` for `interactive` to opt its rectangle into a
single-pixel subsurface, with a raster fallback if unsupported. The ordinary
example stays raster so both approaches can be compared.

```sh
cargo run --release -p update-alloc
cargo run --release -p update-alloc -- --independent
benchmarks/compositor-delta.sh minimal-window
benchmarks/compositor-delta.sh minimal-window "$(pgrep -x gnome-shell | head -1)" --shm
```

The low-level API lives in `rgui-wayland::App`. Construct one window with
`App::new(title, width, height)`, add shapes using `add_rect`, and pass
a synchronous click callback to `run`. It owns the Wayland queue and window;
no background threads or periodic timers are created.

`rgui-draw` also provides CPU-only image primitives for applications:
`PixelFormat::{Rgb565, Rgba8888}`, borrowed `ImageView` data, and
`Canvas::draw_image` with clipping, nearest/bilinear scaling and correct alpha
blending. RGB565 is converted directly into the ARGB8888 framebuffer without
an intermediate RGBA buffer, extra Wayland surfaces or GPU use; custom hybrid
panels can repaint only their dirty rects. These primitives contain no
file-manager logic; rfiles builds its optional `rthumb` thumbnails on top of
them.

See [architecture](docs/architecture.md), [dependencies](docs/dependencies.md),
the [Wayland module boundaries](docs/wayland-modules-spec.md),
the [window-decoration spec](docs/window-decoration-spec.md) and
[measurements](docs/measurements.md). For ahead-of-time antialiased type,
see [compiled fonts](docs/fonts.md), the [binary format](docs/rfont.md)
and the [font measurements](docs/font-benchmarks.md). This is an experimental v0.0.1,
not a production toolkit.

## rfiles

`rfiles` is a lightweight native Wayland file manager built on rGUI, maintained
as a [separate repository](https://github.com/luc444s/rfiles). It vendors
the required rGUI crates and is not part of this workspace.

Install it independently:

```sh
cargo install --git https://github.com/luc444s/rfiles
rfiles
```

See the [rfiles README](https://github.com/luc444s/rfiles#readme) and
[docs](https://github.com/luc444s/rfiles/tree/main/docs) for features
(drag and drop, ghost icon, cross-window clipboard, undo/redo and keyboard
shortcuts).
Current rfiles idle figures at 1584×1020 and 2× scale are RSS ~1,788–1,856 KiB,
PSS ~1,154–1,222 KiB and `PSS_Shmem` 0 KiB after idle SHM release (see
[measurements](docs/measurements.md#auditoría-de-memoria-gráfica-2026-12-26) and
[the graphics memory audit](docs/graphics-memory.md)).
