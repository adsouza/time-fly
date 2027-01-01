"""Unit tests for timefly_bake.cache."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

_BAKE = str(Path(__file__).resolve().parents[1])
if _BAKE not in sys.path:
    sys.path.insert(0, _BAKE)

from timefly_bake.cache import _decode, load_cache, save_cache


class CacheTests(unittest.TestCase):
    def test_roundtrip_mixed_types(self) -> None:
        sample = (
            [
                {"subtype": "water", "geometry": b"\x01\x02\x00\xff", "meta": (1, 2.5, True, None)},
                {"__tf_type__": "literal", 7: "non-string key"},
            ],
            [("road", [(1.0, 2.0), (3.0, 4.0)])],
        )
        with tempfile.TemporaryDirectory() as td:
            path = Path(td) / "nested" / "rows.json"
            save_cache(path, sample)
            self.assertEqual(load_cache(path), sample)
            self.assertFalse(path.with_name("rows.json.tmp").exists())

    def test_unknown_tag_rejected(self) -> None:
        with self.assertRaises(ValueError):
            _decode({"__tf_type__": "pickle", "data": "boom"})

    def test_unsupported_type_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            path = Path(td) / "bad.json"
            with self.assertRaises(TypeError):
                save_cache(path, object())
            self.assertFalse(path.exists())

    def test_file_is_valid_json(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            path = Path(td) / "item.json"
            save_cache(path, {"wkb": b"abc"})
            raw = json.loads(path.read_text(encoding="utf-8"))
            self.assertEqual(raw["wkb"]["__tf_type__"], "bytes")


if __name__ == "__main__":
    unittest.main()
