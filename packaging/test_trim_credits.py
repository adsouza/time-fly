import gzip
import json

import pytest

import trim_credits


def write(path, rows):
    path.parent.mkdir(parents=True, exist_ok=True)
    with gzip.open(path, "wt", encoding="utf-8") as out:
        out.writelines(json.dumps(row, ensure_ascii=False) + "\n" for row in rows)


def read(path):
    with gzip.open(path, "rt", encoding="utf-8") as rows:
        return [json.loads(row) for row in rows]


def test_only_the_credits_of_used_features_stay(tmp_path):
    roads = tmp_path / "historical-roads/sources.jsonl.gz"
    borders = tmp_path / "ohm-political/features.jsonl.gz"
    write(roads, [
        ["w1", "included", None, {"highway": "path", "source": "Ordnance Survey", "License": "CC BY 4.0",
                                  "start_date:source": "map", "source2:date": "1900"}, [7, 8]],
        ["w2", "included", None, {"highway": "path", "resource": "coal"}, [7]],
        ["w3", "included", None, {"highway": "path"}, [8]],
        ["w4", "skipped", "undated", {"source": "TIGER"}, []],
        ["r7", "merged", None, {"route": "road", "attribution": "Städte"}, []],
        ["r8", "merged", None, {"route": "road"}, []],
    ])
    write(borders, [
        {"id": "r1", "kind": "admin", "span": [1, 2], "credits": ["w5"],
         "tags": {"name": "Rome", "source:1:name": "Atlas"}},
        {"id": "r2", "kind": "admin", "span": [1, 2], "tags": {"name": "Gaul"}},
    ])
    trim_credits.main(tmp_path)
    assert read(roads) == [
        ["w1", "included", None, {"source": "Ordnance Survey", "License": "CC BY 4.0",
                                  "start_date:source": "map", "source2:date": "1900"}, [7]],
        ["w2", "included", None, {}, [7]],
        ["r7", "merged", None, {"attribution": "Städte"}, []],
    ]
    assert read(borders) == [{"id": "r1", "tags": {"source:1:name": "Atlas"}}]


def test_a_ledger_without_credits_is_refused(tmp_path):
    ledger = tmp_path / "ledger.gz"
    write(ledger, [{"id": "r2", "tags": {"name": "Gaul"}}])
    with pytest.raises(ValueError, match="no credits"):
        trim_credits.rewrite(ledger, trim_credits.trim_borders)
