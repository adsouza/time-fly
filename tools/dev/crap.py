"""CRAP scores (Change Risk Anti-Patterns) per function, and the ratchet that keeps them down.

    CRAP = complexity² × (1 − coverage)³ + complexity

Complexity is the cyclomatic complexity rust-code-analysis-cli reports (1, plus 1 for each `if`,
`for`, `while`, `loop`, match arm, `&&`, `||` and `?`), with closures folded into the function that
holds them. Coverage is the share of the function's lines that the tests run, from an lcov file
(`cargo llvm-cov report --lcov`). Test code is left out: `#[cfg(test)]` items and the files they
pull in, `#[test]` functions, and the crates' tests/ folders. 30 is the usual threshold; a
function with complexity above 30 scores above it even when fully covered.

`tools/dev/crap-baseline.csv` lists the functions allowed to score above 30, keyed by file and
qualified name (line numbers move too often), with their complexity and score when listed. A
listed function that moves to another file (a module or crate split) keeps its entry when its
file name and qualified name, or else its qualified name alone, is unique among the entries left
unmatched.

Tooling and wiring are left out of the score (EXCLUDED): the benches, the hydro_check dev tool and
the app's plugin list.

    crap.py complexity             # PR check: no unlisted function over complexity 30, and no
                                   # listed one more complex than its baseline (no coverage needed)
    crap.py score --lcov F [--csv OUT] [--summary MD]
                                   # nightly: every function's score; fails on any unlisted
                                   # function over 30
    crap.py baseline --lcov F      # rewrite the baseline from a full run (after a clean-up)

Needs rust-code-analysis-cli on PATH (`cargo install --locked rust-code-analysis-cli`).
"""
import argparse
import bisect
import collections
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

REPO = Path(__file__).resolve().parents[2]
CRATES = sorted(p.parent.name for p in (REPO / "crates").glob("*/src"))
# Keys (file::qualified name) never scored: dev tooling and plain wiring.
EXCLUDED = [re.compile(p) for p in (
    r"^crates/[^/]+/src/bench/",
    r"/hydro_check\.rs::",
    r"^crates/timefly/src/lib\.rs::app$",
)]
BASELINE = REPO / "tools" / "dev" / "crap-baseline.csv"
THRESHOLD = 30.0

TEST_ATTR = re.compile(r"#\[(?:cfg\((?:test|all\(test\b[^)]*\))\)|(?:\w+::)*test)\]")
MOD_DECL = re.compile(r"(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;")
ITEM_KW = re.compile(r"(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|async|unsafe|extern\s+\"\w+\")\s+)*"
                     r"(?:fn|mod|impl|struct|enum|union|trait|type|const|static|use|macro_rules!)\b")
PATH_ATTR = re.compile(r'#\[path\s*=\s*"([^"]+)"\]')


CHAR_LIT = re.compile(r"'(?:\\u\{[0-9a-fA-F_]+\}|\\.|[^\\'\n])'")


def code_only(text):
    """The text with comments and the insides of string and char literals blanked (newlines kept),
    so braces and attributes can be found by position."""
    out, i, n = list(text), 0, len(text)

    def blank(a, b):
        for k in range(a, b):
            if out[k] != "\n":
                out[k] = " "

    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            blank(i, j)
            i = j
        elif text.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            blank(i, j)
            i = j
        elif c in "rb" and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")) and \
                (m := re.match(r"(?:br|r)(#*)\"", text[i:i + 300])):
            close = '"' + m.group(1)
            j = text.find(close, i + m.end())
            j = n if j < 0 else j + len(close)
            blank(i + m.end(), j - len(close))
            i = j
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            blank(i + 1, j)
            i = j + 1
        elif c == "'" and (m := CHAR_LIT.match(text, i)):
            blank(i + 1, m.end() - 1)
            i = m.end()
        else:
            i += 1
    return "".join(out)


def test_ranges(path, text):
    """Line ranges (1-based, inclusive) of test-only items, and test-only `mod x;` declarations."""
    code = code_only(text)
    lines, raw = code.split("\n"), text.split("\n")
    starts = [0]
    for l in lines:
        starts.append(starts[-1] + len(l) + 1)
    line_of = lambda pos: bisect.bisect_right(starts, pos) - 1
    ranges, ext = [], []
    i = 0
    while i < len(lines):
        if not (lines[i].lstrip().startswith("#[") and TEST_ATTR.search(lines[i])):
            i += 1
            continue
        start, j, path_attr = i, i + 1, None
        while j < len(lines) and (lines[j].lstrip().startswith("#[") or not lines[j].strip()):
            m = PATH_ATTR.search(raw[j])
            path_attr = m.group(1) if m else path_attr
            j += 1
        if j >= len(lines):
            break
        m = MOD_DECL.fullmatch(lines[j].strip())
        if m:
            ext.append((m.group(1), path_attr))
            ranges.append((start + 1, j + 1))
            i = j + 1
            continue
        # The item ends at its first `;` (or a field's `,`) outside brackets, or at the brace
        # closing its first `{`.
        item = ITEM_KW.match(lines[j].strip())
        pos, depth, end = starts[j], 0, None
        while pos < len(code):
            ch = code[pos]
            if ch in "([{":
                depth += 1
            elif ch in ")]}":
                depth -= 1
                if depth < 0:  # a field or arm ending its enclosing block
                    end = pos - 1
                    break
                if depth == 0 and ch == "}":
                    end = pos
                    break
            elif depth == 0 and (ch == ";" or (ch == "," and not item)):
                end = pos
                break
            pos += 1
        end_line = line_of(end) if end is not None else len(lines) - 1
        ranges.append((start + 1, end_line + 1))
        i = end_line + 1
    return ranges, ext


def scan_tests(files):
    """Per file: test line ranges; plus the set of files that are test-only as a whole."""
    ranges, test_files, test_dirs = {}, set(), []
    for f in files:
        r, ext = test_ranges(f, (REPO / f).read_text())
        ranges[f] = r
        base, fdir = os.path.basename(f), os.path.dirname(f)
        mod_dir = fdir if base in ("mod.rs", "lib.rs", "main.rs") else os.path.join(fdir, base[:-3])
        for name, path in ext:
            cands = ([os.path.normpath(os.path.join(fdir, path))] if path else
                     [os.path.join(mod_dir, name + ".rs"), os.path.join(mod_dir, name, "mod.rs")])
            for c in cands:
                if (REPO / c).exists():
                    test_files.add(c)
                    test_dirs.append((c[:-3] if not c.endswith("/mod.rs") else os.path.dirname(c)) + "/")
    is_test_file = lambda f: f in test_files or any(f.startswith(d) for d in test_dirs)
    return ranges, is_test_file


def complexity():
    """Every non-test function: crate, module, file, line range, qualified name, complexity."""
    files = sorted(str(p.relative_to(REPO)) for c in CRATES for p in (REPO / "crates" / c / "src").rglob("*.rs"))
    ranges, is_test_file = scan_tests(files)
    funcs = []
    with tempfile.TemporaryDirectory() as out:
        cmd = ["rust-code-analysis-cli", "-m", "-O", "json", "-o", out, "-I", "*.rs"]
        for c in CRATES:
            cmd += ["-p", f"crates/{c}/src"]
        subprocess.run(cmd, cwd=REPO, check=True, stdout=subprocess.DEVNULL)
        for f in files:
            jf = Path(out) / (f + ".json")
            if jf.exists() and not is_test_file(f):
                walk(json.loads(jf.read_text()), f, [], funcs)
    rows = []
    seen = collections.Counter()
    for fn in funcs:
        if any(a <= fn["start"] and fn["end"] <= b for a, b in ranges.get(fn["file"], [])):
            continue
        parts = fn["file"].split("/")
        src = parts.index("src")
        key = fn["file"] + "::" + fn["name"]
        seen[key] += 1
        if seen[key] > 1:  # same qualified name twice in one file (e.g. two impl blocks)
            key += f"#{seen[key]}"
        if any(x.search(key) for x in EXCLUDED):
            continue
        rows.append(dict(fn, key=key, crate=parts[1], module=parts[src + 1].removesuffix(".rs")))
    return rows


def own_decisions(space):
    cyc = lambda s: s["metrics"]["cyclomatic"]["sum"]
    return cyc(space) - sum(cyc(c) for c in space["spaces"]) - 1


def folded(space):
    """Decision points of a function and of the closures inside it (not of named inner fns)."""
    return own_decisions(space) + sum(
        folded(c) for c in space["spaces"] if c["kind"] == "function" and c["name"] == "<anonymous>")


def inner_named(space, out):
    for c in space["spaces"]:
        if c["kind"] == "function" and c["name"] != "<anonymous>":
            out.append((c["start_line"], c["end_line"]))
        else:
            inner_named(c, out)
    return out


def walk(space, file, prefix, funcs):
    for c in space["spaces"]:
        if c["kind"] in ("impl", "trait"):
            walk(c, file, prefix + [c["name"]], funcs)
        elif c["kind"] == "function" and c["name"] != "<anonymous>":
            funcs.append(dict(file=file, name="::".join(prefix + [c["name"]]), start=c["start_line"],
                              end=c["end_line"], cc=int(round(1 + folded(c))), nested=inner_named(c, [])))
            walk(c, file, prefix + [c["name"]], funcs)
        elif c["kind"] == "function":
            walk(c, file, prefix, funcs)


def read_lcov(path):
    lines, cur = collections.defaultdict(dict), None
    for l in open(path):
        if l.startswith("SF:"):
            p = Path(l[3:].strip())
            cur = str(p.relative_to(REPO)) if p.is_absolute() and p.is_relative_to(REPO) else str(p)
        elif l.startswith("DA:") and cur:
            n, c = l[3:].strip().split(",")[:2]
            lines[cur][int(n)] = max(lines[cur].get(int(n), 0), int(float(c)))
    return lines


def score(rows, lcov):
    """Adds lines, covered, coverage and crap to each row (None where nothing was instrumented)."""
    for r in rows:
        fl = lcov.get(r["file"], {})
        inst = [n for n in range(r["start"], r["end"] + 1)
                if n in fl and not any(a <= n <= b for a, b in r["nested"])]
        cov = sum(fl[n] > 0 for n in inst)
        r["lines"], r["covered"] = len(inst), cov
        if inst:
            p = cov / len(inst)
            r["coverage"], r["crap"] = round(p, 4), round(r["cc"] ** 2 * (1 - p) ** 3 + r["cc"], 2)
        else:
            r["coverage"] = r["crap"] = None
    return rows


def read_baseline():
    with open(BASELINE) as f:
        return {r["key"]: r for r in csv.DictReader(f)}


def write_baseline(rows):
    over = sorted((r for r in rows if (r["crap"] or 0) > THRESHOLD or r["cc"] > THRESHOLD), key=lambda r: r["key"])
    with open(BASELINE, "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["key", "cc", "crap"])
        for r in over:
            w.writerow([r["key"], r["cc"], r["crap"] if r["crap"] is not None else ""])
    print(f"{BASELINE.relative_to(REPO)}: {len(over)} functions over {THRESHOLD:g}")


def bare(key):
    """The qualified name of a key, without its file or duplicate number."""
    return key.split(".rs::", 1)[1].split("#")[0]


def leaf(key):
    """The file name and qualified name of a key, e.g. `bears.rs::site` (moves keep both)."""
    return key.split("::", 1)[0].rsplit("/", 1)[-1] + "::" + bare(key)


def pair(rows, base, over):
    """Each row's baseline entry: by key, else (for rows `over` the line) by file name and
    qualified name, or else by qualified name alone, when exactly one unmatched entry has it, so
    a function that moved files or crates keeps its entry."""
    found = {id(r): base[r["key"]] for r in rows if r["key"] in base}
    for name in (leaf, bare):
        left = collections.defaultdict(list)
        for k in set(base) - {b["key"] for b in found.values()}:
            left[name(k)].append(base[k])
        for r in rows:
            if id(r) not in found and over(r) and len(left.get(name(r["key"]), [])) == 1:
                found[id(r)] = left.pop(name(r["key"]))[0]
    return found


def where(r):
    return f"{r['file']}:{r['start']} {r['name']}"


def cmd_complexity(_):
    base = read_baseline()
    bad, tighter = [], []
    rows = complexity()
    found = pair(rows, base, lambda r: r["cc"] > THRESHOLD)
    for r in rows:
        b = found.get(id(r))
        if b is None and r["cc"] > THRESHOLD:
            bad.append(f"{where(r)}: complexity {r['cc']} > {THRESHOLD:g} (not in the baseline)")
        elif b is not None and r["cc"] > int(b["cc"]):
            bad.append(f"{where(r)}: complexity {r['cc']} > its baseline {b['cc']}")
        elif b is not None and r["cc"] < int(b["cc"]):
            tighter.append(f"{where(r)}: complexity {b['cc']} -> {r['cc']}")
    for t in tighter:
        print("improved:", t)
    for b in bad:
        print("::error::" + b)
    if bad:
        print(f"\n{len(bad)} function(s) too complex. Split them up (see tools/dev/crap.py); a function "
              f"over complexity {THRESHOLD:g} scores over {THRESHOLD:g} however well it is tested.")
        return 1
    print(f"complexity ratchet: ok ({len(base)} baseline functions)")
    return 0


def cmd_score(a):
    rows = score(complexity(), read_lcov(a.lcov))
    base = read_baseline()
    measured = [r for r in rows if r["crap"] is not None]
    over = [r for r in measured if r["crap"] > THRESHOLD]
    found = pair(rows, base, lambda r: (r["crap"] or 0) > THRESHOLD)
    new = [r for r in over if id(r) not in found]
    gone = sorted(set(base) - {found[id(r)]["key"] for r in over if id(r) in found})
    order = sorted(measured, key=lambda r: -r["crap"])
    if a.csv:
        with open(a.csv, "w", newline="") as f:
            cols = ["crate", "module", "file", "start", "end", "name", "cc", "lines", "covered", "coverage", "crap"]
            w = csv.DictWriter(f, fieldnames=cols, extrasaction="ignore")
            w.writeheader()
            w.writerows(order)
    lines = [
        f"### CRAP scores: {len(over)} of {len(measured)} functions over {THRESHOLD:g} "
        f"(baseline {len(base)})", "",
        f"{len(new)} new over {THRESHOLD:g}; {len(gone)} baseline entries now at or under it.", "",
        "| CRAP | Complexity | Coverage | Function |", "|---:|---:|---:|---|",
    ] + [f"| {r['crap']:.1f} | {r['cc']} | {100 * r['coverage']:.1f}% | `{where(r)}`"
         f"{' **new**' if id(r) not in found else ''} |" for r in (new + [r for r in order if r not in new])[:30]]
    report = "\n".join(lines) + "\n"
    if a.summary:
        with open(a.summary, "a") as f:
            f.write(report)
    print(report)
    for r in new:
        print(f"::error::{where(r)}: CRAP {r['crap']:.1f} (complexity {r['cc']}, "
              f"coverage {100 * r['coverage']:.1f}%) is over {THRESHOLD:g} and not in the baseline")
    if gone:
        print("Now at or under the threshold (drop them with `crap.py baseline`):", *gone, sep="\n  ")
    return 1 if new else 0


def cmd_baseline(a):
    write_baseline(score(complexity(), read_lcov(a.lcov)))
    return 0


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    sub.add_parser("complexity").set_defaults(fn=cmd_complexity)
    s = sub.add_parser("score")
    s.add_argument("--lcov", required=True)
    s.add_argument("--csv")
    s.add_argument("--summary")
    s.set_defaults(fn=cmd_score)
    b = sub.add_parser("baseline")
    b.add_argument("--lcov", required=True)
    b.set_defaults(fn=cmd_baseline)
    a = p.parse_args()
    sys.exit(a.fn(a))


if __name__ == "__main__":
    main()
