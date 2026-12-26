# Compiled-font measurements (single sample, 2026-12-25; 2× output)

Commands: `cargo test --workspace`, `benchmarks/measure.sh minimal-app 5`,
`bash benchmarks/font.sh`, `cargo tree -p font-demo -e normal`, and
`cargo run --release -p update-alloc -- --hybrid --compiled --grow-text`,
`target/release/rgui-fontc ... --sizes ... --charset ... --alpha 4`.
GNOME Wayland, Linux AArch64. PSS/RSS/SHM from `/proc/PID`; sample is after
two seconds startup plus five seconds idle. Figures are not cross-machine
guarantees. The client numbers do **not** include compositor memory.

| Client | Binary bytes | RSS KiB | PSS KiB | USS KiB¹ | SHM mapped KiB | PSS anon/file/SHM KiB | Threads | Idle ticks / 5s | Faults during idle |
|---|---:|---:|---:|---:|---:|---|---:|---:|---:|
| existing `minimal-app`, legacy text | 529120 | 1408 | 624 | 380 | 476 | 164 / 222 / 238 | 1 | 0 | 0 |
| demo, no labels | 1053408 | 1256 | 618 | 520 | 184 | 164 / 362 / 92 | 1 | 0 | 0 |
| demo, 1 label | 1053408 | 1636 | 820 | 544 | 540 | 164 / 386 / 270 | 1 | 0 | 0 |
| demo, 5 labels | 1053408 | 2368 | 1188 | 548 | 1268 | 164 / 390 / 634 | 1 | 0 | 0 |
| demo, 30 rows | 1053408 | 3092 | 1554 | 556 | 1984 | 168 / 394 / 992 | 1 | 0 | 0 |
| demo, 256 text updates (after 32 warmup) | 1053408 | 1756 | 880 | 548 | 652 | 164 / 390 / 326 | 1 | 0 | 0 |
| demo, 256 strike switches | 1053408 | 2448 | 1252 | 600 | 1292 | 160 / 446 / 646 | 1 | 0 | 0 |

¹ USS approximated as `Private_Clean + Private_Dirty` from smaps_rollup.
The previous historical ~574 KiB PSS / 376 KiB SHM baseline is from an
earlier slot-cache revision; the **current** minimal-app baseline measured
here is 624 KiB / 476 KiB. The programs differ in window size and label
content, so their memory totals are **not** an isolated font-runtime delta.
The demo now selects physical 2× strikes on the measured 2× output and uses
`wl_surface.set_buffer_scale(2)` only on its localized text plane.
Five-label planes use bounding-box union, which explains increased SHM.
The 5- and 30-label cases miss the experimental <1 MiB PSS target.

Compiled glyph render + measure: the isolated 256-iteration allocation
counter test records **0 allocation calls**, **0 allocated bytes**. The
Wayland `update-alloc --hybrid --compiled --grow-text` benchmark recorded
**0 allocations / 0 bytes** inside 256 warmed update+render+commit spans;
514 allocations / 10280 bytes occurred across their Wayland roundtrips
outside those spans. This does not prove zero allocations in every Wayland
protocol path. A 100,000
call `measure("Configuración AV €")` loop took 118099 µs; it has a live
checksum. The 256-update run (plus 32 warmup) committed 288 changes and
the measured 256 calls took 84962 µs, **including roundtrips** (about
332 µs per update), not pure raster latency. No standalone resize latency
or compositor attribution was measured. Switching between four native strikes
256 times committed 256 updates in 143823 µs including roundtrips.

4-bit Quicksand output sizes, bytes (direct `rgui-fontc` CLI builds):

| Charset | 14 px | 12 + 14 + 16 px |
|---|---:|---:|
| printable ASCII | 5605 | 17067 |
| Latin-1 | 11593 | 35254 |
| Extended Latin + punctuation + currency | 28199 | 85668 |

The demo embeds eight strikes (12, 14, 16, 20, 24, 28, 32, 40): **489520 bytes**. This is
not a single-size font; the single-size extended Latin 14px case meets the
32 KiB experimental target. The two release executables differ by 524288
bytes on disk. `.text` is 0x4a8dc versus 0x4d4cc (**11248 bytes
difference**); `.rodata` is 0x7392 versus 0x7ee1a (**490120 bytes
difference**). These section deltas include differing application code,
alignment and embedded font data and are not an isolated attribution to
the renderer. ELF mapping/page granularity also affects PSS.

Runtime dependency audit: `cargo tree -p font-demo -e normal` contains
`rgui-core`, `rgui-draw`, `rgui-wayland`, Wayland crates, `memmap2`,
`libc`, and their support crates. **No fontdue, FreeType, Fontconfig,
Pango, HarfBuzz, GPU toolkit, daemon or async runtime dependency** appears
in the runtime tree. `fontdue`/`ttf-parser` are build-side only; run
`cargo tree -p font-demo -e build` to inspect them. No background threads
are started by the font code.

The reproducible scripts provide empty, 1, 5 and 30-label windows,
updates, measurement and idle samples. Dedicated automated measurements
for window resizing, compositor memory, separate pure rendering latency,
Wayland allocation counts across dispatch/roundtrips and
fractional scaling remain **outstanding**; these are not claimed as passed
benchmarks.
