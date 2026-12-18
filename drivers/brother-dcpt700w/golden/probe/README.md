# Protocol analysis tools (probe)

These Python scripts are analysis tools used to derive and verify `drivers/brother-dcpt700w/docs/protocol.md`. They are not production code and the driver never calls them. They need only Python 3 (no external libraries). Run them from the repository root, for example `python3 drivers/brother-dcpt700w/golden/probe/verify_all.py drivers/brother-dcpt700w/golden/out/*.prn`.

## Scripts

- `verify_all.py`: parses each `.prn` file according to the grammar in protocol.md, then rebuilds it byte by byte (regen) and compares.
- `check_patterns.py`: decodes the plane images of the files in `drivers/brother-dcpt700w/golden/out/` and compares them with the geometry of the test patterns (bounding box, row count, planes that carry ink).
- `walk.py`: lists every command of a `.prn` file with its offset and writes the result to `drivers/brother-dcpt700w/golden/probe/out-walk/`.
- `tok.py`: low-level tokenizer for the command stream (used by `passes.py`).
- `passes.py`: groups tokens into passes (feeds, the `D` flag, the `G`/`Z` entries).
- `dec1.py`: decompresses and compresses one row (`decode`, `encode`).
- `checkenc.py`: checks that the compression algorithm reproduces every `G` payload of the golden files byte for byte.
- `hist.py`: histogram of ink levels (0..4) per plane of a `.prn` file.
- `pix.py`: prints the list of inked pixels (plane, x, y, level) of a `.prn` file.
- `dstat.py`, `dstat2.py`: statistics of K, CMY and overlapping ink per pass, used to look for the rule behind the `D` flag.
- `mkprobe.py`, `mkprobe2.py` ... `mkprobe5.py`: generate the additional PPM test images (Appendix A of protocol.md) into `drivers/brother-dcpt700w/golden/probe/in`, `in2` ... `in5`.

## Regenerating test images and output

The test images (`in*/`) and the output (`out*/`) are both ignored by `.gitignore` and must be regenerated when needed. You need the Docker image `t700w-golden` (see `drivers/brother-dcpt700w/golden/Dockerfile` and `drivers/brother-dcpt700w/golden/run.sh`).

```sh
cd drivers/brother-dcpt700w/golden/probe
python3 mkprobe.py            # likewise mkprobe2.py ... mkprobe5.py
mkdir -p out
docker run --rm --platform linux/386 -v "$PWD/in:/in:ro" -v "$PWD/out:/out" t700w-golden
# repeat with in2/out2 ... in5/out5
```

Then run `python3 dstat.py` or `python3 dstat2.py out2/*.prn` to analyse the results.
