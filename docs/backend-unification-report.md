# Backend unification: implementation and measurements

## Scope

Implemented, without changing `App` method signatures:

- `rgui-core::valid_regions`: one non-allocating validator replaces four
  repeated validation loops (X11, Win32, Wayland paint, Wayland hybrid).
  Callers keep their own limits (12 and 24), empty-list policy, and side effects.
- `rgui-core::Shape` is re-exported as `rgui_{wayland,x11,win32}::Shape`;
  its fields, construction by struct literal and IDs stay unchanged. Shared
  update helpers return the original damaged rectangle. Wayland's independent
  subsurface behavior remains in its backend.
- `rgui-draw::RetainedText` replaces three identical text-bounds implementations
  (font-dependent code cannot move into `rgui-core`, which `rgui-draw` depends on).
  `paint_decoration` similarly replaces three identical geometry/raster blocks.
  Text mutations, `Dirty`, hybrid `text_dirty`, solid cards, overlays and native
  resources remain backend-specific.
- The existing Wayland `render.rs` was divided into small modules in the same
  working change set; this organizational change is **not** counted as
  duplication removed.

No external dependencies, threads, timers, traits, dispatch loops or extra
allocations in the render path were added. `rgui-core::Dirty` and all buffer
ownership/release rules are unchanged. This does not implement TUI/Web/mobile
backends.

## Reproducibility

Baseline at commit `67e1829` with the Wayland render module split already
present as uncommitted working-tree changes; target AArch64 Linux, Rust
1.100.1, `cargo build --release` default profile (`opt-level=z`, LTO,
stripped), local Wayland session, `minimal-window` default 800×600; no
`RGUI_DISABLE_SINGLE_PIXEL`. Measured with `benchmarks/measure.sh
minimal-window 5` (2 s warmup, 5 s idle) and
`cargo run --release -p update-alloc` (32 warmup and 256 raster updates).
Metrics are process-local; compositor not counted. Baseline has **only one**
sample: do not interpret tiny differences as regressions or improvements.

| Metric | Baseline | After (5 runs, where available) |
|---|---:|---:|
| RSS (KiB) | 2888 | 2892–2892 |
| PSS (KiB) | 1403 | 1407–1407 |
| PSS_Anon (KiB) | 180 | 184–184 |
| PSS_Shmem (KiB) | 938 | 938–938 |
| SHM mapped (KiB) | 1876 | 1876 |
| VmHWM (KiB) | not captured | 2888 (one run) |
| Binary, minimal-window (bytes) | 594760 | 594760 |
| Threads | 1 | 1 |
| Idle CPU (user+system ticks / 5 s) | 0 | 0 in all five runs |
| Update+render allocator calls | 0 | 0 in five runs |
| All-process allocations / 256 updates | 514 | 514–558 |
| Elapsed / 256 updates (µs, includes compositor roundtrips) | 108190 | 103460–124540 (five runs) |
| Commits / 256 requested updates | 256 | 256 |

Update elapsed time is a whole-workload proxy, **not per-frame latency**.
The allocator's all-process counts include Wayland dispatch. Context
switches are not expected to be zero (0–4 in four subsequent idle samples);
the first post-change run had 33. Baseline VmHWM and a distribution of
baseline latency were not captured; no percentage-performance claim follows.
Number of duplicated region-validation loops: 4 → 0. Number of duplicated
`Text::bounds` implementations: 3 → 1. Decoration paint bodies: 3 → 1.
Native resource handling remains duplicated only where behavior differs.

## Verification and outstanding checks

- `cargo test --workspace --locked`: passed after validation extraction and
  after retained-scene extraction; tests cover region limits, empty/overlap,
  extreme geometry and shape updates.
- `cargo check --locked -p rgui-x11 -p rgui-wayland`: passed on AArch64.
- `cargo check --locked -p rgui-win32 --target x86_64-pc-windows-gnu`:
  passed; native Windows execution remains pending.
- rfiles vendors independently named crates. Updated the changed source files
  in its `vendor/rgui-{core,draw,wayland,x11,win32}`; left its unrelated
  `drag_drop.rs`, `input.rs` and `window.rs` untouched (they differ only in
  formatting). `cargo test --manifest-path /root/Proyectos/rfiles/Cargo.toml
  --locked` passed **after** synchronization (32 + 52 tests); release build
  also passed. `cargo check --no-default-features --features win32 --target
  x86_64-pc-windows-gnu` passed for rfiles; its vendored X11 crate passed
  `cargo check --offline` as a standalone crate (rfiles itself has no X11
  feature). Wayland smoke: launched release rfiles against `/tmp/opencode`
  with isolated XDG directories; it stayed open after three seconds, one
  thread, VmHWM 14280 KiB. No interaction/drag/resize was exercised.
- rfiles emits existing `unexpected_cfgs` warnings for an undefined `x11`
  feature; these are unrelated to the vendored refactor.
- X11 interactive rendering, Windows native runtime, Wayland hybrid/ghost
  interactions in rfiles and per-frame latency distributions need manual or
  instrumented tests on the relevant systems; no such results are inferred
  from successful compilation.
