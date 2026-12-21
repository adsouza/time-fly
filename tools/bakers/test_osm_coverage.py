"""Coverage must use the same country outlines as the region bake."""
import hashlib
import json
from pathlib import Path

import pytest

import osm_coverage


def test_countries_use_the_exact_region_pin(tmp_path, monkeypatch):
    monkeypatch.setattr(osm_coverage, "PROJECT", tmp_path)
    raw = b'{"features": []}'
    outline = tmp_path / "countries.geojson"
    outline.write_bytes(raw)
    data = tmp_path / "data"
    data.mkdir()
    pin = {
        "path": osm_coverage.ADMIN0,
        "url": "https://example.org/countries",
        "sha256": hashlib.sha256(raw).hexdigest(),
        "bytes": len(raw),
        "licence": "public domain",
    }
    other = dict(pin, path="other/" + Path(pin["path"]).name, sha256="0" * 64)
    (data / "sources.json").write_text(json.dumps({"files": [other, pin]}))
    assert list(osm_coverage._countries(outline)) == []
    outline.write_bytes(raw + b" ")
    with pytest.raises(ValueError, match="Natural Earth"):
        list(osm_coverage._countries(outline))
