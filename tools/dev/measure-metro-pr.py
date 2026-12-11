# /// script
# requires-python = ">=3.10"
# dependencies = ["playwright==1.58.0"]
# ///
"""Compare two served Time Fly builds on a matched Present-day metro approach."""

import argparse
import json
import re
from contextlib import closing
from pathlib import Path
from urllib.parse import urlencode, urlsplit, urlunsplit

from playwright.sync_api import TimeoutError as PlaywrightTimeoutError
from playwright.sync_api import sync_playwright

FIXTURE = Path(__file__).resolve().parents[2] / "docs/testing/metros/approaches.json"
FLIGHT = re.compile(
    r"^flight \(75 s path\): frames (\d+), median ([\d.]+) ms, p95 ([\d.]+) ms", re.M
)
END = "end region bench summary"
INTERACTIVE = "region bench: globe interactive, settling"


def flight_url(site, eye):
    url = urlsplit(site)
    if (
        url.scheme not in ("http", "https")
        or not url.netloc
        or url.query
        or url.fragment
    ):
        raise ValueError("use an HTTP(S) site URL without a query or fragment")
    query = urlencode(
        {"region": f"{eye[0]},{eye[1]},0", "region-bench": "", "new-flight": ""}
    )
    return urlunsplit(url._replace(query=query))


def measure(browser, url):
    with closing(
        browser.new_context(
            viewport={"width": 960, "height": 600}, service_workers="block"
        )
    ) as context:
        page = context.new_page()
        session = context.new_cdp_session(page)
        interactive = []

        def on_console(event):
            if any(INTERACTIVE in str(arg.get("value", "")) for arg in event["args"]):
                interactive.append(event["timestamp"])

        session.on("Runtime.consoleAPICalled", on_console)
        session.send("Runtime.enable")
        page.add_init_script("""performance.setResourceTimingBufferSize(20000);
            performance.addEventListener('resourcetimingbufferfull', () => { window.transferBufferFull = true; });""")
        flight = []
        generated = []
        errors = []

        def read_line(message):
            if "generation:" in message.text:
                generated.extend(
                    re.findall(
                        r"^generation: .*?fallback (yes|no)$", message.text, re.M
                    )
                )
            match = FLIGHT.search(message.text)
            if match and int(match[1]) > 0:
                flight.append((float(match[2]), float(match[3])))

        def check_response(response):
            if response.status >= 400:
                errors.append(f"HTTP {response.status} {response.url}")

        page.on("console", read_line)
        page.on("pageerror", lambda err: errors.append(str(err)))
        page.on("response", check_response)
        try:
            with page.expect_console_message(
                predicate=lambda msg: END in msg.text, timeout=240_000
            ):
                page.goto(url, wait_until="domcontentloaded")
        except PlaywrightTimeoutError as exc:
            raise RuntimeError(
                f"benchmark timed out at {url}: {errors or 'no completion summary'}"
            ) from exc
        if errors:
            raise RuntimeError(f"benchmark errors at {url}: {errors}")
        if not interactive or not flight or set(generated) != {"no"}:
            raise RuntimeError(
                f"incomplete benchmark at {url}: check globe, terrain and flight results"
            )
        transfer = page.evaluate("""() => {
            if (window.transferBufferFull) throw Error('resource timing buffer overflow');
            const entries = [...performance.getEntriesByType('navigation'), ...performance.getEntriesByType('resource')];
            const downloads = entries.filter(e => new URL(e.name).origin === location.origin && e.transferSize > 0);
            const wasm = downloads.find(e => new URL(e.name).pathname.endsWith('/timefly_bg.wasm'));
            if (!wasm?.encodedBodySize) throw Error('no measured WASM download');
            return { origin: performance.timeOrigin, body: downloads.reduce((sum, e) => sum + e.encodedBodySize, 0),
                     wasm: wasm.encodedBodySize };
        }""")
        return (
            transfer["body"],
            transfer["wasm"],
            round(interactive[0] - transfer["origin"]),
            *flight[0],
        )


def main():
    routes = {
        f"{metro['id']}-{i}": centre
        for metro in json.loads(FIXTURE.read_text())
        for i, centre in enumerate(metro["centres"], 1)
    }
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", help="URL of the served base build")
    parser.add_argument("head", help="URL of the served PR build")
    parser.add_argument(
        "approach",
        choices=routes,
        metavar="APPROACH",
        help="component ID from the metro fixture",
    )
    parser.add_argument(
        "--runs", type=int, default=2, help="pairs of cold runs (default 2)"
    )
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("--runs must be positive")
    eye = routes[args.approach]["eye"]
    try:
        urls = [flight_url(site, eye) for site in (args.base, args.head)]
    except ValueError as exc:
        parser.error(str(exc))
    flags = [
        "--enable-unsafe-webgpu",
        "--ignore-gpu-blocklist",
        "--disable-renderer-backgrounding",
    ]
    with sync_playwright() as pw, closing(
        pw.chromium.launch(channel="chrome", args=flags)
    ) as browser:
        print(
            f"**{args.approach}** · Present · Chrome {browser.version} WebGPU · 960 × 600\n"
        )
        print(
            "| Pair | Build | Download (B) | WASM (B) | Interactive (ms) | Flight median (ms) | Flight p95 (ms) |"
        )
        print("|---:|---|---:|---:|---:|---:|---:|", flush=True)
        for pair in range(args.runs):
            results = {}
            for index in (0, 1) if pair % 2 == 0 else (1, 0):
                results[index] = measure(browser, urls[index])
            base, head = results[0], results[1]
            delta = [h - b for b, h in zip(base, head)]
            for label, values in (
                ("Base", base),
                ("Head", head),
                ("Head − base", delta),
            ):
                body, wasm, startup, median, p95 = values
                print(
                    f"| {pair + 1} | {label} | {body:,} | {wasm:,} | {startup:,} | {median:.2f} | {p95:.2f} |",
                    flush=True,
                )


if __name__ == "__main__":
    main()
