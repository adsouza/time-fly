# Time Fly

![A dragonfly arcs over a globe of Pangaea beside the gold rim of a clock.](.github/social-preview.jpg)

Explore the last 540 million years of Earth's history as a dragonfly flying over an interactive 3D globe. Move the time slider to watch continents drift, coastlines shift, and ice sheets retreat, and descend from the globe into a region to fly low over its terrain.

[Play Time Fly in your browser](https://adsouza.github.io/time-fly/), or [download it for a Mac](#download-for-mac). In the browser it draws with WebGPU, or with WebGL 2 where there is none.

Over the last 300,000 years the world has people in it: first foragers round their campfires, in furs or hides as their climate asks, and over the last 12,000 years farmers and towns. Between the standard snapshots, `[` and `]` also stop at cultural moments, and a caption in the lower third names the culture that lived below you at that date (or, in deep time, the geologic epoch, such as the Late Cretaceous). Fly low in a region to see farmland laid out where people farmed, villages and towns built in the style and materials of their culture, and boats of their era sailing its rivers, lakes and coasts or moored at its harbours. The settlements, crops and craft follow cited sources: HYDE 3.3 for land use and population, and the archaeological record for sites, buildings and vessels.

The land is alive too. Animals of the age roam the region, from dinosaurs and Ice Age mammals to today's herds, perched birds, penguins and whales, and farms keep crops and livestock of their place and time. Volcanoes rise, smoke and glow at the dates they were active, sea stacks, arches and karst towers stand along coasts and in limestone country, and twentieth-century airfields fly the aircraft of their day. Famous landmarks, such as the pyramids of Giza, the Great Wall and Stonehenge, stand in the stage they were in at each date.

When flying high over a region, look for small coloured dots and dashes. Descend toward one to spot rare wildlife, from Galápagos iguanas and African rhinos to woolly rhinos and dinosaurs. The marks fade as the animals come into view.

## Download for Mac

On a Mac with Apple silicon (M1 or later) and macOS 13 or later, paste this into Terminal. It downloads the newest version, checks that the file arrived whole and installs `Time Fly.app` into the `Applications` folder in your home folder.

```zsh
(
  mkdir -p ~/Applications && cd ~/Applications &&
  url=$(curl -fsSLI -o /dev/null -w '%{url_effective}' https://github.com/adsouza/time-fly/releases/latest) &&
  url=${url/releases\/tag/releases\/download} &&
  curl -fL --fail-early -O $url/time-fly-app.tar.xz -O $url/time-fly-app.tar.xz.sha256 &&
  shasum -a 256 -c time-fly-app.tar.xz.sha256 &&
  rm -rf "Time Fly.app" &&
  tar -xf time-fly-app.tar.xz &&
  rm time-fly-app.tar.xz time-fly-app.tar.xz.sha256
)
```

Then start Time Fly from Spotlight or Finder like any other app. When there is a newer version, the game says so at the top of the window: click it to download and install the new version while you play, or `Later` to be asked again at the next launch. Once it is ready the game reminds you to restart. A click does that and brings you back where you were, and if you would rather play on, the next start is of the new version. You can also quit the game and paste the command again. Your settings and saved flight are kept elsewhere, so they stay. Get the game this way rather than from the [release page](https://github.com/adsouza/time-fly/releases): the program isn't notarized by Apple, so macOS blocks a copy that a browser downloaded. Like the slim Linux packages [below](#desktop-data-and-desktop-packages), it downloads the world tables (several dozen MB) at first launch, and more as you explore.

## Keyboard and mouse controls

- `W` / `S` (or `↑` / `↓`) fly forward and back, and `A` / `D` (or `←` / `→`) fly sideways while held. Let go to stop. Hold `Option` on a Mac (or `Alt` on Windows and Linux) with `←` / `→` to turn left or right, and with `↑` / `↓` to tilt the view up or down.
- `E` climbs and `Q` descends while held, faster the higher you are (from 1× near the ground up to 4× from 10 km up, so long climbs and descents are quick while landing stays gentle). Hold `Shift` with any movement key to fly faster. Descend from the globe to enter a region, or climb from a region to return to the globe. Over the globe, a red square around the ground under the dragonfly marks the region a dive from there lands in.
- Drag with the left or middle mouse button to pan horizontally across the globe or terrain.
- Drag with the right mouse button to turn the dragonfly and tilt the camera (and combine with `W`/`A`/`S`/`D` and `E`/`Q` to fly freely, as in the Unity editor). Inside a building the view tilts much further up, to see its ceiling.
- Hold `Option` on a Mac (or `Alt` on Windows and Linux) and drag with the left mouse button to orbit around the spot in the centre of the view.
- Scroll to dolly forward or back along the direction the camera is looking, over the globe and in a region alike.
- Double-click the globe or terrain to fly to that spot. Any key press, drag or scroll takes over.
- The readouts below the compass show how fast the dragonfly is actually moving forward and up or down, in m/s and km/s, with an arrow for the direction, whatever moves it.
- To dive under a lake, a river or the sea, hover right on the water and hold `Q` (or keep scrolling in while looking down at the water) for half a second. The dragonfly turns into a nymph and swims, much slower than it flies, with the same controls. Climb to the surface to fly again. Picking another year or pressing `Backspace` brings the nymph up first. The water must be at least half a metre deep. There is no diving under sea ice. A tiny ship on the globe and over the water marks a famous shipwreck to dive to, from the year it sank until it was raised. A tiny statue marks sculptures that were put on the sea bed for divers. Under the water the mark leads the nymph there, until the place itself is in sight. The nymph also hears whales sing, from more than a kilometre away; over the water they are heard only from close by.
- `[` and `]` step to the next older or younger snapshot in time.
- A faint strip of key hints above the time slider lists the controls for the input you used last (the keys or the touch gestures). In a region it also names `?`, the flight guide. The small tab at the right edge of the screen puts it away and brings it back. Dragging the slider also flashes a `[` Older / `]` Newer hint, until you have used either key.
- `B` shows or hides historical political borders on the globe. Borders start hidden.
- `Backspace` climbs out of a region back to the globe. On the way to a saved or shared place, or to your own location, `Backspace` or `Esc` calls the flight off.
- `?` shows or hides a small heading-up map of the land and water for about 1,000 km around you (the region you are flying over and three more on every side), below the compass. While it shows, and the view is from straight above the dragonfly more than 8 km over the ground, the cities below are named too.
- `M` mutes or unmutes all sound, and `-` / `=` turn the volume down and up, of the ambient sound and the sound effects alike.
- `Cmd` (on a Mac) or `Ctrl` with `+`/`=`, `-`, and `0` scale the HUD up, scale it down, or reset it to 100%, and the game remembers your choice.
- `N` (for noise) turns the ambient sound of wind, water, wildlife and towns, and the music over the globe, in the clouds and on the web page's loading screen, off or on; the other sounds keep playing.
- `T` shows or hides a tally of what you have seen: the animals, vehicles in motion, natural phenomena and landmarks, with how many of each there are left to find. Something counts once you are close enough to recognise it. For landmarks it also says which ones you went inside, and in how many different years you have visited. When it is wider than the window, the arrows below it (or `←` and `→`) slide it one column at a time.
- `C` switches between these controls and the [Minecraft-style ones](#minecraft-style-controls), and back. The dragonfly stops, and the game remembers your choice.
- `Esc` shows or hides the dataset credits.
- `F12` or the camera button in the top-right corner saves a screenshot, for bug reports. On the desktop a record of where you are goes beside it; in the browser the screenshot is a download, whose name says where you are.
- The link button in the same corner copies a link to exactly what you are looking at. Anyone who opens the link starts in the browser at the same place, height, heading, camera angle and date. Use it to share a view you like, or to report something that looks wrong.

In the browser, the target button in the top-left corner flies you to where you really are, at whatever date the slider shows. The browser asks for your permission first, and the game uses your location only to fly you there. If your device only knows roughly where you are, as many computers do, the dragonfly stops higher up. The button shows over the globe only, and only back to 5 million years ago, while the continents were still close to where they are today. A link you share after landing shows the spot, like any other shared view.

The game remembers where you were flying, how high and which way, the time, and whether you were over the globe or in a region, and starts there the next time you play, on the desktop and in the browser alike. What you have seen is kept too, in `sightings.jsonl` beside the saved flight (on the web, in the page's local storage): one line for each sighting, with the time, the place and the date in the game. To start at the usual opening instead, launch with `--new-flight` (on the web, add `?new-flight` to the address).

A shared link opens on the desktop too, with `--view=` and the link in quotes. The world is generated the same way for everyone, so the land, plants and buildings match. Moving things such as animals, boats and trains run on each player's own clock, so they will be elsewhere on their paths. If the game has been updated since the link was made, it says so, as details may differ. Your own saved flight is kept until you fly on from the shared view.

## Minecraft-style controls

If you are used to Minecraft, press `C` to fly with its keys instead, and `C` again to go back. The key strip above the time slider lists the keys in use, and the game starts with the same ones next time. You can also launch with `--controls=minecraft` (on the web, add `?controls=minecraft` to the address).

- `W` / `S` (or `↑` / `↓`) fly forward and back, and `A` / `D` (or `←` / `→`) fly sideways, while held. Let go to stop. Hold `Alt` (`Option` on a Mac) with `←` / `→` to turn left or right, and with `↑` / `↓` to tilt the view up or down.
- `Space` climbs and `Shift` descends while held, faster the higher you are: at the usual speed below 100 m, up to four times as fast from 10 km up, so long climbs and descents are quick and landing stays gentle. Descend from the globe to enter a region, or climb from a region to return to the globe.
- `Ctrl` or `E` while flying forward, or `W` (or `↑`) tapped twice and held on the second tap, sprints at twice the speed until you let go. In a browser on Windows or Linux, use `E`: `Ctrl`+`W` closes the tab there.
- Click the globe or terrain to grab the mouse: it then turns the dragonfly and tilts the view as it moves, with a crosshair at the centre. `Esc` frees the mouse (press it again for the credits).
- Right-click flies toward the spot under the crosshair (or under the cursor, with the mouse free). Any key or click takes over.
- The scroll wheel still descends and climbs, dragging with the mouse free still looks around, and `[`, `]`, `B`, `Backspace`, `?`, `C`, `T`, `M`, `-`, `=`, `N` and `F12` work as above.
- There is no flight to switch on or off: the dragonfly always flies.

## Settings file

The game keeps a few settings in a small JSON file that you can edit:

- macOS: `~/Library/Application Support/Time Fly/settings.json`
- Windows: `%APPDATA%\Time Fly\settings.json`
- Linux: `~/.config/time-fly/settings.json` (or under `$XDG_CONFIG_HOME`)

The first launch writes it with the defaults. Set `"controls"` to `"minecraft"` to always fly with the Minecraft-style controls, or `"unity"` for the default ones; `C` in the game changes it for you. A launch flag such as `--controls=unity` overrides the file for that launch. `"hints": false` keeps the control hints put away, as the tab at the right edge of the screen does. `"hud_scale"` (0.75 to 2.5, default 1.0) scales the HUD, as `Cmd`/`Ctrl` with `+`/`-`/`0` do. Under `"sound"`, `"volume"` (0 to 10) is how loud the sound effects are and `"ambient_volume"` how loud the ambient sound is, `"muted"` is what `M` sets, and `"ambient": false` keeps the ambient sound off, as `N` does; `--ambient=off` or `--ambient=on` (on the web, `?ambient=off`) overrides it for one launch. In the browser the settings are kept in the page's local storage instead, and adding `?controls=minecraft` (or `?controls=unity`) to the address is remembered for later visits.

## Touchscreen controls

- Swipes drag the ground under you. Swipe down with one finger to fly forward and up to fly backward. Swipe right to turn left, and left to turn right. The dragonfly glides on after a swipe, faster if the swipe was quicker or longer. Tap to stop it.
- Swipe right with two fingers to fly sideways to the left, and left to fly to the right. Swipe down to look up, and up to look further down. The view then stays as you tilted it until the dragonfly stops, or flies less than 10 m above the ground, where the camera always looks straight ahead. After that the camera turns by itself again to the way you fly.
- Spread two fingers to bring the ground closer, as on a map, and pinch them to rise away from it. The dragonfly moves exactly as far as your fingers do. While the camera is below the dragonfly, looking up, it is the other way round. Less than 10 m above the ground this does nothing, but `Ascend` and `Descend` still work.
- Tap `Descend`, at the top left right below the `Climb` line, to go down automatically to about 50 m above the ground, from the globe through the clouds into a region or from anywhere in one. Tap it again there to go on down to the ground or the water. Right on the water it reads `Plunge` and takes you under, where `Descend` goes down to the bed.
- Tap `Ascend`, right above that line, to climb out of a region and back to the globe, or up to the water's surface. Right under the surface it reads `Surface` and takes you out.
- A button fades when there is nowhere further to go that way, and both do on the way to a double-tapped spot.
- On the way up or down you can still turn and fly in any direction. Tap `Stop` to stay at the height you are at. Hold a button down instead to go only for as long as you hold it.
- In the web game, hold the phone sideways and tap `Enable tilt to steer`, at the top center, to steer by tipping it. Tip it left or right to turn that way, faster the further you tip it, and forward or back to look further down or up. Meanwhile the camera doesn't turn up or down by itself. However you hold the phone when you tap is level. Tap `Disable tilt to steer` to stop, and tap again to start from a new level. Turned upright, the phone steers nothing.
- Tap the loudspeaker at the top center for two upright volume sliders, one for the ambient sound (wind, water, wildlife, towns and the music) and one for the sound effects. Tap it again, or anywhere else, to put them away.
- Double-tap the globe or terrain within the current region to fly to that spot fast and come down there, to about 50 m above the ground. Double-click to fly there at the height you are at. A touch, click or key press on the way takes over.

## What the game counts

The web game counts how much it is played, with [GoatCounter](https://www.goatcounter.com): that somebody opened the page, that the globe came up and how long that took, that they started to play, that they dived into a region, which years they flew in, which landmarks, animals, vehicles and natural phenomena (such as geysers and icebergs) they came across, and whether they played for 3, 5, 10, 15, 20, 30 or 45 minutes. With each count go the width of the screen, the name of the site that linked to the game, and what every web request tells, such as the browser, its language and the internet address, from which GoatCounter works out the country. There are no cookies. Your own location, your position in the game and the links you share or open are never sent.

To stay out of the count, open the game once with `?count=off` added to its address. That browser is then left out until you open the game with `?count=on`.

The [Mac download](#download-for-mac) and the Linux packages ask at their first launch, and send nothing before you answer:

- **Share my name** counts the same things as the web game (without the screen and the linking site), and that you played: your username and your computer's name, such as `ada@engine`. GoatCounter shows how often each name played, not what it did.
- **Count without my name** leaves out the username and the computer's name.
- **Don't count** sends nothing.

To change your answer, close the game and set `"count"` to `"named"`, `"anonymous"` or `"off"` in its `settings.json`, or delete that line to be asked again. The file is in `~/Library/Application Support/Time Fly` on a Mac and in `~/.config/time-fly` on Linux (for the Flatpak, `~/.var/app/io.github.adsouza.TimeFly/config/time-fly`). With `TIMEFLY_OFFLINE=1` the game neither asks nor counts, and neither does one you build yourself.

## Desktop data and desktop packages

The Linux packaging workflow produces the slim Debian package and Flatpak by default, and builds the full offline packages only when dispatched with the `full` input. It builds for x86-64 unless its `arch` input is `arm64`, for 64-bit ARM computers: run `gh workflow run linux-package.yml -f arch=arm64`, or pick `arm64` under **Run workflow** on the [workflow's page](https://github.com/adsouza/time-fly/actions/workflows/linux-package.yml). Its `line-numbers` input adds file and line numbers to the backtraces in crash reports, for about 125 MB more to download; without them a report still names where the crash happened and the functions that led there.

- **Full** (opt-in via the `full` workflow input) includes the world tables, regional terrain, railways and all survey packs. Choose this for fully offline play, benchmarks and headless tools.
- **Slim** (`~slim` in the Debian filename or `-slim.flatpak`) omits the world tables, terrain grids, railway tiles, about 756 MB of surveyed buildings, 416 MB of modern streets, 102 MB of OpenHistoricalMap roads and 50 MB of regional borders. Dated OSM roads and the globe's borders are included. First launch needs internet access for the world tables (about 183 MB, with a small window showing the progress). The game also downloads the terrain overview (about 10 MB) and fetches regional tiles, railways, modern streets and nearby building packs as you explore. The OpenHistoricalMap roads and borders of the whole world (about 152 MB) download in the background while you play, four files at a time, starting closest to you. They are kept, so later launches fetch only what is missing. Only the slim Flatpak has network permission.

The [Mac download](#download-for-mac) holds the same data as the slim Linux packages. The `mac-package` workflow, run by hand on `main`, builds it on Linux and publishes each build as a release of its own. Its `full-opt` input optimizes the game fully, which takes much longer to build. Its `tests` input runs the tests too and publishes only if they pass; CI has already run them on `main`.

The desktop game checks installed files first. Missing world tables come from [the web game](https://tf.adsouza.net/) or, when a table has changed, the matching revision of this repository or of Time Fly Data on `raw.githubusercontent.com`. Every required table must match the build before play starts. The game streams buildings, streets, industry, piers and political boundaries from [Time Fly Data](https://github.com/adsouza/time-fly-data). Modern surveys, dated OpenStreetMap surveys and OpenHistoricalMap surveys each use a separately pinned revision. These requests can reveal which areas you visit.

When the surveyed streets, railways, buildings, industry, golf courses or power lines are improved, the installed Mac game downloads the changed tables in the background and draws the newer data from its next launch on, without a new version of the game. The credits (`Esc`) then give the data's date. If it then crashes twice in a row, it goes back to the data it came with.

Verified downloads are kept in the system cache under `time-fly/tables` and `time-fly/tiles` (normally under `~/.cache` on Linux and `~/Library/Caches` on a Mac). Set `TIMEFLY_OFFLINE=1` to use only installed and cached data. Without cached data, terrain can be coarser and local railways, buildings, streets, piers or political boundaries can be absent. Clearing the tables cache on a slim install means the next launch needs internet access again.

## Run from source

For a smaller clone, download older file contents only when Git needs them.

```sh
git clone --filter=blob:none --single-branch https://github.com/adsouza/time-fly.git
cd time-fly
```

Time Fly uses Rust and Bevy. With `rustup`, `uv`, Git, Python 3 and curl installed, run these commands from the repository root to fetch the globe and terrain source datasets (about 650 MB), bake the globe, the region tiles and the past climate, and launch the desktop app. The climate bake streams only the parts of its source file it needs, so it downloads about 40 MB more. The railway tiles (about 112 MB) come finished from Time Fly Data.

For desktop play with on-demand downloads, skip the `timefly-bake tiles`, `packaging/fetch_railways.py`, `packaging/fetch_modern.py`, `packaging/fetch_historical.py` and `packaging/fetch_osm_history.py` commands. The globe and climate still need their local bakes. `cargo run` reads world tables straight from the checkout's `data/` directory and downloads the [large ones](data/tables/) that Git doesn't keep there. `python3 packaging/fetch_tables.py` fetches those ahead of time, and tests, offline play and web builds need it. For a standalone offline binary, also run `python3 packaging/stage_tables.py data PATH_TO_BINARY_DIR/assets/tables` from the matching checkout. For a complete offline installation, run all the commands. The three [survey collections](data/README.md#survey-storage) together add about 1.36 GB for offline play. Web builds stream them directly.

For [survey tests](data/README.md#survey-tests), fetch modern and OpenHistoricalMap packs. Add `--with-inputs` to the OpenHistoricalMap command below for the survey bundle and political bake tests.

```sh
cd tools/bake
uv run --locked timefly-fetch --sources ../../data/sources.json --raw ../../data/raw
uv run --locked timefly-bake --raw ../../data/raw --out ../../crates/timefly/assets/data/globe
uv run --locked timefly-bake tiles --raw ../../data/raw --out ../../crates/timefly/assets/data/tiles
uv run --locked timefly-bake climate --sources ../../data/sources.json --out ../../crates/timefly/assets/data/climate
cd ../..
python3 packaging/fetch_railways.py crates/timefly/assets/railways
python3 packaging/fetch_tables.py --with-records
python3 packaging/fetch_osm_history.py crates/timefly/assets
python3 packaging/fetch_modern.py crates/timefly/assets
python3 packaging/fetch_historical.py crates/timefly/assets
cargo run --locked -p timefly
```

To run the same build in a WebGPU browser, run the following from the repository root after baking, and open the URL printed in the terminal.

```sh
cargo install --locked wasm-server-runner
python3 packaging/fetch_tables.py
python3 packaging/stage_tables.py --web data crates/timefly/assets/tables
cd crates/timefly
cargo run --locked --profile web-release --target wasm32-unknown-unknown -p timefly
```

For the build that browsers without WebGPU get, add `--no-default-features --features webgl`. On the website, `?graphics=webgl-timed` adds a button that measures what each shader costs on that machine, such as a phone. In WebGL and in Safari edges are smoothed in the finished picture; `?edges=4x` brings back four samples a pixel, to compare.

The web runner serves the staged tables listed in `data/fetched_tables.txt`. Fetch and stage them again after a table changes.

The land-use data (HYDE 3.3) and the cultural tables are already committed or fetched, so they need no bake step.

[data/README.md](data/README.md) describes each dataset and what each bake step writes.

[Reference screenshots](https://github.com/adsouza/time-fly-data/tree/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots) · [Architecture](ARCHITECTURE.md) · [Datasets and credits](data/README.md) · [License](LICENSE)
