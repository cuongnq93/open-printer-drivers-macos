# open-printer-drivers-macos

Native printer drivers for macOS on Apple Silicon, written in Rust.

Vendors often ship Linux drivers only as closed i386 binaries, which can't run on an arm64 Mac. This project rebuilds those drivers as small native CUPS filters with no binary blobs. It reconstructs each printer's command stream from the vendor's own output and checks it byte for byte against that output.

## Supported printers

| Printer | Connection | Paper | Modes | Status |
|---|---|---|---|---|
| Brother DCP-T700W | Network (`socket://<ip>:9100`) | A4, Letter, plain paper | Color, grayscale | All automated tests pass. Not yet tested on real hardware. |

## How it works (DCP-T700W)

```
PDF → macOS cgpdftoraster → CUPS Raster (600×300 dpi)
    → rastertobrt700w: crop → RGB→CMYK → 5-level error diffusion → encode
    → printer command stream → socket://<ip>:9100
```

The repository is a Cargo workspace:

| Path | What it is |
|---|---|
| `crates/cups-raster` | Reads CUPS Raster v2 and v3 without libcups. |
| `crates/brimage` | Color conversion and error-diffusion halftoning. |
| `crates/brcmd` | Encoder and decoder for the DCP-T700W command stream. |
| `crates/rastertobrt700w` | The CUPS filter binary. |
| `tools/brdump` | Debug tool: summarizes a `.prn` job, exports planes as PGM, re-encodes. |
| `tools/mkpage` | Generates the test pages used by the golden harness. |
| `golden/` | Docker harness that runs the vendor's original filter to produce reference output. |
| `macos/` | PPD file and the install/uninstall scripts. |
| `docs/protocol.md` | The decoded command-stream format. |

The repository layout will change as drivers for other printers are added.

## Build and install

You need Rust 1.88 or newer ([rustup](https://rustup.rs)).

```sh
cargo build --release -p rastertobrt700w
sudo macos/install.sh <printer-ip>          # creates the queue DCP_T700W
lp -d DCP_T700W -o ColorModel=RGB file.pdf  # use ColorModel=Gray for grayscale
```

To uninstall, run `sudo macos/uninstall.sh`.

## Testing

```sh
cargo test --workspace
```

The golden byte-exact test and the macOS `cupsfilter` test need extra setup, which is described in [docs/testing.md](docs/testing.md). That file also has the hardware test checklist. The detailed documentation (design spec, protocol notes, testing) is currently written in Vietnamese.

## Legal

This project is not affiliated with or endorsed by Brother Industries, Ltd. "Brother" and "DCP-T700W" are trademarks of their respective owners, and are used here only to identify compatible hardware.

The repository contains no vendor binaries and no decompiled code. The command-stream format was worked out by studying the vendor filter's output on test pages.

Licensed under the GNU General Public License, version 2 or later. See [LICENSE](LICENSE).
