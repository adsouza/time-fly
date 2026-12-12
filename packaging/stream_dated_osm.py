"""Feed the 2026-12-07 OSM planet to extract_dated_osm using bounded S3 reads."""
import concurrent.futures
import os
import subprocess
from pathlib import Path

URL = "https://osm-planet-us-west-2.s3.us-west-2.amazonaws.com/planet/pbf/2026/planet-261207.osm.pbf"
ETAG = '"78aa6263db98168d51a861db921313cd-5743"'
# Verified PBF block offsets. Ranges overlap at each type transition. The reader
# requests just one object type per pass, so no object is processed twice.
RANGES = [
    ("relations", 95000097373, 96336880702),
    ("ways", 62000858585, 96000164892),
    ("nodes", 187, 67002046535),
]
CHUNK = 16 * 1024**2


def fetch(start, stop):
    body = subprocess.check_output([
        "curl", "-fsSL", "--max-time", "90", "--retry", "6", "--retry-all-errors",
        "-H", f"If-Match: {ETAG}", "-r", f"{start}-{stop - 1}", URL,
    ])
    if len(body) != stop - start:
        raise ValueError(f"wrong response length at {start}")
    return body


def stream():
    header = fetch(0, RANGES[-1][1])
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        for name, first, stop in RANGES:
            with open(name + ".pipe", "wb") as out:
                out.write(header)
                todo = iter(range(first, stop, CHUNK))
                pending = []
                written = 0
                while True:
                    while len(pending) < 12 and (start := next(todo, None)) is not None:
                        pending.append(pool.submit(fetch, start, min(start + CHUNK, stop)))
                    if not pending:
                        break
                    written += out.write(pending.pop(0).result())
                    if written % (1024**3) < CHUNK:
                        print(name, written, flush=True)


if __name__ == "__main__":
    for name, *_ in RANGES:
        os.mkfifo(name + ".pipe")
    child = subprocess.Popen(["./extract_dated_osm"])
    try:
        stream()
        if child.wait():
            raise RuntimeError("planet extraction failed")
    finally:
        if child.poll() is None:
            child.kill()
            child.wait()
        for name, *_ in RANGES:
            Path(name + ".pipe").unlink()
