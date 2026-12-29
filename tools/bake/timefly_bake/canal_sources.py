"""Per-survey sources and the atomic canal catalogue published to the game."""
import json
import struct
from numbers import Real
from pathlib import Path
from tempfile import NamedTemporaryFile

from .log import traced

ROOT = Path(__file__).resolve().parents[3]
SOURCES = ROOT / "data/landmarks/canal_sources"
BUNDLE = ROOT / "crates/timefly/assets/landmarks/canals.tfc2"
# Preserve the published order of courses, including Venice's two independent surveys.
SURVEYS = ("grand", "panama", "venice", "suez", "amsterdam", "venice-rii", "rideau", "chicago", "thonburi", "kronverk", "suzhou", "cairo", "alexandria", "damascus", "beijing", "hanoi", "xian", "ur", "uruk", "babylon", "nineveh", "thebes", "osaka", "bruges", "wuzhen", "nanxun", "damnoen", "xochimilco", "kerala", "tigre", "ireland")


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
    data = survey_bytes(source(survey), courses, reaches)
    _atomic(SOURCES / f"{survey}.json", data)


def _coordinate(value, limit, rid):
    if isinstance(value, bool) or not isinstance(value, Real) or not -limit <= value <= limit:
        raise ValueError(f"{rid}: invalid coordinate {value!r}")
    return round(value * 1e6)


@traced
def survey_bytes(original, courses, reaches=None):
    """Convert degree coordinates to the catalogue format without modifying the input."""
    canal = dict(original["canal"])
    if reaches is not None:
        canal["reaches"] = reaches
    encoded = [
        [rid, [[_coordinate(lat, 90, rid), _coordinate(lon, 180, rid)] for lat, lon in points]]
        for rid, points in courses
    ]
    fragment = dict(original, canal=canal, courses=encoded)
    _validate(fragment)
    return _source_bytes(fragment)


def _source_bytes(fragment):
    # One line per course, with the historical metadata still readable for hand editing.
    canal = json.dumps(fragment["canal"], ensure_ascii=False, indent=2, allow_nan=False)
    lines = [json.dumps(c, separators=(",", ":")) for c in fragment["courses"]]
    return ('{\n"canal": ' + canal + ',\n"courses": [\n' + ',\n'.join(lines) + '\n]}\n').encode()


def _validate_reach(reach):
    """Catch invalid stage histories and dimensions before replacing a survey."""
    rid = reach["id"]
    if not isinstance(rid, str) or not 1 <= len(rid.encode()) <= 255:
        raise ValueError(f"invalid TFC1 reach ID {rid!r}")
    if not reach.get("stages"):
        raise ValueError(f"{rid}: missing stages")
    previous = None
    sizes = [reach.get("width_m"), reach.get("depth_m")]
    for stage in reach["stages"]:
        year = stage.get("from")
        if type(year) is not int or year == 0 or (previous is not None and year <= previous):
            raise ValueError(f"{rid}: invalid or out-of-order stage year {year!r}")
        previous = year
        if stage.get("state") not in ("water", "dry", "gone"):
            raise ValueError(f"{rid}: unknown state in {year}")
        sources = stage.get("sources")
        if not isinstance(sources, list) or not sources or not all(isinstance(s, str) and s.strip() for s in sources):
            raise ValueError(f"{rid}: missing sources in {year}")
        if stage.get("width_m") is not None:
            sizes.append(stage["width_m"])
    if any(type(v) not in (int, float) or not 0 < v < 1000 for v in sizes):
        raise ValueError(f"{rid}: invalid width or depth")
    level = reach.get("level_m")
    if level is not None and (type(level) not in (int, float) or not -500 <= level <= 5000):
        raise ValueError(f"{rid}: invalid level")


def _validate(fragment):
    reaches = fragment["canal"]["reaches"]
    for reach in reaches:
        _validate_reach(reach)
    ids = [r["id"] for r in reaches]
    courses = [rid for rid, _ in fragment["courses"]]
    if sorted(ids) != sorted(courses) or len(set(ids)) != len(ids):
        raise ValueError("course IDs must match the unique reach IDs in each survey")
    for rid, points in fragment["courses"]:
        if len(points) < 2 or not all(
            type(a) is int and type(b) is int and -90000000 <= a <= 90000000 and -180000000 <= b <= 180000000
            for a, b in points
        ):
            raise ValueError(f"invalid course for {rid}")


@traced
def assemble():
    return catalogue_bytes([source(survey) for survey in SURVEYS])


@traced
def catalogue_bytes(fragments):
    """Assemble in survey order, keeping distinct surveys of the same canal together."""
    canals, courses = {}, {}
    for fragment in fragments:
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
    metadata = json.dumps(dict(version=1, canals=list(canals.values())), ensure_ascii=False, indent=2, allow_nan=False).encode()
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
