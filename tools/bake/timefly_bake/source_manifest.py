"""One interpretation of sources.json for fetch, climate and the CI cache key.

This module also runs under the isolated system Python before dependencies are
installed. Keep it standard-library only. Leave source-specific fields intact
so that changes to any pin or source metadata affect the relevant cache key.
"""
from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import PurePosixPath
from urllib.parse import urlsplit


class SourcesError(ValueError):
    """A source manifest has invalid or ambiguous entries."""


def _unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise SourcesError(f"duplicate JSON field {key!r}")
        result[key] = value
    return result


def _index(doc, section, field):
    rows = doc.get(section, [])
    if not isinstance(rows, list):
        raise SourcesError(f"{section} must be a list")
    entries = {}
    seen = set()
    for i, row in enumerate(rows):
        key = row.get(field) if isinstance(row, dict) else None
        if not isinstance(key, str) or not key.strip():
            raise SourcesError(f"{section}[{i}] needs a non-empty {field}")
        folded = key.casefold() if field == "path" else key
        if folded in seen:
            raise SourcesError(f"duplicate {section} {field} {key!r}")
        seen.add(folded)
        entries[key] = row
    return entries


@dataclass(frozen=True)
class SourceManifest:
    files: dict[str, dict]
    range_read: dict[str, dict]

    @staticmethod
    def accepts_url(url: object) -> bool:
        """Both download modes require HTTPS, with loopback HTTP for test fixtures."""
        if not isinstance(url, str):
            return False
        try:
            parts = urlsplit(url)
            _ = parts.port  # Also reject malformed and out-of-range ports.
        except ValueError:
            return False
        if parts.scheme == "http":
            return parts.hostname in {"127.0.0.1", "localhost", "::1"}
        return parts.scheme == "https" and bool(parts.hostname)

    @classmethod
    def parse(cls, data: str) -> SourceManifest:
        try:
            doc = json.loads(data, object_pairs_hook=_unique_object)
        except json.JSONDecodeError as exc:
            raise SourcesError(str(exc)) from exc
        if not isinstance(doc, dict):
            raise SourcesError("expected a source manifest object")
        files = _index(doc, "files", "path")
        paths = {key.casefold() for key in files}
        for path in files:
            if "\\" in path or "\0" in path or any(p in ("", ".", "..") for p in path.split("/")):
                raise SourcesError(f"path {path!r} must stay inside the raw directory")
            for parent in PurePosixPath(path).parents:
                if str(parent).casefold() in paths:
                    raise SourcesError(f"{path!r} uses file {str(parent)!r} as a directory")
        return cls(files, _index(doc, "range_read", "name"))
