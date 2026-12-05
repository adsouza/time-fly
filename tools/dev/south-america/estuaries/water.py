import concurrent.futures as cf
import json
import math
import subprocess
from collections import defaultdict
from pathlib import Path

import numpy as np
import rasterio
import shapely as s


def tag(x, y):
    x = math.floor(x / 3) * 3
    y = math.floor(y / 3) * 3
    return f"{'N' if y >= 0 else 'S'}{abs(y):02}{'E' if x >= 0 else 'W'}{abs(x):03}"


groups = defaultdict(list)
matches = json.load(open("matches"))
for i, opts in matches.items():
    b = max(opts, key=lambda a: a["score"])
    if i == "60443230":
        continue
    line = s.LineString(b["coords"])
    a = s.get_coordinates(line.segmentize(0.0004))
    for j, (x, y) in enumerate(a):
        groups[tag(x, y)].append((i, j, x, y))


def run(t):
    dest = Path(t + ".json")
    if dest.exists():
        return
    f = Path(t + ".tif")
    if f.exists():
        raise FileExistsError(f)
    url = f"https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/ESA_WorldCover_10m_2021_v200_{t}_Map.tif"
    try:
        subprocess.run(
            ["curl", "-fsSL", "--retry", "2", "--max-time", "120", url, "-o", str(f)],
            check=True,
        )
        with rasterio.open(f) as ds:
            data = groups[t]
            a, b, x, y = zip(*data)
            r, c = map(np.array, rasterio.transform.rowcol(ds.transform, x, y))
            v = np.zeros(len(x), np.uint8)
            for block in np.unique(r // 512):
                mask = r // 512 == block
                rr, cc = r[mask], c[mask]
                w = rasterio.windows.Window.from_slices(
                    (rr.min(), rr.max() + 1), (cc.min(), cc.max() + 1)
                )
                v[mask] = ds.read(1, window=w)[rr - rr.min(), cc - cc.min()]
            json.dump(list(zip(a, b, v.tolist())), open(dest, "w"))
            print(t, flush=True)
    except Exception as e:
        print(t, e, flush=True)
    finally:
        f.unlink(missing_ok=True)


print(len(groups), flush=True)
with cf.ThreadPoolExecutor(6) as pool:
    list(pool.map(run, groups))
