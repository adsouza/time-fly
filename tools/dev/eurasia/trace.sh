set -eu
d=$1
export TIMEFLY_PROBE_EURASIA=1 TIMEFLY_TRACE_ROUTES=1
for v in baseline prototype; do
 "$d/$v" crates/timefly/assets/data/globe/frames/f0000.*.tfgrid crates/timefly/assets/data/climate/bio_0ka.*.tfgrid "$d/$v.routes.tsv" 2>"$d/$v.routes"
 cmp "$d/$v.routes.tsv" "$d/$v.0.tsv"
done
