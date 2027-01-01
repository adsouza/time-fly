#!/usr/bin/env bash
# Publishes the files packed by package.sh as a release named after the day (UTC), mac-2026-12-24,
# then mac-2026-12-24.2 and so on. Makes it the latest release, which the README's command
# installs, once that command has worked with it.
#
# A version is never changed after it is published, so an install gets the archive and checksum of
# one build. Until the last step the previous version stays the latest, whatever fails here; to
# go back to it later: gh release edit OLD_VERSION --latest
#
# Usage: publish.sh DIST_DIR COMMIT
# Needs zsh, curl, shasum, and gh with GH_TOKEN (contents: write) and GH_REPO.
set -euo pipefail

[ $# -eq 2 ] || { echo "usage: publish.sh DIST_DIR COMMIT" >&2; exit 1; }
dist=$1 commit=$2
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
releases="https://github.com/$GH_REPO/releases"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

(cd "$dist" && shasum -a 256 -c time-fly-app.tar.xz.sha256)

# A name that is taken after all, say because this check had no network, fails the create below.
day=mac-$(date -u +%F)
version=$day
for ((n = 2; ; n++)); do
  gh release view "$version" >/dev/null 2>&1 || break
  version=$day.$n
done

notes="For Macs with Apple silicon. Built from [\`${commit:0:7}\`](https://github.com/$GH_REPO/tree/$commit).

Install it with [the Terminal command in the README](https://github.com/$GH_REPO#download-for-mac), not from the links below: macOS blocks this program when a browser downloaded it."

# gh uploads to a hidden draft and publishes it when all the files are up.
gh release create "$version" "$dist/time-fly-app.tar.xz" "$dist/time-fly-app.tar.xz.sha256" \
  "$dist/time-fly-app.json" \
  --prerelease --target "$commit" --title "Time Fly for Mac, ${version#mac-}" --notes "$notes"

# The exact text players copy, the README's only zsh block, with this version for the latest.
zsh_blocks=$(grep -c '^```zsh$' "$root/README.md")
[ "$zsh_blocks" -eq 1 ] || { echo "publish.sh: expected 1 zsh block in README.md, found $zsh_blocks" >&2; exit 1; }
awk '/^```$/ { on = 0 } on; /^```zsh$/ { on = 1 }' "$root/README.md" |
  sed "s#/releases/latest#/releases/tag/$version#" >"$work/install.zsh"
grep -qF "/releases/tag/$version" "$work/install.zsh"
mkdir "$work/home"
HOME="$work/home" zsh -euo pipefail "$work/install.zsh"
app="$work/home/Applications/Time Fly.app"
grep -qF "$commit" "$app/Contents/Info.plist"
test -x "$app/Contents/MacOS/time-fly"
test -d "$app/Contents/MacOS/assets/"
test "$(ls "$work/home/Applications")" = "Time Fly.app"

gh release edit "$version" --prerelease=false --latest
for _ in 1 2 3 4 5 6; do
  latest=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "$releases/latest")
  if [ "$latest" = "$releases/tag/$version" ]; then
    # What an installed game reads to learn of this version.
    curl -fsSL "$releases/latest/download/time-fly-app.json" | cmp - "$dist/time-fly-app.json"
    echo "$version is the latest release"
    exit 0
  fi
  sleep 10
done
echo "publish.sh: the latest release is still $latest" >&2
exit 1
