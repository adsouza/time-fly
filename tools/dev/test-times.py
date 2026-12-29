#!/usr/bin/env python3
"""Times the unit tests of the crates a branch changes, so slow tests are found before a push.

CI's `test` jobs run about 4,000 unit tests, and each branch that adds a slow one makes every
later branch wait longer. This runs the changed crates' tests as CI does (`cargo test --lib`,
profile ci-test) and fails when a test fails, or when

- one test takes over ONE_TEST seconds, or
- the tests the branch adds take over NEW_TESTS seconds together.

tools/dev/test-times.csv lists the tests that may take longer, with their seconds. Those fail
at half as long again. A test that needs its time gets a line there; it is better to make it
faster (one town instead of ten, coarser steps, a shared fixture).

Seconds are those of a fast GitHub runner: a short fixed program (test-times-speed.rs) is timed
first and every time is divided by this machine's slowness. A test over its limit is run again
by itself, and the shorter time counts, as tests that share a fixture wait for each other.

    tools/dev/test-times.py             # the crates changed since origin/main
    tools/dev/test-times.py --record    # and add a `Test-times:` line to the last commit
    tools/dev/test-times.py CRATE...    # these crates
    tools/dev/test-times.py --hook      # .githooks/pre-push: is every changed crate recorded?

The hook builds nothing. It reads the branch's commit messages for `Test-times:` lines and
refuses a push that changes a crate no line names. Lines stay good after a rebase, a merge of
main or a further push. A commit made elsewhere (from a patch) needs the printed line in its
message. To push without the check: `git push --no-verify`.

Only the changed crates' own tests are timed, not those of the crates that use them, and not the
long world_consistency tests, which have a CI job of their own.
"""
import argparse
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
ALLOWED = ROOT / "tools/dev/test-times.csv"
SPEED = ROOT / "tools/dev/test-times-speed.rs"
ONE_TEST = 10.0
NEW_TESTS = 20.0
SLACK = 1.5  # A listed test may take this many times its listed seconds.
SPEED_SECONDS = 0.4  # What test-times-speed.rs prints on a fast GitHub runner.
SKIP = ["--skip", "world_consistency::"]
TRAILER = "Test-times:"
ZERO = re.compile(r"^0+$")


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True).stdout


def base_of(head):
    """Where `head` left main, or None when this checkout has no origin/main."""
    done = subprocess.run(["git", "merge-base", "origin/main", head], cwd=ROOT, capture_output=True, text=True)
    return done.stdout.strip() if done.returncode == 0 else None


def changed_crates(diff_args):
    """The crates whose Rust code differs, leaving out their integration tests and examples."""
    files = git("diff", "--name-only", "--no-renames", *diff_args, "--", "crates").splitlines()
    found = {m.group(1) for f in files if (m := re.match(r"crates/([^/]+)/(?:src/.*\.rs|build\.rs)$", f))}
    return sorted(c for c in found if (ROOT / "crates" / c / "src/lib.rs").exists())


def recorded(messages):
    """The crates named by the `Test-times:` lines of some commit messages."""
    lines = [l[len(TRAILER):].split("(")[0] for l in messages.splitlines() if l.startswith(TRAILER)]
    return {crate for line in lines for crate in line.split()}


def added_tests(diff):
    """The names of the functions under a `#[test]` that a diff adds and doesn't only move."""
    names, in_test = set(), False
    removed = set(re.findall(r"^-\s*(?:pub )?fn (\w+)", diff, re.M))
    for line in diff.splitlines():
        if not line.startswith("+"):
            in_test = False
        elif re.match(r"\+\s*#\[test\]", line):
            in_test = True
        elif in_test and (m := re.match(r"\+\s*(?:pub )?fn (\w+)", line)):
            names.add(m.group(1))
            in_test = False
    return names - removed


def judge(times, allowed, added):
    """What is too slow, given {(crate, test): seconds}: a list of (crate, test or None, text)."""
    bad = []
    for (crate, test), s in sorted(times.items(), key=lambda t: -t[1]):
        limit = max(ONE_TEST, allowed.get((crate, test), 0) * SLACK)
        if s > limit:
            bad.append((crate, test, f"{crate} {test}: {s:.1f} s, limit {limit:.0f} s"))
    new = {k: s for k, s in times.items() if k[1].split("::")[-1] in added and k not in allowed}
    if sum(new.values()) > NEW_TESTS:
        bad.append((None, None, f"the {len(new)} tests this branch adds take {sum(new.values()):.1f} s together, limit {NEW_TESTS:.0f} s"))
        bad += [(c, t, f"  {s:5.1f} s  {c} {t}") for (c, t), s in sorted(new.items(), key=lambda t: -t[1])[:5]]
    return bad, new


def slowness():
    """How many times slower than a fast GitHub runner this machine is now."""
    with tempfile.TemporaryDirectory() as tmp:
        exe = f"{tmp}/speed"
        subprocess.run(["rustc", "--edition=2024", "-Copt-level=1", "-o", exe, str(SPEED)], cwd=ROOT, check=True)
        return min(float(subprocess.run([exe], check=True, capture_output=True, text=True).stdout) for _ in range(3)) / SPEED_SECONDS


def build(crates):
    """Builds the crates' unit tests: {crate: (test binary, package folder)}."""
    packages = [a for c in crates for a in ("-p", c)]
    done = subprocess.run(
        ["cargo", "test", "--locked", "--profile", "ci-test", *packages, "--lib", "--no-run", "--message-format=json-render-diagnostics"],
        cwd=ROOT, stdout=subprocess.PIPE, text=True)
    if done.returncode:
        sys.exit("test-times: the tests don't build")
    built = {}
    for line in done.stdout.splitlines():
        m = json.loads(line)
        if m.get("reason") == "compiler-artifact" and m["profile"]["test"] and m.get("executable"):
            built[m["target"]["name"]] = (m["executable"], str(Path(m["manifest_path"]).parent))
    return built


def run(exe, folder, args):
    """Runs a test binary: each passed test's seconds, and the failed tests' output."""
    # libtest gives times only with its unstable options, which RUSTC_BOOTSTRAP lets it take.
    env = dict(os.environ, RUSTC_BOOTSTRAP="1", CARGO_MANIFEST_DIR=folder)
    done = subprocess.run([exe, *args, "-Zunstable-options", "--format=json", "--report-time"],
                          cwd=folder, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True)
    times, failed = {}, []
    for line in done.stdout.splitlines():
        try:
            m = json.loads(line)
        except ValueError:
            continue  # A test's own print.
        if m.get("type") == "test" and m.get("event") == "ok":
            times[m["name"]] = m.get("exec_time", 0.0)
        elif m.get("type") == "test" and m.get("event") == "failed":
            failed.append(f"{m['name']}\n{m.get('stdout', '')}")
    if done.returncode and not failed:
        failed.append(f"{exe} stopped with {done.returncode}\n{done.stderr[-2000:]}")
    return times, failed


def measure(crates):
    """Times the crates' tests and prints what is wrong. Returns the record line, or None."""
    built = build(crates)
    slow = slowness()
    print(f"test-times: this machine takes {slow:.2f} times as long as a fast GitHub runner")
    times, failed, started = {}, [], time.time()
    for crate, (exe, folder) in built.items():
        got, bad = run(exe, folder, SKIP)
        times.update({(crate, t): s / slow for t, s in got.items()})
        failed += [f"{crate} {b}" for b in bad]
    if failed:
        print("\n".join(failed))
        return None
    with ALLOWED.open(encoding="utf-8") as f:
        allowed = {(r["crate"], r["test"]): float(r["seconds"]) for r in csv.DictReader(f)}
    base = base_of("HEAD")
    added = added_tests(git("diff", "-U0", base, "--", "crates")) if base else set()
    bad, _ = judge(times, allowed, added)
    for crate, test, _ in bad:
        if test:
            alone, _ = run(*built[crate], ["--exact", test])
            times[crate, test] = min(times[crate, test], alone.get(test, 1e9) / slow)
    bad, new = judge(times, allowed, added)
    if bad:
        print("test-times: too slow (seconds of a fast GitHub runner):")
        print("\n".join("  " + text for _, _, text in bad))
        print(f"Make them faster, or give a test that needs its time a line in {ALLOWED.relative_to(ROOT)}.")
        return None
    print(f"test-times: {len(times)} tests passed in {time.time() - started:.0f} s, none too slow")
    return f"{TRAILER} {' '.join(crates)} ({len(new)} new tests, {sum(new.values()):.1f} s)"


def hook(lines):
    """The pre-push check, given git's `local-ref sha remote-ref sha` lines."""
    for line in lines:
        _, head, remote_ref, _ = line.split()
        if ZERO.match(head) or not remote_ref.startswith("refs/heads/"):
            continue  # A deletion or a tag.
        base = base_of(head)
        if base is None or base == git("rev-parse", head).strip():
            continue
        missing = set(changed_crates([base, head])) - recorded(git("log", "--format=%B", f"{base}..{head}"))
        if missing:
            names = " ".join(sorted(missing))
            print(f"pre-push: no test times for {names}.\n"
                  f"  Where you build and test, run: tools/dev/test-times.py --record {names}\n"
                  "  It runs those crates' tests, fails on slow ones, and adds a `Test-times:` line to the last\n"
                  "  commit. If you commit somewhere else, put that line in the message there.\n"
                  "  If those aren't crates you changed, run `git fetch origin main` first.\n"
                  "  To push without it: git push --no-verify", file=sys.stderr)
            return 1
    return 0


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("crates", nargs="*")
    args.add_argument("--record", action="store_true", help="add the line to the last commit's message")
    args.add_argument("--hook", action="store_true", help="read a pre-push hook's lines on stdin")
    args = args.parse_args()
    if args.hook:
        return hook(sys.stdin)
    base = base_of("HEAD")
    if not args.crates and base is None:
        sys.exit("test-times: no origin/main here to compare with; name the crates")
    crates = args.crates or changed_crates([base])
    if not crates:
        print("test-times: no crate's code changed, so there is nothing to time")
        return 0
    line = measure(crates)
    if line is None:
        return 1
    print(line)
    if args.record:
        if git("status", "--porcelain", "--untracked-files=no", "--", "crates"):
            sys.exit("test-times: commit your changes to crates/ first; nothing was recorded")
        git("commit", "--amend", "--no-verify", "--no-edit", "--only", "--trailer", line)
        print("test-times: added to the last commit's message")
    return 0


if __name__ == "__main__":
    sys.exit(main())
