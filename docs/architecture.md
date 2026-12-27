# Architecture and limitations

- `rgui-x11`: alternative native X11 backend with the same public `App`
  surface as `rgui-wayland`, direct XCB/MIT-SHM bindings, CPU-only
  `rgui-draw` rasterization, dirty-region uploads and event-driven `poll`
  loops. See [docs/x11.md](x11.md).
- `rgui-win32`: alternative native Windows backend with the same public `App`
  surface as `rgui-wayland`/`rgui-x11`, local `user32`/`gdi32` FFI, CPU
  `rgui-draw` rasterization into one BGRA framebuffer, GDI dirty-region
  presentation and an event-driven Win32 message wait loop. See
  [docs/win32.md](win32.md).
- `rgui-core`: rectangles, color, coalesced dirty regions, allocation-free
  validation of bounded non-overlapping regions and the retained `Shape`
  (re-exported under each backend's original public path). Shape updates
  return affected rectangles; backends retain ownership of damage scheduling.
- `rgui-layout`: explicit inset primitive; no retained widget tree.
- `rgui-draw`: shared retained text bounds (including compiled font metrics)
  and decoration raster geometry, plus direct CPU drawing into mapped ARGB8888 SHM; rectangle,
  border, axis-aligned lines, clipping, bitmap text and source-over color
  on opaque canvas.
- `rgui-wayland`: registry, xdg shell, surface, seat/pointer, SHM, optional
  viewporter, single-pixel manager, subcompositor, xdg-decoration negotiation,
   client-side titlebar fallback and optional `wl_data_device` drag-and-drop
   (source with SHM drag icon plus `text/uri-list` drop target read on a worker
   thread), and primary-contact `wl_touch` input routed to `App::run_state`
   as touch events. `App::run` treats touch-down as a click. See the
    [rfiles drag-and-drop spec](https://github.com/luc444s/rfiles/blob/main/docs/drag-and-drop-spec.md).
  Its `render/` modules retain Wayland-specific invalidation and hybrid-plane
  lifecycle; X11/Win32 still own their native presentation and buffer policies.
  Overlay/ghost and window-size methods deliberately remain backend-specific.
  See [the unification report](backend-unification-report.md) for scope and
  measurements.
- `examples`: three independent binaries.

The queue's `blocking_dispatch` flushes before waiting for the socket; while
idle there is no render loop, timer or frame callback. Applications can opt
into `App::set_release_idle_buffers(Some(delay))`: after one frame-free
interval the single poll deadline drops SHM slots that already received
`wl_buffer.release`, and the next repaint allocates/paints only the affected
planes on demand. No periodic wakeup remains after that one-shot deadline. The compositor's
configure is acknowledged before the first buffer commit. Only released SHM
buffers are writable again. Slots can be replaced after release on resize;
up to four buffers can be in flight. No redraw occurs when nothing is dirty.
Logical dirty rectangles are merged and sent via `damage_buffer`. Each SHM
buffer retains its own pending changes while another buffer is attached;
when released and selected, only the union of changes since *its* last
render is repainted. A new/resized buffer gets a full first paint and full
damage; pending histories exceeding 32 regions collapse to full damage.
Background and intersecting shapes are redrawn inside each selected region,
preserving alpha overlap without scanning/rasterizing every pixel. The initial
SHM mapping is allocated lazily.
No rasterizer dependency is needed for these primitives.

Single-pixel buffers need both the manager and viewporter. Their buffer is
one pixel, with viewport destination set to the current logical size.
The root single-pixel path additionally requires negotiated server-side
decoration. When the compositor lacks `xdg-decoration` or selects client-side
mode, the client paints a 32-pixel title bar with bitmap title, close button
and resize border
in SHM; pointer-initiated move/resize use the seat and press serial. See
`docs/window-decoration-spec.md` for behavior and measured memory tradeoff.
Text uses a built-in 5×7 glyph set; no font libraries, glyph atlas or
intermediate framebuffer. `add_text`/`set_text` retain only owned UTF-8
strings, rasterize inside dirty regions and substitute unsupported Unicode
codepoints with `?`. Latin letters, digits, punctuation and common Spanish
accents are supported. No shaping, ligatures, font loading, editing or
keyboard input. Title text may be disabled for A/B measurement with
`RGUI_DISABLE_TITLE_TEXT=1`.
The opt-in `enable_hybrid()` path uses a single-pixel parent and button
plus two SHM subsurfaces: the 32px client titlebar and one aggregate
transparent content-text plane. The text surface has an empty input region
so pointer events reach the button underneath. Released buffers are reused;
changing text commits only its small SHM plane. Other shapes or incompatible
colors disable the hybrid path and fall back to the raster root. See
`docs/hybrid-spec.md` for constraints and measurements.
The non-solid path resets viewport destination to its default.
`add_independent_rect` explicitly opts one opaque rectangle into a subsurface
when subcompositor, viewporter, and single-pixel globals are present. It is
drawn above the parent, positioned in parent coordinates, updated without a
parent commit, and its buffer cache is bounded to eight immutable colors.
Missing protocol, a second independent rectangle, or incompatible geometry
falls back to parent raster. Alpha or clipping changes demote it to raster.
Pointer coordinates on the child are translated back to parent coordinates.
The initial child commit is paired with a parent commit, then desynchronized.
This optimization benefits a solid parent with a changing overlay, but is
not automatic for ordinary widgets; compare `benchmarks/update-alloc` and
`benchmarks/compositor-delta.sh` on the target compositor.

Known limitations: one window per `App`; no keyboard, decorations, HiDPI
fractional scale, frame pacing, hit testing beyond user callbacks, or dynamic
global removal. SHM format advertisements are not inspected; ARGB8888 is
assumed. Alpha compositing targets an opaque canvas. On resize or rapid
updates a four-buffer limit can defer rendering until a release event.
The optional independent surface supports one opaque, unclipped rectangle
above all other shapes; not arbitrary overlapping layers. Bounded SHM slot
history can allocate at first use, and Wayland queue/roundtrip operations
can allocate during steady updates. Compositor accounting is sampled, not
attributed exclusively to the client. These limitations preclude claiming
full protocol coverage or guaranteed resource targets.

The three `unsafe` operations in the backend create/own a Linux memfd and map it:
the descriptor is transferred once to `File`; its size is fixed before mapping,
and the application never truncates it. The compositor receives a separate
descriptor through Wayland. No compositor-owned buffer memory is written
until its `wl_buffer.release` event has been dispatched.
