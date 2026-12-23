"""The Overture listing: every page is read, and a release that is gone is an error."""

from __future__ import annotations

import io
import urllib.error
from urllib.parse import parse_qs, urlsplit

import pytest

from timefly_bake import overture

PREFIX = "release/2026-11-18.0/theme=base/type=land/"


class Store:
    """An opener that answers each listing with the next of `pages`."""

    def __init__(self, *pages):
        self.pages = list(pages)
        self.queries = []

    def open(self, url, timeout):
        self.queries.append(parse_qs(urlsplit(url).query))
        page = self.pages.pop(0)
        if isinstance(page, Exception):
            raise page
        return io.BytesIO(page.encode())


def page(*names, more=None):
    keys = "".join(f"<Contents><Key>{PREFIX}{n}</Key></Contents>" for n in names)
    token = f"<NextContinuationToken>{more}</NextContinuationToken>" if more else ""
    return f"<ListBucketResult>{token}{keys}</ListBucketResult>"


def test_every_page_is_read():
    store = Store(page("b.parquet", "_SUCCESS", more="next/+="), page("a.parquet"))
    got = overture.keys("2026-11-18.0", "base", "land", opener=store)
    assert got == [f"{PREFIX}a.parquet", f"{PREFIX}b.parquet"]
    assert [q["prefix"] for q in store.queries] == [[PREFIX], [PREFIX]]
    assert store.queries[1]["continuation-token"] == ["next/+="]


def test_a_withdrawn_release_is_an_error():
    with pytest.raises(overture.NoFilesError, match="2026-11-18.0 lists no base/land files"):
        overture.keys("2026-11-18.0", "base", "land", opener=Store(page()))


def test_a_refusal_is_an_error():
    refused = urllib.error.HTTPError("url", 503, "Slow Down", None, None)
    with pytest.raises(urllib.error.HTTPError):
        overture.keys("2026-11-18.0", "base", "land", opener=Store(page("a.parquet", more="t"), refused))
