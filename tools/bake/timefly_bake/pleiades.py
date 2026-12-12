"""Compile individual location attestations from the complete numbered Pleiades release."""

import csv
import hashlib
import io
import json
import math
import subprocess
from collections import Counter, defaultdict
from pathlib import Path

from timefly_bake.log import traced

REVISION = "b6a6790f71c45e4a4ef60fce296c506f28f458bf"  # v4.1
SITES = Path(__file__).resolve().parents[3] / "data/culture/sites"
SETTLEMENT = {"settlement", "fortified-settlement", "vicus", "polis", "tell", "urban"}
MODERN = "settlement-modern"
GENERIC = {
    "",
    "unknown",
    "undefined",
    "archaeological-site",
    "ruin",
    "unlocated",
    "numbered feature",
    "feature",
    "unlabeled",
    "label",
}
# These records have the same identity as a curated site, including one spelling variant.
CURATED = {
    49863: "Anuradhapura",
    59669: "Old Kandahar",
    59866: "Kāśī",
    79393: "Camulodunum",
    207439: "Serdica",
    207443: "Singidunum",
    256338: "Olisipo",
    265963: "Malaca",
    373757: "Berenice",
    373786: "Euesperides",
    619103: "Ancyra",
    668216: "Byblos",
    678393: "Sidon",
    687902: "Gaza",
    687915: "Hebron",
    786017: "Waset",
    814688: "Yathrib",
    854719: "Panticapaeum",
    874298: "Amida",
    364279264: "Angkor",
    388037672: "Berenice",
    531398484: "Angkor",
    630721027: "Old Kandahar",
    949325354: "Arbela",
    902113570: "Mohenjo-daro",
    93441396: "Harappa",
    168523099: "Rakhigarhi",
    590230980: "Dholavira",
    717754049: "Shortugai",
    520985: "Byzantion",
    658409: "Halab / Beroia / Aleppo",
    687917: "Jericho",
    687928: "Jerusalem",
    59915: "Samarkand",
    678060: "Beirut",
    339099444: "Beirut",  # Excavations in the souks of the same city.
    216927: "Plovdiv",
}


# Confirmed same-site records in v4.1. The co-located pairs share an exact
# placement. Vouliagmeni has an explicit "certain" same_as connection.
ALIASES = {
    638769: 638770,
    12504073: 648555,
    572048102: 413537087,
    797288429: 462348,
    260499: 886273706,
    262385623: 109279,
    580132: 579939,
    138606: 138496,
}


@traced
def calendar_year(label):
    """Astronomical calendar years (1 BC = 0)."""
    if label.startswith("AD "):
        return int(label[3:])
    if label.endswith(" BC"):
        return 1 - int(label[:-3])
    raise ValueError(f"unknown Pleiades year {label!r}")


@traced
def point_on_geometry(geometry):
    """Take a source point or a point on the site's own line/surface."""
    kind, coords = geometry["type"], geometry["coordinates"]
    if kind == "Point":
        return coords[:2]
    if kind == "MultiPolygon":
        coords = max(coords, key=lambda polygon: extent(polygon[0]))
        kind = "Polygon"
    if kind == "MultiLineString":
        coords = max(coords, key=extent)
        kind = "LineString"
    if kind == "LineString":
        if coords[0] != coords[-1]:
            return coords[len(coords) // 2][:2]
        coords = [coords]
    elif kind != "Polygon":
        raise ValueError(f"unknown Pleiades geometry {kind}")
    # Bisect the outline and take the widest interior segment, allowing for holes
    # and concavities. A vertex remains on the outline of a degenerate ring.
    ys = [p[1] for p in coords[0]]
    y = (min(ys) + max(ys)) / 2
    xs = sorted(
        a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
        for ring in coords
        for a, b in zip(ring, ring[1:])
        if (a[1] <= y < b[1]) or (b[1] <= y < a[1])
    )
    segments = list(zip(xs[::2], xs[1::2]))
    if not segments:
        return coords[0][0][:2]
    left, right = max(segments, key=lambda ab: ab[1] - ab[0])
    return [(left + right) / 2, y]


@traced
def extent(line):
    xs, ys = zip(*(p[:2] for p in line))
    return math.hypot(max(xs) - min(xs), max(ys) - min(ys))


@traced
def distance_m(a, b):
    lon, lat = map(math.radians, a)
    x, y = map(math.radians, b)
    h = (
        math.sin((lat - y) / 2) ** 2
        + math.cos(lat) * math.cos(y) * math.sin((lon - x) / 2) ** 2
    )
    return 12_742_000 * math.asin(math.sqrt(min(1, h)))


@traced
def period_keys(record):
    return {a["timePeriod"] for a in record["attestations"] if a["timePeriod"]}


@traced
def compile_place(place, periods, reviewed, descriptions=None):
    """Return disjoint placements for one identity, or an auditable exclusion."""
    pid = int(place["id"])
    types = set(place["placeTypes"])
    locations = place["locations"]
    descriptions = descriptions or {}
    direct = SETTLEMENT | {MODERN}
    if not (
        types & direct
        or pid in reviewed
        or any(direct.intersection(loc["featureType"]) for loc in locations)
    ):
        return [], "outside settlement classification"
    if pid == 79283:  # Ad Ansam is unlocated. Its proxy is downtown Colchester.
        return [], "uncertain road station at city proxy"
    if pid in CURATED:
        return [], "curated: " + CURATED[pid]
    # Local occupation dates take precedence over the full regional period vocabulary.
    # The numeric bounds use astronomical years, inclusive at both ends.
    if pid == 79574:
        periods = {**periods, "roman": (47, 300), "late-antique": (300, 409)}
    elif pid == 116850368:
        periods = {**periods, "neolithic-eastern-med": (1 - 6500, 1 - 5700)}
    elif pid == 934825975:
        periods = {**periods, "neolithic-eastern-med": (1 - 6850, 1 - 5670)}
    precision = {
        f["id"]: f["properties"]["location_precision"] for f in place["features"]
    }
    names = []
    for n in place["names"]:
        label = (n["romanized"] or n["attested"] or "").split(",")[0].strip()
        if (
            label
            and n["associationCertainty"] == "certain"
            and n["nameType"] == "geographic"
        ):
            names.extend((key, label) for key in sorted(period_keys(n)))

    # A generic location can describe a single-purpose settlement record. On a mixed
    # record a cemetery, for example, cannot date the settlement alongside it.
    settlement_only = bool(types & direct) and not (types - direct - GENERIC)
    choices = []
    reasons = set()
    for loc in locations:
        features = set(loc["featureType"]) - GENERIC
        roles = set(loc["locationType"])
        # This v4.1 point is at Matara. The place description locates Sembel at Asmara.
        if (
            loc["uri"]
            == "https://pleiades.stoa.org/places/43832477/vici-org-location-of-sembel"
        ):
            reasons.add("point conflicts with described settlement")
            continue
        if roles & {"associated_modern", "relocated_modern"}:
            reasons.add("modern proxy")
            continue
        keys = period_keys(loc)
        # On mixed records an untyped point can be corroborated by a geographic
        # name of the settlement in the same period. Do not borrow its other dates.
        if not features and types & direct and not settlement_only:
            keys &= {k for k, _ in names if periods[k][0] < 1700}
        description = descriptions.get(loc["uri"])
        if description:
            keys.update(description[0])
        if not (
            description
            or features & direct
            or (not features and (settlement_only or (types & direct and keys)))
            or (pid in reviewed and features <= types)
        ):
            reasons.add("unmatched feature")
            continue
        geometry = loc["geometry"]
        if not geometry or precision.get(loc["id"]) != "precise":
            reasons.add("rough or absent geometry")
            continue
        xy = point_on_geometry(geometry)
        if not (-180 <= xy[0] <= 180 and -90 <= xy[1] <= 90):
            raise ValueError(f"{loc['uri']}: coordinate outside WGS84")
        if features == {MODERN} and MODERN not in types:
            reasons.add("modern proxy")
            continue
        radius = loc["accuracy_value"]
        rank = (
            {"certain": 0, "less-certain": 1, "uncertain": 2}[
                loc["associationCertainty"]
            ],
            radius if radius is not None else math.inf,
            "central_point" not in roles,
            loc["id"],
        )
        choices.append((rank, xy, keys, loc))

    if not choices:
        return [], ", ".join(sorted(reasons)) or "no direct location"
    choices.sort(key=lambda c: c[0])
    _, best_xy, _, _ = choices[0]
    # Resolve an ancient geographic name to the settlement only if the direct locations
    # agree. A modern name for an excavation is not evidence of modern occupation.
    if settlement_only and all(distance_m(best_xy, c[1]) <= 1000 for c in choices):
        choices[0][2].update(k for k, _ in names if periods[k][0] < 1700)

    spans = [
        (periods[k], i, k) for i, (_, _, keys, _) in enumerate(choices) for k in keys
    ]
    if not spans:
        return [], "no matched dated settlement evidence"
    # Different periods may have different locations. Choose once for each overlap so
    # there is exactly one centre at any date. Keep the original period keys for audit.
    bounds = sorted({v for (start, end), _, _ in spans for v in (start, end + 1)})
    placements = {}
    title = place["title"].strip()
    if not title or title == "Untitled":
        title = f"Unnamed settlement {pid}"
    for start, stop in zip(bounds, bounds[1:]):
        active = [(i, k) for (lo, hi), i, k in spans if lo <= start <= hi]
        if not active:
            continue
        index = min(i for i, _ in active)
        rank, xy, _, loc = choices[index]
        if index not in placements:
            placements[index] = dict(
                pleiades_id=pid,
                name=title,
                lat=xy[1],
                lon=xy[0],
                source=loc["uri"],
                accuracy_m=loc["accuracy_value"],
                certainty=loc["associationCertainty"],
                geometry=loc["geometry"]["type"],
                ambiguous=False,
                phases=[],
                periods=set(),
            )
            if loc["uri"] in descriptions and descriptions[loc["uri"]][1]:
                placements[index]["area_ha"] = descriptions[loc["uri"]][1]
        row = placements[index]
        row["ambiguous"] |= (
            rank[0] != 0
            or (loc["accuracy_value"] or 0) >= 1000
            or "approximate" in loc["title"].lower()
            or any(
                distance_m(xy, choices[i][1]) > max(1000, loc["accuracy_value"] or 0)
                for i, _ in active
            )
            or (
                place["reprPoint"] is not None
                and distance_m(xy, place["reprPoint"])
                > max(1000, loc["accuracy_value"] or 0)
            )
        )
        row["periods"].update(k for _, k in active)
        if row["phases"] and row["phases"][-1][1] == 2 - start:
            row["phases"][-1][1] = 2 - stop
        else:
            row["phases"].append([1 - start, 2 - stop])
    for row in placements.values():
        row["periods"] = sorted(row["periods"])
        dated = sorted(
            {
                (periods[k], label)
                for k, label in names
                if any(
                    periods[k][0] <= 1 - end and periods[k][1] >= 1 - start
                    for start, end in row["phases"]
                )
            },
            key=lambda entry: (
                entry[0][1] - entry[0][0],
                entry[1] != row["name"],
                entry,
            ),
        )
        row["names"] = [[1 - lo, 1 - hi, label] for (lo, hi), label in dated]
    return list(placements.values()), None


@traced
def merge_aliases(rows):
    """Resolve competing records only during their overlap, retaining unique phases."""
    groups = defaultdict(list)
    for row in rows:
        pid = row["pleiades_id"]
        groups[ALIASES.get(pid, pid)].append(row)
    result, merged = [], []
    for primary, group in groups.items():
        ids = sorted({r["pleiades_id"] for r in group})
        if len(ids) == 1:
            result.extend(group)
            continue
        merged.extend((i, primary) for i in ids if i != primary)
        # Prefer the more certain and accurate geometry, then the primary record.
        group.sort(
            key=lambda r: (
                {"certain": 0, "less-certain": 1, "uncertain": 2}[r["certainty"]],
                r["accuracy_m"] if r["accuracy_m"] is not None else math.inf,
                r["pleiades_id"] != primary,
                r["source"],
            )
        )
        bounds = sorted(
            {v for r in group for a, b in r["phases"] for v in (1 - a, 2 - b)}
        )
        by_source = {}
        for start, stop in zip(bounds, bounds[1:]):
            active = [
                r for r in group if any(a >= 1 - start >= b for a, b in r["phases"])
            ]
            if not active:
                continue
            row = active[0]
            dest = by_source.setdefault(
                row["source"],
                dict(
                    row,
                    pleiades_id=primary,
                    also_identified_as=[i for i in ids if i != primary],
                    phases=[],
                    names=[],
                    periods=[],
                ),
            )
            if dest["phases"] and dest["phases"][-1][1] == 2 - start:
                dest["phases"][-1][1] = 2 - stop
            else:
                dest["phases"].append([1 - start, 2 - stop])
            for other in active:
                dest["periods"] = sorted(set(dest["periods"]) | set(other["periods"]))
                for n in other["names"]:
                    if n not in dest["names"]:
                        dest["names"].append(n)
        for row in by_source.values():
            row["names"].sort(key=lambda n: (n[0] - n[1], n[2] != row["name"], n))
        result.extend(by_source.values())
    return result, merged


@traced
def bake(release, out, audit):
    # Use the pinned Git tree as the manifest. Refuse truncated or modified source files.
    manifest = subprocess.check_output(
        [
            "git",
            "-C",
            str(release),
            "ls-tree",
            "-r",
            REVISION,
            "data/json",
            "data/gis/time_periods.csv",
        ],
        text=True,
    )
    files = {}
    for line in manifest.splitlines():
        meta, path = line.split("\t")
        files[path] = meta.split()[-1]

    def read(path):
        raw = (release / path).read_bytes()
        header = f"blob {len(raw)}\0".encode()
        if hashlib.sha1(header + raw).hexdigest() != files[path]:
            raise ValueError(f"modified release file {path}")
        return raw

    vocabulary = "data/gis/time_periods.csv"
    periods = {
        r["key"]: (calendar_year(r["lower_bound"]), calendar_year(r["upper_bound"]))
        for r in csv.DictReader(io.StringIO(read(vocabulary).decode("utf-8-sig")))
    }
    # Five keys in the JSON are defined only in v4.1's data/rdf/time-periods.ttl.
    for key, lo, hi in (
        ("calcolithic-eurasian-cenieh", "3350 BC", "1850 BC"),
        ("bronze-eurasian-cenieh", "1850 BC", "1150 BC"),
        ("iron-age-iic-levant", "700 BC", "586 BC"),
        ("anuradhapura", "377 BC", "AD 1017"),
        ("polonnaruwa", "AD 1017", "AD 1232"),
    ):
        periods[key] = (calendar_year(lo), calendar_year(hi))
    reviewed = json.loads((SITES / "pleiades-reviewed.json").read_text())
    reviewed = {int(k) for k in reviewed}
    descriptions = {}
    with (SITES / "pleiades-description-periods.csv").open(encoding="utf-8") as f:
        for row in csv.DictReader(f):
            keys = row["attestations"].split(";")
            for key in keys:
                if "/" in key:
                    lo, hi = key.replace("BC", " BC").replace("AD", "AD ").split("/")
                    periods[key] = calendar_year(lo), calendar_year(hi)
                elif key not in periods:
                    raise ValueError(f"{row['site']}: unknown period {key}")
            area = float(row["area_ha"]) if row["area_ha"] else None
            descriptions[row["location"]] = (keys, area)
    counts = Counter()
    excluded = defaultdict(list)
    rows = []
    for path in sorted(p for p in files if p.endswith(".json")):
        place = json.loads(read(path))
        added, why = compile_place(place, periods, reviewed, descriptions)
        if why == "outside settlement classification":
            counts["outside"] += 1
            continue
        counts["candidate"] += 1
        if why:
            counts["merged" if why.startswith("curated: ") else "skipped"] += 1
            excluded[why].append(int(place["id"]))
        else:
            counts["imported"] += 1
            rows.extend(added)
    rows, merged = merge_aliases(rows)
    for secondary, primary in merged:
        counts["imported"] -= 1
        counts["merged"] += 1
        excluded[f"same settlement as {primary}"].append(secondary)
    rows.sort(key=lambda r: (r["lat"], r["pleiades_id"], r["source"]))
    out.write_text(
        '{"version":1,"sites":[\n'
        + ",\n".join(
            json.dumps(r, ensure_ascii=False, separators=(",", ":")) for r in rows
        )
        + "\n]}\n",
        encoding="utf-8",
        newline="\n",
    )
    report = dict(
        revision=REVISION,
        places=counts["candidate"] + counts["outside"],
        **counts,
        placements=len(rows),
        reasons={reason: sorted(ids) for reason, ids in sorted(excluded.items())},
    )
    audit.write_text(
        json.dumps(report, ensure_ascii=False, separators=(",", ":"), sort_keys=True)
        + "\n",
        encoding="utf-8",
        newline="\n",
    )
    return report
