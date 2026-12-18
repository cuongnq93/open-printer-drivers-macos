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
    install.conf     FILTER_CRATE, FILTER_BIN, PPD, DEFAULT_QUEUE
  golden/            optional: harness that runs the vendor's filter for reference output
  docs/              optional: protocol notes, testing checklist
```

Only crates go in `drivers/<vendor>-<model>/crates/`. The workspace glob is `drivers/*/crates/*`, and Cargo requires every directory that matches a glob to be a crate. A stray directory there breaks the whole workspace build.

## Shared code

- Read the raster with `cups-raster`.
- Halftone with `halftone`, giving it an `InkConfig` that describes your printer.
- Keep printer-specific constants inside the driver. Do not put them in `crates/`.

## Rules

- No `unsafe` and no FFI.
- License: GPL-2.0-or-later.
- Do not commit vendor files. The list is the same as in `.gitignore`.
- Everything under `golden/in` and `golden/out` is ignored by git.

## Checking your work

```sh
cargo test --workspace
cupstestppd -I filters drivers/<driver>/macos/<Name>.ppd
sudo scripts/install.sh <driver> <ip>        # needs sudo
```
