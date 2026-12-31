// Counts how much the web game is played, in GoatCounter (owner, 2026-12-28): how many people open
// the page, wait until the globe is up, start to play, dive into a region, fly in each of its
// years, come across each kind of animal, vehicle and natural phenomenon and each landmark, and play
// for so many minutes. The desktop packages count the same things themselves, once the player agrees
// (`crates/timefly_shell/src/usage/native.rs`).
//
// GoatCounter keeps no cookies. Its own script sends the page's address along, which here can hold
// a shared view, and with it the exact place somebody is looking at. So this sends the counts
// itself, to the same endpoint (https://www.goatcounter.com/help/countjs-host), and never the
// address.

const ENDPOINT = "https://okamuza.goatcounter.com/count";
// It takes 4 counts a second from one address, and a busy harbour or a herd by a landmark can bring more.
const APART_MS = 400;
// Only the published game: no local page, no test and nobody's own copy of the site.
const HOSTS = ["tf.adsouza.net", "adsouza.github.io"];
// `?count=off` turns the counting off in this browser until `?count=on`.
const SWITCH = "timefly.count";

const GESTURES = ["pointerdown", "keydown", "wheel"];
// Pressed on the way to another tab or window too.
const MODIFIERS = ["Alt", "Control", "Meta", "Shift"];

// The playing times that are counted as they are reached (owner, 2026-12-28). A closing tab can't be relied on to say
// how long it was open: phones end one without a word.
const PLAYED_MIN = [3, 5, 10, 15, 20, 30, 45];
const LOOK_EVERY_MS = 10_000;
// A tab in view that nobody has touched for this long has been left standing.
const AWAY_AFTER_MS = 5 * 60_000;

function switchedOff(scope) {
    const asked = new URLSearchParams(scope.location.search).get("count");
    try {
        if (asked === "off") scope.localStorage.setItem(SWITCH, "off");
        if (asked === "on") scope.localStorage.removeItem(SWITCH);
        return scope.localStorage.getItem(SWITCH) === "off";
    } catch {
        // No storage in this browser: for this visit only.
        return asked === "off";
    }
}

// The site that linked here, without the rest of the address.
function cameFrom({ document, location }) {
    try {
        const { origin } = new URL(document.referrer);
        return origin === location.origin ? "" : origin;
    } catch {
        return "";
    }
}

// Counts the visit, once the page is looked at. Returns `count(name, title)`, which counts a thing
// the first time it happens in this visit. After "loaded" it watches for the player: their first
// key, click, tap or scroll counts as "playing", and the time they play from then on is counted.
export function countUsage(scope = globalThis) {
    const { document, location, navigator } = scope;
    if (!HOSTS.includes(location.hostname) || switchedOff(scope)) return () => {};
    const inView = () => document.visibilityState === "visible";

    const waiting = [];
    let sending = false;
    const sendNext = () => {
        const query = waiting.shift();
        sending = query !== undefined;
        if (!sending) return;
        try {
            navigator.sendBeacon(`${ENDPOINT}?${query}`);
        } catch {
            // The game goes on uncounted.
        }
        scope.setTimeout(sendNext, APART_MS);
    };
    const send = (path, title, more) => {
        waiting.push(new URLSearchParams({
            p: path,
            t: title,
            s: scope.screen.width,
            // GoatCounter's code for a browser that a program drives, which it leaves out.
            b: navigator.webdriver ? 153 : 0,
            rnd: Math.random().toString(36).slice(2, 7),
            ...more,
        }));
        if (!sending) sendNext();
    };

    const visit = () => {
        if (!inView()) return;
        document.removeEventListener("visibilitychange", visit);
        send("/", "Time Fly", { r: cameFrom(scope) });
    };
    document.addEventListener("visibilitychange", visit);
    visit();

    const counted = new Set();
    const count = (name, title) => {
        if (counted.has(name)) return;
        counted.add(name);
        send(name, title, { e: true });
        if (name === "loaded") watchPlayer();
    };

    const watchPlayer = () => {
        let touchedAt;
        const played = event => {
            if (MODIFIERS.includes(event.key)) return;
            if (touchedAt === undefined) {
                count("playing", "Started to play");
                scope.setInterval(look, LOOK_EVERY_MS);
            }
            touchedAt = scope.performance.now();
        };
        for (const type of GESTURES) {
            scope.addEventListener(type, played, { capture: true, passive: true });
        }
        const ahead = [...PLAYED_MIN];
        let playedMs = 0;
        const look = () => {
            if (!inView() || scope.performance.now() - touchedAt > AWAY_AFTER_MS) return;
            playedMs += LOOK_EVERY_MS;
            if (!(playedMs >= ahead[0] * 60_000)) return;
            const minutes = ahead.shift();
            count(`played-${minutes}-min`, `Played for ${minutes} min`);
        };
    };
    return count;
}
