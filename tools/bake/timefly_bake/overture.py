"""The file listing of an Overture Maps release, shared by the bakers.

Overture withdraws a release about two months after publishing it, and its store answers the
listing of a release it no longer has with an empty page, not an error. A bake that took that
for "nothing is here" would make a harbour's land sea, so a listing names files or raises.
"""

from __future__ import annotations

import re
import urllib.parse
import urllib.request

from .log import traced

HOST = "https://overturemaps-us-west-2.s3.amazonaws.com"
_TIMEOUT_S = 60


class NoFilesError(RuntimeError):
    """The release has no files of the theme and type asked for."""


@traced
def keys(release: str, theme: str, kind: str, opener=None) -> list[str]:
    """The parquet files of one type, in name order (:data:`HOST` ``/`` key is the URL)."""
    opener = opener or urllib.request.build_opener()
    out, token = [], None
    while True:
        query = {"list-type": "2", "prefix": f"release/{release}/theme={theme}/type={kind}/"}
        if token:
            query["continuation-token"] = token
        # Any status but success raises.
        url = f"{HOST}/?{urllib.parse.urlencode(query)}"
        with opener.open(url, timeout=_TIMEOUT_S) as response:
            page = response.read().decode()
        out += re.findall(r"<Key>([^<]*\.parquet)</Key>", page)
        more = re.search(r"<NextContinuationToken>([^<]*)</NextContinuationToken>", page)
        if not more:
            break
        token = more.group(1)
    if not out:
        raise NoFilesError(
            f"Overture release {release} lists no {theme}/{kind} files; it may have been "
            f"withdrawn (the current ones are under {HOST}/?prefix=release/&delimiter=/)"
        )
    return sorted(out)
