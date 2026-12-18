# Brother DCP-T700W command protocol (decoded from brdcpt700wfilter 3.0.2)

Evidence: the golden files `drivers/brother-dcpt700w/golden/out/<pattern>-<paper>-<mode>.prn` (produced by `drivers/brother-dcpt700w/golden/run.sh`).
Some conclusions need extra test images outside the golden set. These images are described in Appendix A, can be regenerated, and run through the same Docker image `t700w-golden`. When cited, they are named `probe:<name>-A4-<mode>.prn`.

Conventions used in this document:

- Offsets are absolute file offsets, written in hex. `u16le` and `u32le` are unsigned little-endian integers.
- `W` is the input image width in pixels and `H` is its height (600 dpi lines). A4: `W=4808, H=6868`. Letter: `W=4952, H=6452` (from `inf/paperinfij2`).
- A "line" is one 600 dpi line (1/600 inch) in the vertical direction. A "print row" is one row of the print head; print rows are 2 lines apart (1/300 inch). Print rows always sit at even line coordinates `y = 0, 2, 4, ..., H-2`.
- Every syntax conclusion was checked with the parser in Appendix B. The parser splits all 48 golden files and all 34 probe files according to the grammar below, with no unexplained byte left. The re-generator rebuilds each file from the decoded plane images and matches the original byte for byte, except that the `D` flag is taken from the original file (see section 6.4).

## 1. Overall structure of a job

This is **not** a "send one raster line at a time" protocol. The filter drives the print head directly, one sweep (pass) at a time. Each pass sends a whole block of print rows for the nozzles, with the paper-feed command `F` between passes.

Grammar (every byte of every file belongs to one of the rules below):

```
job        := PAD JOB_START page+ JOB_END
PAD        := 00 × 4608
JOB_START  := 1B 7C 01 00 0E  1B 40
page       := PAGE_START PAGE_HDR body 0C
PAGE_START := 1B 7C 01 00 0E
PAGE_HDR   := 50 bytes, constant per (paper size, colour mode), see sections 3–4
body       := { FEED | PASS }*
FEED       := 'F'(46) u16le                       ; section 5
PASS_mono  := INIT  GCOUNT×5   ENTRY×209          ; sections 6, 9
PASS_color := 'D'(44) u8  INIT  GCOUNT×20  ENTRY×840
INIT       := 'i'(69) 76 54 32 01
GCOUNT     := 'g'(67) u8 id  u8 level  u32le count
ENTRY      := 'Z'(5A)                              ; empty row
            | 'G'(47) u16le len  payload[len]      ; row with data, compressed (section 8)
JOB_END    := 1B 40
```

After `PAGE_HDR` there is no command other than `F`, `D`, `i`, `g`, `Z`, `G` and the end-of-page byte `0C`. There is no separate plane-select command: the plane of an `ENTRY` is determined by its position in the pass (sections 6, 9).

Full example, `hline-A4-Color.prn` (8504 bytes):

| Offset | Content |
|---|---|
| 0000–11FF | `PAD` (4608 bytes of 00) |
| 1200 | `1B 7C 01 00 0E 1B 40` (JOB_START) |
| 1207 | `1B 7C 01 00 0E` (PAGE_START) |
| 120C–123D | `PAGE_HDR`, 50 bytes |
| 123E, 1241 | `F E0 01` (480), `F 40 3D` (15680) |
| 1244 | `D 00` |
| 1246 | `i 76 54 32 01` |
| 124B–12D6 | 20 `g` commands, every count = 0 |
| 12D7 | 635 × `Z` |
| 1552 | `G 7E 0A` + 2686 bytes of payload, decompressing to 2404 bytes |
| 1FD3 | 204 × `Z` (total 635+1+204 = 840 entries) |
| 209F–2134 | 50 `F` commands (see section 9.3) |
| 2135 | `0C` |
| 2136 | `1B 40` |

Multi-page job: `probe:multi-A4-Color.prn` (the input image is two PPM pages: a white page, then a `dot` page). The `0C` byte that ends page 1 is at 12DA. Immediately after it, at 12DB, comes `1B 7C 01 00 0E` and the whole `PAGE_HDR` of page 2. This file is exactly `white-A4-Color.prn` without its last 2 bytes (`1B 40`), concatenated with `dot-A4-Color.prn` from offset 1207. Mono behaves the same way (`probe:multi-A4-Mono.prn`). Both comparisons come out byte-for-byte equal.

## 2. Job leading padding

- 4608 (0x1200) bytes of `00` at offsets 0000–11FF. This length is fixed: it is the same in all 48 golden files and all 34 probe files, regardless of paper size, colour mode or content. The padding appears once per job and is not repeated before later pages (`probe:multi-A4-*.prn`).
- Right after the padding, at offset 1200, come `1B 7C 01 00 0E` and then `1B 40` (ESC @, reset). The sequence `1B 7C 01 00 0E` is probably `ESC |` + a `u16le` length = 1 + 1 parameter byte `0E`. That naming is only a guess. The encoder just emits this sequence verbatim.

## 3. Job header (before the first page)

The only job-level part is `PAD` + `1B 7C 01 00 0E 1B 40` (section 2). Everything else repeats at the start of **every page**: `1B 7C 01 00 0E` followed by the 50-byte `PAGE_HDR` (evidence: `probe:multi-A4-Color.prn` offset 12DB). So `PAGE_HDR` is described together with the page.

`PAGE_HDR` of `white-A4-Color.prn`, offsets 120C–123D. The "Varies with" column lists the bytes that differ between configurations (section 4). The command split follows the "letter + parameters" pattern and is consistent across all files. The names in the "Meaning" column are unverified, except where marked "certain".

| Offset | Bytes | Command split | Varies with | Meaning (a guess unless marked) |
|---|---|---|---|---|
| 120C | `52 02 01` | `R` 02 01 | — | start of page header |
| 120F | `49 41` | `I` u8 | mode: `41` Color, `40` Mono | colour mode (certain correlation) |
| 1211 | `4D 08` | `M` u8 | — | |
| 1213 | `44 00` | `D` u8 | — | |
| 1215 | `4E 04 00` | `N` u16le | — | |
| 1218 | `4E 05 00` | `N` u16le | — | |
| 121B | `50 80 00 D1` | `P` 3 bytes | 3rd byte (121D): `00` Color, `01` Mono | |
| 121F | `54 03` | `T` u8 | — | |
| 1221 | `73 01` | `s` u8 | paper: `01` A4, `00` Letter | paper size code |
| 1223 | `53 4A 00 49 00 49 00 49 00` | `S` 4 × u16le | paper: A4 `74,73,73,73`, Letter `74,75,74,75` | unknown (cannot be derived from W/H, see section 13) |
| 122C | `79 00` | `y` u8 | — | |
| 122E | `55 53 04 00 02 01 00` | `U` `S` u16le=4 … | — | length-prefixed block? |
| 1235 | `51` | `Q` | — | (possibly the 4th byte of the `US` block) |
| 1236 | `59 00 00` | `Y` u16le | — | Y origin = 0? |
| 1239 | `58 00 00` | `X` u16le | — | X origin = 0? |
| 123C | `49 41` | `I` u8 | mode: `41`/`40`, same as 120F | |

Note: the two bytes `44 00` at offset 0x1213 belong to the constant `PAGE_HDR`. They are NOT the per-pass `D` flag (section 6.4). Any decoder that scans for `D` commands must start after `PAGE_HDR`.

The four complete variants (bytes from offset 120C to 123D) that the encoder must emit verbatim:

```
A4 Color:     52 02 01 49 41 4D 08 44 00 4E 04 00 4E 05 00 50 80 00 D1 54 03 73 01 53 4A 00 49 00 49 00 49 00 79 00 55 53 04 00 02 01 00 51 59 00 00 58 00 00 49 41
A4 Mono:      52 02 01 49 40 4D 08 44 00 4E 04 00 4E 05 00 50 80 01 D1 54 03 73 01 53 4A 00 49 00 49 00 49 00 79 00 55 53 04 00 02 01 00 51 59 00 00 58 00 00 49 40
Letter Color: 52 02 01 49 41 4D 08 44 00 4E 04 00 4E 05 00 50 80 00 D1 54 03 73 00 53 4A 00 4B 00 4A 00 4B 00 79 00 55 53 04 00 02 01 00 51 59 00 00 58 00 00 49 41
Letter Mono:  52 02 01 49 40 4D 08 44 00 4E 04 00 4E 05 00 50 80 01 D1 54 03 73 00 53 4A 00 4B 00 4A 00 4B 00 79 00 55 53 04 00 02 01 00 51 59 00 00 58 00 00 49 40
```

Evidence that the header is constant: the headers of all 82 files (48 golden and 34 probe) were compared, grouped by (paper, mode). Each group has exactly one header value, whatever the page content. The header contains neither the image width nor its height. The printer learns the width from the row length after decompression (section 7) and the height from the `F` commands (sections 5, 11).

## 4. Page header: fields that depend on paper size and colour mode

`cmp -l white-A4-Color.prn white-Letter-Color.prn` (cmp counts offsets from 1 and prints values in octal) shows exactly 4 differing bytes in the header:

| Offset (hex) | A4 | Letter | Field |
|---|---|---|---|
| 1222 | `01` | `00` | `s`: paper size code |
| 1226 | `49` (73) | `4B` (75) | `S`[1] |
| 1228 | `49` (73) | `4A` (74) | `S`[2] |
| 122A | `49` (73) | `4B` (75) | `S`[3] |

`S`[0] = 74 for both sizes. The rest of the two files differs only in the number of `F` commands (the Letter page is shorter).

`cmp -l white-A4-Color.prn white-A4-Mono.prn` shows exactly 3 differing bytes in the header:

| Offset (hex) | Color | Mono | Field |
|---|---|---|---|
| 1210 | `41` | `40` | `I` (start of header) |
| 121D | `00` | `01` | 3rd byte of `P` |
| 123D | `41` | `40` | `I` (end of header) |

The print settings (600 dpi, PlainNormal, Diffusion, Vivid) were the same in every run, so it is not possible to tell which header bytes encode them. v1 uses exactly these settings, so emitting the four variants from section 3 verbatim is enough.

What really changes with paper size is in the body, not in the header:

- the row length after decompression = `W/2` bytes (A4 2404, Letter 2476; section 7);
- the number of passes and feed commands, computed from `H` (sections 9.3, 9.4, 11).

## 5. Skipping white lines

There is no dedicated "skip N white lines" command. White areas are handled in two ways:

1. Between passes: the paper-feed command `F` (`46`) + `u16le`. The value is in units of **1/40 of a 600 dpi line** (that is, 1/24000 inch), in the range 1…0x7FFF. Each `F` command adds to the paper position `pos`. To feed a distance longer than 0x7FFF, split it greedily: emit `F FF 7F` (32767) until the remainder is ≤ 32767, then emit the remainder. The remainder is never 0.
2. Within a pass: an empty print row is sent as a single `Z` byte (section 6).

Evidence for the unit:

- `white-A4-Mono.prn` offset 123E: 8 × `F FF 7F` + `F 78 72` (0x7278). Total 8×32767 + 29304 = 291440 = 40 × 7286 = 40 × (6868 + 418).
- `white-Letter-Mono.prn` offset 123E: 8 × `F FF 7F` + `F 78 31` (0x3178). Total 274800 = 40 × 6870 = 40 × (6452 + 418). The difference between A4 and Letter is 16640 = 40 × 416 = 40 × (6868 − 6452), exactly 40 units per line.
- Print row positions match the image: `dot-A4-Mono.prn` offset 123E `F 90 60` = 24720 = 40 × 618, and the first print row of this pass is y = 618 − 418 = 200, exactly the line of the black dot. `hline-A4-Mono.prn` offset 123E `F 30 70` = 28720 = 40 × 718, which corresponds to y = 300.

In every observed file the `F` value is always a multiple of 40, meaning the filter feeds the paper only by whole lines. In Color mode the filter uses only the values 480, 15680, 320 (12, 392, 8 lines; section 9.3). In Mono mode any distance is split with `FF 7F` as above (for example `rect-A4-Mono.prn` offset 123E: `F FF 7F`, `F D1 7C` = 32767 + 31953 = 40 × 1618).

## 6. Raster data commands: opcodes, lengths, plane selection

Raster data appears only inside passes. Each pass corresponds to one horizontal sweep of the print head while the paper is at position `pos` (the sum of the `F` values since the start of the page). Let `f = pos / 40` (in lines).

### 6.1 Command order within a pass

- Mono: `i 76 54 32 01`, 5 × `g`, then exactly 209 `ENTRY`.
- Color: `D u8`, `i 76 54 32 01`, 20 × `g`, then exactly 840 `ENTRY` (210 rows × 4 planes).

`i` + the 4 bytes `76 54 32 01` is constant in every pass of every file. Examples: `dot-A4-Mono.prn` offset 1241, `hline-A4-Color.prn` offset 1246.

### 6.2 ENTRY: `Z` and `G`

- `Z` (`5A`), 1 byte: this print row of this plane has no ink drop at all.
- `G` (`47`) + `u16le len` + `len` bytes of payload. The payload decompresses (section 8) to exactly `W/2` bytes. The filter never emits `G` for an all-zero row: of the 167,710 `G` commands in the golden set, none decompresses to all zeros. The encoder must emit `Z` for an all-zero row.
- The largest `len` is 2748 (A4, a row with no 0 byte: 2404 + ⌈2404/7⌉ = 2748; example `black-A4-Color.prn` offset 12FA `G BC 0A`). A row with many interleaved 0 bytes can be longer than the uncompressed row (example `grayramp-A4-Mono.prn` offset 1269 `G 13 0A` = 2579 > 2404). So the encoder must not assume the payload is shorter than `W/2`.

### 6.3 Plane and row selection

The plane and print row of an `ENTRY` are fully determined by its index `k` (counting from 0) in the pass:

- Mono: `r = k` (0…208), plane K. The print row is at `y = f − 418 + 2r`.
- Color: `r = k div 4` (0…209), plane `q = k mod 4` in the order **C, M, Y, K** (q = 0, 1, 2, 3). The print row is at `y = f − 420 + 2r`.

Evidence: section 6.6 and sections 9, 10.

### 6.4 `D` (Color only)

`D` + 1 byte, at the start of every Color pass. The only observed values are `00` and `FF`.

- `FF` appears only in "slot A" passes (section 9.3) that carry **both** K data **and** C/M/Y data. Example: `grayramp-A4-Color.prn` offset 1244 `D FF`.
- Every slot B/C pass, every K-only pass and every colour-only pass is always `00` (statistics over 901 Color passes, golden and probe).
- Slot A passes that have both K and colour but only a small amount of overlapping ink also carry `00`: `probe:mix`, `kcov`, `kmag`, `kyel`, `gray`, `wgray`, `rampband` (grey band 40 px wide).

The exact rule for choosing `FF` has not been found. It seems to depend on how many K dots coincide with colour dots, and possibly on the history of earlier passes (see section 13). **Recommendation for v1: always emit `D 00`.** This is the value the filter uses for most passes, including passes where K and colour sit side by side.

### 6.5 `g`: ink counters

`g` + `u8 id` + `u8 level` + `u32le count`, 7 bytes.

Mono: 5 commands, `id = 0`, `level = 0…4` in that order. `count[level]` is the number of pixels at level `level` across all 209 rows × `W` pixels of the pass. A `Z` row, including rows that fall below the bottom of the page, counts as `W` pixels at level 0. The 5 counts always sum to 209 × W (A4: 1004872).

- Evidence: `dot-A4-Mono.prn` offset 1246: `g 00 00 47 55 0F 00` (1004871), `g 00 03 01 00 00 00` (1). The other counts are 0. Exactly one pixel at level 3.
- `hline-A4-Mono.prn`: counts = 1001359 / 225 / 0 / 2312 / 976, matching the nibble histogram of the decompressed rows.
- Checked over all 286 Mono passes (golden and probe): `count` always equals the histogram, with no failing pass.

Color: 20 commands, 4 groups in the order `id = 2, 3, 1, 0`, each group with `level = 0…4`. The filter does **not** count real data in Color mode:

- `count` for `level 1…4` is always 0.
- `count` for `level 0` is the same in all 4 groups and equals `W × (209 − last_own)`. Here `last_own` is the largest print row (in the pass's `r` coordinate) that this slot is responsible for and that still lies inside the page (`y ≤ H−2`). The set of rows each slot is responsible for is in section 9.3.

| Slot | Rows it is responsible for | Common `last_own` | Common `count[0]` (A4) |
|---|---|---|---|
| A | r = 6…209 | 209 | 0 |
| B | r ∈ {3, 6, …, 204} | 204 | 5 × 4808 = 24040 |
| C | r ∈ {0, 3, …, 201} | 201 | 8 × 4808 = 38464 |

Evidence:

- `cyan-A4-Color.prn`: offset 2D082 (slot B) `g 02 00 E8 5D 00 00` = 24040. Offset 58CC4 (slot C) `g 02 00 40 96 00 00` = 38464.
- The last triple of an A4 page (A at f = 6932): `last_own` = 177 / 171 / 168. `count[0]` = 32·W = 153856, 38·W = 182704, 41·W = 197128 (`cyan-A4-Color.prn`, last 3 passes; `black-A4-Color.prn` offset 893188 `D 00`, then `g 02 00 00 59 02 00` = 153856).
- Letter (A at f = 6524): 36·W = 178272, 41·W = 203032, 44·W = 217888 (`cyan-Letter-Color.prn`).
- The re-generator computes `count` with exactly this formula and matches all 82 files byte for byte.

In Mono, `id = 0` is K. Which `id` groups map to C, M, Y is unknown (section 13). This does not affect the encoder, because in Color every group has the same value.

### 6.6 Example: reading a pass

`hline-A4-Color.prn`. The pass sits at f = (480 + 15680) / 40 = 404. There are 635 `Z`, then a `G` at entry k = 635, that is r = 158, q = 3 (K), y = 404 − 420 + 316 = 300. This is exactly the black line of the `hline` pattern (`HLINE_Y = 300` in `tools/mkpage/src/lib.rs`).

`dot-A4-Color.prn`: `G` at entry k = 435, that is r = 108, q = 3 (K), y = 404 − 420 + 216 = 200. Exactly `DOT = (100, 200)`.

## 7. Row data format: bits per pixel, drop size, bit order

After decompression, one print row of one plane is `W/2` bytes (A4 2404, Letter 2476; true for every `G` in the golden set: 86,454 A4 rows of length 2404 and 81,256 Letter rows of length 2476).

- **4 bits per pixel.** Byte `i` holds pixel `2i` in the high nibble (bits 7–4) and pixel `2i+1` in the low nibble (bits 3–0).
- The nibble value is the **drop level 0…4**. 0 means no ink. Values 5…15 never appear in any observed file. The encoder may emit only 0…4.
- Level order by ink amount: 1 < 2 < 3 < 4. Evidence: `grayramp-A4-Mono.prn`, level distribution per column. The light grey area (value ≈ 247) has only level 1 (6.6%). The area ≈ 183: level 1 46%, level 2 19%. The area ≈ 103: level 3 55%. The near-black area (≈ 7): level 4 67%. A solid black page (`black-A4-Color.prn`, plane K) is mostly level 4 (12,785,046 dots) and level 3 (3,455,589 dots). A single isolated black dot (`dot-*`) gives level 3. The physical drop size of each level has not been measured (section 13).
- The reading "4 bits/pixel, levels 0…4" is also confirmed by the `g` counters: in Mono, `g 00 k` counts exactly the number of nibbles with value `k` (section 6.5).
- **The vertical resolution is 300 dpi.** Print rows are 2 lines of 600 dpi apart and sit at even `y`. An A4 page has 3434 = 6868/2 print rows per plane, Letter has 3226 (section 9). The horizontal resolution is 600 dpi: W pixels per row, section 10.

The filter itself reduces the 600×600 dpi image to 600×300 with a vertical filter; it does not simply take the even lines:

- `probe:dots` has a black dot at (4807, 3001). This dot produces two dots: row y = 3000 at level 1 and y = 3002 at level 2.
- The dot at (101, 1001) disappears entirely.
- The rectangle y ∈ [1200, 1800) produces 301 rows y = 1200…1800, where row 1800 is only about half as dark (`rect-A4-Mono.prn`).

This is image processing, not protocol. For the encoder, each print row is a 300 dpi row supplied by the image pipeline.

## 8. Compression

Ghidra is not needed: the algorithm was derived entirely from the data and then verified by recompressing.

The payload of a `G` is a sequence of blocks. Each block starts with a control byte `c`:

- `n = c >> 5` (0…7): the number of literal bytes that follow;
- `z = c & 0x1F` (0…31): the number of `00` bytes to insert **before** the literal bytes.

Decompression:

```
out = []
while bytes remain:
    c = read 1 byte
    append (c & 0x1F) bytes of 00 to out
    append the next (c >> 5) bytes, verbatim, to out
```

Compression, exactly the filter's algorithm. It reproduces every byte of all 167,710 `G` payloads in the 48 golden files (and every `G` in the probe files):

```
i = 0
while i < len(row):
    z = 0
    while i < len(row) and row[i] == 0: z += 1; i += 1
    while z >= 31: emit 0x1F; z -= 31            ; 31 zero bytes, 0 literals
    lit = up to 7 consecutive non-zero bytes from row[i..]  (stop at the first 0 byte)
    i += len(lit)
    if len(lit) > 0 or z > 0:
        emit (len(lit) << 5) | z, then lit
```

Two details must be right to match byte for byte:

- The threshold is `z >= 31`. With 31 zero bytes followed by a literal, the filter emits `1F 20 xx`, not `3F xx`. Evidence: `grayramp-A4-Mono.prn`, which has payloads containing `1F 20 10`.
- At the end of a row, if the remaining number of zero bytes is a multiple of 31, no further `00` byte is emitted. Trailing zero bytes of a row are still encoded; they are not trimmed.
- A literal byte is a whole byte (2 pixels). A byte such as `0x30` (even pixel at level 3, odd pixel at level 0) is a literal because it is non-zero.

Example: `dot-A4-Mono.prn` offset 1269: `G 4F 00`, payload 79 bytes `1F 33 30 1F×75 1C`.

- `1F`: 31 zero bytes.
- `33` (n = 1, z = 19): 19 zero bytes, then the literal `30`.
- 75 × `1F`, then `1C`: 75×31 + 28 = 2353 zero bytes.

Total 31 + 19 + 1 + 2353 = 2404 bytes. Byte 50 = `30`: the pixel at x = 100 has level 3.

## 9. Colour plane order and mono mode

### 9.1 Print head model (derived from the data)

- K: 210 nozzles, index r = 0…209, spaced 1/300 inch (2 lines) apart.
- C, M, Y: each colour fires only from nozzles whose r is divisible by 3 (r = 0, 3, …, 207). That is 70 nozzles, spaced 1/100 inch apart.

Evidence: across all Color golden files, the C/M/Y data in a pass appears only at r ≡ 0 (mod 3) (for example `cyan-A4-Color.prn`, first pass: r = 9, 12, …, 207). K data appears at every r from 6 to 209.

- Mono uses 209 K nozzles (entry r maps to nozzle r+1, because `y = f − 418 + 2r = f − 420 + 2(r+1)`).
- Color uses 210 rows per plane.

### 9.2 Plane order

- Color: within a pass, the `ENTRY`s are ordered by row, with 4 entries per row in the order **C, M, Y, K**. Evidence: the level histogram per plane, computed by index `k mod 4`.
  - `cyan-A4-Color`: only plane 0 has data.
  - `magenta-A4-Color`: only plane 1.
  - `yellow-A4-Color`: only plane 2.
  - `black-A4-Color`: only plane 3.
  - `red`: mainly M and Y, plus a little C at level 1.
  - `green`: C and Y, plus a little M.
  - `blue`: C and M, plus a little Y. These planes overlap on the same rows and columns.
- The `g` groups use the `id` order 2, 3, 1, 0 (section 6.5). This is a different order from the entry order.
- Mono: only the K plane. There is no C/M/Y and no composite black. A Mono pass has only 209 entries, no `D`, and `g` has only `id = 0`.
- In Color, grey (`grayramp-A4-Color`, `probe:gray`, `probe:fgray`) is printed with CMY + K (composite).

### 9.3 Pass schedule in Color mode (fixed, independent of content)

Color mode always follows a fixed paper-feed schedule made of **triples of slots** A/B/C. A pass is emitted only for a slot that has data.

```
last = H - 2                                   ; last print row of the page
T    = ceil((last - 402) / 408) + 1            ; number of triples (A4: 17, Letter: 16)
emit F(12 lines)                               ; 'F' E0 01
for t in 0 .. T-1:
    fA = 404 + 408*t
    for (slot, off, feed_before) in [(A,0,392), (B,8,8), (C,16,8)]:
        emit F(feed_before lines)               ; 392 → 'F' 40 3D ; 8 → 'F' 40 01
        f = fA + off ;  y(r) = f - 420 + 2r
        cell (r, plane) is valid if 0 <= y(r) <= last and:
            K  : slot A, r = 6..209
            CMY: slot A r ∈ {6,9,…,207}; slot B r ∈ {3,6,…,204}; slot C r ∈ {0,3,…,201}
        if every valid cell is empty: emit nothing for this slot
        otherwise: emit a pass: D, i, 20×g (section 6.5), then 840 ENTRY;
                   invalid or empty cells → 'Z'
```

Consequences, checked against the data:

- Each triple is responsible for 204 consecutive print rows: y ∈ [408t − 4, 408t + 402]. In slot A coordinates, that is r = 6…209.
- K is printed once, in slot A. Rows with r ≡ 0, 1, 2 (mod 3), in A coordinates, take C/M/Y from slot A, B (offset +8 lines = 4 rows) and C (offset +16 lines = 8 rows) respectively.
- Every even print row y of the page is covered exactly once per plane. Checked on `blue-A4-Color`, `grayramp-A4-Color` and `cyan-Letter-Color`: each plane has 3434 (A4) or 3226 (Letter) rows, with no duplicates, y from 0 to H−2.
- Rows r = 0…5 of slot A are always `Z`: they belong to the previous triple. In the first triple, rows with y < 0 (r < 8 in slot A) are also `Z`.
- A K-only page still follows the full schedule: slots B/C have `F` commands but no pass. Example `black-A4-Color.prn`: 17 passes, one slot A each. The white page (`white-A4-Color.prn`) consists only of `F E0 01`, `F 40 3D`, (`F 40 01`, `F 40 01`, `F 40 3D`) × 16, `F 40 01`, `F 40 01`, then `0C`.

Combined evidence:

- The schedule above, together with sections 6.5 and 8, regenerates every byte of all 24 Color golden files and 17 Color probe files. The `D` command is taken from the original file.
- Example `rect-A4-Color.prn`: passes at f = 1220, 1628, 2036 (slot A of t = 2, 3, 4).
- Pages with solid colour (`cyan`, `blue`, …): passes at f = 404, 412, 420, 812, …

### 9.4 Pass schedule in Mono mode (depends on content)

```
pos = 0 ; next_free = 0 ; last_y0 = none
for y in the print rows (even y) that have at least one non-zero K pixel, ascending:
    if y < next_free: continue                  ; already inside the previous pass
    y0 = y ; f = y0 + 418
    emit F(f - pos) (split per section 5) ; pos = f
    emit a pass: i, 5×g (histogram of 209 rows, section 6.5),
               209 ENTRY for rows y0, y0+2, …, y0+416 (empty row or y > H-2 → 'Z')
    next_free = y0 + 418 ; last_y0 = y0
if last_y0 is none or last_y0 + 418 < H:
    emit F(H + 418 - pos)                       ; section 11
```

Evidence:

- Each pass starts exactly at the first inked row not yet covered. `rect-A4-Mono.prn`: passes at f = 1618 (y0 = 1200) and f = 2036 (y0 = 1618).
- `probe:gaps-A4-Mono.prn` has bars at y = 100, 1500, 1700, 5000. The result is passes at y0 = 100, 1500 and 5000. The bar at 1700 lies inside the pass y0 = 1500.
- `black-A4-Mono.prn`: 17 passes evenly spaced 418 lines apart (`F 50 41` = 16720).
- The re-generator matches all 24 Mono golden files and 17 Mono probe files byte for byte.

## 10. Horizontal coordinates: pixel column to byte mapping

- Pixel column `x` (0 ≤ x < W) is in byte `x >> 1` of the decompressed row. If `x` is even it is in the high nibble, if `x` is odd it is in the low nibble.
- No left margin or offset is added: column 0 of the input image is the high nibble of byte 0, and column W−1 is the low nibble of byte W/2−1. The filter's input image already has the size of the printable area, so the physical margins are handled by the printer itself.

Evidence:

- `dot-A4-Mono.prn` offset 126C: byte 50 = `30`, that is x = 100 (even, high nibble).
- `probe:dots-A4-Mono.prn`:
  - (2000, 0) → byte 1000 = `10` (high nibble);
  - (103, 2002) → byte 51 = `03` (low nibble);
  - (0, 4000) → byte 0 = `30`;
  - (4807, 3001) → byte 2403, low nibble;
  - (2001, 6867) → byte 1000 = `02` (low nibble).
- `rect-A4-Mono.prn`: all points of the rectangle lie at x = 600…1199, exactly `RECT`.

Vertical coordinates: section 6.3. The print row of entry r has `y = f − 420 + 2r` (Color) or `y = f − 418 + 2r` (Mono), where f is the sum of `F`/40 since the start of the page.

## 11. End of page and end of job

- After the last pass or `F` command of a page: one `0C` byte (form feed).
- The next page starts immediately with `1B 7C 01 00 0E` + `PAGE_HDR` (section 3).
- End of job: `1B 40`. These are the last 2 bytes of every file, for example `white-A4-Color.prn` offset 12DB.

The final `F` command of a page:

- **Color:** the schedule in section 9.3 ends with the `F(8)` of slot C of the last triple, plus the C pass if there is one. There is no `F(392)` after that. The total feed is `404 + 408(T−1) + 16` lines: A4 6948, Letter 6540.
- **Mono:** if the page has no pass at all, or the last pass does not reach the bottom of the page (`last_y0 + 418 < H`), the paper is fed further so the total equals `H + 418` lines. Otherwise there is no final `F`.
  - `rect-A4-Mono.prn`, from offset 1F9C2: 6 × `F FF 7F` + `F 56 34`. Total 210000 = 40 × (7286 − 2036).
  - `dot-A4-Mono.prn` offset 138B: 8 × `F FF 7F` + `F E8 11`, totalling 7286.
  - `black-A4-Mono.prn`: the last pass has y0 = 6688 and covers up to 7104 ≥ H. The file ends with `… 5A 0C 1B 40`, with no `F`.
  - `probe:dots-A4-Mono.prn`: the last pass has y0 = 6866 and also has no `F`.

## 12. Fields that vary between runs

**None.**

- Running the filter twice on the same input gave byte-for-byte identical output (DETERMINISTIC).
- `probe:multi-A4-*.prn` (two pages in one job) is exactly the byte-for-byte concatenation of the two separately run files (section 1). So there is no job number, page number or timestamp.
- Every `.log` file (the filter's stderr) is empty.
- The only content-dependent byte not yet described by a formula is the `D` flag (section 6.4). It is still deterministic given the content.

## 13. Open questions

The questions below do not block v1 (A4/Letter, plain paper, 600 dpi, colour and mono), because v1 emits exactly what was observed.

1. **The rule for choosing `D FF`** (section 6.4).
   - v1 emits `D 00`. This value is valid: the filter uses it for 836 of the 901 observed Color passes, including passes where K and colour are on the same row.
   - By observation, `FF` appears only when K and colour overlap heavily within one slot A pass, and it seems to depend on earlier passes too. For example in `probe:dthr2`, a 56 px grey band in triple t = 5 gives `FF`, while a 60 px band in triple t = 1 (with no band before it) gives `00`.
   - `D FF` probably means slowing down or waiting for the ink to dry to prevent smearing. The effect (if any) is only quality or speed in dark areas that have both K and colour. Not tested on a real printer. Finding the exact rule would require reading the code (Ghidra) in phase 2.
2. The meaning of each constant field in `PAGE_HDR` (`R`, `M`, `D`, `N`, `P`, `T`, `S`, `y`, `US…`, `Q`, `Y`, `X`), of `ESC | 01 00 0E` and of the constant `i 76 54 32 01`. Needed to support other paper sizes or resolutions.
3. Which `g` `id` corresponds to C, M, Y (`0` = K is known). In Color all groups have the same value, so the encoder does not need to know.
4. The physical drop size of levels 1…4. Needed by the phase 2 colour pipeline. v1 needs only the order 1 < 2 < 3 < 4.
5. The vertical 600 → 300 dpi filter that the vendor filter uses (section 7). This is image processing, a phase 2 matter.
6. The Mono edge case where `last_y0 + 418 == H` exactly. Not seen in the data. The formula in section 9.4 treats this case as already covering the bottom of the page, so no final `F` is emitted. If that is wrong, the only effect is a missing feed before `0C`, and `0C` still ejects the page.
7. Whether the printer actually uses the `g` counters (to estimate ink?). The filter writes count = 0 for real data in Color mode, so the printer most likely does not require correct values. v1 still reproduces the exact formula.

## Appendix A. Additional test images (probe)

Every image is a PPM P6 at 600 dpi, white background, A4 4808×6868, generated by the scripts `drivers/brother-dcpt700w/golden/probe/mkprobe*.py`. Each image was run through `t700w-golden` in both Color and Mono. Rectangles are written as `(x0, y0, x1, y1)`, where x1 and y1 are not part of the shape.

| Name | Content | Used for |
|---|---|---|
| `dots` | single black dots at (101,1001), (103,2002), (4807,3001), (0,4000), (2000,0), (2001,6867), (1000,5001), (1002,5002) | sections 7, 10 |
| `gaps` | black bars x 100…3999 at y 100–109, 1500–1509, 1700–1709, 5000–5003 | section 9.4 |
| `mix` | cyan (0,500,1000,520); black (0,1000,1000,1020); cyan (0,2000,1000,2020) + black (2000,2000,3000,2020); red (0,3000,1000,3010) | sections 6.4, 9.3 |
| `multi` | 2 pages in one stream: a white page, then a page with a dot at (100,200) | sections 1, 3, 12 |
| `dkcyan`, `gray`, `kcov`, `kcrow`, `kmag`, `kyel` | 1000×40 px patches: dark cyan, grey 128, K + C overlapping, K/C on different rows, K next to M, K next to Y | section 6.4 |
| `fgray`, `wgray`, `rampband`, `ramphalf`, `kcfull` | grey 128 over the whole page; a full-width grey band 40 px high; a gray ramp band (full width / half width) 40 px high; a K band then a C band on different rows | section 6.4 |
| `dthr`, `dthr2` | full-width grey bands 50…400 px high, each in a different triple, with grey levels 64/128/200/250 | section 6.4 |

## Appendix B. Verification

The scripts are in `drivers/brother-dcpt700w/golden/probe/` (see `drivers/brother-dcpt700w/golden/probe/README.md`). They are analysis tools, not production code.

- `verify_all.py` splits each file according to the grammar in section 1. It reports the first byte that does not match the grammar, any decompressed row of the wrong length, and any row printed twice. It then rebuilds the file from the decoded plane images, following sections 3, 5, 6.5, 8, 9.3, 9.4 and 11, and compares byte by byte.
  - Result: 82/82 files (48 golden, 34 probe) split completely, with no leftover bytes.
  - All 82 files are rebuilt identically byte for byte. The only input taken from the original file is the list of `D` values.
- `walk.py` lists every command with its offset for `white-A4-Color.prn` (59 commands), `hline-A4-Color.prn` (84 commands) and `grayramp-A4-Mono.prn` (3561 commands). The consecutive commands cover every byte from 0 to the last.
- `check_patterns.py` decodes the plane images of all 48 golden files and compares them with the pattern geometry in `tools/mkpage/src/lib.rs`: which planes carry ink, the bounding box, the row count. Result: 48/48 match.
  - `dot`: one K dot at (100, 200).
  - `hline`: K at row y = 300, covering the full width.
  - `rect`: K at x = 600…1199, y = 1200…1800.
  - Solid colours: the right planes, covering 0…W−1 × 0…H−2, 3434 or 3226 rows.
