#!/bin/bash
set -eu
# Run from the checkout root. Only the scratch crate reads the experimental table.
dir=$(cd "$1" && pwd)
test -f "$dir/prototype.json"
# Refuse to replace any existing data or source tree.
mkdir "$dir/crates" "$dir/data"
mkdir -p "$dir/crates/timefly_core/src/bin"
cp -R crates/timefly_core/src/. "$dir/crates/timefly_core/src/"
cp crates/timefly_core/Cargo.toml "$dir/crates/timefly_core/"
cp Cargo.lock "$dir/"
printf '[workspace]\nmembers=["crates/timefly_core"]\nresolver="3"\n' > "$dir/Cargo.toml"
cp -R data/hydrology "$dir/data/"
ln -s "$PWD/data/culture" "$dir/data/culture"
cp tools/dev/sumatra/terrain.rs "$dir/crates/timefly_core/src/bin/terrain.rs"
cp tools/dev/sumatra/probe.rs "$dir/crates/timefly_core/src/bin/probe.rs"
for variant in baseline prototype; do
 if [ "$variant" = prototype ]; then
   cp "$dir/prototype.json" "$dir/data/hydrology/rivers_today.json"
 fi
 cp "$dir/data/hydrology/rivers_today.json" "$dir/data/hydrology/rivers_hybrid.json"
 cargo run --offline --release --manifest-path "$dir/Cargo.toml" --bin terrain -- "$dir/data/hydrology"
 if [ "$variant" = baseline ]; then
   mkdir "$dir/baseline_tables"
   cp "$dir/data/hydrology/"{rivers_today.json,ridged_steps.bin,course_floors.bin} "$dir/baseline_tables/"
 fi
 cargo build --offline --release --manifest-path "$dir/Cargo.toml" --bin probe
 cp "$dir/target/release/probe" "$dir/$variant"
done
