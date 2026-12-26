# rgui-wayland module boundaries

## Goal

Split the Wayland backend's single `lib.rs` into focused internal modules
without changing its public API, drawing behavior, input ordering or feature
availability. Keep rfiles' vendored `rgui-wayland` source in sync with the
upstream crate.

## Ownership

- `lib.rs`: public `App`, `InputEvent`, `Shape`, shared protocol state and
  types, registry/output setup, and module wiring.
- `input.rs`: seat capabilities, pointer, keyboard and touch dispatch; event
  delivery, one-shot wake deadline and event loops (`run` / `run_state`).
- `drag_drop.rs`: Wayland data-device/source/offer dispatch, transfer helpers,
  drag start and drop completion.
- `render.rs`: buffers and SHM painting, hybrid planes, dirty regions,
  decoration/shape/text drawing and render diagnostics.
- `window.rs`: shell and decoration dispatch, window construction, resize,
  title/move/close behavior and resource cleanup.

Modules may access their parent module's private shared types. Internal
methods needed across modules are `pub(super)`; the external API is unchanged.
No new dependencies, dynamic dispatch or runtime allocation are introduced
by relocating the code.

## Verification

Both the root workspace and standalone rfiles must build with `--locked`
and pass their tests. Compare the upstream and vendored source files
byte-for-byte, launch rfiles under Wayland and verify that navigation,
settings, dialogs, touch taps, list scrolling, long-press menus and drag
behavior still work. Automated compilation cannot replace a touchscreen
check; runtime interaction remains a manual acceptance step.
