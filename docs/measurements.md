# Measurements (2026-12-25)

## rfiles: idle RSS and PSS (2026-12-26, pre-audit historical baseline)

These snapshots predate the idle SHM release and used a 788×1020 logical
window at 2× scale. Current 1584×1020 figures are in the graphics-memory
section at the end of this file.

On Linux 6.6.118-4k (AArch64), with a Wayland session, the standalone
rfiles `target/release/rfiles` binary (1,119,056 bytes) was launched once per
directory. Each window was sampled from `/proc/$pid/smaps_rollup` about
two seconds after startup, then closed before the next run. Values are
process-local; they do not include compositor memory. These are single
snapshots, not peaks or statistically representative averages.

| Directory opened | RSS | PSS | PSS shared memory |
|---|---:|---:|---:|
| `/tmp/opencode` | 14,016 KiB | 7,100 KiB | 6,284 KiB |
| rfiles repository `src` | 13,932 KiB | 7,034 KiB | 6,266 KiB |
| rGUI repository root | 13,972 KiB | 7,056 KiB | 6,284 KiB |

To reproduce, build [rfiles](https://github.com/luc444s/rfiles) separately,
run `target/release/rfiles DIRECTORY` from its checkout in a Wayland session,
wait two seconds, and read `Rss`, `Pss`, and `Pss_Shmem` from
`/proc/$(pgrep -n -x rfiles)/smaps_rollup` while its window is open.
RSS includes shared mappings in full; PSS apportions them among users.
Directory contents, compositor, and user interaction can change these values.

See [text-cost.md](text-cost.md) for the later bitmap-text and
`minimal-app` measurements. The early values below predate that change.

Debian 13, Linux 6.6.118-4k, AArch64, GNOME Shell Wayland, Rust 1.100.1.
Release `opt-level=z`, LTO, stripped; one 800 × 600 window. Collected
`/proc/$pid/smaps_rollup`, `/proc/$pid/status`, and `/proc/$pid/stat` after
2 seconds startup, followed by 5 seconds idle, using `benchmarks/measure.sh`.
Figures are **process-local**, not inclusive of the compositor. Repeat
on each target compositor; these are not universal guarantees.
The first table and compositor snapshots predate the decorated-window change;
they are retained as historical baselines for undecorated surfaces, **not**
as current default GNOME window results.

With the new window-frame specification (`docs/window-decoration-spec.md`),
the GNOME compositor used the client-side decoration fallback. A fresh
`benchmarks/measure.sh minimal-window 5` produced RSS 4,052 KiB,
PSS 1,936 KiB, 3,140 KiB SHM mapped, one thread, and zero user/system
CPU ticks and context switches over five idle seconds. It no longer
qualifies for the undecorated single-pixel figure on this compositor:
painting the interactive frame requires SHM. On a compositor that
negotiates server-side decoration, the original single-pixel path remains
available; that path was **not** retested here on such a compositor.

| Example / mode | RSS | PSS | SHM mapped | threads | idle CPU ticks (user+system) | idle context switches | binary |
|---|---:|---:|---:|---:|---:|---:|---:|
| minimal / single-pixel | 900 KiB | 358 KiB | 0 KiB | 1 | 0 / 5s | 0 / 5s | 463,584 B |
| minimal / forced SHM | 2,784 KiB | 1,300 KiB | 1,876 KiB | 1 | 0 / 5s | 0 / 5s | 463,584 B |
| interactive / SHM | 2,776 KiB | 1,292 KiB | approximately 1,876 KiB | 1 | 0 / 5s | 0 / 5s | 463,584 B |

The two minimal-window runs had unchanged minor/major page faults
(363/0 single-pixel, 842/0 SHM) across the idle interval. No frame
callback or idle timer is requested. The sampled binary meets the
500-KiB target on this host; the process PSS targets are met here.
`perf`, `pidstat` and `strace` can provide
additional data when installed and permitted; do not interpret absence
of those measurements as zero cost. Five seconds is a smoke benchmark:
repeat with at least 60 seconds and several runs for meaningful power
or wakeup comparisons.

## Controlled updates (incremental renderer)

The table below also predates the client-side title bar. Run it again when
comparing current GNOME window modes; the workload and compositor protocol
cost changed with decoration negotiation.

`cargo run --release -p update-alloc [-- --independent]` warms up 32
updates, then alternates the rectangle color 256 times, doing a Wayland
roundtrip after each update. A global `System`-delegating allocator counts
allocation and reallocation calls across **the entire measured process**,
including Wayland dispatch, not only rGUI rasterization. A second counter
is gated around `set_color` plus drawing/commit (excluding the roundtrip).

| Mode | requested / committed | all allocator calls | update+render calls | requested bytes (all) | elapsed |
|---|---:|---:|---:|---:|---:|
| raster | 256 / 256 | 516 | 0 | 10,308 | 135,704 µs |
| single-pixel subsurface (2-color cache) | 256 / 256 | 514 | 0 | 10,280 | 26,512 µs |

These are one-run observations, not statistically reliable latency results.
The approximately two calls/update occur outside the measured update
and render scope (primarily roundtrip bookkeeping). **Zero allocations
during the steady update+render scope was observed here, not guaranteed
for every workload or window size; zero allocations for the whole
application has not been achieved.**
The per-slot dirty region vectors retain capacity across steady repaints.
No frame is rendered while idle. Time includes compositor sync, not just
CPU drawing.

## Compositor-side snapshots (GNOME Shell PID 20042)

`benchmarks/compositor-delta.sh` reads compositor `smaps_rollup` before
launch, after five seconds with the window open, and five seconds after
close. All figures below are KiB, live minus pre-launch. USS is the sum
of private clean and private dirty. Memory mapped into *both* client
and compositor can contribute to both RSS values, but its PSS is divided.

| Window / mode | compositor ΔRSS | ΔPSS | ΔUSS | Δshared | client live PSS |
|---|---:|---:|---:|---:|---:|
| minimal single-pixel | +516 | +516 | +516 | 0 | 346 |
| minimal SHM | +1,960 | +1,022 | +84 | +1,876 | 1,292 |
| interactive single-pixel subsurface | +688 | +687 | +688 | 0 | 358 |
| interactive raster | −11,572 | −12,510 | −13,448 | +1,876 | 1,304 |

**The last row is visibly contaminated by unrelated GNOME activity**:
its large negative private-memory delta is not attributable to rGUI.
In the minimal SHM run the compositor remained ~4 MiB above its baseline
*after* the client exited, another sign that snapshots alone do not
attribute compositor allocations. Repeat under a quiet compositor,
multiple trials with a no-window control, and preferably compositor
profiling before claiming a causal advantage. These figures do not
include GPU allocations, other compositor processes or startup time.

## Auditoría de memoria gráfica (2026-12-26)

El aumento de ~6 a ~12 MiB de `PSS_Shmem` en rfiles correspondió a una ventana
maximizada con el doble de área (4 buffers ARGB8888 de un solo slot, no una
fuga). rfiles activa ahora `set_release_idle_buffers(Some(1 s))`: en reposo,
tras `wl_buffer.release`, se destruyen los `memfd`/mapeos SHM y el siguiente
repintado los recrea bajo demanda. Medido a 1584×1020 y escala 2×:
PSS 13.794 → 1.218 KiB, PSS_Shmem 12.628 → 0 KiB, RSS 27.056 → 1.852 KiB,
mismos 8 fds y 1 hilo, 0 ticks de CPU en 60 s de reposo. Detalles, tablas de
buffers, estrés, latencia y limitaciones en [graphics-memory.md](graphics-memory.md).
