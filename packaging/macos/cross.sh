#!/usr/bin/env bash
# Builds the game for Apple silicon on Linux, without Apple's SDK:
#
#   cross.sh PROFILE    ->  target/aarch64-apple-darwin/PROFILE/timefly
#
# - Rust code needs nothing of Apple's but the names of the system functions to link to, and
#   system-symbols.txt lists the ones the game uses. They become stub libraries, so a function
#   that is not on the list fails the link here, not the player's launch.
# - The C and C++ in the dependencies compile with zig, which brings its own headers for macOS and
#   the names in its C library (libSystem).
# - Rust's own lld links, and adds the ad-hoc signature that Apple silicon asks for.
#
# When a new dependency needs another system function, the link names it. Check that macOS has it
# (Apple's documentation, or `nm -um` on a build made on a Mac), then add it to the list.
#
# Requires bash, uv and the Rust toolchain.
set -euo pipefail

[ $# -eq 1 ] || { echo "usage: cross.sh PROFILE" >&2; exit 1; }
profile=$1
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
work="$root/target/macos-cross"
target=aarch64-apple-darwin
# The oldest macOS the program starts on.
export MACOSX_DEPLOYMENT_TARGET=13.0

rm -rf "$root/target/macos-cross"
mkdir -p "$work/bin" "$work/sdk/usr/lib"

uv venv -q "$work/venv"
uv pip install -q --python "$work/venv/bin/python" --require-hashes -r "$here/zig.txt"
zig=$(echo "$work"/venv/lib/python*/site-packages/ziglang/zig)

# The compiler that build scripts call: zig, without the flags that only Apple's clang takes, and
# with the stack protection that Apple's turns on by itself.
cat >"$work/bin/cc" <<WRAPPER
#!/usr/bin/env bash
mode=\$(basename "\$0")
args=()
while [ \$# -gt 0 ]; do
  case \$1 in
    -arch | -isysroot | -target | --target) shift ;;
    --target=* | -mmacosx-version-min=* | -mmacos-version-min=* | -gdwarf*) ;;
    *) args+=("\$1") ;;
  esac
  shift
done
exec "$zig" "\$mode" -target aarch64-macos.$MACOSX_DEPLOYMENT_TARGET -g0 -fno-sanitize=undefined \\
  -fstack-protector-strong "\${args[@]}"
WRAPPER
printf '#!/bin/sh\nexec "%s" ar "$@"\n' "$zig" >"$work/bin/ar"
printf '#!/bin/sh\nexec "%s" ranlib "$@"\n' "$zig" >"$work/bin/ranlib"
chmod +x "$work"/bin/*
cp "$work/bin/cc" "$work/bin/c++"

# One stub per library: "LIBRARY SYMBOL" lines, or a library alone when it is linked but unused.
awk -v sdk="$work/sdk" '
  /^#/ || NF == 0 { next }
  {
    if (!($1 in names)) { names[$1] = ""; order[++n] = $1 }
    if (NF > 1) names[$1] = names[$1] (names[$1] == "" ? "" : ", ") "'"'"'" $2 "'"'"'"
  }
  END {
    for (i = 1; i <= n; i++) {
      path = order[i]
      if (match(path, /[A-Za-z]+\.framework/)) {
        dir = sdk "/System/Library/Frameworks/" substr(path, RSTART, RLENGTH)
        file = dir "/" substr(path, RSTART, RLENGTH - 10) ".tbd"
      } else {
        dir = sdk "/usr/lib"
        file = path; sub(/.*\//, "", file); sub(/(\.[0-9A-Z]+)?\.dylib$/, "", file)
        file = dir "/" file ".tbd"
      }
      system("mkdir -p \"" dir "\"")
      print "--- !tapi-tbd\ntbd-version: 4\ntargets: [ arm64-macos ]" > file
      print "install-name: '"'"'" path "'"'"'" > file
      print "current-version: 1\ncompatibility-version: 1" > file
      if (names[path] != "")
        print "exports:\n  - targets: [ arm64-macos ]\n    symbols: [ " names[path] " ]" > file
      print "..." > file
      close(file)
    }
  }' "$here/system-symbols.txt"
for lib in System c m pthread dl; do
  cp "$(dirname "$zig")/lib/libc/darwin/libSystem.tbd" "$work/sdk/usr/lib/lib$lib.tbd"
done

rustup target add "$target"
export SDKROOT="$work/sdk"
export CC_aarch64_apple_darwin="$work/bin/cc" CXX_aarch64_apple_darwin="$work/bin/c++"
export AR_aarch64_apple_darwin="$work/bin/ar" RANLIB_aarch64_apple_darwin="$work/bin/ranlib"
export AWS_LC_SYS_CMAKE_BUILDER=0
# Line tables would stay behind in the object files, and stripping them would need Apple's tools.
env="CARGO_PROFILE_$(echo "$profile" | tr a-z- A-Z_)"
export "${env}_DEBUG=false" "${env}_STRIP=none"
export CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=rust-lld
export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUSTFLAGS="-Clinker-flavor=ld64.lld"
cd "$root"
# winit takes functions of these two frameworks through others that re-export them, which stubs don't.
cargo rustc --locked --profile "$profile" -p timefly --bin timefly --target "$target" -- \
  -Clink-args="-framework ColorSync -framework CoreServices"
