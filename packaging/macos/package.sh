#!/usr/bin/env bash
# Packs the Mac download from a slim install tree (packaging/linux/stage.sh, with the Mac binary,
# then packaging/linux/stage-slim.sh). OUT_DIR gets:
#
#   time-fly-mac.tar.xz           one folder, time-fly-mac/, that runs from anywhere:
#     time-fly                      the game (ad-hoc signed by the linker, which is all that Apple
#                                   silicon asks of a program that no browser downloaded)
#     assets/                       beside it, where Bevy looks
#     README.txt, copyright, font and GSHHG licences
#   time-fly-mac.tar.xz.sha256    for `shasum -a 256 -c`
#
# Usage: package.sh SLIM_STAGE OUT_DIR COMMIT
# Requires bash, coreutils, tar and xz. Runs on Linux, where the data caches are.
set -euo pipefail

die() { echo "package.sh: $*" >&2; exit 1; }
[ $# -eq 3 ] || die "usage: package.sh SLIM_STAGE OUT_DIR COMMIT"
stage=$1 out=$2 commit=$3
name=time-fly-mac

[ -x "$stage/lib/time-fly/time-fly" ] || die "no game in $stage"
# Mach-O, 64-bit, little-endian: a Linux binary here would only fail on the player's Mac.
magic=$(od -An -tx1 -N4 "$stage/lib/time-fly/time-fly" | tr -d ' ')
[ "$magic" = cffaedfe ] || die "not a Mac program: $stage/lib/time-fly/time-fly"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$out" "$work/$name"
cp -R "$stage/lib/time-fly/." "$work/$name/"
cp "$stage"/share/doc/time-fly/{copyright,OFL-Unifont.txt,OFL-Noto.txt,LICENSE-HanaMin.txt,GSHHG-COPYING,GSHHG-COPYING.LESSER} "$work/$name/"

cat >"$work/$name/README.txt" <<README
Time Fly: Earth through deep time, from 540 million years ago to the present.
Built from https://github.com/adsouza/time-fly/tree/$commit

PLAY
  Run the time-fly program in this folder from Terminal. Keep it beside assets/.
  The first launch downloads the world tables (about 111 MB). Terrain, railways,
  buildings and present-day streets download as you explore, which can reveal the
  places you visit. Set TIMEFLY_OFFLINE=1 to use only what is already downloaded.

FILES
  Downloads:         ~/Library/Caches/time-fly
  Settings:          ~/Library/Application Support/Time Fly/settings.json

REMOVE
  Delete this folder and the downloads above.

Licences and data citations: copyright (in this folder).
README

tar -C "$work" --owner=0 --group=0 --numeric-owner --sort=name -cf - "$name" |
  xz -T0 -6 >"$out/$name.tar.xz"
(cd "$out" && sha256sum "$name.tar.xz" >"$name.tar.xz.sha256")
ls -l "$out"
