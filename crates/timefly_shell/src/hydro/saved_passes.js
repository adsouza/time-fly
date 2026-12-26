// Rivers this browser worked out itself, because the site's file hadn't come by the time a region
// needed them (hydro/saved.rs). A later visit opens them instead of asking the site. The browser
// may refuse to keep anything (a private window, a full disk): the game does without.

const PREFIX = "timefly-rivers-";
// Dates kept, the latest saved: about 8 MB each.
const KEPT = 4;

// The bytes saved as `url` by a page of the same `build`, or null.
export async function savedPass(build, url) {
    try {
        const saved = await caches.match(url, { cacheName: PREFIX + build });
        return saved ? await saved.arrayBuffer() : null;
    } catch {
        return null;
    }
}

// Saves `bytes` as `url`, and drops what other builds saved: their rivers are not this one's.
export async function savePass(build, url, bytes) {
    try {
        for (const name of await caches.keys()) {
            if (name.startsWith(PREFIX) && name !== PREFIX + build) await caches.delete(name);
        }
        const cache = await caches.open(PREFIX + build);
        await cache.delete(url);
        await cache.put(url, new Response(bytes));
        const urls = await cache.keys();
        await Promise.all(urls.slice(0, -KEPT).map(old => cache.delete(old)));
    } catch (error) {
        console.info("the rivers worked out here were not saved", error);
    }
}
