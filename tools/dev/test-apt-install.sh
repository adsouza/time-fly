#!/usr/bin/env bash
# Tests apt-install.sh with a stand-in apt-get whose first HANGS runs never end.
set -euo pipefail
cd "$(dirname "$0")/../.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
printf '#!/usr/bin/env bash\nexec "$@"\n' >"$tmp/sudo"
# Logs the mirror it would start from and what it was asked for, and keeps the sources it was given.
cat >"$tmp/apt-get" <<'APT'
#!/usr/bin/env bash
while [[ $1 == -o ]]; do
  case $2 in
    Dir::Etc::SourceList=*) cat "${2#*=}" >"$SEEN" ;;
    Dir::Etc::SourceParts=*) cat "${2#*=}"/* >>"$SEEN" 2>/dev/null ;;
  esac
  shift 2
done
echo "$(head -n 1 "$APT_ETC/apt-mirrors.txt") $*" >>"$LOG"
(($(wc -l <"$LOG") > HANGS)) || exec sleep 60
APT
chmod +x "$tmp/sudo" "$tmp/apt-get"

# A runner's sources: 22.04's list, 24.04's file and another vendor's.
mkdir -p "$tmp/etc/sources.list.d"
cat >"$tmp/etc/sources.list" <<'LIST'
# See the help page about restricted packages.
deb mirror+file:/m.txt jammy main restricted
deb mirror+file:/m.txt jammy universe
deb [arch=amd64] mirror+file:/m.txt jammy multiverse
deb mirror+file:/m.txt jammy-security main restricted universe multiverse
LIST
printf 'Types: deb\nSuites: noble noble-updates\nComponents: main universe restricted multiverse\n' \
  >"$tmp/etc/sources.list.d/ubuntu.sources"
echo 'deb https://vendor.example jammy main' >"$tmp/etc/sources.list.d/vendor.list"

# What apt-get was asked for, a line each, after HANGS=$1.
run() {
  : >"$tmp/log"
  printf '%s\n' a b c >"$tmp/etc/apt-mirrors.txt"
  HANGS=$1 LOG=$tmp/log SEEN=$tmp/seen APT_ETC=$tmp/etc APT_TRY_S=1 PATH=$tmp:$PATH \
    tools/dev/apt-install.sh one two >/dev/null 2>&1
}
get='install -y --no-install-recommends'
expect() {
  diff "$tmp/log" - || { echo "FAIL: $1" >&2; exit 1; }
}

run 0 || { echo "FAIL: a good mirror failed" >&2; exit 1; }
printf '%s\n' "a update" "a $get --download-only one two" "a $get one two" | expect "a good mirror"
diff "$tmp/seen" - <<'SEEN' || { echo "FAIL: other lists than Ubuntu's main and universe" >&2; exit 1; }
# See the help page about restricted packages.
deb mirror+file:/m.txt jammy main
deb mirror+file:/m.txt jammy universe
deb mirror+file:/m.txt jammy-security main universe
Types: deb
Suites: noble noble-updates
Components: main universe
SEEN
run 2 || { echo "FAIL: gave up with a good mirror left" >&2; exit 1; }
printf '%s\n' "a update" "b update" "c update" "c $get --download-only one two" "c $get one two" |
  expect "two hangs"
if run 9; then echo "FAIL: dead mirrors passed" >&2; exit 1; fi
printf '%s\n' "a update" "b update" "c update" | expect "dead mirrors"
[[ $(cat "$tmp/etc/apt-mirrors.txt") == c ]] || { echo "FAIL: no mirror left" >&2; exit 1; }
echo "test-apt-install: ok"
