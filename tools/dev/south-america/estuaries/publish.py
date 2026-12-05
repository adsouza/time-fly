import base64
import csv
import html
import json
import subprocess
from pathlib import Path

from atlas import render
from grade import D, records, routes, eurasia

assert len(records) == (
    len(json.loads(Path("../terminal_ids.json").read_text())) if eurasia else 714
) and all(r["status"] != "Unverified" for r in records)


def payload(rs):
    return json.dumps(
        {
            r["id"]: [
                [[round(x, 7), round(y, 7)] for x, y in g] for g in routes[r["id"]]
            ]
            for r in rs
        },
        separators=(",", ":"),
    ).encode()


def br(b):
    return subprocess.check_output(["brotli", "-q", "6", "-c"], input=b)


with (D / "storage.csv").open("w") as f:
    w = csv.writer(f)
    w.writerow(["region", "scenario", "outlets", "km", "raw_bytes", "brotli_q6_bytes"])
    regions = (
        [
            ("eu", "Europe and Middle East"),
            ("as", "Asia"),
            ("si", "Siberia"),
            ("au", "Asian islands"),
        ]
        if eurasia
        else [("af", "Africa"), ("sa", "South America")]
    )
    for key, region in regions + [("all", "Combined")]:
        recs = [r for r in records if key == "all" or r["region"] == key]
        for label, tiers in [
            ("New", ["High"]),
            ("With Amazon", ["High", "Reference"]),
            ("Including review", ["High", "Reference", "Review"]),
        ]:
            if eurasia and label == "With Amazon":
                continue
            rs = [r for r in recs if r["status"] in tiers]
            b = payload(rs)
            z = br(b)
            assert subprocess.check_output(["brotli", "-d", "-c"], input=z) == b
            w.writerow(
                [
                    region,
                    label,
                    len(rs),
                    round(sum(r["km"] for r in rs), 2),
                    len(b),
                    len(z),
                ]
            )
            if key == "all" and label == ("New" if eurasia else "With Amazon"):
                (D / "overlay.json.br").write_bytes(z)
                fc = dict(
                    type="FeatureCollection",
                    attribution="© OpenStreetMap contributors ODbL via OpenFreeMap / OpenMapTiles. HydroRIVERS v1. ESA WorldCover 2021 v200.",
                    features=[
                        dict(
                            type="Feature",
                            geometry=dict(
                                type="MultiLineString", coordinates=routes[r["id"]]
                            ),
                            properties=r,
                        )
                        for r in rs
                    ],
                )
                (D / "overlay.geojson").write_text(json.dumps(fc, ensure_ascii=False))
        if key != "all":
            high = [r for r in recs if r["status"] == "High"]
            for j in range(0, len(high), 3):
                render(high[j : j + 3], region, j // 3 + 1)
page = """<!doctype html><meta charset=utf-8><title>Estuary atlas</title><style>body{font:17px system-ui;color:#153449;background:#f7f6f1;margin:0 auto;max-width:1450px;padding:2%}header{position:sticky;top:0;background:#f7f6f1;padding:10px 0}input,select{padding:8px;font-size:16px}h2{font-size:21px;margin:1em 0 5px}img{width:100%}b{color:#b53916}span{display:inline-block;width:50%;font-weight:bold;color:#175494}small{display:block;margin:8px 0 14px}</style><h1>Estuary atlas · 714 outlets</h1>104 mapped proposals including the Amazon. The 610 unresolved outlets have no qualifying line. Scores rank geometric evidence, not the probability of a correct mouth. Each pair uses a shared scale with north up. Review and rejected routes are excluded from the overlay.<small>HydroRIVERS v1 · OpenFreeMap © OpenMapTiles © <a href="https://openstreetmap.org/copyright">OpenStreetMap contributors</a> · ESA WorldCover 2021 v200. Map backgrounds use generalized water polygons.</small><header><input placeholder="River or ID" oninput="filterRows()" id="query"> <select onchange="filterRows()" id="tier"><option value="">All tiers</option><option>High</option><option>Reference</option><option>Review</option><option>Reject</option><option>Unresolved</option></select> <select id="reg" onchange="filterRows()"><option value="">Both regions</option><option value="af">Africa</option><option value="sa">South America</option></select> <strong id="count"></strong><p><span>Before · HydroRIVERS</span><b>After · Proposed extension</b></p></header>"""
if eurasia:
    page = (
        page.replace("714 outlets", f"{len(records):,} Eurasian outlets")
        .replace(
            "104 mapped proposals including the Amazon. The 610 unresolved",
            f"{len(routes)} mapped proposals. The {len(records) - len(routes)} unresolved",
        )
        .replace("Both regions", "All source regions")
        .replace(
            '<option value="af">Africa</option><option value="sa">South America</option>',
            "".join(f'<option value="{k}">{v}</option>' for k, v in regions),
        )
    )
for r in records:
    i = r["id"]
    page += f"""<section data-tier="{r["status"]}" data-reg="{r["region"]}"><h2>{html.escape(r["name"] or "Unresolved")} · {i} · {r["status"]} {r["score"]}</h2>"""
    if i in routes:
        page += f"""<small>+{r["km"]} km · {r["water_pct"]}% water · {r["gap_km"]} km join · {r["reason"]}</small><img loading="lazy" src="data:image/png;base64,{base64.b64encode(Path(i + ".png").read_bytes()).decode()}">"""
    else:
        page += f"<small>{r['lat']}, {r['lon']} · {r['discharge']} m³/s</small>"
    page += "</section>"
page += """<script>function filterRows(){let n=0;for(let el of document.querySelectorAll('section')){el.hidden=!!((tier.value&&el.dataset.tier!=tier.value)||(reg.value&&el.dataset.reg!=reg.value)||!el.textContent.toLowerCase().includes(query.value.toLowerCase()));if(!el.hidden)n++}document.getElementById('count').textContent=n+' outlets'}filterRows()</script>"""
(D / "atlas.html").write_text(page)
