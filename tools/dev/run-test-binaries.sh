#!/usr/bin/env bash
# Builds the test binaries `cargo test` would build for the given arguments, then runs them in two
# phases instead of one after another:
#
#   1. the timefly lib (PAIRED), with every light binary run one by one beside it;
#   2. the heavy, many-threaded binaries (SERIAL), one at a time.
#
# `cargo test` runs one binary at a time and waits for each one's slowest test, and on CI's
# 4 vCPUs the runs averaged about 2.6 busy cores (2026-12-03, wall seconds alone: timefly lib 76 at
# about 2.5 cores, core lib 43 at 3.7, region_loading 37 at 2.9, plants 25 at 1.6, shader_compile
# 20 at 1.3, the rest a few seconds). The light ones fit in the timefly lib's idle cores. Running
# the core lib or region_loading beside it oversubscribed the runner, and the wall-clock time-box
# test plants::tiles::tests::placement_never_blocks_a_frame_on_the_web failed that way, two at a
# time as well as three.
#
# TEST_PAIRED and TEST_SERIAL override the two lists (space-separated name:kind ids). CI's `check`
# job, which no longer builds the libs' unit tests (the `test` job runs those), pairs the light
# binaries with shader_compile and runs region_loading alone after them.
#
# Usage: tools/dev/run-test-binaries.sh [cargo test args...]
#   e.g. tools/dev/run-test-binaries.sh --locked --profile ci-test --workspace --lib --test plants
#
# Each binary runs as `cargo test` would run it: from its package's directory, with
# CARGO_MANIFEST_DIR set (Bevy's asset reader reads it at run time). Its output is printed in one
# piece once it finishes, inside a log group on GitHub Actions. The script exits non-zero if any
# binary failed and ends with a table of each binary's wall time. Doc tests are not run: use
# `cargo test --doc`. A name below that isn't built is skipped.
set -euo pipefail

PAIRED=${TEST_PAIRED-timefly:lib}
SERIAL=${TEST_SERIAL-timefly_core:lib region_loading:test}

root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
work=$(mktemp -d "${TMPDIR:-/tmp}/timefly-tests.XXXXXX")
trap 'rm -rf "$work"' EXIT

# One line per test binary: name:kind <tab> executable <tab> package directory.
cargo test "$@" --no-run --message-format=json-render-diagnostics \
  | jq -r 'select(.reason == "compiler-artifact" and .profile.test and .executable != null)
      | "\(.target.name):\(.target.kind[0])\t\(.executable)\t\(.manifest_path | sub("/[^/]*$"; ""))"' \
  >"$work/all.tsv"

if [[ ! -s "$work/all.tsv" ]]; then
  echo "error: cargo test $* --no-run built no test binaries" >&2
  exit 1
fi

# The binaries named in $1, in that order; or, with no names, every one not named in PAIRED or
# SERIAL, in build order (the light ones).
pick() {
  local id
  if [[ -n $1 ]]; then
    for id in $1; do awk -F'\t' -v id="$id" '$1 == id' "$work/all.tsv"; done
  else
    awk -F'\t' -v named=" $PAIRED $SERIAL " 'index(named, " " $1 " ") == 0' "$work/all.tsv"
  fi
}

# Runs the binaries on stdin (queue lines) one after another.
run_all() {
  local id exe dir log status start end
  while IFS=$'\t' read -r id exe dir; do
    log="$work/$(echo "$id" | tr ':/' '__').log"
    start=$(date +%s)
    status=0
    # Bash's time includes all worker threads. Compare CPU with elapsed time even on
    # passing runs, where libtest suppresses the individual tests' captured output.
    (
      cd "$dir" || exit 1
      export CARGO_MANIFEST_DIR="$dir"
      TIMEFORMAT="[$id] wall=%3Rs user=%3Us sys=%3Ss cpu=%P%%"
      time "$exe"
    ) >"$log" 2>&1 </dev/null || status=$?
    end=$(date +%s)
    # One lock-guarded block, so the two lanes' outputs don't interleave.
    {
      flock 9
      if [[ -n ${GITHUB_ACTIONS:-} ]]; then echo "::group::$id ($((end - start)) s, exit $status)"; fi
      echo "==> $id: $((end - start)) s, exit $status ($exe)"
      cat "$log"
      if [[ -n ${GITHUB_ACTIONS:-} ]]; then echo "::endgroup::"; fi
      printf '%s\t%s\t%s\n' "$id" "$((end - start))" "$status" >>"$work/results.tsv"
    } 9>>"$work/lock"
  done
}

: >"$work/results.tsv"
started=$(date +%s)
echo "Phase 1: $PAIRED, with the light binaries one by one beside it"
pick "$PAIRED" | run_all &
paired=$!
pick "" | run_all
wait "$paired"
phase1=$(($(date +%s) - started))
echo "Phase 2: $SERIAL, one at a time"
pick "$SERIAL" | run_all
total=$(($(date +%s) - started))

echo
echo "Test binaries (wall seconds, exit status), $total s in all ($phase1 s in phase 1):"
sort -t$'\t' -k2,2nr "$work/results.tsv" | awk -F'\t' '{ printf "  %-28s %4d s  exit %s\n", $1, $2, $3 }'

ran=$(wc -l <"$work/results.tsv")
built=$(wc -l <"$work/all.tsv")
if [[ $ran -ne $built ]]; then
  echo "error: $built test binaries built but $ran ran" >&2
  exit 1
fi
failed=$(awk -F'\t' '$3 != 0 { print $1 }' "$work/results.tsv")
if [[ -n $failed ]]; then
  echo "error: failed test binaries:" $failed >&2
  exit 1
fi
