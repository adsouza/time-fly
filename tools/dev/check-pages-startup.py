"""Exercise the staged Pages build with headless Chrome, with WebGPU and without.

Run with uv run --with playwright==1.58.0 tools/dev/check-pages-startup.py _site
"""

import argparse
import asyncio
import re
import sys
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread

from playwright.async_api import Error as PlaywrightError
from playwright.async_api import TimeoutError as PlaywrightTimeoutError
from playwright.async_api import async_playwright, expect

# The game's bindings, with or without the deploy's build tag (`timefly.js?v=<commit>`). A glob
# must match the whole URL, query included, so a plain `**/timefly.js` misses a tagged request.
BINDINGS = re.compile(r"/timefly\.js(?:\?|$)")
WEBGL_BINDINGS = re.compile(r"/timefly_webgl\.js(?:\?|$)")
# Where the game fetches its map surveys (`survey_assets` in crates/timefly/src/lib.rs). The site
# itself comes from this machine, so nothing else can be out of service for a moment.
SURVEYS = "https://raw.githubusercontent.com/**"
SURVEY_WAITS_S = (1, 3, 9)
# The tables that the globe opens on. The others come while the player looks around.
GLOBE_TABLES = frozenset(
    line
    for line in (Path(__file__).parents[2] / "data/globe_tables.txt").read_text().splitlines()
    if line and not line.startswith("#")
)


class SiteServer(ThreadingHTTPServer):
    """Serves the site, and says nothing of the files a closed page no longer wants."""

    # The globe loads its frame files concurrently.
    request_queue_size = 256

    def handle_error(self, request, client_address):
        # Closing a page drops whatever it was still fetching. A drop that matters fails the check
        # that was waiting for the file, so the traceback here would only bury real errors.
        if not isinstance(sys.exception(), ConnectionError):
            super().handle_error(request, client_address)


def _page_closed(route):
    """Returns True when the route's page is already closed or cannot be accessed."""
    try:
        return route.request.frame.page.is_closed()
    except PlaywrightError:
        return True


def _is_closed_error(route, error):
    """Returns True when an error reflects a closed page, context, or browser."""
    return type(error).__name__ == "TargetClosedError" or _page_closed(route)


async def _continue_route(route):
    """Continues a route, ignoring errors if its page closed first."""
    try:
        await route.continue_()
    except PlaywrightError as error:
        if not _is_closed_error(route, error):
            raise


async def fetch_survey(route):
    """Asks again while the survey host is out of service, and names a file it never gave."""
    if _page_closed(route):
        return
    url = route.request.url
    for wait in (*SURVEY_WAITS_S, None):
        try:
            response = await route.fetch()
        except PlaywrightError as error:
            if _is_closed_error(route, error):
                return
            response, trouble = None, error.message
        else:
            if response.status < 500:
                try:
                    return await route.fulfill(response=response)
                except PlaywrightError as error:
                    if _is_closed_error(route, error):
                        return
                    raise
            trouble = f"HTTP {response.status}"
        if wait is None:
            break
        print(f"{trouble} for {url}, asking again in {wait} s", flush=True)
        await asyncio.sleep(wait)
        if _page_closed(route):
            return
    print(f"{trouble} for {url}, given up", flush=True)
    try:
        if response is None:
            await route.abort()
        else:
            await route.fulfill(response=response)
    except PlaywrightError as error:
        if not _is_closed_error(route, error):
            raise


def told(message):
    """A console message, with the address Chrome's "Failed to load resource" leaves out."""
    address = message.location["url"]
    if message.text.startswith("Failed to load resource") and address:
        return f"{message.text} {address}"
    return message.text


async def check_graphics_progress(browser, url):
    page = await browser.new_page(reduced_motion="no-preference")
    # Hold startup open so even a fast GPU leaves time to observe the bar.
    await page.route(
        BINDINGS,
        lambda route: route.fulfill(
            content_type="text/javascript",
            body="export default () => new Promise(() => {})",
        ),
    )
    # Chrome takes every probe of this check for a click by the player, after which a page may play
    # without asking. So probe nothing until the loading music has met a page nobody has touched.
    await page.add_init_script("""
        const Context = window.AudioContext;
        window.AudioContext = class extends Context {
            constructor(...options) {
                super(...options);
                console.log("audio context made");
            }
        };
    """)
    async with page.expect_console_message(
        lambda message: message.text == "audio context made"
    ):
        await page.goto(url)
    bar = page.get_by_role("progressbar")
    await expect(page.get_by_text("You’ll see a 3D globe")).to_be_visible()
    await expect(page.get_by_text("Once you see the globe")).to_be_visible()
    # Each of the first steps shows alone, and then the list of them stays.
    shown = await page.evaluate("""() => {
        const steps = [...document.querySelectorAll("#startup-steps > *")]
            .filter(step => getComputedStyle(step).display !== "none");
        const turns = document.getAnimations()
            .filter(({ animationName }) => /^startup-(step|list)$/.test(animationName));
        return [2_500, 7_500, 12_500, 17_500, 60_000].map(time => {
            turns.forEach(turn => { turn.currentTime = time; });
            return steps.map(step => {
                const { left, right } = step.getBoundingClientRect();
                return Number(left < innerWidth && right > 0);
            }).join(" ");
        });
    }""")
    assert shown == ["0 1 0 0 0", "0 0 1 0 0", "0 0 0 1 0", "0 0 0 0 1", "1 0 0 0 0"], (
        shown
    )
    # Each stage of the page's own clears the bar. This is its last, as the engine never starts.
    await expect(page.locator("#startup-status")).to_have_text(
        re.compile(r"^(Downloading|Starting) the game engine"), timeout=60_000
    )
    await page.evaluate("timeFlyStartup.globeStatus('Loading files', 3, 8)")
    assert await bar.evaluate("bar => bar.position") == 3 / 8
    await page.evaluate("timeFlyStartup.advance('next stage', 'Next stage')")
    assert await bar.evaluate("bar => bar.position") == -1

    await page.evaluate("timeFlyStartup.globeStatus('Preparing graphics...', 0, 0)")
    await expect(bar).to_have_accessible_name("Preparing graphics...")
    assert await bar.evaluate("bar => bar.position") == -1
    # Sample the rendered segment twice without another update from the game.
    transform = "getComputedStyle(document.querySelector('.startup-meter'), '::after').transform"
    initial = await page.evaluate(transform)
    await page.wait_for_function(f"initial => {transform} !== initial", arg=initial)
    await page.emulate_media(reduced_motion="reduce")
    await expect(page.locator(".startup-meter")).to_be_visible()
    assert (
        await page.evaluate(
            "getComputedStyle(document.querySelector('.startup-meter'), '::after').animationName"
        )
        == "none"
    )
    # The loading music asks for a gesture, then plays (the page runs on without it if it can't).
    offer = page.locator("#startup-music")
    await expect(offer).to_be_visible()
    async with page.expect_response(re.compile(r"/loading-music\.mp3")) as music:
        await page.mouse.click(5, 5)
    assert (await music.value).ok
    await expect(offer).to_be_hidden()

    await page.evaluate("timeFlyStartup.stop()")
    await expect(bar).to_have_count(0)
    await page.close()


async def check_error(page, expected):
    notice = page.get_by_text(re.compile(r"^Time Fly stopped rendering"))
    await expect(notice).to_contain_text(expected, timeout=90_000)
    message = await notice.inner_text()
    async with page.expect_download() as pending:
        await page.get_by_role("button", name="Download log").click()
    download = await pending.value
    report = (await download.path()).read_text()
    assert " ".join(message.split()) in " ".join(report.split()), message
    assert re.search(r"^Browser: .*Chrome/\d+", report, re.M)
    assert re.search(
        r"^WebGPU adapter limits: .*max_sampled_textures_per_shader_stage: \d+",
        report,
        re.M,
    )
    await expect(page.locator("#startup")).to_have_count(0)


async def check_failed_start(browser, url):
    page = await browser.new_page()
    await page.route(BINDINGS, lambda route: route.abort())
    await page.goto(url, wait_until="domcontentloaded")
    await expect(page.locator("#startup img")).to_be_visible()
    await expect(page.get_by_role("status")).to_contain_text("Time Fly could not start")
    await expect(page.locator("#startup progress")).to_have_count(0)
    # Nothing goes on promising a globe.
    await expect(page.get_by_text(re.compile("globe"))).to_have_count(0)
    await page.close()


async def check_no_graphics(browser, url, firefox):
    """A browser with neither API is told so, and downloads no build."""
    page = await browser.new_page(
        user_agent="Mozilla/5.0 (X11; Linux x86_64; rv:146.0) Gecko/20100101 Firefox/146.0"
        if firefox
        else None
    )
    if firefox:
        await page.add_init_script(
            "Object.defineProperty(Navigator.prototype, 'userAgentData', { value: undefined })"
        )
    await page.add_init_script("""
        Object.defineProperty(Navigator.prototype, "gpu", { value: undefined });
        const getContext = HTMLCanvasElement.prototype.getContext;
        HTMLCanvasElement.prototype.getContext = function (kind, ...rest) {
            return kind === "webgl2" ? null : getContext.call(this, kind, ...rest);
        };
    """)
    asked = []
    page.on("request", lambda request: asked.append(request.url))
    await page.goto(url, wait_until="domcontentloaded")
    await expect(page.get_by_role("status")).to_have_text(
        "Hardware graphics acceleration (WebGPU or WebGL 2) required."
    )
    await expect(page.locator("#startup progress")).to_have_count(0)
    report = page.locator("#startup-gpu")
    await expect(report).to_be_visible()
    await expect(report.locator("code")).to_have_text(
        "about:support#graphics" if firefox else "chrome://gpu"
    )
    builds = [u for u in asked if BINDINGS.search(u) or WEBGL_BINDINGS.search(u)]
    assert not builds, builds
    await page.close()


async def wait_for_globe(page):
    # A constrained adapter may stop during terrain warm-up. A previous first-frame
    # record alone cannot distinguish a playable globe from a subsequent GPU failure.
    await page.wait_for_function(
        """() => {
            const saved = [...Object.entries(localStorage), ...Object.entries(sessionStorage)];
            const record = saved.find(([key]) => key.startsWith("timefly.session."));
            if (!record) return false;
            const state = JSON.parse(record[1]);
            return state.status.kind === "crashed" ||
                (state.reached_first_frame && state.status.kind === "running" &&
                 !document.querySelector("#startup"));
        }""",
        timeout=180_000,
    )


async def check_webgl(browser, url):
    """A browser without WebGPU gets the WebGL 2 build, and it starts.

    It stops short of the globe: without a graphics card the driver holds the page for minutes
    there, until Chrome ends its graphics process. That tests the driver, not the game.
    """
    # Storage of its own: the other pages have left their sessions in theirs.
    context = await browser.new_context(viewport={"width": 800, "height": 600})
    page = await context.new_page()
    try:
        await page.route(SURVEYS, fetch_survey)
        await page.add_init_script(
            "Object.defineProperty(Navigator.prototype, 'gpu', { value: undefined })"
        )
        errors = []
        console = []

        def heard(message):
            console.append(told(message))
            # The game's own log lines all come through console.log, its errors included.
            if message.type == "error" or message.text.startswith("%cERROR"):
                errors.append(told(message))

        page.on("pageerror", lambda error: errors.append(str(error)))
        page.on("console", heard)
        try:
            async with page.expect_console_message(
                lambda message: "globe scene assembled" in message.text, timeout=60_000
            ):
                async with page.expect_response(WEBGL_BINDINGS) as bindings:
                    await page.goto(url, wait_until="commit")
                assert (await bindings.value).ok
        except PlaywrightTimeoutError:
            print("The WebGL 2 build didn't start. The page's console:", *console, sep="\n")
            raise
        assert not errors, "\n".join(errors)
        print("Verified that the WebGL 2 build starts.", flush=True)
    finally:
        if not page.is_closed():
            await page.unroute_all(behavior="ignoreErrors")
        await context.close()


async def check_lost_device(browser, url):
    """The page starts again by itself when it loses its graphics device, but not twice in a row."""
    page = await browser.new_page()
    loads = []
    console = []
    page.on("domcontentloaded", lambda _: loads.append(page.url))
    page.on("console", lambda message: console.append(told(message)))
    await page.goto(
        url + "?diagnostics-probe=lost-device", wait_until="domcontentloaded"
    )
    try:
        await check_error(page, "DeviceLost")
    except AssertionError:
        print(f"{len(loads)} loads. The page's console:", *console, sep="\n")
        raise
    assert len(loads) == 2, loads
    print("Verified that the page starts again once after a lost graphics device.", flush=True)
    await page.close()


async def check(url, software):
    async with async_playwright() as playwright:
        flags = ["--enable-unsafe-webgpu"]
        if software:
            flags.extend(["--enable-unsafe-swiftshader", "--use-angle=swiftshader"])
            if sys.platform == "linux":
                # Headless Linux needs Vulkan on SwiftShader to present a WebGPU
                # canvas as a shared image (Chromium issue 575926500).
                flags.extend(["--use-vulkan=swiftshader", "--enable-features=Vulkan"])
        browser = await playwright.chromium.launch(channel="chrome", args=flags)
        await check_graphics_progress(browser, url)
        # The globe page keeps a software adapter busy for as long as it is open, which starves
        # every other page. So these two come before it.
        probe = await browser.new_page()
        probe_console = []
        probe.on("pageerror", lambda error: probe_console.append(f"pageerror: {error}"))
        probe.on("console", lambda message: probe_console.append(told(message)))
        await probe.goto(
            url + "?diagnostics-probe=render-error", wait_until="domcontentloaded"
        )
        try:
            await check_error(probe, "Time Fly diagnostics probe")
        except AssertionError:
            print("The render-error probe failed. The page's console:", *probe_console, sep="\n")
            raise
        await probe.close()
        await check_lost_device(browser, url)
        await check_failed_start(browser, url)
        for firefox in (False, True):
            await check_no_graphics(browser, url, firefox)

        page = await browser.new_page(viewport={"width": 800, "height": 600})
        bindings = asyncio.Event()
        manifest = asyncio.Event()
        requested_manifest = asyncio.Event()
        release_frame = asyncio.Event()
        late_tables = asyncio.Event()
        try:
            # Chrome accepts texture and sampler lets. Exercise the fallback and
            # inspect the actual WGSL passed to the device during region warm-up.
            await page.add_init_script(r"""
                const features = navigator.gpu.wgslLanguageFeatures;
                if (features) {
                    const has = features.has.bind(features);
                    Object.defineProperty(features, "has", {
                        value: name => name !== "texture_and_sampler_let" && has(name),
                    });
                }
                window.fetched = [];
                const ask = window.fetch;
                window.fetch = (what, ...more) => {
                    fetched.push(new URL(what.url ?? what, location).href);
                    return ask(what, ...more);
                };
                window.pbrCheck = { direct: 0, aliases: 0 };
                const create = GPUDevice.prototype.createShaderModule;
                GPUDevice.prototype.createShaderModule = function (descriptor) {
                    const code = descriptor.code;
                    if (/textureSampleBias\(\s*\w+base_color_texture,/.test(code)) pbrCheck.direct++;
                    if (/\blet \w+ = \w+pbr_bindings_\w+_(texture|sampler);/.test(code)) pbrCheck.aliases++;
                    return create.call(this, descriptor);
                };
                window.loadingMessages = new Set();
                const watchLoadingStatus = () => {
                    const status = document.querySelector("#startup-status");
                    if (!status) return;
                    window.loadingMessages.add(status.textContent);
                    new MutationObserver(() => window.loadingMessages.add(status.textContent))
                        .observe(status, { childList: true });
                };
                if (document.readyState === "loading") {
                    document.addEventListener("DOMContentLoaded", watchLoadingStatus, { once: true });
                } else {
                    watchLoadingStatus();
                }
            """)
            page_console = []

            def log_page_error(error):
                entry = f"pageerror: {error}"
                page_console.append(entry)
                print(f"Page error: {error}", flush=True)

            def log_console_message(message):
                entry = told(message)
                page_console.append(entry)
                if message.type == "error":
                    print(entry, flush=True)

            page.on("pageerror", log_page_error)
            page.on("console", log_console_message)
            await page.route(SURVEYS, fetch_survey)
            # The game looks for its stop's rivers in a folder named after its own sources: a site
            # whose rivers another build made answers 404, and every phone works them out itself.
            rivers = asyncio.get_running_loop().create_future()

            def heard(response):
                if "/data/rivers/" in response.url and not rivers.done():
                    rivers.set_result(response)

            page.on("response", heard)
            # Stall the module and the first data request independently. A fast local
            # server must not hide an early handoff to a blank canvas.

            async def hold_bindings(route):
                await bindings.wait()
                await _continue_route(route)

            async def hold_manifest(route):
                requested_manifest.set()
                await manifest.wait()
                await _continue_route(route)

            # Hold a single frame so the file-count state also lasts a paint on a warm cache.

            async def hold_frame(route):
                await release_frame.wait()
                await _continue_route(route)

            # The globe must do without the tables that aren't its own.

            async def hold_late_table(route):
                path = route.request.url.split("/assets/tables/")[1].split("?")[0].removesuffix(".z")
                if path not in GLOBE_TABLES:
                    await late_tables.wait()
                await _continue_route(route)

            await page.route("**/assets/tables/**", hold_late_table)
            await page.route("**/data/globe/frames/*.tfgrid", hold_frame, times=1)
            await page.route(BINDINGS, hold_bindings)
            await page.route("**/data/globe/manifest.json", hold_manifest)
            await page.goto(url, wait_until="commit")
            preview = page.locator("#startup img")
            await expect(preview).to_be_visible()
            await preview.evaluate("img => img.decode()")
            assert await preview.evaluate("img => img.naturalWidth > 0")
            texture_limit = await page.evaluate("""async () => {
                const adapter = await navigator.gpu.requestAdapter({powerPreference: "high-performance"});
                return adapter.limits.maxSampledTexturesPerShaderStage;
            }""")
            bindings.set()
            await asyncio.wait_for(requested_manifest.wait(), timeout=180)
            await expect(preview).to_be_visible()
            manifest.set()

            await expect(page.get_by_role("status")).to_contain_text(
                "globe files loaded", timeout=60_000
            )
            release_frame.set()
            await wait_for_globe(page)
            loading_messages = await page.evaluate("Array.from(window.loadingMessages)")
            late_tables.set()
            # What the page asked for early is what the game then wanted.
            early, unwanted = await page.evaluate("""() => {
                const early = [...document.querySelectorAll("link[rel=preload][as=fetch]")]
                    .map(link => link.href);
                return [early.length, early.filter(url => !fetched.includes(url))];
            }""")
            assert early and not unwanted, unwanted
            # They come after the late tables, and a software adapter takes tens of seconds over a frame.
            shipped = await asyncio.wait_for(rivers, timeout=180)
            assert shipped.ok, f"{shipped.status}: {shipped.url}"
            notice = page.get_by_text(re.compile(r"^Time Fly stopped rendering"))
            if texture_limit < 17:
                # A validation callback can trail the first interactive frame. Also allow
                # successful rendering if the terrain fits a 16-slot adapter in a future build.
                try:
                    await notice.wait_for(timeout=5000)
                except PlaywrightTimeoutError:
                    pass
            if not await notice.is_visible():
                # Secondary region warm-up runs once the globe is interactive; on SwiftShader,
                # compiling the shadow cascades and secondary stand-ins stalls rAF for tens of
                # seconds per frame, so poll on a timer instead of rAF.
                try:
                    await page.wait_for_function(
                        """() => window.pbrCheck.direct > 0 || window.pbrCheck.aliases > 0 ||
                            Boolean(document.body?.innerText.includes("Time Fly stopped rendering"))""",
                        timeout=120_000,
                        polling=200,
                    )
                except PlaywrightTimeoutError:
                    pbr = await page.evaluate("window.pbrCheck")
                    startup_count = await page.locator("#startup").count()
                    notice_visible = await notice.is_visible()
                    print(
                        f"Timed out waiting for secondary PBR warm-up: "
                        f"pbrCheck={pbr}, texture_limit={texture_limit}, "
                        f"startup_count={startup_count}, notice_visible={notice_visible}. "
                        f"The page's console:",
                        *page_console,
                        sep="\n",
                        flush=True,
                    )
                    raise
            if await notice.is_visible():
                pbr = await page.evaluate("window.pbrCheck")
                assert pbr["aliases"] == 0, pbr
                assert texture_limit < 17, await notice.inner_text()
                await check_error(
                    page, re.compile(r"sampled textures.*exceeds", re.I | re.S)
                )
                print(
                    f"Verified the render-error notice on the {texture_limit}-slot adapter.",
                    flush=True,
                )
            else:
                pbr = await page.evaluate("window.pbrCheck")
                assert pbr["aliases"] == 0, pbr
                assert pbr["direct"] > 0, pbr
                await expect(page.locator("#startup")).to_have_count(0)
                await expect(page.locator("canvas").first).to_be_visible()
                assert "Preparing graphics..." in loading_messages, loading_messages
                print(
                    f"Verified an interactive globe on the {texture_limit}-slot adapter.",
                    flush=True,
                )
        finally:
            bindings.set()
            manifest.set()
            release_frame.set()
            late_tables.set()
            if not page.is_closed():
                await page.unroute_all(behavior="ignoreErrors")
                await page.close()

        await check_webgl(browser, url)
        await browser.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("site", type=Path)
    parser.add_argument(
        "--software", action="store_true", help="Use SwiftShader in headless CI"
    )
    args = parser.parse_args()
    handler = partial(SimpleHTTPRequestHandler, directory=args.site.resolve())
    with SiteServer(("127.0.0.1", 0), handler) as server:
        Thread(target=server.serve_forever, daemon=True).start()
        try:
            asyncio.run(check(f"http://127.0.0.1:{server.server_port}/", args.software))
        finally:
            server.shutdown()
