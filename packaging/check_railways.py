"""Check the complete railway directory before shipping Linux or Pages assets."""

import hashlib
import struct
import sys
from pathlib import Path

_BAKE = str(Path(__file__).resolve().parents[1] / "tools" / "bake")
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)
from timefly_bake.log import configure, traced


# Hash the filename and binary digest of each canonical tile in filename order.
DIGEST = "5c31640c5f328a5671297e555086ae2111f463ebc69f884502da378216efb14b"


@traced
def check(root: Path) -> None:
    index = (root / "index.bin").read_bytes()
    if len(index) != 72 * 36 or not any(index) or max(index) > 1:
        raise ValueError("invalid railway tile index")
    expected = {root / f"{i}.rail" for i, used in enumerate(index) if used}
    mismatch = expected.symmetric_difference(root.glob("*.rail"))
    if mismatch:
        raise ValueError(f"missing or unexpected railway tiles: {mismatch}")
    header = struct.Struct("<2501I")
    digest = hashlib.sha256()
    for path in sorted(expected):
        digest.update(path.name.encode())
        digest.update(hashlib.sha256(path.read_bytes()).digest())
        with path.open("rb") as f:
            offsets = header.unpack(f.read(header.size))
        if (
            offsets[0] != 0
            or offsets[-1] + header.size != path.stat().st_size
            or any(b < a or b % 12 for a, b in zip(offsets, offsets[1:]))
        ):
            raise ValueError(f"invalid railway cell offsets in {path}")
    if digest.hexdigest() != DIGEST:
        raise ValueError(f"unexpected railway data: {digest.hexdigest()}")
    print(f"Validated {len(expected)} railway tiles")


if __name__ == "__main__":
    configure(None)
    check(Path(sys.argv[1]))
