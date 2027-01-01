# Castles of the World

`castles.json` holds 9,461 castles, fortresses, palaces and ruins outside the curated landmarks in
[`landmarks.json`](../landmarks.json) and the dated buildings imported from OpenHistoricalMap.
The game reads it in `timefly_core::landmarks::castles` as generic tier-2 landmarks without
captions (rank 0, group `castles`), and `timefly_landmarks_castles::generic` builds their
schematic models.

## Source and licence

| Source | What it gives | Licence |
| --- | --- | --- |
| [Castles of the World v2.5.0](https://github.com/Flightmussy/castlemap-dataset/tree/b066dcd88fb1b4aa922c71a200864f39cc71e9a8) (`Flightmussy/castlemap-dataset`, DOI [`10.5281/zenodo.21322359`](https://doi.org/10.5281/zenodo.21322359)), pinned in [`data/sources.json`](../../sources.json) | Wikidata QID, English name, category (`castle`, `fortress`, `palace`, `ruin`), WGS84 `lat`/`lon`, founding `year` (negative = BCE, no year zero), `year_approx`, `century`, `fame_rank` | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |

Curated upstream from Wikidata (CC0). Only factual columns are imported; Wikipedia URLs, Wikimedia
Commons photo URLs, photographer credits and photo licences are stripped and never bundled.

## Format

One compact row per site, sorted by `(fame_rank, qid)`:

`[qid, name, category, lat, lon, built, approx, fame_rank]`

- `category`: `0` = `castle`, `1` = `fortress`, `2` = `palace`, `3` = `ruin`.
- `built`: chronology founding year (negative = BCE, no year zero); `0` = unknown. Converted to
  astronomical `CalendarYear` via `CalendarYear::from_chronology` when loading.
- `approx`: `1` when the founding year is marked approximate upstream (or derived from a century
  fallback), else `0`.
- `fame_rank`: upstream global rank (`1..=9911`), used to scale schematic footprint sizes within
  compact bounds so adjacent city palaces remain separated.

## Category, dating and ruin rules

- **`castle` (3,256), `fortress` (1,552), `palace` (2,218):** rendered as `State::Built` from
  their founding year with distinct schematic silhouettes (keep + curtain wall + corner towers;
  low bastioned walls + citadel; courtyard/U-plan residential palace with hipped roofs) and broad
  regional masonry.
- **`ruin` (2,435):** upstream provides founding dates only, **not** destruction or abandonment
  dates. Rather than fabricating destruction years, ruins stand as `State::Ruined` (broken stone
  walls, partial tower stub and fallen blocks) from their documented founding year, captioned
  `ruins (founded ...)` so deep-time stops never portray ancient ruins such as Los Millares as
  intact castles. Site-specific intact-to-ruin dates can replace an entry later in `landmarks.json`.
- **Undated sites (1,976 with `built = 0`):** no founding year is invented; they load at
  `CalendarYear::PRESENT` (2026 CE) and appear only at the Present stop, mirroring
  [`power_plants`](../power_plants/README.md).
- **BCE years (105):** preserved through `CalendarYear::from_chronology` (no year zero).

## Deduplication

From 9,911 upstream records, 450 are dropped before writing `castles.json` (plus a runtime
`shares_site` overlap check in `castles.rs`):

| Rule | Dropped |
| --- | ---: |
| `landmark_overlap` — oriented-rectangle overlap (+10 m margin) with `landmarks.json` footprints, precincts or ruins | 216 |
| `ohm_wikidata` — exact Wikidata QID match in OHM `linked-sources.jsonl.gz` and `sources.jsonl.gz` | 183 |
| `internal_proximity` — within 40 m of a higher-`fame_rank` row in `castles.csv` | 25 |
| `landmark_name` — normalized name / token match within 1.5 km against non-overlapping `landmarks.json` entries (excluding non-fort categories such as bridges, churches and civic halls for substring matches) | 19 |
| `covered_line_or_wall` — Great Wall (`Q12501`, `Q1190340`, `Q111192246`), Hadrian's Wall (`Q57357`), City Wall of Nanjing (`Q927701`) | 5 |
| `armory` — overlap or within 120 m of `armories.json` | 2 |
| `monastery` / `stadium_or_power_plant` | 0 |

## Reproduction

```sh
cd tools/bake && uv run timefly-fetch --sources ../../data/sources.json --raw ../../data/raw
python3 packaging/fetch_tables.py --with-records
uv run --script tools/bakers/bake_castles.py bake \
  data/raw/castles/castles.csv data/landmarks/castles/castles.json
```

(Pass `--ohm-sources PATH` if reading `sources.jsonl.gz` from another path.)
