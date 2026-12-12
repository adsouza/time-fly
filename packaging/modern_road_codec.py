"""Lossless present-day road frames. Each frame resets the coordinate deltas."""

import struct

HEADER = struct.Struct("<Qd5B")
POINT = struct.Struct("<ii")
MAGIC = b"MR1"


def _planes(data, size):
    return b"".join(data[i::size] for i in range(size))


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


def decode(data):
    if not data.startswith(MAGIC) or len(data) < 4 or not 1 <= data[3] <= 128:
        raise ValueError("invalid modern road frame")
    split = 4 + data[3] * HEADER.size
    if len(data) < split:
        raise ValueError("incomplete road headers")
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
