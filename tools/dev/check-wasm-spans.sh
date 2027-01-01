#!/usr/bin/env bash
# Fails if a wasm32 build of timefly would enable Bevy's trace spans (ruling R29: on wasm,
# tracing-wasm writes a performance mark and measure per span, which the browser never frees).
#
#   tools/dev/check-wasm-spans.sh            check the real wasm feature tree
#   tools/dev/check-wasm-spans.sh --stdin    check a `cargo tree -e features` listing on stdin
set -euo pipefail
cd "$(dirname "$0")/../.."
if [[ "${1:-}" == "--stdin" ]]; then
  tree="$(cat)"
  if grep -qE 'bevy_ecs feature "trace"' <<<"$tree"; then
    echo "check-wasm-spans: the wasm32 build enables bevy_ecs \"trace\" (ruling R29)." >&2
    grep -E 'feature "trace"' <<<"$tree" >&2 || true
    exit 1
  fi
else
  check_tree() {
    local label=$1
    shift
    local tree
    if ! tree="$(cargo tree --locked -e features --target wasm32-unknown-unknown "$@" -i bevy_ecs 2>/dev/null)"; then
      # e.g. timefly_worker has no bevy_ecs dependency at all.
      return 0
    fi
    if grep -qE 'bevy_ecs feature "trace"' <<<"$tree"; then
      echo "check-wasm-spans: the wasm32 $label build enables bevy_ecs \"trace\" (ruling R29)." >&2
      grep -E 'feature "trace"' <<<"$tree" >&2 || true
      exit 1
    fi
  }
  check_tree "timefly (webgpu)" -p timefly
  check_tree "timefly (webgl)" -p timefly --no-default-features --features webgl
  check_tree "timefly_worker" -p timefly_worker
fi
echo "check-wasm-spans: no bevy_ecs trace in the wasm32 feature tree"
