"""Avoid pyshp's unowned temporary copies when reading continental shapefiles."""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[4] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


from io import BytesIO
from zipfile import ZipFile
import shapefile


@traced
def river_reader(path):
    with ZipFile(path) as archive:
        parts = {
            suffix: BytesIO(
                archive.read(
                    next(
                        name
                        for name in archive.namelist()
                        if name.endswith("." + suffix)
                    )
                )
            )
            for suffix in ("dbf", "shx", "shp")
        }
    return shapefile.Reader(**parts)
