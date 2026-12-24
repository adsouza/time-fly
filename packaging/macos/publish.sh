#!/usr/bin/env bash
# Puts the files packed by package.sh on the rolling `mac` release, which the README's command
# downloads from. One release is kept and its files are swapped, rather than a release per build,
# so the links never change.
#
# Usage: publish.sh DIST_DIR COMMIT    (needs gh, GH_TOKEN with contents: write, and GH_REPO)
set -euo pipefail

[ $# -eq 2 ] || { echo "usage: publish.sh DIST_DIR COMMIT" >&2; exit 1; }
dist=$1 commit=$2
tag=mac
files=(time-fly-mac.tar.xz time-fly-mac.tar.xz.sha256)
title="Time Fly for Mac (newest build)"
notes="For Macs with Apple silicon. Built from [\`${commit:0:7}\`](https://github.com/$GH_REPO/tree/$commit), and replaced by each newer build.

Install it with [the Terminal command in the README](https://github.com/$GH_REPO#download-for-mac), not from the links below: macOS blocks this program when a browser downloaded it."

if ! gh release view "$tag" >/dev/null 2>&1; then
  gh release create "$tag" --target "$commit" --title "$title" --notes "$notes"
fi

# Upload under other names first, so the old files stay up during the slow part.
incoming=$(mktemp -d)
for file in "${files[@]}"; do cp "$dist/$file" "$incoming/new-$file"; done
gh release upload "$tag" "$incoming"/new-* --clobber

release=$(gh api "repos/$GH_REPO/releases/tags/$tag" --jq .id)
asset() {
  gh api "repos/$GH_REPO/releases/$release/assets?per_page=100" \
    --jq ".[] | select(.name == \"$1\") | .id"
}
for file in "${files[@]}"; do
  new=$(asset "new-$file")
  old=$(asset "$file")
  if [ -n "$old" ]; then gh api -X DELETE "repos/$GH_REPO/releases/assets/$old"; fi
  gh api -X PATCH "repos/$GH_REPO/releases/assets/$new" -f name="$file" --jq .name
done
gh release edit "$tag" --title "$title" --notes "$notes"

# So that the release's "Source code" links match too. The notes already name the commit, and
# GitHub may refuse the workflow's token a tag move across a workflow change.
gh api -X PATCH "repos/$GH_REPO/git/refs/tags/$tag" -f sha="$commit" -F force=true --jq .object.sha ||
  echo "::warning::The $tag tag stayed on an older commit"
