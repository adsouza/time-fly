// Music for the loading screen (owner, 2026-12-22): the globe's waltz as animals, the first people
// and then an orchestra play it. The game performs its own music, but its instruments are in the
// wasm this page is still fetching, so here it is a recording, which tools/music/compose_loading.py
// makes. The browser plays it off the page's main thread, which the engine blocks as it starts.
//
// Browsers let a page make sound only after a click, a tap or a key press, so a line on the loading
// screen asks for one, and nothing is fetched before it. Where a browser needs no asking, the music
// starts by itself. The game ends the music as its own is about to be heard
// (`endLoadingMusic` in web_startup.js).

// The orchestra's part goes round between these times until the game is ready. The script prints
// them.
export const GOES_ROUND_S = [33.9756, 67.576];

// Softer than the game's own music, which it makes way for.
const SOFTLY = 0.6;
const FADE_IN_S = 0.5;
// As soon as the globe's piece makes way for another (`MAKE_WAY_S` in timefly_score's player.rs):
// the game's music starts as this ends.
const FADE_OUT_S = 1.2;
// How long after the loading screen it plays on if the game never ends it.
const AFTER_LOADING_MS = 20_000;
const GESTURES = ["pointerdown", "pointerup", "touchend", "click", "keydown"];

// How loud the player has the game's music, 0 to 1: what the settings file keeps
// (`SoundLevel` in settings.rs), by the game's own volume rule (`SoundSettings::gain_db`), with
// `?ambient=on|off` over it.
export function musicLevel(settings, query) {
    let sound = {};
    try {
        sound = JSON.parse(settings ?? "{}")?.sound ?? {};
    } catch {
        // The game starts from the defaults too.
    }
    const { volume = 7, ambient_volume: level = volume, muted = false, ambient = true } = sound;
    const asked = { on: true, off: false }[new URLSearchParams(query).get("ambient")];
    if (muted || !(asked ?? ambient)) return 0;
    return (Math.min(10, Math.max(0, level)) / 10) ** 2;
}

// Offers the music with `hint`, an element that is shown while a gesture is needed. Returns
// `loaded()`, for when the loading screen goes, and `end()`, which fades the music out for good.
export function offerMusic({ url, hint, scope = globalThis }) {
    let settings;
    try {
        settings = scope.localStorage?.getItem("timefly.settings");
    } catch {
        // No storage in this browser: the defaults.
    }
    const level = SOFTLY * musicLevel(settings, scope.location?.search);
    const nothing = { loaded() {}, end() {} };
    if (level === 0 || typeof scope.AudioContext !== "function") return nothing;

    const context = new scope.AudioContext();
    let asked = false;
    let ended = false;
    let playing;

    const wake = event => {
        // The game's own keys for no sound and no music.
        if (event.type === "keydown" && /^[mn]$/i.test(event.key)) end();
        else if (context.state === "suspended") context.resume().catch(() => {});
    };
    const settle = () => {
        hint.style.visibility = "hidden";
        for (const type of GESTURES) {
            if (type !== "keydown") scope.removeEventListener(type, wake, true);
        }
    };

    async function play() {
        if (asked || ended || context.state !== "running") return;
        asked = true;
        settle();
        try {
            const response = await scope.fetch(url);
            if (!response.ok) throw new Error(`HTTP ${response.status}`);
            const buffer = await context.decodeAudioData(await response.arrayBuffer());
            if (ended) return;
            const source = context.createBufferSource();
            source.buffer = buffer;
            source.loop = true;
            [source.loopStart, source.loopEnd] = GOES_ROUND_S;
            const gain = context.createGain();
            gain.gain.setValueAtTime(0, context.currentTime);
            gain.gain.linearRampToValueAtTime(level, context.currentTime + FADE_IN_S);
            source.connect(gain).connect(context.destination);
            source.start();
            playing = { source, gain };
        } catch (error) {
            console.warn("No loading music:", error);
            end();
        }
    }

    function end() {
        if (ended) return;
        ended = true;
        settle();
        context.removeEventListener("statechange", play);
        scope.removeEventListener("keydown", wake, true);
        const close = () => context.close().catch(() => {});
        if (!playing) return close();
        const { source, gain } = playing;
        const now = context.currentTime;
        const from = gain.gain.value;
        gain.gain.cancelScheduledValues(now);
        gain.gain.setValueAtTime(from, now);
        gain.gain.linearRampToValueAtTime(0, now + FADE_OUT_S);
        source.onended = close;
        source.stop(now + FADE_OUT_S);
    }

    context.addEventListener("statechange", play);
    for (const type of GESTURES) {
        scope.addEventListener(type, wake, { capture: true, passive: true });
    }
    hint.style.visibility = "visible";
    play();
    return {
        loaded() {
            if (playing) scope.setTimeout(end, AFTER_LOADING_MS);
            else end();
        },
        end,
    };
}
