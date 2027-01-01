# /// script
# requires-python = ">=3.10"
# dependencies = ["fonttools==4.69.1"]
# ///
"""Fetches the UI fonts from their upstream releases and subsets them (M4 Task 13e).

Run it from anywhere with uv (it installs nothing into the system Python):

    uv run tools/fonts/fetch_and_subset.py [--download-dir EMPTY_DIR]

The downloads go in their own empty directory (a fresh temporary one unless
`--download-dir` names one), are checked against the SHA-256 pinned below, and are only ever
read as data (the Source Serif archive is opened with `zipfile`, one member read, nothing
extracted or run). The outputs, committed to the repository, are the subset fonts, the
upstream licence texts and `VERSIONS.txt` under `crates/timefly/fonts/`.

Re-running with the same pins writes byte-identical files (no timestamps; fontTools'
`recalcTimestamp` is off).

Fonts (all SIL Open Font License 1.1):

- Atkinson Hyperlegible Next, Regular and Bold: the default for UI text.
  https://github.com/googlefonts/atkinson-hyperlegible-next (no tags or releases; pinned to a commit)
- Atkinson Hyperlegible Mono, Regular: the live readouts (Next's digits are proportional).
  https://github.com/googlefonts/atkinson-hyperlegible-next-mono (pinned to a commit)
- Source Serif 4, Regular: the narrative lines. https://github.com/adobe-fonts/source-serif
  release 4.005R. Its OFL declares the Reserved Font Name "Source", and a subset is a modified
  version, so the subset is renamed ("Time Fly Serif").

The glyph set is Basic Latin, Latin-1 Supplement (accents, `°` `×` `·`), Latin Extended-A,
Romanian's Ș and Ț, the dashes, quotes and `…`, and the minus sign. Source Serif also includes
the Hawaiian ʻokina and the Vietnamese letters.
We use `--no-hinting` because Bevy defaults to `FontHinting::Disabled`.
"""

from __future__ import annotations

import argparse
import hashlib
import io
import sys
import tempfile
import urllib.request
import zipfile
from dataclasses import dataclass
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

REPO_ROOT = Path(__file__).resolve().parents[2]
OUT_DIR = REPO_ROOT / "crates" / "timefly" / "fonts"

NEXT_COMMIT = "7925f50f649b3813257faf2f4c0b381011f434f1"
MONO_COMMIT = "154d50362016cc3e873eb21d242cd0772384c8f9"
NEXT_RAW = f"https://raw.githubusercontent.com/googlefonts/atkinson-hyperlegible-next/{NEXT_COMMIT}"
MONO_RAW = f"https://raw.githubusercontent.com/googlefonts/atkinson-hyperlegible-next-mono/{MONO_COMMIT}"
SERIF_ZIP = "https://github.com/adobe-fonts/source-serif/releases/download/4.005R/source-serif-4.005_Desktop.zip"
SERIF_DIR = "source-serif-4.005_Desktop"

# What the UI can draw: U+0020..007E, U+00A0..00FF (Latin-1, with ° × ·), U+0100..017F,
# Romanian Ș ș Ț ț, Hawaiian ʻokina, Vietnamese letters (Ơ, Ư and U+1EA0..1EF9), en and em dash, single and double quotes, ellipsis, minus.
UNICODES = (
    list(range(0x20, 0x7F))
    + list(range(0xA0, 0x100))
    + list(range(0x100, 0x180))
    + list(range(0x218, 0x21C))
    + list(range(0x1EA0, 0x1EFA))
    + [0x01A0, 0x01A1, 0x01AF, 0x01B0]
    + [0x02BB, 0x2013, 0x2014, 0x2018, 0x2019, 0x201C, 0x201D, 0x2026, 0x2212]
)


@dataclass(frozen=True)
class Download:
    """One upstream file: where from, and the hash it must have."""

    name: str  # the file's name in the download directory
    url: str
    sha256: str


@dataclass(frozen=True)
class Font:
    """One subset output: its source download (and the member of it, for an archive)."""

    out: str
    source: str  # a Download.name
    member: str | None = None
    rename: str | None = None  # the subset's new family name, for a Reserved Font Name


DOWNLOADS = [
    Download(
        "next-Regular.ttf",
        f"{NEXT_RAW}/fonts/ttf/AtkinsonHyperlegibleNext-Regular.ttf",
        "88ed5c31a71584c7772963b02d04bef1eb7e3d2e9c8b9cb204339b1f82cf432c",
    ),
    Download(
        "next-Bold.ttf",
        f"{NEXT_RAW}/fonts/ttf/AtkinsonHyperlegibleNext-Bold.ttf",
        "994414047df66bb4998d01c1cb1eeb4a2ddc4622d1aa56bbb8adbeca7645b041",
    ),
    Download(
        "next-OFL.txt",
        f"{NEXT_RAW}/OFL.txt",
        "aca6a428580965d2297d1b718042dd427c2a9443ece3b0d02d758e161e0c4030",
    ),
    Download(
        "mono-Regular.ttf",
        f"{MONO_RAW}/fonts/ttf/AtkinsonHyperlegibleMono-Regular.ttf",
        "2c9a7b9fabebd5c746a808d8a1ef2f52e618850caad6ec4fd9f5c48f56e1c1af",
    ),
    Download(
        "mono-OFL.txt",
        f"{MONO_RAW}/OFL.txt",
        "1ebb31cf7393164f20d10c1d48406cddb5314feff8465531cf1e4ba37e9dd740",
    ),
    Download(
        "serif.zip",
        SERIF_ZIP,
        "549fdb8f9a682bd06944298621404969f6de77c2e422ff3b8244a1dcd6a0c425",
    ),
]

FONTS = [
    Font("AtkinsonHyperlegibleNext-Regular.subset.ttf", "next-Regular.ttf"),
    Font("AtkinsonHyperlegibleNext-Bold.subset.ttf", "next-Bold.ttf"),
    Font("AtkinsonHyperlegibleMono-Regular.subset.ttf", "mono-Regular.ttf"),
    Font(
        "SourceSerif4-Regular.subset.ttf",
        "serif.zip",
        member=f"{SERIF_DIR}/TTF/SourceSerif4-Regular.ttf",
        rename="Time Fly Serif",
    ),
]

# Licence texts, verbatim from upstream: (output name, download name, archive member).
LICENCES = [
    ("OFL-AtkinsonHyperlegibleNext.txt", "next-OFL.txt", None),
    ("OFL-AtkinsonHyperlegibleMono.txt", "mono-OFL.txt", None),
    ("OFL-SourceSerif4.txt", "serif.zip", f"{SERIF_DIR}/LICENSE.md"),
]


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def fetch(download_dir: Path) -> dict[str, bytes]:
    """Downloads every pinned file into `download_dir` and returns their verified bytes."""
    got: dict[str, bytes] = {}
    for d in DOWNLOADS:
        print(f"fetching {d.url}")
        with urllib.request.urlopen(d.url, timeout=120) as response:  # noqa: S310 (pinned https)
            data = response.read()
        digest = sha256(data)
        if digest != d.sha256:
            sys.exit(f"{d.name}: sha256 {digest} is not the pinned {d.sha256}")
        (download_dir / d.name).write_bytes(data)
        print(f"  {len(data):>10,} bytes  sha256 {digest}")
        got[d.name] = data
    return got


def member_bytes(got: dict[str, bytes], source: str, member: str | None) -> bytes:
    if member is None:
        return got[source]
    with zipfile.ZipFile(io.BytesIO(got[source])) as archive:
        return archive.read(member)


def rename_family(font: TTFont, family: str) -> None:
    """Gives the subset its own family name (the OFL's Reserved Font Name clause)."""
    names = font["name"]
    postscript = family.replace(" ", "") + "-Regular"
    for record in list(names.names):
        if record.nameID in (1, 16):
            names.setName(family, record.nameID, record.platformID, record.platEncID, record.langID)
        elif record.nameID == 4:
            names.setName(f"{family} Regular", 4, record.platformID, record.platEncID, record.langID)
        elif record.nameID == 6:
            names.setName(postscript, 6, record.platformID, record.platEncID, record.langID)
        elif record.nameID == 3:
            names.setName(f"{postscript};subset", 3, record.platformID, record.platEncID, record.langID)
        elif record.nameID in (21, 22, 25):
            names.removeNames(nameID=record.nameID)


def make_subset(data: bytes, rename: str | None) -> bytes:
    options = subset.Options()
    options.hinting = False
    options.layout_features = ["kern"]
    options.name_IDs = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 17]
    options.notdef_outline = True
    options.glyph_names = False
    options.recalc_timestamp = False
    font = TTFont(io.BytesIO(data), recalcTimestamp=False)
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=UNICODES)
    subsetter.subset(font)
    if rename:
        rename_family(font, rename)
    out = io.BytesIO()
    font.save(out)
    return out.getvalue()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument(
        "--download-dir",
        type=Path,
        help="an empty (or new) directory for the downloads; default: a fresh temporary one",
    )
    args = parser.parse_args()
    if args.download_dir is None:
        download_dir = Path(tempfile.mkdtemp(prefix="timefly-fonts-"))
    else:
        download_dir = args.download_dir
        download_dir.mkdir(parents=True, exist_ok=True)
        if any(download_dir.iterdir()):
            sys.exit(f"{download_dir} is not empty: downloads need their own new directory")
    got = fetch(download_dir)

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    lines = [
        "Embedded UI fonts (M4 Task 13e), written by tools/fonts/fetch_and_subset.py.",
        "Do not edit by hand: run the script again.",
        "",
    ]
    for d in DOWNLOADS:
        lines.append(f"source  {d.sha256}  {d.url}")
    lines.append("")
    for f in FONTS:
        subset_bytes = make_subset(member_bytes(got, f.source, f.member), f.rename)
        (OUT_DIR / f.out).write_bytes(subset_bytes)
        lines.append(f"subset  {sha256(subset_bytes)}  {len(subset_bytes):>7,} bytes  {f.out}")
        print(f"wrote {f.out}: {len(subset_bytes):,} bytes")
    lines.append("")
    lines.append(f"glyph set: {len(UNICODES)} code points, U+0020..007E U+00A0..017F U+01A0 U+01A1 U+01AF U+01B0 U+0218..021B U+1EA0..1EF9 U+02BB U+2013 U+2014 U+2018 U+2019 U+201C U+201D U+2026 U+2212")
    for out, source, member in LICENCES:
        (OUT_DIR / out).write_bytes(member_bytes(got, source, member))
        print(f"wrote {out}")
    (OUT_DIR / "VERSIONS.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
