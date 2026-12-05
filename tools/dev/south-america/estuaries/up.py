import json
import struct
import zipfile
from pathlib import Path

import numpy as np
from archive_reader import river_reader
import shapely as s

out = {}
for r in ["eu", "as", "si", "au", "af"] if Path("eurasia").exists() else ["af", "sa"]:
    file = Path.home() / f"Data/HydroRIVERS_v10_{r}_shp.zip"
    with zipfile.ZipFile(file) as archive:
        b = archive.read(next(t for t in archive.namelist() if t.endswith(".dbf")))
    n, h, w = struct.unpack_from("<IHH", b, 4)
    p = 1
    v = {}
    for j in range(32, h - 1, 32):
        key = b[j : j + 11].strip(b"\0").decode()
        wid = b[j + 16]
        if key in ["DIS_AV_CMS", "NEXT_DOWN", "HYRIV_ID"]:
            v[key] = np.ndarray(
                n, dtype="S%d" % wid, buffer=b, offset=h + p, strides=(w,)
            ).astype(float)
        p += wid
    reader = river_reader(file)
    base = int(v["HYRIV_ID"][0])
    assert np.all(v["HYRIV_ID"] == np.arange(base, base + n))
    main = {
        int(v["NEXT_DOWN"][j]): int(j)
        for j in np.argsort(v["DIS_AV_CMS"])
        if v["DIS_AV_CMS"][j] >= 20
    }
    for region, i, q, g in json.load(open("rows")):
        if r != region:
            continue
        j = i
        while j in main and s.LineString(g).length < 0.65:
            j = main[j] + base
            g = reader.shape(j - base).points[:-1] + g
        out[i] = g
json.dump(out, open("upstream", "w"))
