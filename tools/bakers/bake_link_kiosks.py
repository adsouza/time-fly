"""Bake Manhattan's LinkNYC kiosks: where each stands, since when and which make.

    python3 tools/bakers/bake_link_kiosks.py CACHE

writes `data/buildings/modern/link_kiosks.json`. CACHE is a folder of its own for the city's list
(NYC Open Data, "LinkNYC Kiosk Locations"), which is fetched when it isn't there yet.

- A row is `[latitude, longitude, year, make]`: degrees to 6 places, the year it was installed,
  and `kiosk` (the first make), `tower` (the 5G one, 32 ft tall, with screens) or `bare-tower`
  (the same without them).
- Six that the city has taken away for now, to be put back, count as standing. The four old
  payphones in the list are left out.
"""

import argparse
import json
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/bake"))

from timefly_bake.log import configure, traced  # noqa: E402

OUT = ROOT / "data/buildings/modern/link_kiosks.json"
URL = "https://data.cityofnewyork.us/resource/s4kf-3yrf.json?boro=Manhattan&$limit=5000"
MAKES = {"Link1.0": "kiosk", "Link5G_Ad": "tower", "Link5G_NonAd": "bare-tower"}
STANDING = {"Live", "Removed Pending Reinstall"}
# Manhattan with its islands: south, west, north, east (degrees).
BOX = (40.68, -74.05, 40.89, -73.90)


@traced
def fetch(path, tries=4):
    """The city's list, asked for again after a pause when the server fails."""
    for attempt in range(tries):
        try:
            with urllib.request.urlopen(URL, timeout=120) as response:
                path.write_bytes(response.read())
                return
        except (urllib.error.URLError, TimeoutError):
            if attempt == tries - 1:
                raise
            time.sleep(5 * 2**attempt)


@traced
def rows(listed):
    """The table's rows from the city's, from south to north."""
    south, west, north, east = BOX
    found = []
    for site in listed:
        make = MAKES.get(site["planned_kiosk_type"])
        if make is None or site["link_installation_status"] not in STANDING:
            continue
        lat, lon = float(site["latitude"]), float(site["longitude"])
        if not (south < lat < north and west < lon < east):
            raise ValueError(f"{site['link_site_id']} is not in Manhattan: {lat}, {lon}")
        year = int(site["link_installation"][:4])
        found.append([round(lat, 6), round(lon, 6), year, make])
    return sorted(found)


@traced
def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("cache", type=Path)
    cache = parser.parse_args().cache
    cache.mkdir(parents=True, exist_ok=True)
    configure(cache)
    listed = cache / "link_kiosks.json"
    if not listed.exists():
        fetch(listed)
    table = rows(json.loads(listed.read_text()))
    lines = ",\n".join(json.dumps(row, separators=(",", ":")) for row in table)
    OUT.write_text(f"[\n{lines}\n]\n")
    print(f"{len(table)} kiosks")


if __name__ == "__main__":
    main()
