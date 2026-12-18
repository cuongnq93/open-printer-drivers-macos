# Brother DCP-T700W

A native macOS CUPS driver for the Brother DCP-T700W inkjet printer, written in Rust.

| | |
|---|---|
| Connection | Network, `socket://<ip>:9100` |
| Paper | A4 and Letter, plain paper |
| Modes | Color and grayscale |
| Status | Prints for real; color accuracy not yet verified on a printer with clean print heads |

## Layout

| Path | What it is |
|---|---|
| `crates/protocol` | Encoder and decoder for the DCP-T700W command stream (package `dcpt700w-protocol`). |
| `crates/filter` | The CUPS filter binary `rastertobrt700w`. |
| `crates/brdump` | Debug tool: summarizes a `.prn` job, exports planes as PGM, re-encodes. |
| `macos/` | The PPD file and `install.conf`, read by the shared install scripts. |
| `golden/` | Docker harness that runs the vendor's original filter to produce reference output. |
| `docs/` | Protocol notes and the testing checklist. |

## Build, install and print

Run these from the repository root. You need Rust 1.88 or newer.

```sh
cargo build --release -p rastertobrt700w
sudo scripts/install.sh brother-dcpt700w <printer-ip>   # creates the queue DCP_T700W
lp -d DCP_T700W -o ColorModel=RGB file.pdf              # use ColorModel=Gray for grayscale
```

To uninstall, run `sudo scripts/uninstall.sh brother-dcpt700w`.

## Documentation

- [docs/protocol.md](docs/protocol.md): the decoded command-stream format.
- [docs/testing.md](docs/testing.md): automated tests and the real-printer checklist.
