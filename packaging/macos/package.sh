#!/usr/bin/env bash
# Packs the Mac download from a slim install tree (packaging/linux/stage.sh, with the Mac binary,
# then packaging/linux/stage-slim.sh). OUT_DIR gets:
#
#   time-fly-app.tar.xz           one app, "Time Fly.app", that runs from anywhere:
#     Contents/Info.plist
#     Contents/MacOS/time-fly       the game (ad-hoc signed by the linker, which is all that Apple
#                                   silicon asks of a program that no browser downloaded)
#     Contents/MacOS/assets         link to ../Resources/assets: Bevy looks beside the program
#     Contents/Resources/           assets/, the icon, copyright, font and GSHHG licences
#   time-fly-app.tar.xz.sha256    for `shasum -a 256 -c`
#   time-fly-app.json             the archive's commit, size and SHA-256, by which an installed game
#                                 updates itself (crates/timefly_shell/src/updates.rs)
#
# Usage: package.sh SLIM_STAGE OUT_DIR COMMIT
# Requires bash, coreutils, python3, rsvg-convert, tar and xz. Runs on Linux, where the data
# caches are.
set -euo pipefail

die() { echo "package.sh: $*" >&2; exit 1; }
[ $# -eq 3 ] || die "usage: package.sh SLIM_STAGE OUT_DIR COMMIT"
stage=$1 out=$2 commit=$3
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
name=time-fly-app

[ -x "$stage/lib/time-fly/time-fly" ] || die "no game in $stage"
# Mach-O, 64-bit, little-endian: a Linux binary here would only fail on the player's Mac.
magic=$(od -An -tx1 -N4 "$stage/lib/time-fly/time-fly" | tr -d ' ')
[ "$magic" = cffaedfe ] || die "not a Mac program: $stage/lib/time-fly/time-fly"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
contents="$work/Time Fly.app/Contents"
mkdir -p "$out" "$contents/MacOS" "$contents/Resources"
cp "$stage/lib/time-fly/time-fly" "$contents/MacOS/"
cp -R "$stage/lib/time-fly/assets" "$contents/Resources/"
ln -s ../Resources/assets "$contents/MacOS/assets"
cp "$stage"/share/doc/time-fly/{copyright,OFL-Unifont.txt,OFL-Noto.txt,LICENSE-HanaMin.txt,GSHHG-COPYING,GSHHG-COPYING.LESSER} "$contents/Resources/"

app_version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$here/../../crates/timefly/Cargo.toml")
[ -n "$app_version" ] || die "no version in crates/timefly/Cargo.toml"
cat >"$contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleExecutable</key><string>time-fly</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundleIdentifier</key><string>io.github.adsouza.TimeFly</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleName</key><string>Time Fly</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$app_version</string>
  <key>CFBundleVersion</key><string>$app_version</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.simulation-games</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>TimeFlySourceCommit</key><string>$commit</string>
</dict>
</plist>
PLIST

# An .icns file is a list of PNGs, each after its type and length.
for size in 128 256 512 1024; do
  rsvg-convert -w "$size" -h "$size" "$here/icon.svg" -o "$work/$size.png"
done
python3 -I - "$work" "$contents/Resources/icon.icns" <<'PYTHON'
import pathlib, struct, sys

entries = b""
for kind, size in (b"ic07", 128), (b"ic08", 256), (b"ic09", 512), (b"ic10", 1024):
    png = pathlib.Path(sys.argv[1], f"{size}.png").read_bytes()
    entries += kind + struct.pack(">I", len(png) + 8) + png
pathlib.Path(sys.argv[2]).write_bytes(b"icns" + struct.pack(">I", len(entries) + 8) + entries)
PYTHON

tar -C "$work" --owner=0 --group=0 --numeric-owner --sort=name -cf - "Time Fly.app" |
  xz -T0 -6 >"$out/$name.tar.xz"
(cd "$out" && sha256sum "$name.tar.xz" >"$name.tar.xz.sha256")
printf '{"commit": "%s", "bytes": %s, "sha256": "%s"}\n' \
  "$commit" "$(stat -c %s "$out/$name.tar.xz")" "$(cut -d' ' -f1 "$out/$name.tar.xz.sha256")" \
  >"$out/$name.json"
ls -l "$out"
