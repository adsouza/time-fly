"""Bake data/culture/political/empires.json from Cliopatria.

Cliopatria (Seshat Global History Databank, CC BY 4.0) gives each polity's
borders for ranges of years. For each empire or regional state listed below,
this script marks the cells of a 0.1 degree grid by the years their centre lay
inside one of its polities, merges touching ranges, and run-length encodes the
grid row by row.

    python3 tools/bakers/bake_empires.py cliopatria.geojson.zip \
        data/culture/political/empires.json

Accepts either ``cliopatria.geojson`` or ``cliopatria.geojson.zip`` from
https://github.com/Seshat-Global-History-Databank/cliopatria (release v0.2.2).
Years are Cliopatria's: whole years, negative for BCE, both ends inclusive.
"""

import sys as _sys
from pathlib import Path as _Path
_BAKE = str(_Path(__file__).resolve().parents[2] / "tools" / "bake")
if _BAKE not in _sys.path:
    _sys.path.insert(0, _BAKE)
from timefly_bake.log import traced  # noqa: E402


import collections
import json
import math
import sys
import zipfile

import numpy as np
from shapely import contains_xy, prepare
from shapely.geometry import shape

RESOLUTION = 0.1
SOURCE = "Cliopatria v0.2.2 (Seshat Global History Databank), CC BY 4.0"

# Each spec is (occupier, state_name, occupies, cliopatria_names).
# - occupies=True: conquering imperial group emitting "<occupier> occupation"
#   outside its HOMELANDS in crates/timefly_core/src/culture/empires.rs.
# - occupies=False: regional/pre-1500 state that only fills blank survey lines
#   using state_name and never emits "occupation".
# Keep in step with HOMELANDS in crates/timefly_core/src/culture/empires.rs.
SPECS = (
    # Existing 26 conquering empires.
    ("Akkadian", "Akkadian Empire", True, ["Akkadian Empire"]),
    ("Assyrian", "Assyrian Empire", True, ["Assyria", "Neo-Assyrian Empire", "Assyrian Egypt"]),
    ("Carthaginian", "Carthage", True, ["Carthage"]),
    ("Achaemenid", "Achaemenid Empire", True, ["Achaemenid Empire"]),
    ("Macedonian", "Macedonian Empire", True, ["Macedonian Empire", "Antigonid Macedonia"]),
    ("Seleucid", "Seleucid Empire", True, ["Seleucid Empire"]),
    ("Ptolemaic", "Ptolemaic Kingdom", True, ["Ptolemaic Kingdom"]),
    ("Mauryan", "Maurya Empire", True, ["Maurya Empire"]),
    ("Parthian", "Parthian Empire", True, ["Parthian Empire"]),
    ("Roman", "Roman Empire", True, ["Roman Republic", "Roman Empire", "Western Roman Empire", "Eastern Roman Empire"]),
    ("Sasanian", "Sasanian Empire", True, ["Sasanian Empire"]),
    ("Rashidun", "Rashidun Caliphate", True, ["Rashidun Caliphate"]),
    ("Umayyad", "Umayyad Caliphate", True, ["Umayyad Caliphate"]),
    ("Abbasid", "Abbasid Caliphate", True, ["Abbasid Caliphate"]),
    ("Fatimid", "Fatimid Caliphate", True, ["Fatimid Caliphate"]),
    ("Seljuk", "Great Seljuk Empire", True, ["Great Seljuk Empire"]),
    ("Mongol", None, True, ["Mongol Empire", "Yuan Dynasty", "Golden Horde", "Chagatai Khanate", "Ilkhanate", "Northern Yuan"]),
    ("Delhi Sultanate", "Delhi Sultanate", True, ["(Delhi Sultanate)"]),
    ("Mamluk", "Mamluk Sultanate", True, ["Mamluk Sultanate"]),
    ("Timurid", "Timurid Empire", True, ["Timurid Empire"]),
    ("Ottoman", "Ottoman Empire", True, ["Ottoman Empire"]),
    ("Safavid", "Safavid Empire", True, ["Safavid Dynasty"]),
    ("Mughal", "Mughal Empire", True, ["Mughal Empire"]),
    ("Qing", "Qing Dynasty", True, ["Qing Dynasty"]),
    ("Aztec", "Aztec Empire", True, ["Aztec Triple Alliance"]),
    ("Inca", "Inca Empire", True, ["Inca Empire"]),
    # New conquering empires: Ancient Near East & Nile.
    ("Egyptian", "New Kingdom of Egypt", True, ["New Kingdom of Egypt"]),
    ("Hittite", "Hittite Empire", True, ["Hittites"]),
    ("Babylonian", "Neo-Babylonian Empire", True, ["Neo-Babylonian Empire"]),
    # New conquering empires: Mediterranean & Steppe.
    ("Byzantine", "Byzantine Empire", True, ["Byzantine Empire"]),
    ("Hunnic", "Hunnic Empire", True, ["Hunnic Empire"]),
    ("Avar", "Avar Khaganate", True, ["Avar Khaganate"]),
    # New conquering empires: North & Sub-Saharan Africa.
    ("Almoravid", "Almoravid Dynasty", True, ["Almoravid Dynasty"]),
    ("Almohad", "Almohad Caliphate", True, ["Almohad Caliphate"]),
    ("Mali", "Mali Empire", True, ["Mali Empire"]),
    ("Songhai", "Songhai Empire", True, ["Songhai Empire"]),
    # New conquering empires: Middle East, Central & South Asia.
    ("Ayyubid", "Ayyubid Sultanate", True, ["Ayyubid Sultanate"]),
    ("Ghaznavid", "Ghaznavid Empire", True, ["Ghaznavid Empire"]),
    ("Ghurid", "Ghurid Empire", True, ["Ghurid Dynasty"]),
    ("Khwarazmian", "Khwarazmian Empire", True, ["Khwarezmid Dynasty", "Khwarezmid Empire"]),
    ("Kushan", "Kushan Empire", True, ["Kushan Empire"]),
    ("Kara-Khitan", "Qara Khitai", True, ["Kara-Khitans"]),
    ("Göktürk", "Göktürk Khaganate", True, ["Göktürk Khaganate", "Eastern Göktürks", "Western Göktürks"]),
    ("Chola", "Chola Empire", True, ["Chola Empire"]),
    # New conquering empires: East & Southeast Asia.
    ("Han", "Han Dynasty", True, ["Han Dynasty", "Xin Dynasty"]),
    ("Tang", "Tang Dynasty", True, ["Tang Dynasty"]),
    ("Ming", "Ming Dynasty", True, ["Ming Dynasty"]),
    ("Tibetan", "Tibetan Empire", True, ["Tibetan Empire"]),
    ("Khmer", "Khmer Empire", True, ["Khmer Empire"]),
    ("Taungoo", "Taungoo Empire", True, ["Toungoo Dynasty"]),
    # Regional / pre-1500 blank-gap polities: Africa.
    ("Kingdom of Kush", "Kingdom of Kush", False, ["Kingdom of Kush"]),
    ("Kingdom of Aksum", "Kingdom of Aksum", False, ["Kingdom of Axum"]),
    ("Ethiopian Empire", "Ethiopian Empire", False, ["Ethiopian Empire"]),
    ("Ghana Empire", "Ghana Empire", False, ["Ghana Empire"]),
    ("Kanem-Bornu", "Kanem–Bornu Empire", False, ["Empire of Kanem", "Bornu Empire"]),
    ("Kingdom of Kongo", "Kingdom of Kongo", False, ["Kingdom of Kongo"]),
    ("Marinid Sultanate", "Marinid Sultanate", False, ["Marinid Sultanate"]),
    ("Adal Sultanate", "Adal Sultanate", False, ["Adal Sultanate"]),
    ("Kingdom of Numidia", "Kingdom of Numidia", False, ["Kingdom of Numidia"]),
    ("Oyo Empire", "Oyo Empire", False, ["Oyo Empire"]),
    # Regional / pre-1500 blank-gap polities: Southeast Asia.
    ("Funan", "Funan", False, ["Funan"]),
    ("Chenla", "Chenla", False, ["Chenla"]),
    ("Srivijaya", "Srivijaya", False, ["Srivijaya"]),
    ("Pagan Kingdom", "Pagan Kingdom", False, ["Pagan Kingdom"]),
    ("Majapahit", "Majapahit", False, ["Majapahit"]),
    ("Sukhothai Kingdom", "Sukhothai Kingdom", False, ["Sukhothai Kingdom"]),
    ("Ayutthaya Kingdom", "Ayutthaya Kingdom", False, ["Ayutthaya Kingdom"]),
    ("Lan Xang", "Lan Xang", False, ["Lan Xang"]),
    ("Đại Việt", "Đại Việt", False, ["Đại Việt"]),
    ("Champa", "Champa", False, ["Chámpa"]),
    # Regional / pre-1500 blank-gap polities: South Asia.
    ("Gupta Empire", "Gupta Empire", False, ["Gupta Empire"]),
    ("Satavahana Dynasty", "Satavahana Dynasty", False, ["Satavahana Dynasty"]),
    ("Shunga Empire", "Shunga Empire", False, ["Shunga Empire"]),
    ("Harsha's Empire", "Harsha's Empire", False, ["Harsha's Empire"]),
    ("Pala Empire", "Pala Empire", False, ["Pala Empire"]),
    ("Rashtrakuta Dynasty", "Rashtrakuta Dynasty", False, ["Rashtrakuta Dynasty"]),
    ("Gurjara-Pratihara Dynasty", "Gurjara-Pratihara Dynasty", False, ["Gurjara-Pratihara Dynasty"]),
    ("Vijayanagara Empire", "Vijayanagara Empire", False, ["Vijayanagara Empire"]),
    ("Maratha Empire", "Maratha Empire", False, ["Maratha Empire"]),
    # Regional / pre-1500 blank-gap polities: East & Inner Asia.
    ("Qin Dynasty", "Qin Dynasty", False, ["Qin Dynasty"]),
    ("Sui Dynasty", "Sui Dynasty", False, ["Sui Dynasty"]),
    ("Song Dynasty", "Song Dynasty", False, ["Northern Song", "Southern Song"]),
    ("Liao Dynasty", "Liao Dynasty", False, ["Liao Dynasty"]),
    ("Jin Dynasty", "Jin Dynasty", False, ["Great Jin"]),
    ("Xiongnu", "Xiongnu", False, ["Xiongnu"]),
    ("Uyghur Khaganate", "Uyghur Khaganate", False, ["Uyghur Khaganate"]),
    ("Goguryeo", "Goguryeo", False, ["Goguryeo"]),
    ("Goryeo", "Goryeo", False, ["Goryeo"]),
    ("Joseon", "Joseon", False, ["Joseon"]),
    # Regional / pre-1500 blank-gap polities: Europe.
    ("Frankish Empire", "Frankish Empire", False, ["Kingdom of the Franks", "(Carolingian Empire)"]),
    ("Visigothic Kingdom", "Visigothic Kingdom", False, ["Visigothic Kingdom"]),
    ("Ostrogothic Kingdom", "Ostrogothic Kingdom", False, ["Ostrogothic Kingdom"]),
    ("Emirate of Córdoba", "Emirate of Córdoba", False, ["Emirate of Córdoba"]),
    ("Caliphate of Córdoba", "Caliphate of Córdoba", False, ["Caliphate of Córdoba"]),
    ("First Bulgarian Empire", "First Bulgarian Empire", False, ["First Bulgarian Empire"]),
    ("Second Bulgarian Empire", "Second Bulgarian Empire", False, ["Second Bulgarian Empire"]),
    ("Kievan Rus'", "Kievan Rus'", False, ["Kievan Rus'"]),
    ("Khazaria", "Khazaria", False, ["Khazaria"]),
    ("Grand Duchy of Lithuania", "Grand Duchy of Lithuania", False, ["Grand Duchy of Lithuania"]),
    ("Novgorod Republic", "Novgorod Republic", False, ["Novgorod Republic"]),
    # Regional / pre-1500 blank-gap polities: Middle East / Central Asia.
    ("Samanid Empire", "Samanid Empire", False, ["Samanid Empire"]),
    ("Buyid Dynasty", "Buyid Dynasty", False, ["Buyid Dynasty"]),
    ("Hephthalite Empire", "Hephthalite Empire", False, ["Hephthalites"]),
    # Regional / pre-1500 blank-gap polities: Pre-Columbian Americas.
    ("Chimu Empire", "Chimu Empire", False, ["Chimu Empire"]),
    ("Purépecha Empire", "Purépecha Empire", False, ["Michoacán"]),
    ("Mayan City-States", "Mayan City-States", False, ["Mayan City-States", "Later Mayan City-States"]),
    ("Zapotec Civilization", "Zapotec Civilization", False, ["Zapotec Civilization"]),
    ("Haudenosaunee", "Haudenosaunee", False, ["Haudenosaunee"]),
)


@traced
def load_features(source):
    """Read GeoJSON features from a ``.geojson`` file or ``.geojson.zip`` archive."""
    path = str(source)
    if path.endswith(".zip"):
        with zipfile.ZipFile(path) as archive:
            names = [n for n in archive.namelist() if n.endswith(".geojson")]
            if len(names) != 1:
                raise ValueError(f"{path}: expected one .geojson member, found {names}")
            with archive.open(names[0]) as f:
                return json.load(f)["features"]
    with open(path, encoding="utf-8") as f:
        return json.load(f)["features"]


@traced
def polity(properties):
    """The Cliopatria name a row counts under. Its "Ptolemaic Kingdom" rows
    before Alexander's death (331-324 BCE) draw Alexander's conquests."""
    name = properties["Name"]
    if name == "Ptolemaic Kingdom" and properties["ToYear"] < -323:
        return "Macedonian Empire"
    return name


@traced
def merged(ranges):
    runs = []
    for start, end in sorted(ranges):
        if runs and start <= runs[-1][1] + 1:
            runs[-1][1] = max(runs[-1][1], end)
        else:
            runs.append([start, end])
    return runs


@traced
def bake(features, occupier, names, state=None, occupies=True):
    feats = [f for f in features if polity(f["properties"]) in names]
    missing = set(names) - {polity(f["properties"]) for f in feats}
    assert not missing, f"{occupier}: no Cliopatria rows for {missing}"
    geoms = [shape(f["geometry"]) for f in feats]
    x0 = math.floor(min(g.bounds[0] for g in geoms) / RESOLUTION)
    y0 = math.floor(min(g.bounds[1] for g in geoms) / RESOLUTION)
    x1 = math.ceil(max(g.bounds[2] for g in geoms) / RESOLUTION)
    y1 = math.ceil(max(g.bounds[3] for g in geoms) / RESOLUTION)
    width, height = x1 - x0, y1 - y0
    cover = collections.defaultdict(list)
    for feature, geom in zip(feats, geoms):
        prepare(geom)
        w, s, e, n = geom.bounds
        i0, i1 = math.floor(w / RESOLUTION) - x0, math.ceil(e / RESOLUTION) - x0
        j0, j1 = math.floor(s / RESOLUTION) - y0, math.ceil(n / RESOLUTION) - y0
        ii, jj = np.meshgrid(np.arange(i0, i1), np.arange(j0, j1))
        inside = contains_xy(geom, (ii + x0 + 0.5) * RESOLUTION, (jj + y0 + 0.5) * RESOLUTION)
        years = (feature["properties"]["FromYear"], feature["properties"]["ToYear"])
        for i, j in zip(ii[inside], jj[inside]):
            cover[int(j) * width + int(i)].append(years)
    table = {(): 0}
    rle = []
    for cell in range(width * height):
        key = tuple(map(tuple, merged(cover.get(cell, []))))
        index = table.setdefault(key, len(table))
        if rle and rle[-2] == index:
            rle[-1] += 1
        else:
            rle += [index, 1]
    runs = [list(map(list, key)) for key in sorted(table, key=table.get)]
    entry = {"occupier": occupier}
    if state is not None:
        entry["state"] = state
    if not occupies:
        entry["occupies"] = False
    entry.update({"x0": x0, "y0": y0, "width": width, "runs": runs, "rle": rle})
    return entry


@traced
def main(source, target):
    features = load_features(source)
    empires = [
        bake(features, occupier, names, state=state, occupies=occupies)
        for occupier, state, occupies, names in SPECS
    ]
    out = {
        "source": SOURCE,
        "resolution": RESOLUTION,
        "empires": empires,
    }
    with open(target, "w", encoding="utf-8") as f:
        json.dump(out, f, separators=(",", ":"), ensure_ascii=False)
        f.write("\n")


if __name__ == "__main__":
    main(*sys.argv[1:])
