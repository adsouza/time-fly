"""ETOPO 2022 (60 arc-second, surface) loader: netCDF or GeoTIFF to an elevation grid on the node
lattice.

CI reads the GeoTIFF ``ETOPO_2022_v1_60s_N90W180_surface.tif`` from NOAA's plain file server
(the THREDDS server that serves the netCDF was down for hours on 2026-12-17). Both hold the same
float32 surface on a 10800 x 21600 grid of cell centres: the GeoTIFF north to south from its
corner at (90 N, 180 W) with pixel-is-area cells, the netCDF south to north. The netCDF
``ETOPO_2022_v1_60s_N90W180_surface.nc`` holds ``z`` (m, ``lat`` x ``lon``). Its axes are cell
centres (first latitude -89.99167, i.e. half a step in from the pole, and ``node_offset = 1``),
so the loader averages onto the node lattice the tiles use
(:func:`timefly_bake.tiles.cell_to_node_mean`) and logs that it did. A node-registered file
(axes starting on the pole and the antimeridian) is accepted as is.
"""

from __future__ import annotations

import logging
from pathlib import Path

import netCDF4
import numpy as np
import tifffile

from timefly_bake import tiles
from timefly_bake.log import traced

_log = logging.getLogger(__name__)
_AXIS_TOL_DEG = 1e-6
_STEP_DEG = 1.0 / tiles.PER_DEG


@traced
def load(path) -> np.ndarray:
    """Elevation in metres as float32 on the node lattice, south to north, shape
    ``(180 * 60 + 1, 360 * 60)`` (the 180 E column is the -180 column)."""
    path = Path(path)
    if path.suffix.lower() in (".tif", ".tiff"):
        return tiles.cell_to_node_mean(_read_geotiff(path))
    with netCDF4.Dataset(path) as ds:
        for name in ("z", "lat", "lon"):
            if name not in ds.variables:
                raise ValueError(f"{path.name}: no '{name}' variable")
        lat = np.asarray(ds.variables["lat"][:], dtype=np.float64)
        lon = np.asarray(ds.variables["lon"][:], dtype=np.float64)
        var = ds.variables["z"]
        if var.dimensions != ("lat", "lon"):
            raise ValueError(f"{path.name}: 'z' has dimensions {var.dimensions}")
        var.set_auto_mask(True)
        z = np.ma.filled(var[:].astype(np.float32), np.nan)
    if not (np.all(np.diff(lat) > 0) and np.all(np.diff(lon) > 0)):
        raise ValueError(f"{path.name}: lat and lon must ascend")
    if z.shape != (lat.size, lon.size) or lat.size != 180 * tiles.PER_DEG:
        raise ValueError(f"{path.name}: grid {z.shape} is not 60 arc-second global")
    if lon.size != 360 * tiles.PER_DEG:
        raise ValueError(f"{path.name}: grid {z.shape} is not 60 arc-second global")
    bad = int(np.count_nonzero(~np.isfinite(z)))
    if bad:
        raise ValueError(f"{path.name}: {bad} missing or non-finite elevation samples")
    steps = np.concatenate([np.diff(lat), np.diff(lon)])
    if np.abs(steps - _STEP_DEG).max() > _AXIS_TOL_DEG:
        raise ValueError(f"{path.name}: axes are not spaced 1/60 degree")
    if abs(lat[0] + 90.0 - _STEP_DEG / 2) < _AXIS_TOL_DEG and abs(
        lon[0] + 180.0 - _STEP_DEG / 2
    ) < _AXIS_TOL_DEG:
        _log.info(
            "%s is cell-registered (lat %.5f..%.5f, lon %.5f..%.5f): averaging the four cells "
            "around each node onto the node lattice",
            path.name,
            lat[0],
            lat[-1],
            lon[0],
            lon[-1],
        )
        return tiles.cell_to_node_mean(z)
    raise ValueError(
        f"{path.name}: unsupported registration (lat starts {lat[0]!r}, lon starts {lon[0]!r}); "
        "expected cell centres half a step from -90 and -180"
    )


# GeoTIFF keys: GTRasterTypeGeoKey (1025) RasterPixelIsArea (1), GeographicTypeGeoKey (2048) WGS 84.
_PIXEL_IS_AREA = 1
_WGS84 = 4326


@traced
def _read_geotiff(path: Path) -> np.ndarray:
    """The GeoTIFF's surface as float32 cells, south to north (the netCDF's order), after checking
    that it is the global 60 arc-second cell grid with its corner at (90 N, 180 W)."""
    with tifffile.TiffFile(path) as tif:
        page = tif.pages[0]
        tags = page.tags
        for name in ("ModelPixelScaleTag", "ModelTiepointTag", "GeoKeyDirectoryTag"):
            if name not in tags:
                raise ValueError(f"{path.name}: no {name}")
        scale = tags["ModelPixelScaleTag"].value
        tie = tags["ModelTiepointTag"].value
        keys = tags["GeoKeyDirectoryTag"].value
        nodata = tags["GDAL_NODATA"].value if "GDAL_NODATA" in tags else None
        z = page.asarray()
    geokeys = {keys[i]: keys[i + 3] for i in range(4, 4 + 4 * keys[3], 4) if keys[i + 1] == 0}
    if z.dtype != np.float32 or z.shape != (180 * tiles.PER_DEG, 360 * tiles.PER_DEG):
        raise ValueError(f"{path.name}: grid {z.shape} {z.dtype} is not 60 arc-second float32")
    if max(abs(scale[0] - _STEP_DEG), abs(scale[1] - _STEP_DEG)) > _AXIS_TOL_DEG:
        raise ValueError(f"{path.name}: pixels are not 1/60 degree")
    if (
        tuple(tie[:2]) != (0.0, 0.0)
        or abs(tie[3] + 180.0) > _AXIS_TOL_DEG
        or abs(tie[4] - 90.0) > _AXIS_TOL_DEG
    ):
        raise ValueError(f"{path.name}: tie point {tie} is not the corner at (90 N, 180 W)")
    if geokeys.get(1025) != _PIXEL_IS_AREA or geokeys.get(2048) != _WGS84:
        raise ValueError(f"{path.name}: not pixel-is-area WGS 84 cells")
    if nodata is not None:
        z = np.where(z == np.float32(float(nodata)), np.float32(np.nan), z)
    bad = int(np.count_nonzero(~np.isfinite(z)))
    if bad:
        raise ValueError(f"{path.name}: {bad} missing or non-finite elevation samples")
    _log.info(
        "%s is a cell-registered GeoTIFF: flipping to south-to-north and averaging the four cells "
        "around each node onto the node lattice",
        path.name,
    )
    return np.ascontiguousarray(z[::-1])
