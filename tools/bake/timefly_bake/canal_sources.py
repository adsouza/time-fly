"""Per-survey sources and the atomic canal catalogue published to the game."""
import json
import struct
from pathlib import Path
from tempfile import NamedTemporaryFile

from .log import traced

ROOT = Path(__file__).resolve().parents[3]
SOURCES = ROOT / "data/landmarks/canal_sources"
BUNDLE = ROOT / "crates/timefly/assets/landmarks/canals.tfc2"
# Preserve the published order of courses, including Venice's two independent surveys.
SURVEYS = ("grand", "panama", "venice", "suez", "amsterdam", "venice-rii", "rideau", "chicago", "thonburi", "kronverk", "suzhou", "cairo", "alexandria", "damascus", "beijing", "hanoi", "xian", "ur", "uruk", "babylon", "nineveh", "thebes")


def _atomic(path, data):
    with NamedTemporaryFile(dir=path.parent, delete=False) as f:
        temporary = Path(f.name)
    try:
        temporary.write_bytes(data)
        temporary.chmod(0o644)
        temporary.replace(path)
    finally:
        temporary.unlink(missing_ok=True)


@traced
def source(survey):
    return json.loads((SOURCES / f"{survey}.json").read_text())


@traced
def update(survey, courses, reaches=None):
    """Replace one survey's coordinates and metadata together."""
    fragment = source(survey)
    if reaches is not None:
        fragment["canal"]["reaches"] = reaches
    fragment["courses"] = [
        [rid, [[round(lat * 1e6), round(lon * 1e6)] for lat, lon in points]]
        for rid, points in courses
    ]
    _validate(fragment)
    _atomic(SOURCES / f"{survey}.json", _source_bytes(fragment))


def _source_bytes(fragment):
    # One line per course, with the historical metadata still readable for hand editing.
    canal = json.dumps(fragment["canal"], ensure_ascii=False, indent=2)
    lines = [json.dumps(c, separators=(",", ":")) for c in fragment["courses"]]
    return ('{\n"canal": ' + canal + ',\n"courses": [\n' + ',\n'.join(lines) + '\n]}\n').encode()


def _validate(fragment):
    ids = [r["id"] for r in fragment["canal"]["reaches"]]
    courses = [rid for rid, _ in fragment["courses"]]
    if sorted(ids) != sorted(courses) or len(set(ids)) != len(ids):
        raise ValueError("course IDs must match the unique reach IDs in each survey")
    for rid, points in fragment["courses"]:
        if len(points) < 2 or not all(-90000000 <= a <= 90000000 and -180000000 <= b <= 180000000 for a, b in points):
            raise ValueError(f"invalid course for {rid}")


@traced
def assemble():
    canals, courses = {}, {}
    for survey in SURVEYS:
        fragment = source(survey)
        _validate(fragment)
        metadata = dict(fragment["canal"])
        reaches = metadata.pop("reaches")
        canal = canals.setdefault(metadata["id"], dict(metadata, reaches=[]))
        if metadata != {k: v for k, v in canal.items() if k != "reaches"}:
            raise ValueError(f"inconsistent metadata for {canal['id']}")
        canal["reaches"].extend(reaches)
        for rid, points in fragment["courses"]:
            if rid in courses:
                raise ValueError(f"duplicate course {rid}")
            courses[rid] = points
    metadata = json.dumps(dict(version=1, canals=list(canals.values())), ensure_ascii=False, indent=2).encode()
    binary = bytearray(b"TFC1") + struct.pack("<I", len(courses))
    for rid, points in courses.items():
        name = rid.encode()
        binary.extend(struct.pack("<B", len(name)) + name + struct.pack("<I", len(points)))
        for point in points:
            binary.extend(struct.pack("<ii", *point))
    return b"TFC2" + struct.pack("<I", len(metadata)) + metadata + binary


if __name__ == "__main__":
    import sys
    data = assemble()
    if sys.argv[1:] == ["--check"]:
        if data != BUNDLE.read_bytes():
            sys.exit("regenerate canals.tfc2 from its survey sources")
    elif sys.argv[1:]:
        sys.exit("usage: python -m timefly_bake.canal_sources [--check]")
    else:
        _atomic(BUNDLE, data)
