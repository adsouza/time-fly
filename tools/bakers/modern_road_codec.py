"""Lossless present-day road frames. Each frame resets the coordinate deltas."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import struct

HEADER = struct.Struct("<Qd5B")
POINT = struct.Struct("<ii")
MAGIC = b"MR1"


def _planes(data, size):
    return b"".join(data[i::size] for i in range(size))


@traced
def encode(rows):
    if not 1 <= len(rows) <= 128:
        raise ValueError("invalid modern road count")
    headers = bytearray()
    points = bytearray()
    x = y = 0
    for key, start, end, width, surface, crossing, uncertain, path, coords in rows:
        if (start, end) != (2026, 2027) or not 2 <= len(coords) <= 32:
            raise ValueError("invalid modern road interval or point count")
        headers.extend(
            HEADER.pack(key, width, surface, crossing, uncertain, path, len(coords))
        )
        for lon, lat in coords:
            points.extend(POINT.pack(lon - x, lat - y))
            x, y = lon, lat
    return (
        MAGIC
        + bytes([len(rows)])
        + _planes(headers, HEADER.size)
        + _planes(points, POINT.size)
    )


def _records(data, record):
    n, extra = divmod(len(data), record.size)
    if extra:
        raise ValueError("incomplete road record")
    raw = bytearray(len(data))
    for i in range(record.size):
        raw[i :: record.size] = data[i * n : (i + 1) * n]
    return record.iter_unpack(raw)


@traced
def decode(data):
    data, extra = split_profiles(data)
    if not data.startswith(MAGIC) or len(data) < 4 or not 1 <= data[3] <= 128:
        raise ValueError("invalid modern road frame")
    split = 4 + data[3] * HEADER.size
    if len(data) < split:
        raise ValueError("incomplete road headers")
    if extra:
        profiles(data, extra)
    points = _records(data[split:], POINT)
    rows = []
    x = y = 0
    for *fields, n in _records(data[4:split], HEADER):
        if not 2 <= n <= 32:
            raise ValueError("invalid road point count")
        coords = []
        for _ in range(n):
            delta = next(points, None)
            if delta is None:
                raise ValueError("short road geometry")
            x += delta[0]
            y += delta[1]
            coords.append([x, y])
        rows.append([fields[0], 2026, 2027, *fields[1:], coords])
    if next(points, None) is not None:
        raise ValueError("unused road geometry")
    return rows


@traced
def with_profiles(body, extra):
    if not extra:
        return body
    return b"MR2" + struct.pack("<H", len(extra)) + extra + body[3:]


@traced
def split_profiles(data):
    if data.startswith(b"MR2"):
        if len(data) < 6:
            raise ValueError("short freeway frame")
        end = 5 + int.from_bytes(data[3:5], "little")
        if not 5 < end < len(data):
            raise ValueError("invalid freeway header")
        return MAGIC + data[end:], data[5:end]
    return data, b""


@traced
def profiles(body, extra):
    """Read the sparse MR2 directory. Rows without a profile use ordinary strips."""
    n = body[3]
    result = {}
    while extra:
        if len(extra) < 2:
            raise ValueError("incomplete freeway flags")
        index, flags = extra[:2]
        i = index & 127
        if i >= n or flags >= 128 or i in result or len(body) < 4 + n * HEADER.size:
            raise ValueError("invalid freeway row")
        count = body[4 + 20 * n + i]
        if body[4 + 19 * n + i] or body[4 + 17 * n + i] > 1:
            raise ValueError("path or tunnel in freeway profile")
        extra = extra[2:]
        if flags & 64:
            if len(extra) < 2:
                raise ValueError("incomplete freeway join")
            extra = extra[2:]
        heights = bytes(count)
        if index & 128:
            heights, extra = extra[:count], extra[count:]
        if (
            len(heights) != count
            or not 2 <= count <= 32
            or min(heights) < (flags & 7) * 32
        ):
            raise ValueError("invalid freeway heights")
        result[i] = (flags, heights)
    return result
