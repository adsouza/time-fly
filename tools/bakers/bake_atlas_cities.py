# /// script
# requires-python = ">=3.12"
# dependencies = ["numpy>=2", "opencv-python-headless==4.10.0.84", "pyproj>=3.7", "pyshp==2.3.1"]
# ///
"""Bake the two historical Atlas of Urban Expansion cohorts for the 1929 stop.

Usage: uv run --script tools/bakers/bake_atlas_cities.py Blocks_and_Roads_Table_2.csv SOURCES
SOURCES contains the pinned MP4s and survey ZIPs from the Atlas historical data page.
See data/README.md for map registration, dates, resolution and limitations.
"""

import csv
import hashlib
import io
import json
import zipfile
import sys
from pathlib import Path

import cv2
import numpy as np
import shapefile
from pyproj import CRS, Transformer

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))
from timefly_bake.log import configure, traced  # noqa: E402

CSV_SHA = "0c258719f031a2d96894c2089eb2dcdf86b96db30c9bd7f3761e47779d048d9c"


def _check(path, expected):
    if hashlib.sha256(path.read_bytes()).hexdigest() != expected:
        raise ValueError(f"Unexpected Atlas source: {path}")


def _profile(row, period):
    # Keep a missing survey distinct from a measured zero percent grid.
    area, grid = row[30 + period].strip(), row[65 + period].strip()
    if not area and not grid:
        return None
    ha = float(area)
    pct = int(grid.removesuffix("%"))
    if not grid.endswith("%") or not 0 <= pct <= 100 or not 0 < ha < 25:
        raise ValueError(f"Invalid block survey for {row[0]}")
    return {"hectares": ha, "grid_percent": pct}


def _verify_registration(spec, path, final):
    # Check the frozen affine fit against the authors' georeferenced last epoch.
    # Using a frozen fit keeps the historical grid independent of optimizer versions.
    _check(path, spec["survey_sha256"])
    with zipfile.ZipFile(path) as archive:
        key = next(k for k in archive.namelist() if k.endswith("/urban_edge_t3.shp"))
        if CRS(archive.read(key[:-3] + "prj").decode()).to_epsg() != spec["epsg"]:
            raise ValueError(f"Unexpected coordinate system for {path}")
        reader = shapefile.Reader(shp=io.BytesIO(archive.read(key)))
    survey = np.zeros_like(final, dtype=np.uint8)
    for polygon in reader.iterShapes():
        offsets = (
            (np.array(polygon.points) - spec["center"]) * [1, -1] / spec["resolution"]
        )
        pixels = np.einsum("ij,kj->ki", spec["affine"], offsets) + spec["pixel"]
        rings = np.split(np.rint(pixels).astype(np.int32), list(polygon.parts)[1:])
        cv2.fillPoly(survey, rings, 255)

    def blur(a):
        return cv2.GaussianBlur(a, (9, 9), 0)

    score = cv2.computeECC(blur(survey), blur(final.astype(np.uint8) * 255))
    print(f"{spec['city']} registration {score:.4f}")
    if not np.isfinite(score) or score < 0.9:
        raise ValueError(f"Insufficient overlap for {path}")


def _cohorts(spec, folder):
    path = folder / (spec["animation"] + ".mp4")
    _check(path, spec["animation_sha256"])
    video = cv2.VideoCapture(str(path))
    masks = []
    try:
        for index in spec["frames"]:
            video.set(cv2.CAP_PROP_POS_FRAMES, index)
            ok, frame = video.read()
            if not ok or frame.shape != (1080, 1920, 3):
                raise ValueError(f"Bad frame {index} in {path}")
            # Coloured urban extent on a neutral background. Omit the legend and captions.
            mask = np.ptp(frame, axis=2) > 27
            mask[:, :365] = False
            mask[:190, 1500:] = False
            masks.append(mask)
    finally:
        video.release()
    _verify_registration(spec, folder / spec["survey"], masks[2])
    return np.where(masks[1], np.where(masks[0], 2, 1), 0).astype(np.uint8)


def _grid(spec, mask):
    # Same spherical tangent frame (east, south in metres) as RegionFrame.
    lat, lon = spec["at"]
    local = f"+proj=aeqd +lat_0={lat} +lon_0={lon} +R=6371000 +units=m"
    ll = Transformer.from_crs(local, 4326, always_xy=True)
    utm = Transformer.from_crs(4326, spec["epsg"], always_xy=True)
    # Sample four subcells per hectare. Aggregate before thresholding for large cities.
    axis = np.arange(-24975, 25000, 50)
    east, north = utm.transform(*ll.transform(*np.meshgrid(axis, -axis)))
    x = (east - spec["center"][0]) / spec["resolution"]
    y = (spec["center"][1] - north) / spec["resolution"]
    u, v = [
        np.rint(a * x + b * y + shift).astype(int)
        for (a, b), shift in zip(spec["affine"], spec["pixel"], strict=True)
    ]
    valid = (u >= 0) & (v >= 0) & (u < mask.shape[1]) & (v < mask.shape[0])
    samples = np.zeros_like(x, dtype=np.uint8)
    samples[valid] = mask[v[valid], u[valid]]
    if np.any(samples[[0, -1], :]) or np.any(samples[:, [0, -1]]):
        raise ValueError(f"Clipped extent for {spec['city']}")
    for factor in range(1, 6):
        step = 2 * factor
        size = (500 + step - 1) // step
        tiles = np.pad(samples, size * step - 500).reshape(
            size * 2, step, size * 2, step
        )
        built = (tiles > 0).sum(axis=(1, 3))
        old = (tiles == 2).sum(axis=(1, 3))
        cells = np.where(built * 2 >= step**2, np.where(old * 2 >= built, 2, 1), 0)
        if np.count_nonzero(cells) <= 10_000:
            break
    else:
        raise ValueError(f"Too many built cells in {spec['city']}")
    if not np.any(cells):
        raise ValueError(f"No built cells in {spec['city']}")
    j, i = np.nonzero(cells)
    half = int(max(abs(j - size + 0.5).max(), abs(i - size + 0.5).max()) + 0.5)
    cells = cells[size - half : size + half, size - half : size + half]
    if not all(np.any(cells == v) for v in (1, 2)):
        raise ValueError(f"Missing cohort in {spec['city']}")
    runs = []
    for row, values in enumerate(cells):
        for v in (1, 2):
            changes = np.flatnonzero(np.diff(np.r_[False, values == v, False]))
            for start, end in changes.reshape(-1, 2).tolist():
                runs.append([row, start, end, v])
    return {"cell_m": 100 * factor, "half": half, "runs": runs}


@traced
def main(table, sources):
    _check(table, CSV_SHA)
    with table.open(encoding="utf-8-sig", newline="") as f:
        rows = {r[0]: r for r in csv.reader(f) if r and r[0]}
    output = []
    for spec in json.loads(Path(__file__).with_name("atlas_maps.json").read_text()):
        row = rows[spec["csv"]]
        if (
            [int(row[i]) for i in (6, 8, 14)] != spec["years"]
            or not 1925 <= int(row[8]) <= 1929
            or spec["score"] < 0.9
        ):
            raise ValueError(f"Unverified dates or alignment for {row[0]}")
        mask = _cohorts(spec, sources)
        output.append(
            dict(
                name=spec["city"],
                at=spec["at"],
                years=spec["years"][:2],
                blocks=[_profile(row, i) for i in range(2)],
                **_grid(spec, mask),
            )
        )
    path = ROOT / "data/culture/cities/atlas_1929.json"
    path.write_text(
        "[\n"
        + ",\n".join(json.dumps(r, separators=(",", ":")) for r in output)
        + "\n]\n"
    )


if __name__ == "__main__":
    configure(None)
    main(Path(sys.argv[1]), Path(sys.argv[2]))
