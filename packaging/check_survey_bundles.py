"""Verify staged road, building and industry bundles against the game's indexes."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import json
import struct
import sys
from pathlib import Path

DATA = Path(__file__).resolve().parents[1] / "data"
# Roads and modern buildings index whole bundles. The OHM building and industry
# indexes list individual frames (FRAMES_PER_PACK in crates/timefly_settlement/src/survey.rs).
FRAMES_PER_PACK = 32
BOUNDS = struct.Struct("<4i2d")
ZSTD_MAGIC = b"\x28\xb5\x2f\xfd"
LAYERS = (
    ("osm-buildings", "osm/history/buildings", "ohb", 1),
    ("osm-roads", "osm/history/roads", "rds", 1),
    ("historical-roads", "roads/historical", "rds", 1),
    ("modern-buildings", "buildings/modern", "ohb", 1),
    ("modern-roads", "roads/modern", "rds", 1),
    # One street detail pack per street pack (crates/timefly_core/src/settlement/city/street_detail.rs).
    ("modern-streets", "roads/modern", "sds", 1),
    ("modern-golf", "golf", "glf", 1),
    ("modern-power", "power", "pwl", 1),
    ("ohm-buildings", "landmarks/ohm", "ohb", FRAMES_PER_PACK),
    ("modern-piers", "industry/modern", "ohb", FRAMES_PER_PACK),
    ("ohm-industry", "industry/ohm", "ohb", FRAMES_PER_PACK),
    ("today-districts", "culture/districts", "tdp", 1),
)


@traced
def check_modern_buildings(path, expected_bounds):
    _bounded_pack(path, expected_bounds, b"TMB2")


def _bounded_pack(path, expected_bounds, magic):
    # The startup table indexes whole packs. Verify the numbered pack covers that exact
    # envelope so a stale pack at the right filename cannot silently hide its buildings.
    data = path.read_bytes()
    count = int.from_bytes(data[4:8], "little")
    offset = 8 + 4 * count
    if data[:4] != magic or not 1 <= count <= FRAMES_PER_PACK or offset > len(data):
        raise ValueError(f"{path}: invalid building pack header")
    lengths = struct.unpack_from(f"<{count}I", data, 8)
    if offset + sum(lengths) != len(data):
        raise ValueError(f"{path}: invalid building pack lengths")
    frames = []
    for size in lengths:
        if not data.startswith(ZSTD_MAGIC, offset + BOUNDS.size, offset + size):
            raise ValueError(f"{path}: missing Zstandard frame after building bounds")
        frames.append(BOUNDS.unpack_from(data, offset))
        offset += size
    west, south, east, north, start, end = zip(*frames)
    if [min(west), min(south), max(east), max(north), min(start), max(end)] != expected_bounds:
        raise ValueError(f"{path}: building bounds disagree with the index")


@traced
def check(assets, *, remote_osm=False, remote_modern=False, remote_historical=False):
    if remote_historical:
        for ext in ("opm", "opg"):
            if any((assets / "ohm-political").glob(f"*.{ext}")):
                raise ValueError("Unexpected local packs in remote layer ohm-political")
    for directory, index_dir, extension, per_bundle in LAYERS:
        if (remote_modern and directory.startswith("modern-")) or (
            remote_historical
            and directory in ("historical-roads", "ohm-buildings", "ohm-industry", "today-districts")
        ):
            if any((assets / directory).glob(f"*.{extension}")):
                raise ValueError(f"Unexpected local packs in remote layer {directory}")
            continue
        if remote_osm and directory in ("osm-buildings", "osm-roads"):
            continue
        index = json.loads((DATA / index_dir / "index.json").read_bytes())
        count = (len(index) + per_bundle - 1) // per_bundle
        expected = {f"{number}.{extension}" for number in range(count)}
        actual = {p.name for p in (assets / directory).glob(f"*.{extension}") if p.is_file()}
        if actual != expected:
            missing = sorted(expected - actual)
            extra = sorted(actual - expected)
            raise ValueError(f"{directory}: missing {missing}, unexpected {extra}")
        if directory in (
            "modern-buildings",
            "modern-golf",
            "modern-power",
            "osm-buildings",
            "osm-roads",
        ):
            for number, bounds in enumerate(index):
                magic = b"TMB2" if directory == "modern-buildings" else b"TRD1"
                _bounded_pack(assets / directory / f"{number}.{extension}", bounds, magic)


if __name__ == "__main__":
    check(
        Path(sys.argv[1]),
        remote_osm="--remote-osm" in sys.argv[2:],
        remote_modern="--remote-modern" in sys.argv[2:],
        remote_historical="--remote-historical" in sys.argv[2:],
    )
