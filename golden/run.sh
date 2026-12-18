#!/bin/sh
# Chạy trên host macOS: sinh ảnh thử, build image, chạy filter gốc.
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
IN="$ROOT/golden/in"
OUT="$ROOT/golden/out"
mkdir -p "$IN" "$OUT"

cargo build --release -q -p mkpage --manifest-path "$ROOT/Cargo.toml"
MK="$ROOT/target/release/mkpage"

for spec in A4:4808:6868 Letter:4952:6452; do
  paper=${spec%%:*}; rest=${spec#*:}; w=${rest%%:*}; h=${rest#*:}
  for p in $("$MK" --list); do
    "$MK" "$p" "$w" "$h" - | gzip -1 > "$IN/$p-$paper.ppm.gz"
  done
done

docker build -q --platform linux/386 -f "$ROOT/golden/Dockerfile" -t t700w-golden "$ROOT" >/dev/null
docker run --rm --platform linux/386 -v "$IN:/in:ro" -v "$OUT:/out" t700w-golden
echo "prn files: $(ls "$OUT"/*.prn | wc -l | tr -d ' ')"
