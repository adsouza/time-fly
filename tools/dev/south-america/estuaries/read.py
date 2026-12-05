import gzip
from pathlib import Path

import mapbox_vector_tile as m


def decode(f):
    b = Path(f).read_bytes()
    if b[:2] == b"\x1f\x8b":
        b = gzip.decompress(b)
    return m.decode(b, default_options={"y_coord_down": True})
