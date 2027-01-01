"""Safe JSON-based disk cache for baker scripts (replaces pickle)."""

from __future__ import annotations

import base64
import json
import os
from pathlib import Path
from typing import Any

from .log import traced

_TAG = "__tf_type__"


def _encode(value: Any) -> Any:
    """Convert Python cache values (JSON scalars, lists, dicts, tuples, bytes) to JSON data."""
    if value is None or isinstance(value, (bool, int, float, str)):
        return value
    if isinstance(value, (bytes, bytearray, memoryview)):
        return {_TAG: "bytes", "b64": base64.b64encode(bytes(value)).decode("ascii")}
    if isinstance(value, tuple):
        return {_TAG: "tuple", "items": [_encode(item) for item in value]}
    if isinstance(value, list):
        return [_encode(item) for item in value]
    if isinstance(value, dict):
        if _TAG in value or not all(isinstance(k, str) for k in value):
            return {_TAG: "dict", "items": [[_encode(k), _encode(v)] for k, v in value.items()]}
        return {k: _encode(v) for k, v in value.items()}
    raise TypeError(f"unsupported cache value type: {type(value).__name__}")


def _decode(value: Any) -> Any:
    """Restore Python values produced by :func:`_encode`."""
    if value is None or isinstance(value, (bool, int, float, str)):
        return value
    if isinstance(value, list):
        return [_decode(item) for item in value]
    if isinstance(value, dict):
        tag = value.get(_TAG)
        if tag is not None:
            if tag == "bytes":
                return base64.b64decode(value["b64"].encode("ascii"))
            if tag == "tuple":
                return tuple(_decode(item) for item in value["items"])
            if tag == "dict":
                return {_decode(k): _decode(v) for k, v in value["items"]}
            raise ValueError(f"unknown cache tag: {tag!r}")
        return {k: _decode(v) for k, v in value.items()}
    raise TypeError(f"unsupported JSON value type: {type(value).__name__}")


@traced
def load_cache(path: str | os.PathLike[str]) -> Any:
    """Load a cache file written by :func:`save_cache`."""
    with open(path, "r", encoding="utf-8") as fh:
        return _decode(json.load(fh))


@traced
def save_cache(path: str | os.PathLike[str], value: Any) -> Any:
    """Atomically write ``value`` to ``path`` as tagged JSON and return ``value``."""
    target = Path(path)
    target.parent.mkdir(parents=True, exist_ok=True)
    tmp = target.with_name(f"{target.name}.tmp")
    with open(tmp, "w", encoding="utf-8") as fh:
        json.dump(_encode(value), fh, separators=(",", ":"))
    os.replace(tmp, target)
    return value
