# /// script
# requires-python = ">=3.12"
# dependencies = ["fonttools==4.54.1"]
# ///
"""Build Noto Sans Bold font subsets covering every commercial streetfront shop sign across all
supported languages (`crates/timefly_core/src/settlement/city/shopfronts/translations/`), every
street and highway sign (`crates/timefly_core/src/settlement/city/street_signs/voices/`), every
newspaper's headlines (`crates/timefly_core/src/settlement/city/newspapers/words/`), what the
advertisements say in Chinese and Korean (`crates/timefly_core/src/ads/`) and the landmarks' names
on New York's street kiosks (`data/landmarks/landmarks.json`).

Re-running with the same pins writes byte-identical files (no timestamps; `recalcTimestamp` off):

    uv run tools/fonts/subset_shop_signs.py [--source-dir DIR]
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import re
import subprocess
import unicodedata
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont

from fetch_and_subset import rename_family

ROOT = Path(__file__).resolve().parents[2]
TRANS_DIR = ROOT / "crates/timefly_core/src/settlement/city/shopfronts/translations"
ADS = {face: ROOT / f"crates/timefly_core/src/ads/{of}.rs" for face, of in (("SC", "zh"), ("KR", "ko"))}
VOICES_DIR = ROOT / "crates/timefly_core/src/settlement/city/street_signs/voices"
BOOKS_DIR = ROOT / "crates/timefly_core/src/settlement/city/books/titles"
PAPERS_DIR = ROOT / "crates/timefly_core/src/settlement/city/newspapers/words"
LANDMARKS = ROOT / "data/landmarks/landmarks.json"
DEST = ROOT / "crates/timefly/fonts"

NOTO_COMMIT = "ffebf8c1ee449e544955a7e813c54f9b73848eac"
CJK_COMMIT = "f8d157532fbfaeda587e826d4cd5b21a49186f7c"
NOTO_BASE = f"https://raw.githubusercontent.com/notofonts/noto-fonts/{NOTO_COMMIT}/unhinted/ttf"
CJK_BASE = f"https://raw.githubusercontent.com/notofonts/noto-cjk/{CJK_COMMIT}/Sans/SubsetOTF"

STRING_RE = re.compile(r'"((?:[^"\\]|\\.)*)"')

# (output stem, source filename, url, sha256, translation stems covered)
FACES = [
    (
        "NotoSans",
        "NotoSans.ttf",
        f"{NOTO_BASE}/NotoSans/NotoSans-Bold.ttf",
        "8239dbed6eaad90b19ca8e53b9bc443f364a5b7106fdca24583b06b3a53b36b9",
        ("ru", "el", "vi"),
    ),
    (
        "Arabic",
        "Arabic.ttf",
        f"{NOTO_BASE}/NotoSansArabic/NotoSansArabic-Bold.ttf",
        "db2f902747ebc4007e324f5d1f113f2d74539e34369953738955c60ff5789ec8",
        ("ar", "fa"),
    ),
    (
        "Devanagari",
        "Devanagari.ttf",
        f"{NOTO_BASE}/NotoSansDevanagari/NotoSansDevanagari-Bold.ttf",
        "046ae364827052d146898fa1cdd95d4557af7b3d9a724598a550063f1548f136",
        ("hi", "sa"),
    ),
    (
        "Bengali",
        "Bengali.ttf",
        f"{NOTO_BASE}/NotoSansBengali/NotoSansBengali-Bold.ttf",
        "61e3a05761f30f813ab075cd8cca8480d01f1aaafc55ec908f83ce0b9bb75bf7",
        ("bn",),
    ),
    (
        "Thai",
        "Thai.ttf",
        f"{NOTO_BASE}/NotoSansThai/NotoSansThai-Bold.ttf",
        "b9ad2bc665bbd28ddbb7ec8c0516444fe8e507569e02ff4d2c793da142a7e1cc",
        ("th",),
    ),
    (
        "SC",
        "SC.otf",
        f"{CJK_BASE}/SC/NotoSansSC-Bold.otf",
        "c6cb5a93abaa9edc8ee7463b7ebb7f42d618d40e6ed2f7a5371c97b0b64767c0",
        ("zh_hans",),
    ),
    (
        "TC",
        "TC.otf",
        f"{CJK_BASE}/TC/NotoSansTC-Bold.otf",
        "55420b259eb119bf5f2a0aadba10cf9d736c12d64ab93e78546d69ef5f43558b",
        ("zh_hant",),
    ),
    (
        "JP",
        "JP.otf",
        f"{CJK_BASE}/JP/NotoSansJP-Bold.otf",
        "1b0edfb500b73a4fa8a4fcaae1bbbd403994e08e73e3e0da37e70d3853f42c5f",
        ("ja",),
    ),
    (
        "KR",
        "KR.otf",
        f"{CJK_BASE}/KR/NotoSansKR-Bold.otf",
        "5a6ceb287ed2fc6cfc6213144ebea68cbd94b20fc9eb873d8486493bf02d9bda",
        ("ko",),
    ),
]

# The street signs' voices in each face; every other voice is written in Latin letters.
VOICES = {
    "NotoSans": ("RUSSIAN", "UKRAINIAN", "BULGARIAN", "GREEK", "VIETNAMESE"),
    "Arabic": ("ARABIC", "PERSIAN"),
    "Devanagari": ("HINDI",),
    "Bengali": ("BENGALI",),
    "Thai": ("THAI",),
    "SC": ("CHINESE_SIMPLIFIED",),
    "TC": ("CHINESE_TRADITIONAL",),
    "JP": ("JAPANESE",),
    "KR": ("KOREAN",),
}
VOICE_RE = re.compile(r"const (\w+): (?:Voice|Press|Shelf) = (?:Voice|Press|Shelf) \{(.*?)\n\};", re.S)

LATIN_LANGS = ("es", "fr", "pt", "de", "it", "nl", "pl", "tr", "id", "sw", "la")


def codepoints(text: str, non_ascii_only: bool) -> set[int]:
    chars = {ord(ch) for s in STRING_RE.findall(text) for ch in s}
    return {cp for cp in chars if not non_ascii_only or cp >= 128}


def collect_codepoints(stems: tuple[str, ...], non_ascii_only: bool) -> set[int]:
    texts = [(TRANS_DIR / f"{stem}.rs").read_text(encoding="utf-8") for stem in stems]
    return codepoints("\n".join(texts), non_ascii_only)


def read_voices(folder: Path) -> dict[str, str]:
    """The source of the words of each voice in `folder`, by its constant's name."""
    texts = [p.read_text(encoding="utf-8") for p in sorted(folder.glob("*.rs"))]
    # A message's line break is written `\n`, which no font has to draw.
    return dict(VOICE_RE.findall("\n".join(texts).replace("\\n", " ")))


def landmark_letters() -> set[int]:
    entries = json.loads(LANDMARKS.read_text(encoding="utf-8"))["entries"]
    return {ord(ch) for entry in entries for ch in entry["name"]}


def with_decompositions(cps: set[int], non_ascii_only: bool) -> set[int]:
    out = set(cps)
    for cp in cps:
        ch = chr(cp)
        for form in ("NFD", "NFKD"):
            for part in unicodedata.normalize(form, ch):
                pcp = ord(part)
                if not non_ascii_only or pcp >= 128:
                    out.add(pcp)
    return out


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--source-dir", type=Path, help="optional directory of cached raw fonts")
    args = parser.parse_args()

    atkinson_cmap = set(
        TTFont(DEST / "AtkinsonHyperlegibleNext-Bold.subset.ttf").getBestCmap()
    )
    said = [read_voices(folder) for folder in (VOICES_DIR, PAPERS_DIR, BOOKS_DIR)]
    names = {name for words in said for name in words}
    if missing := {name for name in names if any(name not in words for words in said)}:
        raise ValueError(f"no signs, papers or books: {sorted(missing)}")
    voices = {name: "".join(words[name] for words in said) for name in sorted(names)}
    named = {voice for face in VOICES.values() for voice in face}
    if unknown := named - voices.keys():
        raise ValueError(f"no such voices: {sorted(unknown)}")
    latin_voices = "\n".join(text for name, text in voices.items() if name not in named)
    latin_extra = (
        collect_codepoints(LATIN_LANGS, non_ascii_only=False)
        | codepoints(latin_voices, non_ascii_only=False)
        | landmark_letters()
    ) - atkinson_cmap
    # Ensure ASCII digits, spaces, and basic punctuation are present in NotoSans alongside
    # Cyrillic/Greek/Vietnamese so spacing and punctuation remain consistent within a sign.
    ascii_basics = set(range(0x20, 0x7F))

    total_bytes = 0
    for name, filename, url, digest, stems in FACES:
        if args.source_dir and (args.source_dir / filename).is_file():
            raw = (args.source_dir / filename).read_bytes()
        else:
            raw = subprocess.check_output(["curl", "-fsSL", url])
        actual = hashlib.sha256(raw).hexdigest()
        if actual != digest:
            raise ValueError(f"{name}: sha256 {actual} != pinned {digest}")

        spoken = "\n".join(voices[voice] for voice in VOICES[name])
        if name in ADS:
            spoken += ADS[name].read_text(encoding="utf-8")
        if name == "NotoSans":
            keep = with_decompositions(
                collect_codepoints(stems, non_ascii_only=False)
                | codepoints(spoken, non_ascii_only=False)
                | latin_extra | ascii_basics,
                non_ascii_only=False,
            )
        elif name in ("SC", "TC", "JP", "KR"):
            keep = with_decompositions(
                collect_codepoints(stems, non_ascii_only=True)
                | codepoints(spoken, non_ascii_only=True)
                | {0x20},
                non_ascii_only=True,
            )
        else:
            # Keep ASCII space/digits/punctuation and decomposed marks used during shaping.
            keep = with_decompositions(
                collect_codepoints(stems, non_ascii_only=False)
                | codepoints(spoken, non_ascii_only=False)
                | {0x20},
                non_ascii_only=False,
            )
            if name == "Thai":
                # harfrust decomposes Thai SARA AM (U+0E33) into NIKHAHIT (U+0E4D) + SARA AA (U+0E32).
                keep |= {0x0E32, 0x0E4D}

        font = TTFont(io.BytesIO(raw), recalcTimestamp=False)
        cmap = font.getBestCmap()
        missing = sorted(cp for cp in keep if cp not in cmap and cp >= 128)
        if missing:
            raise ValueError(f"{name}: missing upstream codepoints {[hex(m) for m in missing]}")

        options = subset.Options()
        options.layout_features = ["*"]
        options.hinting = False
        options.recalc_timestamp = False
        options.prune_unicode_ranges = False
        options.notdef_outline = True
        options.name_IDs = ["*"]
        sub = subset.Subsetter(options)
        sub.populate(unicodes=keep.intersection(cmap))
        sub.subset(font)
        rename_family(font, f"Time Fly Sign {name}")

        ext = "otf" if font.sfntVersion == "OTTO" else "ttf"
        out_path = DEST / f"Sign-{name}.subset.{ext}"
        font.save(out_path)
        size = out_path.stat().st_size
        total_bytes += size

        out_cmap = set(TTFont(out_path).getBestCmap())
        wanted = collect_codepoints(stems, non_ascii_only=True) | codepoints(spoken, True)
        still_missing = sorted(cp for cp in wanted if cp not in out_cmap)
        if still_missing:
            raise ValueError(f"{name}: missing subset codepoints {[hex(m) for m in still_missing]}")
        print(f"wrote {out_path.name:30s} {size:>8,} bytes  ({len(out_cmap):4d} cmap entries)")

    print(f"total sign font subsets: {total_bytes:,} bytes ({total_bytes / 1024:.1f} KiB)")


if __name__ == "__main__":
    main()
