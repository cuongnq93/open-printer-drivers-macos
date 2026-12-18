# Testing OpenT700W

All commands run from the repository root.

## 1. Automated tests

```sh
cargo test --workspace
cargo test --release -p dcpt700w-protocol --test golden -- --ignored      # run drivers/brother-dcpt700w/golden/run.sh first
cargo test -p rastertobrt700w --test macos_cupsfilter -- --ignored --nocapture
```

The last test runs on macOS only. It uses `/usr/sbin/cupsfilter` with `drivers/brother-dcpt700w/macos/OpenT700W.ppd` to produce a real raster, passes it through the filter, then decodes the result with `dcpt700w_protocol::decode`.

PPD check: `cupstestppd -I filters drivers/brother-dcpt700w/macos/OpenT700W.ppd` (the result must be `PASS`).

## 2. Real macOS raster (observed 2026-12-18)

The raster is version **v3** (little-endian), not v2. The two stderr lines of the test, copied verbatim:

```
RGB: V3 Little, HWResolution [600, 300], PageSize [595, 842], 4808x3433, 24 bpp, cupsColorSpace 1, ImagingBoundingBox [9, 9, 586, 833]
Gray: V3 Little, HWResolution [600, 300], PageSize [595, 842], 4808x3433, 8 bpp, cupsColorSpace 18, ImagingBoundingBox [9, 9, 586, 833]
```

macOS sends only the printable area (the raster origin is at 9 pt, 9 pt), so the filter takes its origin from `ImagingBoundingBox` and does no further cropping. A full-page raster (bbox 0) is still cropped by 75 px / 37 rows.

The `cupsfilter` commands that worked (no `-e`, `--ppd` or sudo needed):

```sh
/usr/sbin/cupsfilter -m application/pdf page.txt > page.pdf
/usr/sbin/cupsfilter -p drivers/brother-dcpt700w/macos/OpenT700W.ppd -m application/vnd.cups-raster \
    -o ColorModel=RGB -o PageSize=A4 page.pdf > out.ras      # Gray: -o ColorModel=Gray
```

## 3. Real-printer checklist (for the user to do)

Record the outcome in each "Result" line.

1. [ ] Check the network path and protocol before installing, by sending a golden file directly:
   `nc -w 10 <ip> 9100 < drivers/brother-dcpt700w/golden/out/dot-A4-Mono.prn`.
   The printer must output one page with a single small dot in the top-left corner.
   Note: `drivers/brother-dcpt700w/golden/out` is produced by `drivers/brother-dcpt700w/golden/run.sh` (needs Docker/OrbStack, about 5 minutes) and is not in git.
   Result: ______
2. [ ] Build and install:
   - `cargo build --release -p rastertobrt700w`
   - `sudo scripts/install.sh brother-dcpt700w <ip>`
   - `lpstat -p DCP_T700W` must report `idle`.

   Result: ______
3. [ ] Test print:
   - create a test PDF with `cupsfilter -m application/pdf` from a text file;
   - `lp -d DCP_T700W -o PageSize=A4 -o ColorModel=RGB test.pdf`;
   - repeat with `ColorModel=Gray` and `PageSize=Letter`;
   - check the copy count: `lp -d DCP_T700W -n 2 test.pdf` must print exactly 2 pages;
   - the queue uses `printer-error-policy=abort-job`: a filter error only cancels the job and does not stop the queue.

   Result: ______
4. [ ] Inspect the printout:
   - margins of about 3 mm, text not clipped;
   - straight lines have no jagged edges or offsets between the 204-row bands;
   - no colour channel shift;
   - the printer reports no error.

   Result: ______
5. [ ] Cancel a running job with `cancel -a DCP_T700W`. The printer must eject the page and not hang, and later jobs must still print.
   Result: ______
6. [ ] Check the `D` flag (protocol section 6.4):
   - `cargo run -q --release -p brdump -- --reencode drivers/brother-dcpt700w/golden/out/grayramp-A4-Color.prn /tmp/grayramp-d00.prn`
   - print both `drivers/brother-dcpt700w/golden/out/grayramp-A4-Color.prn` and `/tmp/grayramp-d00.prn` through `nc`;
   - compare the dark areas: look for smearing or slower printing.

   Result: ______
7. [ ] Mono edge case `last_y0 + 418 == H` (protocol section 13.6): write "not checked" if no suitable test page can be made.
   Result: ______

## 4. Uninstall

```sh
sudo scripts/uninstall.sh brother-dcpt700w
```
