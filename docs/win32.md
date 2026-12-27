# rgui-win32 backend (spec)

`rgui-win32` is the native Windows backend for rGUI. It exposes the same
`App` and retained scene API as `rgui-wayland` and `rgui-x11`, while leaving
the Linux backends untouched. Applications select it at build time:

```sh
cargo run --release -p rgui-win32 --example win32-demo --target x86_64-pc-windows-gnu
cargo run --release -p minimal-window --no-default-features --features win32 --target x86_64-pc-windows-gnu
```

## Goals

- One native Win32 window per `App`, created through `CreateWindowExW` with
  native decorations for `App::new` and `WS_POPUP` for `App::new_borderless`.
- CPU-only rasterization through `rgui-core` and `rgui-draw::Canvas` into one
  top-down 32-bit BGRA framebuffer (`width × height × 4` bytes). No GPU, D3D,
  Direct2D, GTK, Qt, Electron, async runtime or background threads.
- Direct local FFI to `user32`, `gdi32`, `kernel32`, `shell32` and `comdlg32`
  import libraries; no new Rust crate dependencies and no `windows-rs` bloat.
- Dirty-region repaints and presentation through `StretchDIBits`/GDI BitBlt,
  one reusable framebuffer slot bounded to `width × height × 4` bytes, with
  optional idle release matching `set_release_idle_buffers`.
- Event-driven message loop using `PeekMessageW`/`MsgWaitForMultipleObjectsEx`
  while idle. No periodic timer, animation loop or redraw when nothing is
  dirty. `set_wake_deadline` and optional wake handles reuse the wait timeout
  and wake path.
- Retained API parity with `rgui-x11`: rectangles, rounded rectangles,
  circles, clipping, bitmap and compiled antialiased text, overlays, drag
  ghosts, custom paint regions through `Canvas::new_subcanvas`, clicks,
  right clicks, double buffering compatibility, benchmarks and diagnostics.
- Input translation: pointer down/up/move/leave/right button, wheel scrolling
  with Ctrl modifier, keyboard up/down with Linux evdev-compatible codes
  derived from virtual-key scan codes, and `WM_SIZE` resize events. Borderless
  windows support edge resize grips and an optional move zone through
  `WM_NCHITTEST`/`WM_NCLBUTTONDOWN`.
- Clipboard: `set_clipboard_uri_list`, `clear_clipboard` and
  `clipboard_uri_list` exchange UTF-8 text through the Windows clipboard
  (`CF_UNICODETEXT`), preserving the local payload for self-reads.
- Drag and drop: inbound `WM_DROPFILES` is translated to `DragEnter` and
  `DropData` events with `file:///` URI lists derived from dropped paths.
  Outbound OLE drag (`start_drag`) is accepted for API compatibility but
  currently returns `false`; `finish_drop` is a no-op. OLE `IDropSource`/
  `IDataObject` can be added later without touching the rest of the API.
- HiDPI starts at scale 1 with `SetProcessDPIAware`; compiled text scale is 1
  in this first iteration. `output_scale()` returns 1 and
  `output_logical_size()` reports the primary screen metrics.
- Wayland-only features have explicit portable behaviour: `enable_hybrid`,
  `set_hybrid_regions` and `single_pixel_available` are unavailable;
  `add_solid_card` returns `None`; `add_independent_rect` uses the retained
  rectangle path; `set_single_buffer` is a compatibility no-op.

## Non-goals (v1)

- Outbound OLE drag-and-drop, per-monitor DPI v2 scaling, IME/text input,
  touch/pen injection, transparency/Aero glass effects and GPU acceleration.
- Running `rgui-win32` under Unix or Wine as a supported target; the crate is
  compiled for `x86_64-pc-windows-gnu` (MinGW-w64) or
  `x86_64-pc-windows-msvc`.

## Validation

1. `cargo check --workspace` on Linux keeps the crate target-gated.
2. `cargo build --release -p rgui-win32 --example win32-demo --target x86_64-pc-windows-gnu`
   produces a PE32+ Windows executable linked only against system DLLs.
3. On the Windows host: launch `win32-demo.exe`, verify rendering, clicks,
   wheel scroll, text cursor, idle release (`RGUI_IDLE_RELEASE=1`) and
   `--diagnostics`/`--benchmark` output; then run `minimal-window.exe` with
   feature `win32` and `app-example.exe` to compare rendered geometry with
   the X11/Wayland screenshots.
