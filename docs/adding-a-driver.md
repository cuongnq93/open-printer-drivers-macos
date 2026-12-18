# Adding a driver

Each printer lives in its own directory under `drivers/`. Shared code lives in `crates/`.

## Required layout

```
drivers/<vendor>-<model>/
  README.md
  crates/            every Rust crate of this driver, and nothing else
    filter/          CUPS filter binary (required)
    ...              protocol encoder, debug tools (optional)
  macos/
    <Name>.ppd       *cupsFilter2 points at /Library/Printers/OpenPrinterDrivers/Filter/<FILTER_BIN>
    install.conf     FILTER_CRATE, FILTER_BIN, PPD, DEFAULT_QUEUE, optional LEGACY_NAME
  golden/            optional: harness that runs the vendor's filter for reference output
  docs/              optional: protocol notes, testing checklist
```

Only crates go in `drivers/<vendor>-<model>/crates/`. The workspace glob is `drivers/*/crates/*`, and Cargo requires every directory that matches a glob to be a crate. A stray directory there breaks the whole workspace build.

## Cargo package names

Cargo package names are unique across the whole workspace, so prefix each package with the model, for example `dcpt700w-protocol`. The directory may keep a short name such as `filter`.

To use the shared crates, put this in `drivers/<name>/crates/<crate>/Cargo.toml`:

```toml
halftone = { path = "../../../../crates/halftone" }
cups-raster = { path = "../../../../crates/cups-raster" }
```

## install.conf

```sh
# Cargo package of the filter; built with `cargo build --release -p <FILTER_CRATE>`.
FILTER_CRATE=rastertoexample
# Binary name in target/release. Must equal the last segment of the PPD *cupsFilter2 path
# (/Library/Printers/OpenPrinterDrivers/Filter/<FILTER_BIN>). No '/' allowed.
FILTER_BIN=rastertoexample
# PPD file name in macos/. Must be unique across drivers: all PPDs share
# /Library/Printers/PPDs/Contents/Resources. No '/' allowed.
PPD=Example.ppd
# Default print queue name. Must be unique across drivers.
DEFAULT_QUEUE=Example_Printer
# Optional: a single directory name under /Library/Printers that held an older install of this driver.
# Install and uninstall remove it. Letters, digits, '.', '_' and '-' only.
#LEGACY_NAME=OldExample
```

## Shared code

- Read the raster with `cups-raster`.
- Halftone with `halftone`, giving it an `InkConfig` that describes your printer.
- Keep printer-specific constants inside the driver. Do not put them in `crates/`.

## Rules

- No `unsafe` and no FFI.
- License: GPL-2.0-or-later.
- Do not commit vendor files. Add your vendor's proprietary file patterns to `.gitignore` (it currently lists only Brother's).
- Library crates are std-only. Only the filter binary may add a dependency (such as `signal-hook`); keep dependencies minimal.
- Everything under `golden/in` and `golden/out` is ignored by git.

## Checking your work

```sh
cargo test --workspace
cargo build --release -p <FILTER_CRATE>
cupstestppd -I filters drivers/<driver>/macos/<Name>.ppd
sudo scripts/install.sh <driver> <ip>        # needs sudo
```
