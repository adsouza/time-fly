"""Translate Overpass way geometry and relation members into ordered paths in degrees."""
from __future__ import annotations

from .log import traced

Point = tuple[float, float]
Line = tuple[Point, ...]


def _index(document, kind):
    elements = document.get("elements") if isinstance(document, dict) else None
    if not isinstance(elements, list):
        raise ValueError("Overpass response needs an elements list")
    result = {}
    for element in elements:
        if not isinstance(element, dict):
            raise ValueError("invalid Overpass element")
        if element.get("type") != kind:
            continue
        key = element.get("id")
        if type(key) is not int or key in result:
            raise ValueError(f"invalid or duplicate {kind} ID {key!r}")
        result[key] = element
    return result


def _point(raw, way, index):
    if isinstance(raw, dict):
        lat, lon = raw.get("lat"), raw.get("lon")
        if (type(lat) in (int, float) and -90 <= lat <= 90
                and type(lon) in (int, float) and -180 <= lon <= 180):
            return lat, lon
    raise ValueError(f"way {way}: invalid latitude or longitude at point {index}")


@traced
def way_lines(document, required) -> dict[int, Line]:
    """Read only requested ways. Extra ways in a regional export need no geometry."""
    ways = _index(document, "way")
    lines = {}
    for key in dict.fromkeys(required):
        points = ways.get(key, {}).get("geometry")
        if not isinstance(points, list) or len(points) < 2:
            raise ValueError(f"way {key}: missing or incomplete geometry")
        lines[key] = tuple(_point(p, key, i) for i, p in enumerate(points))
    return lines


@traced
def relation_lines(geometry, members, roles: dict[int, str | None]) -> dict[int, list[Line]]:
    """Join two Overpass responses by typed ID, preserving relation order and direction."""
    relations = _index(members, "relation")
    selected = {}
    for rid, role in roles.items():
        rows = relations.get(rid, {}).get("members")
        if not isinstance(rows, list):
            raise ValueError(f"relation {rid}: missing members")
        ids = []
        for row in rows:
            if not isinstance(row, dict):
                raise ValueError(f"relation {rid}: invalid member")
            if row.get("type") != "way" or (role is not None and row.get("role", "") != role):
                continue
            if type(row.get("ref")) is not int:
                raise ValueError(f"relation {rid}: invalid way reference")
            ids.append(row["ref"])
        if not ids:
            raise ValueError(f"relation {rid}: no matching ways")
        selected[rid] = ids
    ways = way_lines(geometry, (key for ids in selected.values() for key in ids))
    return {rid: [ways[key] for key in ids] for rid, ids in selected.items()}
