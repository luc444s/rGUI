# `.rfont` v0

All integer fields are fixed-width **little-endian**; offsets are absolute from
the beginning of the file except glyph bitmap offsets, which are relative to
their strike's bitmap base. No Rust layouts are serialized. Unknown versions
and invalid lengths/offsets are rejected. No compression or pointers.

| Offset | Size | File header |
|---:|---:|---|
| 0 | 8 | ASCII `RGFONT` followed by two NULs |
| 8 | 2 | version, zero |
| 10 | 2 | flags, zero |
| 12 | 4 | strike count |
| 16 | 4 | complete file size |
| 20 | 4 | reserved, zero |

Immediately following the header are `count` 36-byte strike records, sorted
by strictly increasing physical pixel size:

| Offset | Size | Field |
|---:|---:|---|
| 0 | 2 | pixel size |
| 2 | 1 | coverage depth |
| 3 | 1 | reserved (zero) |
| 4 | 4 | bitmap base |
| 8 | 2 | descent (signed pixels) |
| 10 | 2 | line height (signed pixels, positive) |
| 12 | 2 | ascent (signed pixels) |
| 14 | 2 | reserved, zero |
| 16 | 4 | glyph count |
| 20 | 4 | sparse kerning pair count |
| 24 | 4 | glyph table offset |
| 28 | 4 | kerning table offset |
| 32 | 4 | replacement Unicode scalar |

Each glyph table has `glyph count` sorted 24-byte records:

| Offset | Size | Field |
|---:|---:|---|
| 0 | 4 | Unicode scalar |
| 4 | 4 | offset relative to bitmap base |
| 8 | 2 | bitmap width |
| 10 | 2 | bitmap height |
| 12 | 2 | signed horizontal bearing (pixels; left of pen) |
| 14 | 2 | signed vertical bearing (pixels; above baseline) |
| 16 | 2 | signed advance in 26.6 fixed-point pixels |
| 18 | 6 | reserved, zero |

The optional sorted sparse kerning table contains 12-byte records: left
codepoint `u32` (offset 0), right codepoint `u32` (offset 4), signed 26.6
adjustment `i16` (offset 8), reserved `u16` (offset 10). Pairs are sorted
lexicographically by codepoint. Unlisted pairs have adjustment zero.

Coverage is row-major, no row padding, bounding rectangle only. 1-bit uses
MSB-first bit order; 4-bit stores the first pixel in the high nibble and
converts `v` to `v * 17` on rendering; 8-bit stores one unsigned byte per
pixel. Unused low bits/nibbles in the last byte are zero. Strikes and
sections are stored contiguously by the compiler, with no compression.
Unknown glyphs use the replacement scalar. Newlines are handled by the
renderer, not stored as glyphs.
