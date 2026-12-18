#!/bin/sh
# Runs inside the container: every /in/*.ppm.gz x {Color, Mono} -> /out/*.prn
set -eu
BR=/opt/brother/Printers/dcpt700w
fail=0
for gz in /in/*.ppm.gz; do
  base=$(basename "$gz" .ppm.gz)      # example: black-A4
  paper=${base##*-}
  for mode in Color Mono; do
    rc=/tmp/rc-$paper-$mode
    sed -e "s/^PaperType=.*/PaperType=$paper/" \
        -e "s/^ColorOrMono=.*/ColorOrMono=$mode/" \
        "$BR/inf/brdcpt700wrc" > "$rc"
    if ! gzip -dc "$gz" | "$BR/lpd/brdcpt700wfilter" -pi "$BR/inf/paperinfij2" -rc "$rc" \
         > "/out/$base-$mode.prn" 2> "/out/$base-$mode.log"; then
      echo "FAIL: $base-$mode" >&2
      fail=1
    fi
  done
done
exit $fail
