#!/bin/bash
set -eu
d=$1
for i in {0..12}; do
  order="baseline prototype"
  if ((i % 2)); then order="prototype baseline"; fi
  for v in $order; do
    /usr/bin/time -l "$d/$v" crates/timefly/assets/data/globe/frames/f0000.*.tfgrid \
      crates/timefly/assets/data/climate/bio_0ka.*.tfgrid "$d/$v.$i.tsv" \
      >"$d/$v.$i.stats" 2>"$d/$v.$i.time"
    cmp "$d/$v.0.tsv" "$d/$v.$i.tsv"
    echo "$i $v $(cat "$d/$v.$i.stats") $(grep 'maximum resident' "$d/$v.$i.time")"
  done
done
