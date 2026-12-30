#!/usr/bin/env bash
# Installs Ubuntu packages on a CI runner, trying again when the package mirror hangs.
#
# Usage: tools/dev/apt-install.sh PACKAGE...
#
# apt-get's own timeouts don't bound a whole run: on 2026-12-30 one `apt-get update` waited on a
# silent mirror until its job's 45-minute limit. Updating and downloading usually take under half
# a minute together, so each gets TRIES tries of TRY_S seconds. The install itself then reads only
# what was downloaded, and is never cut short: that could leave packages half set up.
#
# Later that day a mirror that answered, but slowly, outlasted all three tries. So each try after
# the first starts from the next mirror of the runner's list, and the package lists are only those
# our packages come from: no restricted or multiverse (drivers, mostly), no other vendors', and no
# translated descriptions. That is less than half of what a runner fetches otherwise (13 of 30 MB).
set -euo pipefail
TRIES=3
TRY_S=${APT_TRY_S:-120}
ETC=${APT_ETC:-/etc/apt}

(($#)) || { echo "usage: $0 PACKAGE..." >&2; exit 2; }

# Ubuntu's own sources, main and universe only: `sources.list` up to 22.04, `ubuntu.sources` since.
# Their URIs stay as they are, for apt names its lists by them and the runner's image comes with
# those of the release, which never change.
lists=$(mktemp -d)
trap 'rm -rf "$lists"' EXIT
mkdir "$lists/parts"
touch "$lists/sources.list"
ours() {
  sed -E -e '/^(deb|Components:)/ s/[[:space:]](restricted|multiverse)\b//g' \
    -e '/^deb(-src)?([[:space:]]+\[[^]]*\])?[[:space:]]+[^[:space:]]+[[:space:]]+[^[:space:]]+[[:space:]]*$/d' \
    "$1"
}
[[ ! -f $ETC/sources.list ]] || ours "$ETC/sources.list" >"$lists/sources.list"
[[ ! -f $ETC/sources.list.d/ubuntu.sources ]] ||
  ours "$ETC/sources.list.d/ubuntu.sources" >"$lists/parts/ubuntu.sources"
opts=(
  -o "Dir::Etc::SourceList=$lists/sources.list"
  -o "Dir::Etc::SourceParts=$lists/parts"
  -o Acquire::Languages=none
)

# Drops the first mirror of the runner's list, unless it is the last one left. A new list of the
# same name keeps the names of apt's files, so what is partly downloaded is carried on with.
next_mirror() {
  local mirrors=$ETC/apt-mirrors.txt
  if [[ -f $mirrors ]] && (($(grep -c . "$mirrors") > 1)); then
    sudo sed -i 1d "$mirrors"
    echo "next mirror: $(head -n 1 "$mirrors")"
  fi
}

try() {
  local n
  for ((n = 1; n <= TRIES; n++)); do
    if sudo timeout --kill-after=10 "$TRY_S" apt-get "${opts[@]}" "$@"; then
      return
    fi
    echo "::warning::apt-get $1: try $n of $TRIES failed or took over $TRY_S s"
    next_mirror
  done
  return 1
}

try update
try install -y --no-install-recommends --download-only "$@"
sudo apt-get "${opts[@]}" install -y --no-install-recommends "$@"
