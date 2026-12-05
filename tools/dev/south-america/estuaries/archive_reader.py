"""Avoid pyshp's unowned temporary copies when reading continental shapefiles."""

from io import BytesIO
from zipfile import ZipFile
import shapefile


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
