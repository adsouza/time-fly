#!/usr/bin/env bash
# Tests real-data-tests.sh's `check` on copies of the integration tests with one change each,
# then runs it on the real tree.
set -euo pipefail
cd "$(dirname "$0")/../.."
script=tools/dev/real-data-tests.sh
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# A fresh copy of every crates/*/tests/*.rs under $tmp/<name>.
copy() {
  local f
  for f in crates/*/tests/*.rs; do
    mkdir -p "$tmp/$1/$(dirname "$f")"
    cp "$f" "$tmp/$1/$f"
  done
}

expect_fail() {
  if "$script" check "$tmp/$1" 2>/dev/null; then
    echo "FAIL: check passed with $2" >&2
    exit 1
  fi
}

copy clean
"$script" check "$tmp/clean" || { echo "FAIL: check failed on an unchanged copy" >&2; exit 1; }

# A new real-data test that is on neither list.
copy new
printf '\n#[test]\n#[ignore = "needs the real bake and tiles under assets/"]\nfn brand_new() {}\n' \
  >>"$tmp/new/crates/timefly/tests/region_bench.rs"
expect_fail new "an unlisted real-data test"

# A listed test renamed: `cargo test --exact` would run nothing for it.
copy renamed
sed -i.bak 's/^fn everest_tile_keeps_its_peak_in_f16/fn everest_renamed/' \
  "$tmp/renamed/crates/timefly_core/tests/real_bake_region.rs"
grep -q '^fn everest_renamed' "$tmp/renamed/crates/timefly_core/tests/real_bake_region.rs"
expect_fail renamed "a listed test renamed"

# A listed test no longer ignored (it would then run in the main test job without the bake).
copy unignored
awk '/^#\[ignore/ { held = $0; next }
     held != "" { if ($0 !~ /^fn aegean_coast_run_follows_a_real_coast/) print held; held = "" }
     { print }' crates/timefly/tests/region_bench.rs >"$tmp/unignored/crates/timefly/tests/region_bench.rs"
# (`! cmd` never trips `set -e`, so the fixture's own check is an explicit if.)
if grep -B1 '^fn aegean_coast_run_follows_a_real_coast' \
  "$tmp/unignored/crates/timefly/tests/region_bench.rs" | grep -q '#\[ignore'; then
  echo "FAIL: the fixture still ignores the Aegean test" >&2
  exit 1
fi
expect_fail unignored "a listed test no longer ignored"

"$script" check
echo "test-real-data-tests: ok"
