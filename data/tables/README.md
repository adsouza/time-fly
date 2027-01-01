# World tables in Time Fly Data

The game loads the tables in [`fetched_tables.txt`](../fetched_tables.txt) before play (the web game only those in [`globe_tables.txt`](../globe_tables.txt), and the rest behind the globe). The large ones that a script bakes are kept in [Time Fly Data](https://github.com/adsouza/time-fly-data/tree/main/tables), because Git stores a whole new copy of such a file at every bake. The small, hand-edited ones and those compiled into the game stay in this repository.

- [`packs.json`](packs.json) pins the size and SHA-256 of 27 tables (145 MB). Each is at the same path under `data/` here and under `tables/` there.
- [`records.json`](records.json) pins 14 source records (70 MB): the ledgers and tile lists that the bakes write beside their tables. The bake tests and the full packages read them. `source` is each one's path in the data repository.
- [`revision.txt`](revision.txt) is the data repository's commit for both.

Git ignores the fetched files here. From the repository root:

```sh
python3 packaging/fetch_tables.py                  # the tables
python3 packaging/fetch_tables.py --with-records   # and the source records
python3 packaging/fetch_tables.py --check          # verify only
```

`cargo run` works without this: the game downloads any table it can't find. Tests, examples and Clippy with `--all-targets` embed the tables, so their build stops and names the command when one is missing. It also stops when a local table isn't the pinned one, as after pulling a new bake. Fetch again then. Only the changed files are downloaded, and they are shared with the game's own table cache, so another checkout or worktree on the same machine copies them from there. A file that is replaced stays in that cache under its SHA-256.

## Publishing a new bake

1. Bake the table to its usual path under `data/` and run `python3 packaging/fetch_tables.py --write-pins`. Test the game with it.
2. Run `python3 packaging/fetch_tables.py --copy-to PATH_TO_TIME_FLY_DATA` to copy the newly pinned files into a checkout of the data repository. Merge them there first, with the credits in its `tables/README.md` up to date. Use a merge commit or pin the commit on its `main`, and keep older pinned commits reachable.
3. In the game PR, put that commit in `revision.txt` beside the new pins. A fresh checkout's `python3 packaging/fetch_tables.py --with-records` must succeed before the merge.

To move another table there, add it to `packs.json` and `.gitignore` and run `git rm --cached` on it.
