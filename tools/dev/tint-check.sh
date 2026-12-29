#!/usr/bin/env bash
# Compiles every composed shader variant with Tint, Chrome's WebGPU shader compiler, so a shader
# that would blank the web build fails here instead (tools/shader-check/tint-check.mjs says why).
#
# Usage: tools/dev/tint-check.sh [cargo profile, default dev]
# Needs Node and npm. Installs tools/shader-check's pinned packages on first use.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
profile=${1:-dev}
dump=$(mktemp -d "${TMPDIR:-/tmp}/timefly-wgsl.XXXXXX")
trap 'rm -rf "$dump"' EXIT

cd "$root"
# --workspace, as CI's test step: with `-p timefly` Cargo picks other features for our crates and
# compiled them all again, about 4 minutes (2026-12-28).
TIMEFLY_WGSL_DUMP_DIR="$dump" cargo test --locked --profile "$profile" --workspace \
    --test shader_compile -- --ignored --exact dump_composed_wgsl --nocapture

if [[ ! -d tools/shader-check/node_modules/webgpu ]]; then
    # The one install script only clears macOS's quarantine flag, which a fresh npm download lacks.
    npm ci --prefix tools/shader-check --ignore-scripts --no-audit --no-fund
fi
node tools/shader-check/tint-check.mjs "$dump"
