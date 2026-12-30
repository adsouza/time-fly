#!/usr/bin/env bash
# Tests apt-install.sh with a stand-in apt-get whose first HANGS runs never end.
set -euo pipefail
cd "$(dirname "$0")/../.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
printf '#!/usr/bin/env bash\nexec "$@"\n' >"$tmp/sudo"
cat >"$tmp/apt-get" <<'APT'
#!/usr/bin/env bash
echo "$*" >>"$LOG"
(($(wc -l <"$LOG") > HANGS)) || exec sleep 60
APT
chmod +x "$tmp/sudo" "$tmp/apt-get"

# What apt-get was asked for, a line each, after HANGS=$1.
run() {
  : >"$tmp/log"
  HANGS=$1 LOG=$tmp/log APT_TRY_S=1 PATH=$tmp:$PATH tools/dev/apt-install.sh one two >/dev/null 2>&1
}
get='install -y --no-install-recommends'
expect() {
  diff "$tmp/log" - || { echo "FAIL: $1" >&2; exit 1; }
}

run 0 || { echo "FAIL: a good mirror failed" >&2; exit 1; }
printf '%s\n' update "$get --download-only one two" "$get one two" | expect "a good mirror"
run 2 || { echo "FAIL: gave up on a mirror that came back" >&2; exit 1; }
printf '%s\n' update update update "$get --download-only one two" "$get one two" | expect "two hangs"
if run 9; then echo "FAIL: a dead mirror passed" >&2; exit 1; fi
printf '%s\n' update update update | expect "a dead mirror"
echo "test-apt-install: ok"
