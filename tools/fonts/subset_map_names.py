# /// script
# requires-python = ">=3.12"
# dependencies = ["fonttools==4.54.1", "zstandard==0.25.0"]
# ///
"""Build script fallbacks covering every recorded name the game can draw over the map: the
pinned OHM survey's, the documented settlements', the recorded cities' and the Chinese
provinces'."""

import gzip
import hashlib
import io
import json
import subprocess
import tarfile
import tempfile

from pathlib import Path

import zstandard

from fontTools import subset
from fontTools.ttLib import TTFont

from fetch_and_subset import rename_family

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "crates/timefly/fonts"
RELEASE = "https://unifoundry.com/pub/unifont/unifont-17.0.04/font-builds"
NOTO = "https://raw.githubusercontent.com/notofonts/noto-fonts/ffebf8c1ee449e544955a7e813c54f9b73848eac/unhinted/ttf"
FACES = [
    (
        "unifont",
        f"{RELEASE}/unifont-17.0.04.otf",
        "d1f664a9753b9c6b7ff357128749e32b5d3eee90c7c03618363fabd43a39b5b7",
    ),
    (
        "unifont_upper",
        f"{RELEASE}/unifont_upper-17.0.04.otf",
        "adce94bc065675242e9d65d8cc4c250de9471041f0c0f22deb9d14086d9f59ea",
    ),
    (
        "Cuneiform",
        f"{NOTO}/NotoSansCuneiform/NotoSansCuneiform-Regular.ttf",
        "f43c85fc3ca6c8ad14e9724829e3aacbc670d1eb3c1528ef6a381e631d8093d1",
    ),
    (
        "Egyptian",
        f"{NOTO}/NotoSansEgyptianHieroglyphs/NotoSansEgyptianHieroglyphs-Regular.ttf",
        "c90b1641864750e14f6a49b8d52d566393dc0a362b5b0fa525f44173622ee571",
    ),
    (
        "Tangut",
        f"{NOTO}/NotoSerifTangut/NotoSerifTangut-Regular.ttf",
        "788a67394f60f7cf1bd6f08aa3ac5d933e2612e82816a6ba718050724e32659e",
    ),
    (
        "Han",
        "https://deb.debian.org/debian/pool/main/f/fonts-hanazono/fonts-hanazono_20170904-3_all.deb",
        "ead623c26f77cb15874dae03d6f581e890225eacfe3fbe9f0665ecd6f4effd11",
    ),
]


def place_names():
    """The names of places outside the OHM survey: `the_map_faces_draw_every_place_name` checks
    the same tables against the shipped faces."""

    def table(path):
        data = path.read_bytes()
        if path.suffix == ".zst":
            data = zstandard.ZstdDecompressor().decompressobj().decompress(data)
        return json.loads(data)

    culture = ROOT / "data/culture"
    sites = culture / "sites"
    # The OHM snapshot's rows: the id, the name, then the place and its dates.
    rows, _overrides = table(sites / "ohm.json.zst")
    for _id, name, *_ in rows:
        yield name
    for path in sites.glob("*.json"):
        for site in table(path).get("sites", []):
            yield site["name"]
            for *_, name in site.get("names", []):
                yield name
    for city in table(culture / "cities/cities.json")["cities"]:
        yield city["name"]
    world = table(culture / "cities/world_cities.json")
    for name, *_, former, _founded in world["cities"]:
        yield name
        yield from (n for n, _until in former)
    for names in world["recorded"].values():
        yield from (n for n, _until in names)
    for province in table(culture / "political/china-provinces.json").values():
        yield from province["names"].values()


def main():
    chars = {ord(ch) for name in place_names() for ch in name}
    with gzip.open(
        ROOT / "data/culture/political/features.jsonl.gz", "rt", encoding="utf-8"
    ) as f:
        for feature in map(json.loads, f):
            for k, value in feature["tags"].items():
                if k == "name" or k.startswith("name:"):
                    chars.update(map(ord, value))
    chars.difference_update(
        TTFont(DEST / "AtkinsonHyperlegibleNext-Regular.subset.ttf").getBestCmap()
    )
    for face, url, digest in FACES:
        raw = subprocess.check_output(["curl", "-fsSL", url])
        if hashlib.sha256(raw).hexdigest() != digest:
            raise ValueError(f"{face} differs from the pinned release")
        if url.endswith(".deb"):
            with tempfile.NamedTemporaryFile() as archive:
                archive.write(raw)
                archive.flush()
                data = subprocess.check_output(
                    ["ar", "-p", archive.name, "data.tar.xz"]
                )
            with tarfile.open(fileobj=io.BytesIO(data), mode="r:xz") as tar:
                raw = tar.extractfile(
                    "./usr/share/fonts/truetype/hanazono/HanaMinB.ttf"
                ).read()
        font = TTFont(io.BytesIO(raw), recalcTimestamp=False)
        keep = chars.intersection(font.getBestCmap())
        options = subset.Options()
        options.prune_unicode_ranges = False
        options.name_IDs = ["*"]
        sub = subset.Subsetter(options)
        sub.populate(unicodes=keep)
        sub.subset(font)
        rename_family(font, f"Time Fly Map {face}")
        ext = "otf" if font.sfntVersion == "OTTO" else "ttf"
        font.save(DEST / f"Map-{face}.subset.{ext}")
        chars.difference_update(keep)
    if chars:
        raise ValueError(f"Missing map glyphs: {sorted(chars)}")


if __name__ == "__main__":
    main()
