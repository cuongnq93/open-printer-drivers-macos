#!/bin/sh
# Runs on the macOS host: generates test images, builds the image, runs the original filter.
set -eu
DRIVER=$(cd "$(dirname "$0")/.." && pwd)
ROOT=$(cd "$DRIVER/../.." && pwd)
IN="$DRIVER/golden/in"
OUT="$DRIVER/golden/out"
mkdir -p "$IN" "$OUT"

cargo build --release -q -p mkpage --manifest-path "$ROOT/Cargo.toml"
MK="$ROOT/target/release/mkpage"

PATTERNS=$("$MK" --list)
for spec in A4:4808:6868 Letter:4952:6452; do
  paper=${spec%%:*}; rest=${spec#*:}; w=${rest%%:*}; h=${rest#*:}
  for p in $PATTERNS; do
    "$MK" "$p" "$w" "$h" "$IN/$p-$paper.ppm"
    gzip -1 -f "$IN/$p-$paper.ppm"
  done
done

rm -f "$OUT"/*.prn "$OUT"/*.log

docker build -q --platform linux/386 -f "$DRIVER/golden/Dockerfile" -t t700w-golden "$ROOT" >/dev/null
docker run --rm --platform linux/386 -v "$IN:/in:ro" -v "$OUT:/out" t700w-golden
echo "prn files: $(ls "$OUT"/*.prn | wc -l | tr -d ' ')"
