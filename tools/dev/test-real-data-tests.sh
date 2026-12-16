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
  "$tmp/renamed/crates/timefly_worldgen/tests/real_bake_region.rs"
grep -q '^fn everest_renamed' "$tmp/renamed/crates/timefly_worldgen/tests/real_bake_region.rs"
expect_fail renamed "a listed test renamed"

# A listed test no longer ignored (it would then run in the main test job without the bake).
copy unignored
awk '/^#\[ignore/ { held = $0; next }
     held != "" { if ($0 !~ /^fn bench_coast_runs_follow_real_coasts/) print held; held = "" }
     { print }' crates/timefly/tests/region_bench.rs >"$tmp/unignored/crates/timefly/tests/region_bench.rs"
# (`! cmd` never trips `set -e`, so the fixture's own check is an explicit if.)
if grep -B1 '^fn bench_coast_runs_follow_real_coasts' \
  "$tmp/unignored/crates/timefly/tests/region_bench.rs" | grep -q '#\[ignore'; then
  echo "FAIL: the fixture still ignores the coast test" >&2
  exit 1
fi
expect_fail unignored "a listed test no longer ignored"

"$script" check

# Record the cargo invocations without compiling or loading a real bake.
mkdir "$tmp/bin"
printf '%s\n' '#!/bin/sh' 'echo "$*"' >"$tmp/bin/cargo"
chmod +x "$tmp/bin/cargo"
export PATH="$tmp/bin:$PATH"
for suite in all core game; do
  REAL_DATA_SUITE=$suite "$script" run --profile ci-test >"$tmp/$suite.args"
  test -s "$tmp/$suite.args"
done
diff -u <(sort "$tmp/all.args") <(sort "$tmp/core.args" "$tmp/game.args")
if REAL_DATA_SUITE=typo "$script" run 2>/dev/null; then exit 1; fi

# The test names an invocation file asks for, one a line, sorted.
names() { sed 's/.* --exact //' "$@" | tr ' ' '\n' | grep . | sort; }

# Shards split the suite: together they run each test exactly once.
for k in 1 2 3; do
  REAL_DATA_SUITE=core REAL_DATA_SHARD=$k/3 "$script" run 2>/dev/null >"$tmp/shard$k.args"
  test -s "$tmp/shard$k.args"
done
diff -u <(names "$tmp/core.args") <(names "$tmp/shard"{1,2,3}.args)

# A SHARE unit's tests all land on one shard.
sed -n '/^SHARE=(/,/^)/p' "$script" | sed '1d;$d' | tr -d '"' | while read -r unit tests; do
  test -n "$tests"
  held=0
  for k in 1 2 3; do
    in=$(comm -12 <(tr ' ' '\n' <<<"$tests" | sort) <(names "$tmp/shard$k.args") | wc -l)
    if [[ $in -gt 0 ]]; then
      [[ $in == $(wc -w <<<"$tests") ]] || { echo "FAIL: $unit split across shards" >&2; exit 1; }
      held=1
    fi
  done
  [[ $held == 1 ]] || { echo "FAIL: $unit on no shard" >&2; exit 1; }
done

# REAL_DATA_RIVERS=false leaves out exactly the river-history tests.
REAL_DATA_SUITE=core REAL_DATA_RIVERS=false "$script" run 2>/dev/null >"$tmp/norivers.args"
rivers=$(sed -n '/^RIVER_HISTORY=(/,/^)/p' "$script" | sed '1d;$d' | tr -d ' ' | sort)
test "$(wc -l <<<"$rivers")" -gt 1
diff -u <(comm -23 <(names "$tmp/core.args") <(echo "$rivers")) <(names "$tmp/norivers.args")
for bad in REAL_DATA_SHARD=3/2 REAL_DATA_SHARD=0/2 REAL_DATA_SHARD=x REAL_DATA_RIVERS=no; do
  if env "$bad" "$script" run 2>/dev/null; then echo "FAIL: run accepted $bad" >&2; exit 1; fi
done
echo "test-real-data-tests: ok"
