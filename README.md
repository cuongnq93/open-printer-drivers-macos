# open-printer-drivers-macos

Native printer drivers for macOS on Apple Silicon, written in Rust.

Vendors often ship Linux drivers only as closed i386 binaries, which can't run on an arm64 Mac. This project rebuilds those drivers as small native CUPS filters with no binary blobs. It reconstructs each printer's command stream from the vendor's own output and checks it byte for byte against that output.

## Supported printers

| Printer | Connection | Paper | Modes | Status | Details |
|---|---|---|---|---|---|
| Brother DCP-T700W | Network (`socket://<ip>:9100`) | A4, Letter, plain paper | Color, grayscale | All automated tests pass. Prints for real; color accuracy not yet verified on a printer with clean print heads. | [drivers/brother-dcpt700w](drivers/brother-dcpt700w/README.md) |

## How it works (DCP-T700W)

```
PDF → macOS cgpdftoraster → CUPS Raster (600×300 dpi)
    → rastertobrt700w: crop → RGB→CMYK → 5-level error diffusion → encode
    → printer command stream → socket://<ip>:9100
```

The repository is a Cargo workspace:

| Path | What it is |
|---|---|
| `crates/` | Shared libraries: `cups-raster` (reads CUPS Raster v2 and v3 without libcups) and `halftone` (color conversion and error-diffusion halftoning). |
| `tools/mkpage` | Generates the test pages used by the golden harness. |
| `drivers/<driver>/` | Everything specific to one printer: protocol crate, CUPS filter, PPD, golden harness, docs. |
| `scripts/` | The shared install and uninstall scripts. |
| `docs/adding-a-driver.md` | How to add a driver for another printer. |

## Build and install

You need Rust 1.88 or newer ([rustup](https://rustup.rs)).

```sh
cargo build --release -p rastertobrt700w
sudo scripts/install.sh brother-dcpt700w <printer-ip>  # creates the queue DCP_T700W
lp -d DCP_T700W -o ColorModel=RGB file.pdf             # use ColorModel=Gray for grayscale
```

To uninstall, run `sudo scripts/uninstall.sh brother-dcpt700w`.

## Testing

```sh
cargo test --workspace
```

The golden byte-exact test and the macOS `cupsfilter` test need extra setup, which is described in [drivers/brother-dcpt700w/docs/testing.md](drivers/brother-dcpt700w/docs/testing.md). That file also has the hardware test checklist.

## Legal

This project is not affiliated with or endorsed by Brother Industries, Ltd. "Brother" and "DCP-T700W" are trademarks of their respective owners, and are used here only to identify compatible hardware.

The repository contains no vendor binaries and no decompiled code. The command-stream format was worked out by studying the vendor filter's output on test pages.

Licensed under the GNU General Public License, version 2 or later. See [LICENSE](LICENSE).
