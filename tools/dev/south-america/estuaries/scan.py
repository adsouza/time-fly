import concurrent.futures as cf
import json
import math
import struct
import subprocess
import sys
import zipfile
from pathlib import Path

import numpy as np
from archive_reader import river_reader


def tile(x, y, z=8):
    return (
        (x + 180) / 360 * 2**z,
        (1 - math.asinh(math.tan(math.radians(y))) / math.pi) / 2 * 2**z,
    )


def get(t):
    z, x, y = t
    f = Path(f"{z}-{x}-{y}.pbf")
    if not f.exists():
        url = json.load(open("planet"))["tiles"][0].format(z=z, x=x, y=y)
        subprocess.run(
            [
                "curl",
                "-fsSL",
                "--compressed",
                "--max-time",
                "25",
                "--retry",
                "2",
                url,
                "-o",
                str(f),
            ],
            check=True,
        )


if __name__ == "__main__":
    z = int(sys.argv[1])
    pad = {8: 0.34, 9: 0.28}[z]

    if Path("eurasia").exists():
        keep = set(json.loads(Path("../terminal_ids.json").read_text()))
    rows = []
    for r in (
        ["eu", "as", "si", "au", "af"] if Path("eurasia").exists() else ["af", "sa"]
    ):
        file = Path.home() / f"Data/HydroRIVERS_v10_{r}_shp.zip"
        with zipfile.ZipFile(file) as archive:
            b = archive.read(next(t for t in archive.namelist() if t.endswith(".dbf")))
        n, h, w = struct.unpack_from("<IHH", b, 4)
        p = 1
        v = {}
        for j in range(32, h - 1, 32):
            key = b[j : j + 11].strip(b"\0").decode()
            wid = b[j + 16]
            if key in ["DIS_AV_CMS", "NEXT_DOWN", "ENDORHEIC", "HYRIV_ID"]:
                v[key] = np.ndarray(
                    n, dtype="S%d" % wid, buffer=b, offset=h + p, strides=(w,)
                ).astype(float)
            p += wid
        sel = (v["DIS_AV_CMS"] >= 20) & (v["NEXT_DOWN"] == 0) & (v["ENDORHEIC"] == 0)
        reader = river_reader(file)
        for i in np.flatnonzero(sel):
            a = reader.shapeRecord(int(i))
            if Path("eurasia").exists() and a.record.HYRIV_ID not in keep:
                continue
            rows.append([r, a.record.HYRIV_ID, a.record.DIS_AV_CMS, a.shape.points])
    json.dump(rows, open("rows", "w"))
    tiles = set()
    for r, i, q, g in rows:
        x, y = tile(*g[-1], z)
        for u in range(int(x - pad), int(x + pad) + 1):
            for v in range(int(y - pad), int(y + pad) + 1):
                tiles.add((z, u % (2**z), v))
    print(len(tiles), flush=True)
    with cf.ThreadPoolExecutor(6) as pool:
        list(pool.map(get, sorted(tiles)))
