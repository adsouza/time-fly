# /// script
# requires-python = ">=3.12"
# dependencies = ["pyarrow==27.0.0", "zstandard==0.25.0"]
# ///
"""List the highways that trucks may not use, for the game's container trucks.

Reads the restrictions of OpenStreetMap's main roads from an Overture Maps release (their public
bucket, some 10 GB of it, about 20 minutes) and keeps the ways that the modern street packs draw
as a highway or slip road. Overture keeps a release for about two months, so another run needs a
newer one. See data/trucks/README.md.

The table is each way's id as the step from the one before, in rising order: a little-endian
base-128 number whose bytes have their high bit set but for the last.
"""

import argparse
import struct
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

_HERE = str(Path(__file__).resolve().parent)
if _HERE not in sys.path:
    sys.path.insert(0, _HERE)
import modern_road_codec as codec
from timefly_bake.log import configure, traced

ROOT = Path(__file__).resolve().parents[2]
PACKS = ROOT / "crates/timefly/assets/modern-roads"
TABLE = ROOT / "data/trucks/bans.bin"
RELEASE = "2026-12-16.0"
BUCKET = "overturemaps-us-west-2/release/{}/theme=transportation/type=segment"
ROADS = ("motorway", "trunk", "primary")
# A highway's or slip road's profile, but not a trunk street's (freeway.rs).
HIGHWAY = 8 | 16


@traced
def bans(rules):
    """Whether these restrictions keep trucks off at any hour, in both directions."""
    for rule in rules or []:
        when = rule["when"] or {}
        if (
            rule["access_type"] == "denied"
            and "hgv" in (when.get("mode") or [])
            and not any(when.get(k) for k in ("during", "heading", "using"))
        ):
            return True
    return False


@traced
def ways(sources):
    """The OpenStreetMap ways a piece of road comes from ("w123@4")."""
    records = (s["record_id"] or "" for s in sources)
    return {int(r[1:].split("@")[0]) for r in records if r.startswith("w")}


@traced
def banned(source, path):
    """The banned ways of one of the release's files."""
    from pyarrow import parquet

    found = set()
    table = parquet.ParquetFile(source.open_input_file(path), pre_buffer=True)
    for k in range(table.num_row_groups):
        rows = table.read_row_group(k, columns=["class", "access_restrictions"])
        rows = rows.to_pydict()
        pairs = zip(rows["class"], rows["access_restrictions"])
        hit = [i for i, (kind, rules) in enumerate(pairs) if kind in ROADS and bans(rules)]
        if hit:
            sources = table.read_row_group(k, columns=["sources"]).take(hit)
            found.update(*map(ways, sources.to_pydict()["sources"]))
    return found


@traced
def frames(pack):
    """A street pack's frames, unpacked."""
    import zstandard

    data = pack.read_bytes()
    count = struct.unpack_from("<I", data, 4)[0]
    at = 8 + 4 * count
    for size in struct.unpack_from(f"<{count}I", data, 8):
        packed = data[at + 32 : at + size]
        yield zstandard.ZstdDecompressor().decompress(packed, max_output_size=1 << 28)
        at += size


@traced
def drawn():
    """The ways that the street packs draw as highways and slip roads."""
    found = set()
    for frame in (f for pack in sorted(PACKS.glob("*.rds")) for f in frames(pack)):
        body, extra = codec.split_profiles(frame)
        if not extra:
            continue
        profiles = codec.profiles(body, extra)
        for i, row in enumerate(codec.decode(frame)):
            if i in profiles and profiles[i][0] & HIGHWAY and row[0] % 10 == 2:
                found.add(row[0] // 10)
    return found


@traced
def packed(numbers):
    """The table of these ways."""
    out = bytearray()
    before = 0
    for number in sorted(numbers):
        step, before = number - before, number
        while step > 127:
            out.append(step & 127 | 128)
            step >>= 7
        out.append(step)
    return bytes(out)


@traced
def main():
    from pyarrow import fs

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--release", default=RELEASE)
    args = parser.parse_args()
    ours = drawn()
    source = fs.S3FileSystem(anonymous=True, region="us-west-2")
    folder = fs.FileSelector(BUCKET.format(args.release))
    files = [f.path for f in source.get_file_info(folder) if f.size]
    with ThreadPoolExecutor(10) as pool:
        found = set().union(*pool.map(lambda path: banned(source, path), files))
    TABLE.write_bytes(packed(found & ours))
    print(len(ours), "ways drawn,", len(found & ours), "of them closed to trucks")


if __name__ == "__main__":
    configure(None)
    main()
