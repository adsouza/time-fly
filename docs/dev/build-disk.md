# Build disk hygiene

## Why

Bevy builds are huge. Every profile (debug, release), target triple (wasm32) and
feature combination keeps its own full copy of every dependency in `target/`, and
cargo never removes stale artifacts. On a laptop with a few GB free this fills the disk.

## Profile choices (root `Cargo.toml`)

- `dev`: `opt-level = 1`, `debug = false` for workspace crates, plus `codegen-units = 64` for
  the three largest (`timefly`, `timefly_core`, `timefly_landmarks`). DWARF line tables add
  ~550 MB of `__debug_str` to `libtimefly.rlib` from Bevy generics; pass
  `CARGO_PROFILE_DEV_DEBUG=line-tables-only` when line-level stack traces are needed.
- `dev` dependencies: `opt-level = 3`, `debug = false` (no debuginfo for third-party code,
  the largest single saving).
- `release` is the everyday optimized native build. It keeps line tables for crash reports
  (the Mac download never has them, manual Linux packages only on request) and uses Cargo's
  default 16 codegen units without cross-crate LTO.
- `dist` inherits `release` and enables thin LTO (keeping the default 16 codegen units so huge
  crates aren't compiled as a single monolithic LLVM module) for tagged Linux packages.
- `web-release` inherits `dist`, disables debug info, strips the wasm, sets `codegen-units = 1`,
  and compiles dependencies plus the one-shot procedural model/score crates (`timefly_landmarks`,
  `timefly_wildlife`, `timefly_railways`, `timefly_score`) at `opt-level = "s"` to stay well
  under GitHub Pages' 100 MB per-file limit.
- `ci-test` inherits `dev` and builds dependencies at optimization level 0 to reduce CI compile time.
- `real-data` inherits `dev` and optimizes both the core simulation and its dependencies at level 3
  for the CPU-intensive real-bake tests. CI builds only `timefly_core` with this profile.

## The guard

`tools/dev/target-guard.sh` keeps `<repo>/target` (or Cargo's configured `target-dir`, including
a parent `.cargo/config.toml` shared by git worktrees, or `CARGO_TARGET_DIR`) under a budget and
watches free disk space. It only ever deletes inside that directory (refuses if it is a symlink or
missing, never follows symlinks inside it). It never deletes anything outside `target/`.

| Variable | Default | Meaning |
|---|---|---|
| `TIMEFLY_TARGET_BUDGET_MB` | 15360 | max size of `target/` |
| `TIMEFLY_MIN_FREE_MB` | 5120 | min free space on the disk |
| `TIMEFLY_WARN_FREE_MB` | 10240 | warn Claude after any Bash command when free space is below this |
| `TIMEFLY_XCTRACE_MIN_FREE_MB` | 10240 | block `xctrace record` when free space is below this |

If both limits hold it does nothing. Otherwise it prunes, re-measuring after each step:

1. incremental-compilation sessions not modified in 2 h (`INCR_STALE_MIN=120`);
1b. excess workspace-crate build hashes (`target/*/build/timefly*/<hash>`), keeping the 2 most
   recent hashes per crate (`KEEP_WORKSPACE_HASHES=2`) and any hash touched in the last 30 min
   (`WORKSPACE_FRESH_MIN=30`), leaving third-party crates (Bevy, glam, etc.) untouched;
2. `cargo sweep --time 2`, if `cargo-sweep` is installed;
3. whole build dirs (`release`, `wasm32-unknown-unknown`, `scratch-*`, ...) not modified in
   24 h, oldest first, never the most recently modified one;
4. last resort, only if free space is still below the minimum: whole build dirs, fresh or not,
   one at a time in the order `release`, `<triple>/` dirs, `scratch-*`, any others, `debug`
   last, stopping as soon as free space is back above the minimum. Only if every dir has to go
   does `target/` end up empty (the same as `cargo clean`; the guard no longer runs it).
   It also stops if a deletion raised free space by less than half the dir's size: the space is
   not being returned, usually because of APFS local snapshots or a process holding the files
   open, and deleting more builds would not help. The report says so; check with
   `tmutil listlocalsnapshots /` and `lsof +L1`. A dir that can't be deleted (permissions) is
   reported as such and the next one is tried.

All pruning steps (1–4) are skipped while a `cargo` or `rustc` process is running. Steps 1-4 run under a
lock, the directory `target/.guard-lock`, so overlapping hook runs don't prune at once. A run
that finds the lock held skips pruning (the hook still warns about low free space). A lock older
than 10 minutes is a leftover from a killed run and is taken over: renamed away, then re-checked
(a run that loses that race skips pruning). This is best effort: with a stale lock present, three
runs overlapping within microseconds can still let two of them prune at once. If the lock can't be created
and none exists (a full disk), the guard prunes without it. If free space is short
of the minimum by more than all of `target/` holds, deleting builds would not fix it: the guard
deletes nothing for free space (steps 1-3 still run for the budget) and instead lists the likely
culprits outside `target/` (below).

### Hooks

`.claude/settings.json` registers three hooks on `Bash`:

- `PostToolUse` and `PostToolUseFailure`: `target-guard.sh --hook`, after every command. A
  command that exits non-zero fires `PostToolUseFailure` instead of `PostToolUse`, so both are
  needed; the hook answers under whichever event called it. It never blocks.
  - **Free space:** one `df` call and nothing else; if free space is at least
    `TIMEFLY_WARN_FREE_MB` it exits silently. Below it, it tells Claude the free space (plus the
    size of `target/`, but only after cargo commands, to avoid a `du`), and the largest
    regular files (500 MB or more, at most 5) directly in `$TMPDIR`, where xctrace leaves its raw
    `instruments*.ktrace`. It deletes none of them: the owner must approve deleting anything
    outside `target/`.
  - **Pruning** (the steps above) runs only when the command actually runs cargo: as a command
    at the start or after `&&`, `||`, `;`, `|`, `(`, `$(` or a newline, optionally behind
    `VAR=value` assignments, `env`, `time`, `nice`, `command`, `nohup`, `exec`, `sudo`,
    `timeout <duration>` or `direnv exec <dir>`, or as a path ending in `/cargo`. Commands nested
    in `bash`/`sh`/`zsh -c '…'` and in double-quoted `"$(…)"` count too. Mentions such as `pgrep -fl 'cargo|rustc'`, `grep cargo`,
    `ls ~/.cargo/bin` or `echo "run cargo test"` do not count. It reports to Claude Code only when
    it pruned, limits are still exceeded, or free space is low.
- `PreToolUse`: `target-guard.sh --pre-hook`, before every command. It denies `xctrace record`
  (also by path, through `xcrun`, behind the same prefixes as above, including `nohup … &` and
  `timeout 60 …`, whose kill is what leaves the .ktrace behind, and nested in `bash -c '…'` or
  `"$(…)"`) without `--time-limit`, and any `xctrace record` while free space is under
  `TIMEFLY_XCTRACE_MIN_FREE_MB`; the reason says why and how to proceed. Mentions (`grep`, `rg`,
  `echo`, `git log --grep`), `xctrace list` and `xcrun simctl` are allowed. It allows everything
  else, and allows everything if the input can't be parsed or neither `jq` nor `python3` is
  available. Heredoc bodies (`<<EOF`, `<<'EOF'`, `<<"EOF"`, `<<-EOF`, also inside `"$(cat <<'EOF' …)"`,
  the usual commit/PR message form) are text, not commands, for both hooks.

```sh
tools/dev/target-guard.sh --status   # sizes and limits, deletes nothing
tools/dev/target-guard.sh            # prune now, with a report
tools/dev/test-target-guard.sh       # self-test of the guard
```

### Worktrees and scheduled cleanup

Git worktrees sharing the main checkout's `target-dir` via a parent `.cargo/config.toml` should set
`incremental = false` under `[build]` in that parent config so short-lived worktrees do not leave
incremental caches behind (while the main checkout keeps incremental builds enabled). On 16 GB
machines, also cap `jobs` (e.g., `jobs = 3` or `4`) under `[build]` in `~/.cargo/config.toml` (which caps both
concurrent `rustc` processes and parallel LLVM codegen/ThinLTO threads inside each `rustc`).

On macOS, Claude hooks alone do not cover Antigravity worktrees or manual shells; an hourly
`launchd` agent (`~/Library/LaunchAgents/io.github.adsouza.timefly-target-guard.plist`) runs
`tools/dev/target-guard.sh` with `TIMEFLY_GUARD_ROOT=/Users/adsouza/Code/time-fly` and `PATH`
including `/opt/homebrew/bin` (so `cargo-sweep` is found) so stale workspace hashes, incremental
sessions, and old build artifacts stay pruned automatically whenever no build is running.

### Incidents behind the current rules (2026-11-24)

- **xctrace filled the Mac.** `xctrace record` streams its raw trace to
  `$TMPDIR/instruments<random>.ktrace`, not to `--output`. Two aborted recordings left 3.4 + 4.3 GB
  there and the disk hit ENOSPC. The guard only ran after cargo commands and only looked inside
  `target/`. Hence the free-space warning after every command and the xctrace block. For GPU
  cost, prefer sampling `ioreg -c IOAccelerator` ("Device Utilization %", see
  `docs/testing/region-m2/performance.md`); if you do record, pass `--time-limit` and check
  `df -h` first.
- **A mention of cargo wiped every build.** With 3.8 GiB free, `pgrep -fl 'cargo|rustc'` matched
  the old `*cargo*` filter and the last resort ran a full `cargo clean` (10.6 GB: debug 5.8,
  release 4.8), when deleting `target/release` alone would have restored the 5 GB minimum. Hence
  the cargo-invocation check and the proportional last resort.

## Rule for development

Never build feature-combination or profile variants into the main target dirs ad hoc.
Use `CARGO_TARGET_DIR=target/scratch-<name>` and delete it when done. Verify wasm with
`cargo check --target wasm32-unknown-unknown` except in the web end-to-end checks.

Optional, for finer pruning: `cargo install cargo-sweep` (the guard uses it when present).

## Toolchain

The project uses one toolchain: rustup's `1.100.0` (`rust-toolchain.toml`; it includes the
`wasm32-unknown-unknown` std). Homebrew's standalone `cargo`/`rustc` may be the same release, but
its version string ends in "(Homebrew)", so cargo fingerprints it as a different compiler:
alternating between the two rebuilds everything and leaves duplicate artifacts in `target/`.

rustup's proxies live in the keg-only `/opt/homebrew/opt/rustup/bin`, which is not on `PATH`.
Run every cargo command for this project with it first:

```sh
PATH="/opt/homebrew/opt/rustup/bin:$PATH" cargo build -p timefly
```

`target-guard.sh` does this itself. To make it the default in this directory, add
`PATH_add /opt/homebrew/opt/rustup/bin` to your (git-ignored) direnv `.envrc`.
Check with `cargo -vV` (no "(Homebrew)") and `rustc --print sysroot` (inside `~/.rustup/toolchains/1.100.0-*`).

To move to a new Rust release, run `cargo clean` first, then change `channel` in
`rust-toolchain.toml`. A new compiler invalidates every artifact, and the old ones would stay in
`target/` next to the new. CI's caches rebuild once, cold.
