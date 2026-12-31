//! Runs the real game app with `--region`, waits for the region's terrain, saves a shaded and a
//! wireframe (`F2`) screenshot from the region camera, then exits. For visual review of the CDLOD
//! terrain (Task 7) and later the painterly look.
//!
//! Like `ui_tour`, the camera renders into an offscreen image of the window's size and that is
//! what gets saved: window-surface screenshots of a process started from an agent's shell come
//! back blank on macOS. So the window is opened hidden and unfocused: the tour never shows it or
//! takes the focus (on macOS the app is not activated), and runs as fast as a focused window
//! would. `--show-window`, anywhere among the arguments, opens it shown and focused as before;
//! `time` without `--offscreen` draws to the window, so it always shows it.
//!
//! `--game-cache`, anywhere among the arguments, takes the terrain, railways, buildings, streets
//! and world tables that the assets folder lacks from the game's download cache, and from the
//! network unless `TIMEFLY_OFFLINE` is set, as the game itself does. So the folder needs only what
//! Git holds and the baked globe and climate. A shot then waits for its files, up to
//! [`FILES_WAIT_SECS`]. Without the flag a tour reads the folder alone.
//!
//! `--batch <shots.txt>` (or `--batch=<shots.txt>`, beside nothing but [`BATCH_FLAGS`]) takes
//! many shots in one run, so the app starts once: each line of the file is one shot, written as
//! this command line's arguments without the program's name, e.g.
//!
//! ```text
//! # out_dir WxH LAT,LON,AGE_YEARS prefix mode AGL_M, flags anywhere
//! renders/taj 1600x900 27.175,78.042,0 taj-high high 1500 --heading=200
//! renders/taj 1600x900 27.175,78.042,0 taj-close shaded 200 --eye-agl=40
//! renders/repro 1600x900 0,0,0 shot907 --from-shot "/Users/me/Pictures/Time Fly/x.json"
//! ```
//!
//! Blank lines and `#` comments are skipped; quotes keep a path with spaces in one argument;
//! relative paths are the working directory's. The shots run in order, each as its own run would
//! (leaving the last shot's region, then over the globe asking for the next or restoring its bug
//! shot), and write the same files. Every line must give the same window size and scene flags
//! (`--night`, `--no-dunes`, `--noise`, `--render-scale`, `--no-rivers`, `--no-water`,
//! `--minimap`, `--web-plants`), which the app is built with: split a batch where they change.
//! A `--from-shot` line keeps the batch's noise and render scale (a lone repro takes its shot's
//! unless pinned): pin them with `--noise=`/`--render-scale=` on every line to match a shot.
//! The timing run (`time`, `cloudtime`, …), `dive`/`divekey` and `hop`/`hop1` run alone. A shot
//! that fails is reported and the batch goes on; each shot prints a `region tour batch: shot N of
//! M (prefix) done` line, and the run exits with an error naming the failed prefixes if any.
//!
//! `cargo run -p timefly --example region_tour -- <out_dir> [WxH] [LAT,LON,AGE_YEARS] [prefix]
//! [shaded|high|fly|cruise|cloud|descent|time|cloudtime|cloudtime1|…|globedescent] [AGL_M]` (run through cargo, or set `BEVY_ASSET_ROOT=crates/timefly`, so the assets are
//! found). `--no-dunes`, anywhere among the arguments, turns the dunes off as the game's flag
//! does; `--noise=full` or `--noise=simple` pins the terrain's noise simplification as the game's
//! flag does (a bad value is an error). The region defaults to the Alps at the present (`46.5,10,0`) and the prefix to
//! `cdlod`, giving `<prefix>-shaded.png` and `<prefix>-wire.png`; a fifth argument `shaded`
//! skips the wireframe shot. Exits with an error if the region never appears. Set a fresh
//! `TIMEFLY_LOG_DIR` per run.
//!
//! On macOS the capture examples wait for one another before starting the renderer.
//! The same user lock covers a whole batch, including runs from renamed binaries and
//! other worktrees. It releases on exit. Leave the lock file in place.
//!
//! A sixth argument `AGL_M` places the camera that many metres above `max(ground, 0)` at the
//! region's centre instead of [`CAMERA_START_ALTITUDE_M`]. Heights outside the flight clearance
//! and absolute ceiling at that centre cause the tour to exit with an error. In the `high` mode a
//! negative one holds the fly that far under the ground, for pictures in a mine.
//!
//! `--eye-agl=M`, anywhere among the arguments, lowers the region camera (not the fly) to `M`
//! metres above the drawn ground (or the drawn water) under it every frame, after the chase camera places it, looking
//! along its heading [`EYE_PITCH_DEG`] down: close-ups of the ground from any eye height (M4
//! Task 5's detail relief; since Task 11 the fly itself may skim at 0.5 m too).
//! The terrain selects its patches by this camera, so the finest levels come in under it.
//!
//! `--plant=KIND,D[,AZ[,K]]`, anywhere among the arguments, holds the region camera `D` metres from
//! the plant of `KIND` (`ButtressTree`: what `PlantKind` calls it) nearest the region's centre, or
//! from the `K`th nearest (from 0), `AZ` degrees clockwise from north of it (default 180, so
//! looking north) and `0.2 D` above the ground there, looking at its foot: a portrait of a plant
//! where it stands. Ground plants show only near the fly: keep it low (an `AGL_M` of 5).
//!
//! `--macro=D[,AZ]`, anywhere among the arguments, holds the region camera `D` metres from the
//! fly every frame, after the chase camera places it, [`MACRO_ELEVATION_DEG`] above the fly's
//! horizon and `AZ` degrees round from behind it (0 behind, 90 on its right; default 0),
//! looking at it, with the near plane following that distance as the chase camera's does: a
//! close-up of the dragonfly itself (M4 Task 12). Render large (`3840x2160`) and crop.
//!
//! Every saved shot logs the terrain noise state at its capture frame (`region tour screenshot`:
//! `noise adaptive|full (pinned)|simple (pinned)|pinned at R, reduction R`). The bug shot of
//! `bugshot` is the game's own, so its `.json` sidecar is the game's and carries the noise state
//! (no second sidecar writer). `--from-shot` restores the shot's noise unless `--noise=` is given.
//!
//! `--boat=D[,AZ[,TYPE]]`, anywhere among the arguments, keeps the fly `D` metres from the
//! region's boat nearest its centre (M5 Task 13), or that of vessel type or entry `TYPE` (Task
//! 20), a boating place's too,
//! `AZ` degrees round from astern (0 astern, 90 to starboard; default 30) and `0.35 D` above
//! its waterline, facing it, every frame once the boats are on the water, so the chase camera
//! frames the boat and the plants and buildings stream round it. The shaded shot waits until
//! the fly has been held by its boat for a few seconds (the boats come only once the region's
//! routes are traced), or as long as the settlement wait at most.
//!
//! `--airship=D[,AZ[,ID]]`, anywhere among the arguments, keeps the fly `D` metres from the
//! region's airship `ID` (as `data/aviation/airships.json` names it; the first when left out),
//! `AZ` degrees round from astern (default 60) and `0.1 D` below its axis, facing it, as it
//! flies its round.
//!
//! `--balloon=D[,AZ]` does the same for the hot-air balloon nearest the region's centre, `AZ`
//! degrees clockwise from north of it (default 0) and `0.1 D` below its basket.
//!
//! `--warplane=D[,AZ[,ID]]` does the same for the leader of the military flight `ID` (the
//! region's first, if none), its azimuth round from astern (default 60).
//!
//! `--tank=D[,AZ[,ID]]` does the same for the first tank on the training ground `ID` (as
//! `data/military/tank_grounds.json` names it; the region's first, if none), `AZ` degrees round
//! from astern (default 60) and `0.25 D` above it.
//!
//! `--bus=D[,AZ]` does the same for the bus, cab, cart or self-driving car on a street nearest the
//! region's centre when they first come, `AZ` degrees round from astern (default 60) and
//! `0.25 D` above the road. `--car=D[,AZ]` does it for the self-driving car on a highway, and
//! `--cyclist=D[,AZ]` for someone on a bicycle.
//!
//! `--crane=D[,AZ]` does it for the container dock nearest the region's centre, `AZ` from
//! straight out over the water. `--truck=D[,AZ[,K]]` does the same for the container truck nearest the region's centre (of
//! those with livery number `K`, if given).
//!
//! `--farm=D[,AZ[,WHAT]]` does the same for the `tractor`, the `combine` or the field of `bales`
//! (`WHAT`; whichever, if none) nearest the region's centre, out to 900 m.
//!
//! `--wind=D[,AZ[,WHAT]]` does the same for the `turbine`, `lattice` or the windmill of the kind
//! `WHAT` (as `Mill` names them, in lower case: `smock`, `farmpump`; whichever, if none) nearest the
//! region's centre, `AZ` degrees round from where it faces (default 40).
//!
//! `--solar=D[,AZ[,WHAT]]` does the same for the rows of `fixed` or `tracked` panels, the `troughs`,
//! the `mirrors` on posts or the `tower` nearest the region's centre, `AZ` degrees round from the way
//! they face (default 35), and for a grazing `sheep` or one `resting` there, `AZ` degrees round from
//! along the rows.
//!
//! `--power=D[,AZ[,WHAT]]` does the same for the pylon of the kind `WHAT` (as `Pylon` names them,
//! in lower case: `barrel`, `hframe`), or the `yard` where a line ends, nearest the region's centre,
//! `AZ` degrees round from the way its wires go on (default 35).
//!
//! `--camp=D[,AZ]`, anywhere among the arguments, keeps the fly `D` metres from the foragers'
//! camp nearest the region's centre, `AZ` degrees clockwise from north of it (default 180, so
//! looking north) and `0.35 D` above the ground there, facing it. Camps stand about 20 km apart
//! at random, so no place can be named for one. The shaded shot waits as for a boat, and a
//! `region tour camp` line logs where it is. `--village=D[,AZ]` does the same for the nearest
//! hamlet, village or town.
//!
//! `--flock=D[,AZ[,BIRD]]`, anywhere among the arguments, keeps the fly `D` metres from the
//! birds on the telephone wires nearest the region's centre (`BIRD`s only, if it is given, as
//! `WireBird` names them: `Pigeon`, `HouseCrow`), `AZ` degrees round from the way the first of
//! them faces (default 50) and a little above, facing it. A wire hangs near the houses, so an
//! `AZ` near 90 keeps clear of them. A `region tour flock` line logs where they are.
//!
//! `--dumpster=D[,AZ[,K]]` does the same for the `K`th nearest dumpster with raccoons in it (from
//! 0, the default), `AZ` degrees round from its front (default 25), looking down into it.
//!
//! `--climber=D[,AZ[,K]]` does the same for the `K`th nearest rose or bougainvillea up a house's
//! wall, `AZ` degrees round from the way out of the wall (default 25).
//!
//! `--transformer=D[,AZ[,K]]` does the same for the `K`th nearest transformer on a street's
//! utility pole, `AZ` degrees round from the way one of its logos faces (default 25).
//!
//! `--duck=D[,AZ[,K[,T]]]` does the same for the `K`th nearest party of ducks (`K` may name a
//! kind instead, `Mallard`, or `Ducklings` or `Bank` for the nearest with some), `AZ` degrees round
//! from the way its first duck faces (default 60), and holds them as they are at `T` seconds
//! (default 0).
//!
//! `--hippo=D[,AZ[,K[,T]]]` does the same for the `K`th nearest pod of hippos; with `--under=M` the
//! nymph is held `M` metres under the water there, where they dance.
//!
//! `--monkey=D[,AZ[,K[,T]]]` does the same for the leader of the `K`th nearest troop of monkeys, `AZ`
//! degrees round from the way it goes (default 80), and holds them `T` seconds past the middle of
//! its way. The fly winds out from the region's middle until it finds a pod or a troop.
//!
//! `--squirrel=D[,AZ[,K[,T]]]` does the same for the `K`th nearest gap that squirrels leap, `AZ`
//! degrees round from the way they go (default 90, side-on), and holds them `T` seconds past the
//! middle of the leap (default 0). The fly must start within some 80 m of the gap.
//!
//! `--person=D[,AZ[,K]]` does the same for the head of the `K`th nearest of the people drawn when
//! the first of them come (in a boat, on a cart, on a swing), `AZ` degrees round from the way they
//! face (default 30), and goes with them. The fly must start within 400 m of them (`--at`).
//!
//! `--home=ROOM[,K]`, anywhere among the arguments, takes the fly into the home that opens nearest
//! the region's centre with such a room (`living`, `kitchen`, `bed`, `bath`, `hall`, `one` for a
//! house of one room), or into the `K`th nearest (from 0), and holds it there, looking across the
//! room. `mirror` holds it before a looking glass, `tub`, `toilet`, `towel`, `tv`, `stove`, `fireplace` and
//! `great-stove` before a bathtub, a toilet, a towel rack, a television or a fire, `window` in the air outside of an open window, `saloon` in a saloon
//! looking out at the street, `stall` in a shop open to the street, `half-doors` pushing in
//! through a saloon's doors, and `sign` in the street before a saloon's sign. `shop` holds it on
//! the pavement before a shop, and a trade (`baker`, `tavern`, `grocer`, ...) before one of that
//! trade's. What someone at home can be doing (`play`, `watch`, `cook`, `roast`, `eat`, `read`,
//! `write`, `type`, `music`, `mend`, `sleep`, `rest`) holds it by the nearest who is at that.
//! Hover low (an `AGL_M` of 12 or so) over a town.
//! Nothing of the UI is drawn over these shots. A `region tour home` line logs where.
//!
//! `--stream=AGL[,HALF_WIDTH[,rapids]]`, anywhere among the arguments, holds the fly `AGL` metres
//! over a briskly flowing river near the region's centre, no more than `HALF_WIDTH` metres
//! from its middle to its bank (default 15), looking upstream: running water up close. With
//! `rapids`, the river is one at a rapid's boulder. A `region tour stream` line logs where.
//!
//! `--under=DEPTH[,FROTH_S]`, anywhere among the arguments, holds the fly `DEPTH` metres under the
//! nearest water to the region's centre deep enough for it, a painted canal too, as the nymph
//! (`fly_camera::swim`), heading as `--heading` says, else along the water. With `FROTH_S` the
//! dive is caught that many seconds in, still under the froth. A `DEPTH` below 0 holds the fly in
//! the air, that many metres over the water, and from less than 4 m over the nearest shallows, whose
//! bed shows. A `region tour under` line logs where. With `--boat`
//! too, the nymph is held that deep beside the boat: a submarine shows its hull.
//!
//! `--beside=ANIMAL,M`, with `--under`, takes the nymph from there to `M` metres off the side of
//! the nearest animal of that name (`SeaTurtle`, `Mosasaur`: what `Swimmer` and `Animal` call
//! them), or ship's hull (`HullBelow`), once one has come in, and keeps it there, facing it. With
//! none at hand it goes to the nearest home of one, or looks further and further round. The shaded
//! shot waits for it as for a boat. With a `DEPTH` below 0 the fly is held in the air south of that
//! home, half again as far as it is high, facing it. Nothing of the UI is drawn over these shots.
//! A `region tour beside` line logs where. With a negative `DEPTH` it is seen from the air: one
//! that walks on the shore is named as `SeaTurtle ashore`, an animal on its own as `Browser roaming`
//! or `Tiger roaming` (what `Ancient`, `Species` or `Animal` calls it), hunters with their prey as
//! `Hunt`, Iceland's horses as `Horse herd`, other herds as `Zebra herd`, camels as `Dromedary caravan`.
//!
//! `--render-scale=S`, anywhere among the arguments, pins the region view's render scale at `S`
//! (0.25 to 1) as the game's flag does (M4 Task 13d); absent, it adapts to the load. Every saved
//! shot's log line also names the scale at its capture frame, the bug shot's sidecar records it,
//! and `--from-shot` restores it unless `--render-scale=` is given.
//!
//! A seventh argument `LATER_S` (with `shaded`) saves a second shot, `<prefix>-later.png`, that
//! many seconds after the first, for motion such as the swash (each screenshot resolves a few
//! frames after its request, so the gap between the captured frames is about `LATER_S`).
//!
//! `tools/dev/region-shots.sh` runs it over the Task 8 set (the bench regions and one region
//! per vegetation era).
//!
//! A fifth argument `fly` replaces the wireframe shot with a scripted flight through the real
//! controls (Task 9): after the start shot it holds `W` and `Q` (forward and down) for
//! [`DIVE_SECS`], then `W` alone for [`CRUISE_SECS`], and saves `<prefix>-low.png`; then it
//! presses `[` (the next older snapshot), waits for the region to regenerate around the
//! camera's crust position and the fade to finish, and saves `<prefix>-older.png`.
//!
//! A fifth argument `high` checks a region from high up (M3 Task 6; give a large `AGL_M`): after
//! the start shot (looking north at the start pitch) it sets the steepest view pitch
//! ([`MIN_PITCH_DEG`], the chase camera looking 45° down) and saves `<prefix>-down.png`. Given
//! a `LATER_S`, it then saves [`DOWN_BURST`] more down shots `LATER_S` seconds apart,
//! `<prefix>-down-1.png` …, for a clip of the animated water (Task 11c fix round 5).
//!
//! `--require-water` waits for complete terrain tiles and the requested era’s hydrology on
//! a shaded, high or timing flight. Failed or incomplete input is reported before capture.
//!
//! `--heading=DEG`, anywhere among the arguments, starts the fly (and the chase camera behind
//! it) facing `DEG` degrees clockwise from north instead of north, for views of a landmark's
//! other faces (`bugshot` keeps its own heading).
//!
//! `--at=EAST,SOUTH`, anywhere among the arguments, holds the fly that many metres east and south
//! of the region's centre until the shot, in place of over it: a field or a shore near by, seen
//! without a region of its own.
//!
//! `--pitch=DEG`, anywhere among the arguments, starts the fly with the view pitch `DEG`
//! degrees (the game's `FlyState::pitch`, negative looks down) instead of the start pitch
//! (−20°, the chase looking 15° down), within [`MIN_PITCH_DEG`] (−50°, looking 45° down) and
//! [`INDOOR_MAX_PITCH_DEG`] (70°, looking 75° up; outdoors the player stops at 0°, looking 5°
//! up): views as the player has tilted them, such as looking up at a vault. `high` mode still sets
//! the steepest pitch for its down shot.
//!
//! `--drift=M`, anywhere among the arguments, moves the fly `M` metres along its heading halfway
//! between the `high` burst's shots (a teleport, so the pose is exact), for a flip-book of what
//! moves with the camera, such as the rivers that bounced with the old camera-centred water mesh
//! (2026-12-01).
//!
//! A fifth argument `cruise` checks the chase camera in sustained flight (M3 Task 3): after the
//! start shot it holds `W` for [`FLIGHT_SHOT_SECS`] and saves `<prefix>-cruise.png` while still
//! flying, then holds `Shift`+`W` (boost) as long and saves `<prefix>-boost.png`. Each shot logs
//! a `region tour chase view` line with how far the fly sits below the view's centre.
//!
//! A fifth argument `cloud` checks the transition cloud (M3 Task 5): after the start shot it
//! presses `]` (the next younger snapshot; start the region at an older one) and, as the cloud
//! gathers, holds its density at 0.5 for [`PIN_FRAMES`] and saves `<prefix>-cloud-half.png`,
//! then, once the cloud is opaque, holds it at 1.0 as long and saves `<prefix>-cloud-full.png`,
//! and after the change saves `<prefix>-cloud-after.png`. A fifth argument `cloudtime` is `time`
//! with the cloud held at density 0.5 throughout, so the two read the cloud pass's cost as a
//! difference; `cloudtime1` holds it at 1.0 (opaque) instead.
//!
//! `--offscreen`, anywhere among the arguments, makes `time` and `cloudtime` render into the
//! offscreen image as the other modes do: a window the compositor is not showing (behind
//! others, on another Space) gets no main pass at all, only the shadow and compute passes, so
//! GPU costs read from a trace (Metal System Trace) are only real offscreen.
//!
//! A fifth argument `descent` checks the wings in a descent (M3 Task 13; give a high `AGL_M`,
//! say 20000, so the fly is still well up when the shots are done): after the start shot (level
//! flight) it holds `Q` (straight down at the climb keys' full speed, which pitches the fly
//! `MAX_PITCH_DEG` nose down) for [`DESCENT_SECS`] and saves `<prefix>-descent.png`, then
//! `<prefix>-descent-b.png` [`DESCENT_SHOT_GAP`] frames later (another point of the flap);
//! then, still descending, holds the cloud at [`DESCENT_CLOUD_DENSITY`] and saves
//! `<prefix>-descent-cloud.png`. Each shot logs a `region tour wings` line: the fly's drawn
//! pitch, the chase eye's elevation above the fly's horizon, and the angles between the view
//! and the body's plane and the resting wings' plane (0° is edge-on).
//!
//! A fifth argument `dive` checks the dive and the climb through the cloud (M3 Task 7). The game
//! starts on the globe (no launch region), the globe camera renders into the offscreen image
//! too, and the tour puts the fly over `LAT,LON` at `AGE_YEARS`, [`ABOVE_CLOUD_KM`] up, just
//! above the cloud: `<prefix>-globe-above.png`. Then it holds `Q` (descend) through the cloud
//! top and the dive altitude, and saves `<prefix>-dive-cloud.png` in the white-out over the
//! globe and `<prefix>-dive-swap.png` from the swap frame, on the region's side. Once the fly
//! has emerged below the cloud base and the region has settled: `<prefix>-region-below.png`,
//! then, with the view pitched fully down (the colours a dive meets, for comparing with the
//! globe above), `<prefix>-region-down.png`. Then it holds `Space` (climb) up through the cloud
//! base, saving `<prefix>-climb-cloud.png` (the region in the white-out) and
//! `<prefix>-climb-swap.png` (the globe's side of the swap), and once the fly has climbed out
//! over the globe, `<prefix>-globe-after.png`. A fifth argument `divekey` climbs out with
//! `Backspace` instead. Each step logs a `region tour dive` line.
//!
//! A fifth argument `lowclimb` checks the opaque cloud against near ground (M3 Task 7, fix
//! round 1): after the start shot (give a low `AGL_M`, facing a ridge) it presses `Backspace`,
//! and as the cloud gathers for the climb out holds its density at 0.5 for [`PIN_FRAMES`] and
//! saves `<prefix>-climb-05.png` (mid-gather: near ground veiled, never sharp in front of the
//! cloud), then at 0.995 (`<prefix>-climb-0995.png`) and at 1.0 (`<prefix>-climb-opaque.png`,
//! what the frame before the swap draws: everything but the fly covered). Then it lets the climb finish onto the globe.
//!
//! A fifth argument `hop` checks the region hop (M3 Task 9) twice, `hop1` once: after the start
//! shot, for each hop the fly is put [`HOP_START_M`] short of the region's east edge, facing
//! east at `AGL_M`, and `<prefix>-hopN-before.png` is shot there. Then it holds `W` out into the
//! cloud bank, shooting `<prefix>-hopN-cloud.png` as the cloud closes on the old region's side
//! and `<prefix>-hopN-swap.png` from the swap frame on the neighbour's, releases `W`, and once
//! the cloud has cleared and the fly is back at its height, shoots `<prefix>-hopN-after.png`
//! where the hop left it. Last, `<prefix>-hopN-same.png` is shot in the neighbour from the
//! `before` shot's place and heading, carried into its frame: the same view in both regions.
//! Each step logs a `region tour hop` line.
//!
//! A fifth argument `bugshot` checks the bug shot (M3 Task 12): after the settle (the fly at
//! `AGL_M` over the centre, turned to face [`BUG_HEADING_DEG`] so the rose turns), it presses
//! `F12`, the game's own key, with the shot's folder set to `<out_dir>` and its capture to the
//! offscreen image, so the game writes `timefly_<…>_region+<id>.png` and its `.json` sidecar there.
//! `globebug` does the same over the globe: the game starts on the globe, the fly is put over
//! `LAT,LON` at `AGE_YEARS`, `AGL_M` metres up (default [`GLOBE_BUG_ALTITUDE_KM`]), facing
//! [`BUG_HEADING_DEG`].
//!
//! A fifth argument `globedescent` checks the wings in a descent over the globe (M3 Task 14):
//! the game starts on the globe, the fly is put over `LAT,LON` at `AGE_YEARS`, `AGL_M` metres up
//! (default the top altitude), facing [`BUG_HEADING_DEG`], with the view dragged as far up as it
//! goes (the chase eye at its lowest elevation). After the settle it holds `Q` (straight down at
//! the climb keys' full speed, the fly pitched `MAX_PITCH_DEG` nose down) for
//! [`GLOBE_DESCENT_SECS`] and saves `<prefix>-globe-descent.png`, then
//! `<prefix>-globe-descent-b.png` [`DESCENT_SHOT_GAP`] frames later. Each shot logs a
//! `region tour wings` line, as `descent` does.
//!
//! `--minimap`, anywhere among the arguments, starts with the regional minimap shown (the
//! game's `?`), so the `bugshot` shot, which draws the HUD, shows it.
//!
//! `--from-shot <json>` (or `--from-shot=<json>`), anywhere among the arguments, starts the game
//! at a bug shot's pose (the game's own `--from-shot`): the window is the shot's size unless
//! `WxH` is given, the region and mode arguments are ignored, and once the pose is restored and
//! [`SETTLE_SECS`] have passed it saves `<prefix>-repro.png`, to compare with the shot. The
//! shot's size is its logical size: a game shot at 2× (Retina, 2560 × 1440) replays at
//! 1280 × 720, and the tour renders offscreen at that size, so the repro PNG has half the shot's
//! pixels on each side. Pass the shot's pixel size as `WxH` (here `2560x1440`) for a PNG of the
//! shot's size, the same view (the aspect is unchanged), to diff against it.
//!
//! A fifth argument `time` measures frame times instead of taking shots (art pass, ruling R8: the
//! region bench never flies over a sand sea). The region camera draws to the window, vsync is off
//! (as in the benches), the camera is held `AGL_M` above the centre, and after the settle it
//! records [`TIME_SECS`] of frame deltas and logs one `region tour frame times` line (mean,
//! median, p95 and worst), then exits. Run the same pose over two scenes to read a cost as a
//! difference. Where the device has timestamp queries it also logs a `region tour gpu frame
//! times` line from the game's pass timestamps (rivers and lakes Task 10), the frames' GPU time,
//! which reads a cost even when the display paces the frames. A `region tour terrain patches`
//! line gives the fewest and most terrain patches drawn while timing and the region camera's
//! height above the ground, which selects them (M4 Task 2). A `region tour noise` line then says
//! which noise mode ran, the share of the timed frames the simplification was on (reduction
//! above zero), the mean reduction and how many times it switched, so a timed run is never read
//! as the other state. A `region tour scale` line follows: the render scale's mode (`dynamic` or
//! `pinned at S`) and its lowest, median and highest value and switches over the timed frames.
//!
//! A fifth argument `skimtime` is `time` while skimming (M4 Task 11): the fly starts `AGL_M`
//! over the centre facing north and holds `W` through the timing, through the real controls,
//! bouncing off and sliding along whatever stands in its way.
//!
//! A fifth argument `skim` flies into trunks (M4 Task 11, the scripted hand flight; give a low
//! `AGL_M`, say 3): after the start shot it turns the fly to face the nearest trunk ahead
//! ([`NearObstacles`]) and holds `W` until it bumps, lets go for [`SKIM_REST_SECS`] (the
//! bounce), then aims past another trunk by [`SKIM_GLANCE`] of its reach and holds `W` for
//! [`SKIM_GLANCE_SECS`] (a glancing contact, a slide). Every [`SKIM_SHOT_FRAMES`] frames it
//! saves `<prefix>-skim-NNN.png`, and it logs each `FlyBumped` and a `region tour skim` line per
//! stage (the fly's place, its distance from the trunk's axis and its speed).
//!
//! A fifth argument `lowpath` flies the low-flight bench's path (`--low-flight-bench`'s
//! [`LowPath`]: the descent from 300 m to 2 m, the skim, the weave, the treetop run and the
//! climb; give `AGL_M` 300) at a fixed 1/60 s of path a frame, from its start once the plant
//! tiles have settled there (at most [`LOW_POISE_SECS`]). From `FROM` to `TO` seconds into the
//! path (`--low-shots=FROM,TO`, default the descent's lower part, 6 to 15 s) it saves
//! `<prefix>-low-NNN.png` every [`LOW_SHOT_FRAMES`] frames, and it logs a `region tour tree
//! tile landed` line for every tree tile placed during the path: its nearest point's distance
//! from the fly and the next shot's number, so a late tile can be found in the frames.
//! `--web-plants[=DIV]`, anywhere among the arguments, places the plants as the web does (its
//! tier, ranges and caps, time-boxed on the main thread) with `1/DIV` of the web's time box
//! (default 1): a CPU `DIV` times slower (trees popping in beside a fast fly, 2026-12-01).
//!
//! Scene switches for those differences (rivers and lakes Task 10), anywhere among the
//! arguments: `--no-rivers` turns the continental pass off, so the region has no rivers or lakes
//! (the water still draws its sea and discards over dry land); `--no-water` hides the water
//! entirely.

mod capture_lock;

use std::f64::consts::TAU;
use std::path::PathBuf;

use bevy::camera::RenderTarget;
use bevy::camera::primitives::Aabb;
use bevy::math::{DVec2, DVec3, IVec2, Vec3Swizzles};
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PresentMode, PrimaryWindow};
use timefly::application::dive::{ClearPools, DiveState, WaterHere, Waters};
use timefly::application::flight::CAMERA_START_ALTITUDE_M;
use timefly::application::view::Canals;
use timefly::args::{
    LaunchArgs, NoiseMode, RenderScaleArg, parse_launch_args, parse_region, parse_window_size,
};
use timefly::bench::frame_time_stats;
use timefly::bench::gpu_frame_line;
use timefly::bench::region::LowPath;
use timefly::bench::region::path::follow_low_path;
use timefly::cloud::CloudDensity;
use timefly::creature::{FlyPose, dragonfly_wings_mesh};
use timefly::diagnostics;
use timefly::diagnostics::gpu_time::{GpuFrameMeasured, GpuFrameTime};
use timefly::downloads::ToolDownloads;
use timefly::flight_input::LEAVE_KEY;
use timefly::flight_input::{CRUISE_RANGE, FlightInputSystems, FlightIntent, clamp_axes};
use timefly::fly_camera::flight_surface_m;
use timefly::fly_camera::{
    CAMERA_CEILING_M, FLY_CLEARANCE_M, FlyBumped, FlyState, FlySystems, INDOOR_MAX_PITCH_DEG,
    MIN_PITCH_DEG, Obstacle, START_PITCH_DEG,
};
use timefly::globe::GlobeScene;
use timefly::globe_flight::{GlobeFlightState, GlobeLook};
use timefly::hydro::HydroSettings;
use timefly::navigation::World;
use timefly::navigation::{NavPhase, Navigation, NavigationSystems, same_region};
use timefly::people::Face;
use timefly::plants::tiles::web_plant_budget;
use timefly::plants::{PlantSettings, PlantTiles};
use timefly::region::GenMode;
use timefly::region::launch::launch_request;
use timefly::region::{
    ActiveRegion, RegionEntered, RegionLeaveRequested, RegionRequested, RegionState,
};
use timefly::render_origin::RenderOrigin;
use timefly::scene::PlantTier;
use timefly::scene::RegionCamera;
use timefly::scene::obstacles::{NearObstacles, NearTreeTops};
use timefly::scene::{GlobeCamera, GlobeRenderStatus};
use timefly::settlement::buses::Buses;
use timefly::settlement::cyclists::Cyclists;
use timefly::settlement::farm_work::{FarmWork, Sight};
use timefly::settlement::homes::{Doing as AtHome, Fitting, HomeRooms, Role};
use timefly::settlement::power::PowerDrawn;
use timefly::settlement::shops::{ShopWindow, Trade};
use timefly::settlement::solar::{Sight as SunFarm, SolarDrawn};
use timefly::settlement::trucks::Trucks;
use timefly::settlement::wind::WindDrawn;
use timefly::settlement::{SettlementTiles, docks::Docks};
use timefly::sky::RegionSky;
use timefly::terrain::{
    NoiseQuality, NoiseTally, RenderScale, ScaleTally, TerrainPatch, TerrainScene, TerrainSettings,
    WIREFRAME_KEY, ground_under_m,
};
use timefly::time::{
    GlobeTime, GlobeTimeWriter, OLDER_KEY, TimeChangeCause, YOUNGER_KEY, nearest_stop,
};
use timefly::ui::bug_shot::{
    HeldCamera, LastShot, SHOT_KEY, ShotFolder, ShotPose, ShotRestore, ShotTarget, load_shot,
};
use timefly::water::RegionWater;
use timefly_core::deep_time::YearsBp;
use timefly_core::fauna::ducks::{Duck, Party, Role as DuckRole};
use timefly_core::fauna::swimmers::{HOME_M, Shoal, Swimmer, roamers, shoals};
use timefly_core::flight::altitudes::{CLOUD_TOP_KM, GLOBE_MAX_ALTITUDE_KM};
use timefly_core::flight::dive::Dive;
use timefly_core::flight::globe::{GLOBE_MIN_ALTITUDE_KM, GlobeFlight};
use timefly_core::geo::{RenderDir, geo_to_latlon, render_to_geo};
use timefly_core::region::biome::BiomeClass;
use timefly_core::region::frame::RegionFrame;
use timefly_core::region::grid::{RIBBON_NONE_M, RegionGrid, RegionSpec};
use timefly_core::region::tidal_rivers;
use timefly_core::settlement::city::wire_birds::WireBird;
use timefly_core::terrain::{blended_surface_m, blended_water};
use timefly_core::transport::docks::Berth;
use timefly_core::vegetation::bed_life::Habitat;
use timefly_core::vegetation::kinds::{PlantKind, SizeClass};
use timefly_core::water::{Column, Water};
use timefly_settlement::power::Placed as PlacedPylon;
use timefly_settlement::solar_flock::Doing;
use timefly_settlement::wind::Placed;

/// Seconds after the region appears before the first shot, so its pipelines compile and the
/// shadow cascades settle.
const SETTLE_SECS: f32 = 6.0;
/// `lowpath`: the longest wait at the path's start for the plant tiles to settle (s).
const LOW_POISE_SECS: f32 = 30.0;
/// The longest wait after the settle for the settlement tiles to be drawn before the shaded shot
/// (s): a software renderer places Mohenjo-daro's tiles in about a minute.
const SETTLEMENT_WAIT_SECS: f32 = 120.0;
/// It waits this many times as long for the animal of a `--beside` shot.
const BESIDE_PATIENCE: f32 = 4.0;
/// `lowpath`: a shot every this many frames (of 1/60 s of path each).
const LOW_SHOT_FRAMES: u32 = 4;
/// Frames between a shot and the next change, and between toggling the wireframe and its shot.
const WIRE_FRAMES: u32 = 20;
/// `high` mode with a `LATER_S`: this many more down shots, `LATER_S` seconds apart.
const DOWN_BURST: u32 = 6;
/// `--game-cache`: how long no download may have been under way before a shot (s). The railways
/// are laid within it once their files are in.
const FILES_QUIET_SECS: f32 = 3.0;
/// The same after a read that failed: the game asks a busy server again within 10 s.
const FILES_RETRY_SECS: f32 = 12.0;
/// The longest a shot waits for its downloads after the settle (s).
const FILES_WAIT_SECS: f32 = 120.0;
/// Frames after the last shot before exiting.
const DONE_FRAMES: u32 = 240;
/// Seconds to wait for the region.
const GIVE_UP_SECS: f32 = 180.0;
/// The scripted flight: seconds diving forward and down, then cruising forward.
const DIVE_SECS: f32 = 4.5;
const CRUISE_SECS: f32 = 1.5;
/// Seconds after a snapshot change finishes before its shot (pipelines and shadows settle).
const AFTER_CHANGE_SECS: f32 = 4.0;
/// Seconds of frame deltas the `time` mode records after the settle.
const TIME_SECS: f32 = 30.0;
/// Seconds of steady flight (`cruise`) before each in-flight shot.
const FLIGHT_SHOT_SECS: f32 = 2.0;
/// Frames the `cloud` mode holds the cloud's density for each shot: the shot resolves within
/// (two or three frames), and the change goes on underneath, so the hold at full cover is still
/// to come when the half shot is done.
const PIN_FRAMES: u32 = 8;
/// Seconds the `descent` mode descends before its first shot: the drawn pitch settles (its time
/// constant is 0.25 s) at the full nose-down pitch.
const DESCENT_SECS: f32 = 1.5;
/// Frames between the `descent` mode's two clear shots, so they catch different points of the
/// flap.
const DESCENT_SHOT_GAP: u32 = 2;
/// The density the `descent` mode holds the cloud at for its cloudy shot.
const DESCENT_CLOUD_DENSITY: f32 = 0.5;
/// The density `cloudtime` holds the cloud at.
const TIMED_CLOUD_DENSITY: f32 = 0.5;
/// The density `cloudtime1` holds the cloud at: opaque.
const TIMED_OPAQUE_DENSITY: f32 = 1.0;
/// The `dive` mode's first shot: the fly this far above the cloud top (km), where the globe's
/// handoff paint is whole.
const ABOVE_CLOUD_KM: f64 = 100.0;
/// The longest the `dive` mode's first shot waits for the globe's handoff paint (s).
const PAINT_WAIT_SECS: f32 = 60.0;
/// Frames after a swap before its shot is requested (each shot resolves a few frames later).
const SWAP_SHOT_FRAMES: u32 = 1;
/// The `hop` mode puts the fly this far short of the east edge: outside the lift's lead, so the
/// first shot is clear.
const HOP_START_M: f32 = 25_000.0;
/// The `hop` mode's cloud shot: as the cloud passes this density on the old region's side.
const HOP_CLOUD_SHOT_DENSITY: f32 = 0.95;
/// Frames the `hop` mode waits after placing the fly before shooting: the chase camera's turn
/// (its offsets glide with a 0.2 s time constant, and a placement may turn the fly a quarter
/// round), the terrain's patches and the shadows settle, and a shot resolves a later frame. At
/// about 200 fps, 90 frames left a third of the turn still to glide.
const HOP_PLACE_FRAMES: u32 = 600;
/// Frames the `hop` mode gives each stage before it gives up.
const HOP_GIVE_UP_FRAMES: u32 = 6_000;
/// The heading the `bugshot` and `globebug` modes turn the fly to (degrees clockwise from
/// north), so the rose shows its marks turned.
const BUG_HEADING_DEG: f64 = 47.0;
/// The `globebug` mode's default altitude (km).
const GLOBE_BUG_ALTITUDE_KM: f64 = 5_000.0;
/// Seconds the `globedescent` mode descends before its first shot: the drawn pitch settles (a
/// 0.25 s time constant) while the fly, at 0.8 × its altitude a second, is still well above the
/// cloud from the top altitude.
const GLOBE_DESCENT_SECS: f32 = 1.0;
/// `skim`: frames between the frame-sequence shots.
const SKIM_SHOT_FRAMES: u32 = 3;
/// `skim`: seconds to let go after the head-on bump (the bounce plays out).
const SKIM_REST_SECS: f32 = 1.2;
/// `skim`: the glancing pass aims this share of the trunk's reach (its radius and the fly's)
/// off its axis, so the fly meets it at about 50°... of the surface's normal, a slide.
const SKIM_GLANCE: f32 = 0.75;
/// `skim`: seconds of the glancing pass.
const SKIM_GLANCE_SECS: f32 = 3.0;
/// `skim`: give up a stage after this long (s).
const SKIM_GIVE_UP_SECS: f32 = 20.0;
/// Seconds the `bugshot`, `globebug` and `--from-shot` modes wait for the shot to be written.
const SHOT_GIVE_UP_SECS: f32 = 30.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    WaitRegion,
    Settle,
    /// The shaded shot is requested; a screenshot resolves frames later, so wait before F2.
    Shaded,
    Wire,
    /// The steepest look is set (`high`); its shot follows once the chase camera has glided.
    Down,
    /// Descending at full speed (`descent`): the clear shots, then the cloudy one.
    Descend,
    /// The scripted flight (`fly`): diving, then cruising.
    Dive,
    Cruise,
    /// The low shot is requested; then `[` is pressed.
    Low,
    /// Waiting for the snapshot change to finish.
    Older,
    /// Recording frame deltas (`time`).
    Timing,
    /// Sustained flight (`cruise`): plain, then boosted.
    Plain,
    Boosted,
    /// The cloud (`cloud`): gathering to half, held at half, closing, held opaque, clearing.
    CloudGather,
    CloudHalf,
    CloudClose,
    CloudFull,
    CloudClear,
    /// `lowclimb`: climbing out, the shots held below opaque and opaque; then to the globe.
    LowGather,
    LowAfter,
    /// `hop`: [`hop_tour`] has the controls.
    Hop,
    /// `bugshot`: `F12` is pressed; waiting for the game to write the shot.
    BugShot,
    /// `skim`: aiming at a trunk and flying into it, resting, then the glancing pass.
    SkimAim,
    SkimIn,
    SkimRest,
    SkimGlance,
    /// `lowpath`: held at the path's start until the plants settle, then flying it.
    LowPoise,
    LowFly,
    Done,
}

/// What follows the start shot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Wire,
    Shaded,
    High,
    Fly,
    Cruise,
    Cloud,
    /// A full-speed descent, clear and in the cloud (`descent`).
    Descent,
    Time,
    /// `Backspace` from low, the cloud held just below opaque and opaque (`lowclimb`).
    LowClimb,
    /// The dive and the climb (`dive`: climbing out through the cloud base; `divekey`: with
    /// `Backspace`).
    Dive {
        backspace: bool,
    },
    /// The region hop, `hops` times east (`hop`, `hop1`).
    Hop {
        hops: u32,
    },
    /// The game's bug shot (`bugshot` in the region, `globebug` over the globe).
    Bug {
        globe: bool,
    },
    /// `--from-shot`: the repro of a bug shot.
    FromShot,
    /// A full-speed descent over the globe with the view dragged up (`globedescent`).
    GlobeDescent,
    /// Flying into trunks head-on and glancing (`skim`).
    Skim,
    /// The low-flight bench's path, a frame sequence (`lowpath`).
    LowPath,
}

impl Mode {
    /// Whether [`shot_tour`] drives the shot (it starts on the globe) instead of [`tour`].
    fn uses_shot_tour(self) -> bool {
        matches!(
            self,
            Mode::Bug { globe: true } | Mode::FromShot | Mode::GlobeDescent
        )
    }

    /// Whether the shot can be one line of a `--batch`: the timing run and the modes with tours
    /// of their own (the dive and the hop) run alone.
    fn batchable(self) -> bool {
        !matches!(self, Mode::Time | Mode::Dive { .. } | Mode::Hop { .. })
    }
}

/// The flight the scripted segments hold, as speed multiples in the fly's local axes (`y` the
/// climb, `z` the negated cruise), written into the flight intent every frame. It is what held
/// keys used to be: a segment sets it and clears it when the segment ends.
#[derive(Resource, Default)]
struct Drive(Vec3);

impl Drive {
    /// Fly forward at `multiple` times the cruise speed (0 stops).
    fn cruise(&mut self, multiple: f32) {
        self.0.z = -multiple;
    }

    /// Climb at `multiple` times the climb speed (negative descends, 0 stops).
    fn climb(&mut self, multiple: f32) {
        self.0.y = multiple;
    }
}

/// Adds the held [`Drive`] to this frame's flight intent, after the devices are gathered and
/// before navigation and the fly steps read it.
fn apply_drive(drive: Res<Drive>, mut intent: ResMut<FlightIntent>) {
    if drive.0 != Vec3::ZERO {
        intent.movement.move_local = clamp_axes(intent.movement.move_local + drive.0);
    }
}

#[derive(Resource)]
struct Tour {
    out: PathBuf,
    prefix: String,
    size: (u32, u32),
    target: Option<Handle<Image>>,
    mode: Mode,
    requested: RegionRequested,
    /// Camera height above `max(ground, 0)` at the centre.
    agl_m: f32,
    /// Seconds after the shaded shot to save the `later` one (`shaded` mode), or between the
    /// down burst's shots (`high` mode).
    later_s: Option<f32>,
    /// The down burst's shots taken so far (`high` mode).
    burst: u32,
    /// `--drift=M`: the fly moves this far along its heading between the burst's shots.
    drift_m: Option<f32>,
    /// The fly has drifted since the last burst shot.
    drifted: bool,
    /// `--heading=DEG`: the fly starts facing this many degrees clockwise from north.
    heading_deg: Option<f32>,
    /// `--at=EAST,SOUTH`: where the fly is held (region-local x and z, m).
    at_m: [f64; 2],
    require_water: bool,
    /// `--pitch=DEG`: the fly starts with this view pitch (degrees, negative looks down).
    pitch_deg: Option<f32>,
    /// When the shaded shot was requested.
    shot_at: f32,
    step: Step,
    /// The snapshot change has started (`Older`).
    changing: bool,
    /// The current flight segment's shot is requested (`cruise`).
    shot_taken: bool,
    since: f32,
    frames: u32,
    left_generating: bool,
    /// Frame deltas recorded in `time` mode, milliseconds.
    frame_ms: Vec<f32>,
    /// GPU frame times read while timing (`time` mode), milliseconds.
    gpu_ms: Vec<f32>,
    /// Terrain patches drawn per frame while timing, and the region camera's height above the
    /// ground under it, which selects them (`time` mode; M4 Task 2).
    patches: Vec<usize>,
    camera_agl_m: f32,
    /// The terrain noise state now, and over the timed frames.
    noise_label: String,
    noise_reduction: f32,
    noise_tally: NoiseTally,
    /// The render scale now, its mode, and over the timed frames (M4 Task 13d).
    scale_label: String,
    scale_now: f32,
    scale_tally: ScaleTally,
    /// The density the cloud is held at, if any (`cloud`, `cloudtime`).
    pin: Option<f32>,
    /// `time` renders into the offscreen image too (`--offscreen`).
    offscreen: bool,
    /// `skimtime`: `time` holding `W`.
    skim_time: bool,
    /// `skim`: the trunk aimed at, the frame-sequence shots taken, and the bumps seen.
    skim_trunk: Option<Obstacle>,
    skim_shots: u32,
    bumps: u32,
    /// `lowpath`: the path, the path's frame, the shots' span (s) and the shots taken, and the
    /// tree tiles placed so far.
    low: Option<LowPath>,
    low_frame: u32,
    low_shots: (f32, f32),
    low_shot_n: u32,
    low_trees_placed: usize,
    /// One shot of a `--batch`: it never exits the app; [`run_batch`] moves on when it is done.
    batch: bool,
    /// When the shot began (real seconds; 0 for the first): its give-up times count from here.
    started: f32,
    /// The shot failed (a batch's shot; a lone run exits with an error instead).
    failed: bool,
}

/// Ends the shot with an error: a lone run exits; a batch's shot is marked failed and done, so
/// the batch goes on to the next.
fn fail(tour: &mut Tour, exit: &mut MessageWriter<AppExit>) {
    if tour.batch {
        tour.failed = true;
        tour.step = Step::Done;
        tour.frames = DONE_FRAMES;
    } else {
        exit.write(AppExit::error());
    }
}

/// The noise state at a shot's capture frame, for the log line that names the shot.
fn noise_shot_note(label: &str, reduction: f32) -> String {
    format!("noise {label}, reduction {reduction:.2}")
}

/// The line after the gpu line: the noise mode and what the simplification did over the timed
/// frames (simplified: reduction above zero).
fn noise_tour_line(prefix: &str, label: &str, tally: &NoiseTally) -> String {
    format!(
        "region tour noise: {prefix}: mode {label}, simplified {:.0}% of timed frames, mean reduction {:.2}, {} switches",
        tally.simplified_percent(),
        tally.mean_reduction(),
        tally.switches()
    )
}

/// The render scale at a shot's capture frame, for the same log line.
fn scale_shot_note(label: &str, scale: f32) -> String {
    format!("render scale {label}, {scale:.2}")
}

/// The line after the noise line: the render scale's mode and what it did over the timed frames.
fn scale_tour_line(prefix: &str, label: &str, tally: &ScaleTally) -> String {
    format!(
        "region tour scale: {prefix}: mode {label}, over timed frames {}",
        tally.summary()
    )
}

/// Takes `--render-scale=S` out of the arguments, wherever it is.
fn take_render_scale_flag(argv: &mut Vec<String>) -> Result<Option<RenderScaleArg>, String> {
    let Some(i) = argv.iter().position(|a| a.starts_with("--render-scale")) else {
        return Ok(None);
    };
    let flag = argv.remove(i);
    let launch = parse_launch_args([flag.clone()]);
    match launch.render_scale {
        Some(scale) if launch.unknown.is_empty() => Ok(Some(scale)),
        _ => Err(format!("bad {flag:?}: want --render-scale=<0.25 to 1>")),
    }
}

/// Keeps the tour's view of the render scale current, and tallies it while timing.
fn record_scale(mut tour: ResMut<Tour>, scale: Option<Res<RenderScale>>) {
    let Some(scale) = scale else {
        return;
    };
    tour.scale_label = scale.label();
    tour.scale_now = scale.scale();
    if tour.step == Step::Timing {
        tour.scale_tally.record(scale.scale());
    }
}

/// Takes `--noise=full|simple` out of the arguments, wherever it is.
fn take_noise_flag(argv: &mut Vec<String>) -> Result<NoiseMode, String> {
    let Some(i) = argv.iter().position(|a| a.starts_with("--noise")) else {
        return Ok(NoiseMode::Adaptive);
    };
    let flag = argv.remove(i);
    let launch = parse_launch_args([flag.clone()]);
    if launch.unknown.is_empty() && launch.noise != NoiseMode::Adaptive {
        Ok(launch.noise)
    } else {
        Err(format!("bad {flag:?}: want --noise=full or --noise=simple"))
    }
}

/// Keeps the tour's view of the terrain noise state current, and tallies it while timing.
fn record_noise(mut tour: ResMut<Tour>, quality: Option<Res<NoiseQuality>>) {
    let Some(quality) = quality else {
        return;
    };
    tour.noise_label = quality.label();
    tour.noise_reduction = quality.reduction();
    if tour.step == Step::Timing {
        tour.noise_tally.record(quality.reduction());
    }
}

fn shoot(commands: &mut Commands, tour: &Tour, name: &str) {
    let Some(target) = tour.target.clone() else {
        return;
    };
    let path = tour.out.join(format!("{}-{name}.png", tour.prefix));
    info!(
        path = %path.display(),
        "region tour screenshot, {}, {}",
        noise_shot_note(&tour.noise_label, tour.noise_reduction),
        scale_shot_note(&tour.scale_label, tour.scale_now)
    );
    commands
        .spawn(Screenshot::image(target))
        .observe(save_to_disk(path));
}

/// A region or globe camera spawned this frame.
type NewWorldCamera = Or<(Added<RegionCamera>, Added<GlobeCamera>)>;

/// Points the region camera (and in `dive` mode the globe camera, which carries the UI) at an
/// offscreen image the size of the window when it appears (except in `time` mode, which draws
/// to the window as the game does).
fn render_offscreen(
    mut tour: ResMut<Tour>,
    mut images: ResMut<Assets<Image>>,
    cameras: Query<(Entity, Has<GlobeCamera>), NewWorldCamera>,
    mut commands: Commands,
) {
    if tour.mode == Mode::Time && !tour.offscreen {
        return;
    }
    let (w, h) = tour.size;
    // The globe camera carries the UI on the globe. A batch draws it offscreen too: its shots
    // may start on the globe, and the hidden window then has no camera at all.
    let diving = tour.batch
        || matches!(
            tour.mode,
            Mode::Dive { .. } | Mode::Bug { .. } | Mode::FromShot | Mode::GlobeDescent
        );
    for camera in cameras.iter().filter(|(_, globe)| diving || !globe) {
        let camera = camera.0;
        let target = tour
            .target
            .get_or_insert_with(|| {
                images.add(Image::new_target_texture(
                    w,
                    h,
                    TextureFormat::Rgba8UnormSrgb,
                    None,
                ))
            })
            .clone();
        // The game's bug shots capture the same image.
        commands.insert_resource(ShotTarget(Some(target.clone())));
        commands
            .entity(camera)
            .insert(RenderTarget::Image(target.into()));
    }
}

/// Logs where the scripted flight is, for the report.
fn log_flight(label: &str, fly: &FlyState, region: Option<&ActiveRegion>, time: &GlobeTime) {
    let ground = region.map_or(0.0, |r| {
        timefly_core::terrain::blended_height_m(&r.grid, fly.pos_m.x, fly.pos_m.z)
    });
    info!(
        label,
        x_m = fly.pos_m.x,
        y_m = fly.pos_m.y,
        z_m = fly.pos_m.z,
        ground_m = ground,
        pitch_deg = fly.pitch.to_degrees(),
        years = time.years().0,
        snapshot_years = region.map(|r| r.grid.spec.snapshot.0),
        "region tour flight"
    );
}

/// Logs how the chase camera sees the fly's wings (`descent`, `globedescent`): the fly's drawn
/// pitch, the eye's elevation above the fly's horizon (`up` is the fly's local vertical), and the
/// angles (degrees, 0 edge-on) between the view and the body's plane and the resting wings'
/// plane (the wing mesh's own normal).
fn log_wings(label: &str, pose: &FlyPose, camera: &Transform, up: Vec3) {
    let to_eye = (camera.translation - pose.translation).normalize();
    let rotation = pose.transform().rotation;
    let wing_normal = match dragonfly_wings_mesh().attribute(Mesh::ATTRIBUTE_NORMAL) {
        Some(VertexAttributeValues::Float32x3(n)) => Vec3::from(n[0]),
        _ => Vec3::NAN,
    };
    let seen = |n: Vec3| (rotation * n).dot(to_eye).abs().asin().to_degrees();
    info!(
        label,
        pitch_deg = pose.pitch_rad.to_degrees(),
        bank_deg = pose.bank_rad.to_degrees(),
        eye_elevation_deg = to_eye.dot(up).asin().to_degrees(),
        body_plane_view_deg = seen(Vec3::Y),
        wing_plane_view_deg = seen(wing_normal),
        "region tour wings"
    );
}

/// Logs where the fly sits in the chase camera's view: degrees below the view's centre
/// (negative is above) and sideways. The camera is drawn in render space.
fn log_chase_view(label: &str, camera: &Transform, fly: &FlyState, origin: &RenderOrigin) {
    let fly_render = origin.to_render(fly.pos_m);
    let to = (fly_render - camera.translation).normalize();
    let forward = camera.forward().as_vec3();
    let below_deg = (-to.dot(camera.up().as_vec3()))
        .atan2(to.dot(forward))
        .to_degrees();
    let side_deg = to.dot(camera.right().as_vec3()).asin().to_degrees();
    info!(
        label,
        below_deg,
        side_deg,
        distance_m = (fly_render - camera.translation).length(),
        "region tour chase view"
    );
}

/// The tour's view of obstacles, bumps and the plant and settlement tiles.
type Skim<'w, 's> = (
    (
        Option<Res<'w, NearObstacles>>,
        Option<Res<'w, NearTreeTops>>,
    ),
    MessageReader<'w, 's, FlyBumped>,
    Option<Res<'w, PlantTiles>>,
    (
        Option<Res<'w, SettlementTiles>>,
        Option<Res<'w, BoatFollow>>,
        Option<Res<'w, AloftFollow>>,
        (Option<Res<'w, CampFollow>>, Option<Res<'w, FlockFollow>>),
        Option<Res<'w, HomeView>>,
        Option<Res<'w, UnderView>>,
        Option<Res<'w, Beside>>,
        Option<Res<'w, BesideMet>>,
        Option<Res<'w, FilesIn>>,
    ),
);

/// `--game-cache`: when the downloads will have been quiet for long enough to shoot.
#[derive(Resource, Default)]
struct FilesIn {
    /// In real seconds; pushed on while one is under way.
    at: f32,
    failed: usize,
}

impl FilesIn {
    fn note(&mut self, under_way: bool, failed: usize, now: f32) {
        if under_way {
            self.at = self.at.max(now + FILES_QUIET_SECS);
        }
        if failed > self.failed {
            warn!(
                failed = failed - self.failed,
                "region tour: map files not loaded; the picture may lack them"
            );
            self.failed = failed;
            self.at = self.at.max(now + FILES_RETRY_SECS);
        }
    }

    /// Whether a shot that began to settle at `since` may be taken.
    fn ready(&self, since: f32, now: f32) -> bool {
        now >= self.at || now - since >= SETTLE_SECS + FILES_WAIT_SECS
    }
}

fn watch_files(
    downloads: Option<Res<ToolDownloads>>,
    real: Res<Time<Real>>,
    mut files: ResMut<FilesIn>,
) {
    if let Some(d) = downloads {
        files.note(d.under_way(), d.failed(), real.elapsed_secs());
    }
}

type TourFlight<'w> = (
    Res<'w, Navigation>,
    ResMut<'w, FlyState>,
    Option<Res<'w, ActiveRegion>>,
    Res<'w, GlobeTime>,
    Option<Res<'w, timefly::region::RegionProvenance>>,
);

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn tour(
    mut tour: ResMut<Tour>,
    mut drive: ResMut<Drive>,
    mut entered: MessageReader<RegionEntered>,
    scene: Option<Res<TerrainScene>>,
    state: Res<State<RegionState>>,
    real: Res<Time<Real>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    flight: TourFlight<'_>,
    origin: Option<Res<RenderOrigin>>,
    pose: Res<FlyPose>,
    cameras: Query<&Transform, With<RegionCamera>>,
    last_shot: Res<LastShot>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
    gpu: Option<Res<GpuFrameTime>>,
    skim: Skim<'_, '_>,
) {
    let (nav, mut fly, region, time, provenance) = flight;
    let ((near, tops), mut bumped, plants, held) = skim;
    let (settlements, boat, aloft, (camp, flock), home, under, beside, met, files) = held;
    let beside = beside.zip(met);
    let bumps: Vec<FlyBumped> = bumped.read().copied().collect();
    for b in &bumps {
        info!(surface = ?b.surface, speed_mps = b.speed_mps, pos = ?fly.pos_m, "region tour bump");
    }
    tour.bumps += bumps.len() as u32;
    let origin = origin.as_deref().copied().unwrap_or_default();
    let now = real.elapsed_secs();
    tour.frames += 1;
    if *state.get() == RegionState::Generating {
        tour.left_generating = true;
    }
    let timed_flight = tour.mode == Mode::Time;
    let density = nav.density;
    let on_course = *state.get() == RegionState::InRegion
        && nav.phase == NavPhase::Flying
        && region.as_ref().is_some_and(|r| {
            same_region(
                r.grid.spec.center,
                r.grid.spec.snapshot,
                tour.requested.era_dir,
                tour.requested.snapshot,
            )
        });
    let held_still = tour.step == Step::Settle || (tour.step == Step::Timing && !tour.skim_time);
    if held_still {
        if timed_flight && !on_course {
            error!("region tour: left the selected region during the timing run");
            fail(&mut tour, &mut exit);
            return;
        }
        if let Some(r) = region.as_ref() {
            let [x, z] = tour.at_m;
            let surface = timefly_core::terrain::blended_surface_m(&r.grid, x, z);
            let above = (FLY_CLEARANCE_M..=CAMERA_CEILING_M - surface).contains(&tour.agl_m);
            if !above && tour.agl_m >= 0.0 {
                error!(
                    requested_agl_m = tour.agl_m,
                    min_agl_m = FLY_CLEARANCE_M,
                    max_agl_m = CAMERA_CEILING_M - surface,
                    "region tour: requested height is outside the flight limits"
                );
                fail(&mut tour, &mut exit);
                return;
            }
            // A nymph stays in the water it is held in, which tells the years open to it.
            if under.is_none_or(|view| view.depth_m <= 0.0) {
                fly.pos_m = DVec3::new(x, f64::from(surface + tour.agl_m), z);
            }
            if tour.mode == (Mode::Bug { globe: false }) {
                // Yaw is positive to the west.
                fly.yaw = -(BUG_HEADING_DEG.to_radians() as f32);
            } else if let Some(heading) = tour.heading_deg {
                fly.yaw = -heading.to_radians();
            } else if tour.batch {
                // As a lone run starts: facing north (the last shot may have turned the fly).
                fly.yaw = 0.0;
            }
            if let Some(pitch) = tour.pitch_deg {
                fly.pitch = pitch.to_radians();
            } else if tour.batch {
                fly.pitch = -START_PITCH_DEG.to_radians();
            }
        }
    }
    match tour.step {
        Step::WaitRegion => {
            let failed = tour.left_generating && *state.get() == RegionState::Globe;
            if failed || now - tour.started > GIVE_UP_SECS {
                error!(failed, inputs = ?provenance.as_deref(), "region tour: required region inputs never arrived");
                fail(&mut tour, &mut exit);
                return;
            }
            // A batch's later shots start over the globe after another region: only the
            // requested region, flown in, will do.
            let ready = if timed_flight || tour.batch {
                on_course
            } else {
                entered.read().last().is_some() || scene.is_some() && tour.target.is_some()
            };
            if ready && tour.require_water {
                let Some(p) = provenance.as_deref().filter(|p| {
                    on_course && region.as_ref().is_some_and(|r| r.grid.spec == p.spec)
                }) else {
                    return;
                };
                if !p.missing_tiles.is_empty() {
                    error!(missing = ?p.missing_tiles, "region tour: required terrain tiles missing");
                    fail(&mut tour, &mut exit);
                    return;
                }
                if !matches!(p.hydrology, timefly_flow::Input::Used(age) if age == p.spec.snapshot.0)
                {
                    return;
                }
            }
            if ready {
                tour.step = Step::Settle;
                tour.since = now;
            }
        }
        Step::Settle => {
            // A queued date change can start another transition after region entry.
            // Restart the settle so the bug shot captures the flight HUD once it clears.
            if tour.mode == (Mode::Bug { globe: false }) && !on_course {
                tour.step = Step::WaitRegion;
                return;
            }
            if files.is_some_and(|f| !f.ready(tour.since, now)) {
                return;
            }
            if now - tour.since >= SETTLE_SECS && tour.mode == Mode::Time {
                info!(agl_m = tour.agl_m, "region tour: timing frames");
                tour.step = Step::Timing;
                tour.since = now;
                tour.frame_ms.clear();
            } else if now - tour.since >= SETTLE_SECS && tour.mode == (Mode::Bug { globe: false }) {
                info!("region tour: pressing the bug-shot key");
                keys.press(SHOT_KEY);
                tour.step = Step::BugShot;
                tour.since = now;
                tour.frames = 0;
            } else if now - tour.since >= SETTLE_SECS
                && ((settlements.as_deref().is_none_or(SettlementTiles::settled)
                    // The street trees come a frame or more after their streets.
                    && plants.as_deref().is_none_or(PlantTiles::settled)
                    && boat.as_deref().is_none_or(|b| b.ready(now))
                    && aloft.as_deref().is_none_or(|a| a.ready(now))
                    && camp.as_deref().is_none_or(|c| c.ready(now))
                    && flock.as_deref().is_none_or(|f| f.ready(now))
                    && home.as_deref().is_none_or(|h| h.ready(now))
                    && beside.as_ref().is_none_or(|(_, met)| met.ready(now)))
                    || now - tour.since
                        >= SETTLE_SECS
                            + SETTLEMENT_WAIT_SECS
                                * beside.as_ref().map_or(1.0, |_| BESIDE_PATIENCE))
            {
                shoot(&mut commands, &tour, "shaded");
                tour.step = Step::Shaded;
                tour.frames = 0;
                tour.shot_at = now;
            }
        }
        Step::Shaded => {
            if tour.mode == Mode::Cloud && tour.frames >= WIRE_FRAMES {
                if tour.frames == WIRE_FRAMES {
                    keys.press(YOUNGER_KEY);
                } else {
                    keys.release(YOUNGER_KEY);
                    info!("region tour: snapshot change requested");
                    tour.step = Step::CloudGather;
                    tour.since = now;
                    tour.frames = 0;
                }
            } else if tour.mode == Mode::LowClimb && tour.frames >= WIRE_FRAMES {
                if tour.frames == WIRE_FRAMES {
                    log_flight("low climb start", &fly, region.as_deref(), &time);
                    keys.press(LEAVE_KEY);
                } else {
                    keys.release(LEAVE_KEY);
                    tour.step = Step::LowGather;
                    tour.frames = 0;
                }
            } else if tour.mode == Mode::Descent && tour.frames >= WIRE_FRAMES {
                if let Ok(camera) = cameras.single() {
                    log_wings("level", &pose, camera, Vec3::Y);
                }
                tour.step = Step::Descend;
                tour.since = now;
                tour.shot_taken = false;
                tour.frames = 0;
            } else if tour.mode == Mode::High && tour.frames >= WIRE_FRAMES {
                fly.pitch = MIN_PITCH_DEG.to_radians();
                tour.step = Step::Down;
                tour.frames = 0;
            } else if tour.mode == Mode::Cruise && tour.frames >= WIRE_FRAMES {
                tour.step = Step::Plain;
                tour.since = now;
                tour.shot_taken = false;
            } else if matches!(tour.mode, Mode::Hop { .. }) && tour.frames >= WIRE_FRAMES {
                tour.step = Step::Hop;
                tour.frames = 0;
            } else if tour.mode == Mode::LowPath && tour.frames >= WIRE_FRAMES {
                tour.step = Step::LowPoise;
                tour.since = now;
                tour.frames = 0;
            } else if tour.mode == Mode::Skim && tour.frames >= WIRE_FRAMES {
                tour.step = Step::SkimAim;
                tour.since = now;
                tour.frames = 0;
            } else if tour.mode == Mode::Fly && tour.frames >= WIRE_FRAMES {
                log_flight("start", &fly, region.as_deref(), &time);
                tour.step = Step::Dive;
                tour.since = now;
            } else if tour.mode == Mode::Shaded && tour.frames >= WIRE_FRAMES {
                match tour.later_s {
                    Some(later) if now - tour.shot_at < later => {}
                    Some(later) => {
                        info!(
                            seconds = now - tour.shot_at,
                            requested = later,
                            "region tour: later shot"
                        );
                        shoot(&mut commands, &tour, "later");
                        tour.later_s = None;
                        tour.frames = 0;
                    }
                    None => {
                        tour.step = Step::Done;
                        tour.frames = 0;
                    }
                }
            } else if tour.frames >= WIRE_FRAMES {
                // The real toggle: press F2 for one frame.
                keys.press(WIREFRAME_KEY);
                tour.step = Step::Wire;
                tour.frames = 0;
            }
        }
        Step::Down => {
            if tour.frames == 2 * WIRE_FRAMES {
                shoot(&mut commands, &tour, "down");
                tour.shot_at = now;
            } else if let Some(dt) = tour.later_s.filter(|_| tour.burst < DOWN_BURST) {
                // Halfway to the next shot, well after the last one resolved.
                if let Some(step) = tour.drift_m
                    && !tour.drifted
                    && tour.frames > 2 * WIRE_FRAMES
                    && now - tour.shot_at >= 0.5 * dt
                {
                    // North turned by the yaw (positive west).
                    let heading =
                        DVec3::new(-f64::from(fly.yaw.sin()), 0.0, -f64::from(fly.yaw.cos()));
                    fly.pos_m += heading * f64::from(step);
                    tour.drifted = true;
                    info!(pos = ?fly.pos_m, "region tour drift");
                }
                if tour.frames > 2 * WIRE_FRAMES && now - tour.shot_at >= dt {
                    tour.drifted = false;
                    tour.burst += 1;
                    let name = format!("down-{}", tour.burst);
                    shoot(&mut commands, &tour, &name);
                    tour.shot_at = now;
                    // Let the last shot resolve before the tour ends.
                    tour.frames = 2 * WIRE_FRAMES + 1;
                }
            } else if tour.frames > 3 * WIRE_FRAMES {
                tour.step = Step::Done;
                tour.frames = 0;
            }
        }
        Step::Descend => {
            // Straight down at the climb keys' full speed.
            drive.climb(-1.0);
            let wings = |label: &str| {
                if let Ok(camera) = cameras.single() {
                    log_wings(label, &pose, camera, Vec3::Y);
                    log_chase_view(label, camera, &fly, &origin);
                }
            };
            if !tour.shot_taken {
                if now - tour.since >= DESCENT_SECS {
                    wings("descent");
                    log_flight("descent", &fly, region.as_deref(), &time);
                    shoot(&mut commands, &tour, "descent");
                    tour.shot_taken = true;
                    tour.frames = 0;
                }
            } else if tour.frames == DESCENT_SHOT_GAP {
                wings("descent-b");
                shoot(&mut commands, &tour, "descent-b");
            } else if tour.frames == 2 * WIRE_FRAMES {
                tour.pin = Some(DESCENT_CLOUD_DENSITY);
            } else if tour.frames == 2 * WIRE_FRAMES + PIN_FRAMES {
                info!(pin = ?tour.pin, "region tour: cloudy descent shot");
                wings("descent-cloud");
                log_flight("descent-cloud", &fly, region.as_deref(), &time);
                shoot(&mut commands, &tour, "descent-cloud");
            } else if tour.frames >= 4 * WIRE_FRAMES {
                // The shot has resolved under the held cloud.
                drive.climb(0.0);
                tour.pin = None;
                tour.step = Step::Done;
                tour.frames = 0;
            }
        }
        Step::Wire => {
            keys.release(WIREFRAME_KEY);
            if tour.frames >= WIRE_FRAMES {
                shoot(&mut commands, &tour, "wire");
                tour.step = Step::Done;
                tour.frames = 0;
            }
        }
        Step::Dive => {
            drive.cruise(1.0);
            drive.climb(-1.0);
            if now - tour.since >= DIVE_SECS {
                drive.climb(0.0);
                log_flight("dived", &fly, region.as_deref(), &time);
                tour.step = Step::Cruise;
                tour.since = now;
            }
        }
        Step::Cruise => {
            drive.cruise(1.0);
            if now - tour.since >= CRUISE_SECS {
                drive.cruise(0.0);
                log_flight("low", &fly, region.as_deref(), &time);
                shoot(&mut commands, &tour, "low");
                tour.step = Step::Low;
                tour.frames = 0;
            }
        }
        Step::Plain | Step::Boosted => {
            let boosted = tour.step == Step::Boosted;
            // The boost segment flies at the cruise throttle's top, as `Shift+W` did.
            drive.cruise(if boosted { CRUISE_RANGE.1 } else { 1.0 });
            let name = if boosted { "boost" } else { "cruise" };
            if !tour.shot_taken && now - tour.since >= FLIGHT_SHOT_SECS {
                log_flight(name, &fly, region.as_deref(), &time);
                if let Ok(camera) = cameras.single() {
                    log_chase_view(name, camera, &fly, &origin);
                }
                shoot(&mut commands, &tour, name);
                tour.shot_taken = true;
                tour.frames = 0;
            } else if tour.shot_taken && tour.frames >= WIRE_FRAMES {
                // Still flying while the shot resolves; then the next segment.
                if boosted {
                    drive.cruise(0.0);
                    tour.step = Step::Done;
                } else {
                    tour.step = Step::Boosted;
                    tour.since = now;
                    tour.shot_taken = false;
                }
                tour.frames = 0;
            }
        }
        Step::CloudGather | Step::CloudClose => {
            let (target, next, name) = if tour.step == Step::CloudGather {
                (0.5, Step::CloudHalf, "cloud-half")
            } else {
                (1.0, Step::CloudFull, "cloud-full")
            };
            if density >= target {
                info!(density, pinned = target, phase = ?nav.phase, "region tour cloud shot");
                tour.pin = Some(target);
                shoot(&mut commands, &tour, name);
                tour.step = next;
                tour.frames = 0;
            } else if now - tour.since > GIVE_UP_SECS
                || matches!(
                    nav.phase,
                    NavPhase::Flying | NavPhase::ChangingSnapshot { placed: true, .. }
                )
            {
                error!(phase = ?nav.phase, "region tour: the cloud never gathered");
                fail(&mut tour, &mut exit);
            }
        }
        Step::CloudHalf | Step::CloudFull => {
            if tour.frames >= PIN_FRAMES {
                tour.pin = None;
                tour.frames = 0;
                tour.step = if tour.step == Step::CloudHalf {
                    Step::CloudClose
                } else {
                    tour.since = now;
                    Step::CloudClear
                };
            }
        }
        Step::CloudClear => {
            if nav.phase != NavPhase::Flying {
                tour.since = now;
            } else if now - tour.since >= AFTER_CHANGE_SECS {
                log_flight("after the cloud", &fly, region.as_deref(), &time);
                shoot(&mut commands, &tour, "cloud-after");
                tour.step = Step::Done;
                tour.frames = 0;
            }
            if *state.get() == RegionState::Globe {
                error!(phase = ?nav.phase, "region tour: the snapshot change did not finish");
                fail(&mut tour, &mut exit);
            }
        }
        Step::LowGather => {
            if !matches!(nav.phase, NavPhase::Climbing { .. }) {
                error!(phase = ?nav.phase, "region tour: the climb ended before its shots");
                fail(&mut tour, &mut exit);
            } else if tour.frames == 1 {
                tour.pin = Some(0.5);
                shoot(&mut commands, &tour, "climb-05");
            } else if tour.frames == 1 + PIN_FRAMES {
                tour.pin = Some(0.995);
                shoot(&mut commands, &tour, "climb-0995");
            } else if tour.frames == 1 + 2 * PIN_FRAMES {
                tour.pin = Some(1.0);
                shoot(&mut commands, &tour, "climb-opaque");
            } else if tour.frames == 1 + 3 * PIN_FRAMES {
                tour.pin = None;
                log_flight("low climb shots", &fly, region.as_deref(), &time);
                tour.step = Step::LowAfter;
                tour.frames = 0;
            }
        }
        Step::LowAfter => {
            if nav.phase == NavPhase::Globe {
                tour.step = Step::Done;
                tour.frames = 0;
            } else if tour.frames > 600 {
                error!(phase = ?nav.phase, "region tour: the climb never reached the globe");
                fail(&mut tour, &mut exit);
            }
        }
        Step::Low => {
            if tour.frames == WIRE_FRAMES {
                keys.press(OLDER_KEY);
            } else if tour.frames > WIRE_FRAMES {
                keys.release(OLDER_KEY);
                tour.step = Step::Older;
                tour.since = now;
                tour.changing = false;
            }
        }
        Step::Older => {
            let changing = matches!(nav.phase, NavPhase::ChangingSnapshot { .. });
            if changing && !tour.changing {
                tour.changing = true;
                info!("region tour: snapshot change started");
            }
            if !tour.changing || nav.phase != NavPhase::Flying {
                tour.since = now;
            }
            if tour.changing
                && nav.phase == NavPhase::Flying
                && now - tour.since >= AFTER_CHANGE_SECS
            {
                log_flight("older", &fly, region.as_deref(), &time);
                shoot(&mut commands, &tour, "older");
                tour.step = Step::Done;
                tour.frames = 0;
            } else if *state.get() == RegionState::Globe || now - tour.started > GIVE_UP_SECS * 2.0
            {
                error!(phase = ?nav.phase, "region tour: the snapshot change did not finish");
                fail(&mut tour, &mut exit);
            }
        }
        Step::SkimAim | Step::SkimIn | Step::SkimRest | Step::SkimGlance => {
            if tour.frames.is_multiple_of(SKIM_SHOT_FRAMES) {
                let name = format!("skim-{:03}", tour.skim_shots);
                shoot(&mut commands, &tour, &name);
                tour.skim_shots += 1;
            }
            let obstacles = near.as_deref().map_or(&[][..], |n| &n.0);
            let skim_line = |label: &str, fly: &FlyState, trunk: Option<Obstacle>| {
                let axis = trunk.map(|t| (fly.pos_m.xz() - t.xz()).length());
                info!(label, pos = ?fly.pos_m, axis_m = ?axis, bounce = ?fly.bounce, "region tour skim");
            };
            if now - tour.since > SKIM_GIVE_UP_SECS {
                error!(step = ?tour.step, "region tour: the skim stage never finished");
                fail(&mut tour, &mut exit);
                return;
            }
            match tour.step {
                Step::SkimAim => {
                    // The nearest tall trunk 3 to 15 m off, faced head-on.
                    let p = fly.pos_m;
                    let pick = obstacles.iter().copied().find(|o| {
                        let d = (o.xz() - p.xz()).length();
                        matches!(o, Obstacle::Capsule { base_m, .. } if base_m.y < p.y)
                            && (3.0..15.0).contains(&d)
                            && o.top_m() > p.y + 2.0
                    });
                    if let Some(trunk) = pick {
                        let to = trunk.xz() - p.xz();
                        fly.yaw = (-to.x).atan2(-to.y) as f32;
                        tour.skim_trunk = Some(trunk);
                        skim_line("aim", &fly, Some(trunk));
                        tour.step = Step::SkimIn;
                        tour.since = now;
                        tour.bumps = 0;
                    }
                }
                Step::SkimIn => {
                    drive.cruise(1.0);
                    if !bumps.is_empty() {
                        drive.cruise(0.0);
                        skim_line("bumped", &fly, tour.skim_trunk);
                        tour.step = Step::SkimRest;
                        tour.since = now;
                    }
                }
                Step::SkimRest => {
                    drive.cruise(0.0);
                    if tour.frames.is_multiple_of(10) {
                        skim_line("rest", &fly, tour.skim_trunk);
                    }
                    if now - tour.since >= SKIM_REST_SECS {
                        // Another trunk, passed by a share of its reach: a glancing contact.
                        let p = fly.pos_m;
                        let last = tour.skim_trunk;
                        let pick = obstacles.iter().copied().find(|o| {
                            let d = (o.xz() - p.xz()).length();
                            Some(*o) != last
                                && matches!(o, Obstacle::Capsule { base_m, .. } if base_m.y < p.y)
                                && (3.0..15.0).contains(&d)
                                && o.top_m() > p.y + 2.0
                        });
                        if let Some(trunk @ Obstacle::Capsule { radius_m, .. }) = pick {
                            let to = trunk.xz() - p.xz();
                            let reach = f64::from(radius_m + timefly::fly_camera::FLY_RADIUS_M);
                            let off = (f64::from(SKIM_GLANCE) * reach / to.length()).asin();
                            fly.yaw = ((-to.x).atan2(-to.y) + off) as f32;
                            tour.skim_trunk = Some(trunk);
                            skim_line("glance", &fly, Some(trunk));
                            tour.step = Step::SkimGlance;
                            tour.since = now;
                            tour.bumps = 0;
                        }
                    }
                }
                _ => {
                    drive.cruise(1.0);
                    if tour.frames.is_multiple_of(10) {
                        skim_line("sliding", &fly, tour.skim_trunk);
                    }
                    if now - tour.since >= SKIM_GLANCE_SECS {
                        drive.cruise(0.0);
                        info!(bumps = tour.bumps, "region tour skim done");
                        tour.step = Step::Done;
                        tour.frames = 0;
                    }
                }
            }
        }
        Step::Timing => {
            if tour.skim_time {
                drive.cruise(1.0);
            }
            let ms = real.delta_secs() * 1000.0;
            tour.frame_ms.push(ms);
            if now - tour.since >= TIME_SECS {
                let s = frame_time_stats(&tour.frame_ms);
                let mean = tour.frame_ms.iter().sum::<f32>() / tour.frame_ms.len().max(1) as f32;
                info!(
                    prefix = %tour.prefix,
                    agl_m = tour.agl_m,
                    frames = s.frames,
                    mean_ms = mean,
                    median_ms = s.median_ms,
                    p95_ms = s.p95_ms,
                    worst_ms = s.worst_ms,
                    "region tour frame times"
                );
                println!(
                    "region tour frame times: {} at {} m: {} frames, mean {:.2} ms, median {:.2} \
                     ms, p95 {:.2} ms, worst {:.2} ms",
                    tour.prefix, tour.agl_m, s.frames, mean, s.median_ms, s.p95_ms, s.worst_ms
                );
                let gpu_line = gpu_frame_line(
                    &tour.prefix,
                    &tour.gpu_ms,
                    gpu.as_deref().is_some_and(|g| g.available),
                );
                let gpu_mean = tour.gpu_ms.iter().sum::<f32>() / tour.gpu_ms.len().max(1) as f32;
                info!(
                    gpu_mean_ms = gpu_mean,
                    "region tour gpu frame times: {gpu_line}"
                );
                println!("region tour gpu frame times: {gpu_line}, mean {gpu_mean:.2} ms");
                let noise_line =
                    noise_tour_line(&tour.prefix, &tour.noise_label, &tour.noise_tally);
                info!("{noise_line}");
                println!("{noise_line}");
                let scale_line =
                    scale_tour_line(&tour.prefix, &tour.scale_label, &tour.scale_tally);
                info!("{scale_line}");
                println!("{scale_line}");
                let (lo, hi) = tour
                    .patches
                    .iter()
                    .fold((usize::MAX, 0), |(lo, hi), &n| (lo.min(n), hi.max(n)));
                info!(
                    patches_min = lo,
                    patches_max = hi,
                    camera_agl_m = tour.camera_agl_m,
                    "region tour terrain patches"
                );
                println!(
                    "region tour terrain patches: {lo}..{hi} drawn, the region camera {:.1} m \
                     above the ground",
                    tour.camera_agl_m
                );
                exit.write(AppExit::Success);
            }
        }
        Step::Hop => {}
        Step::BugShot => {
            keys.release(SHOT_KEY);
            if last_shot.saved {
                info!(png = ?last_shot.png, "region tour: bug shot saved");
                tour.step = Step::Done;
                tour.frames = 0;
            } else if now - tour.since > SHOT_GIVE_UP_SECS {
                error!("region tour: the bug shot was never written");
                fail(&mut tour, &mut exit);
            }
        }
        Step::LowPoise | Step::LowFly => {
            let (Some(low), Some(r)) = (tour.low.clone(), region.as_deref()) else {
                error!("region tour: no region for the low path");
                fail(&mut tour, &mut exit);
                return;
            };
            let settings = timefly_core::terrain::LodSettings::region();
            let surface = |x: f64, z: f64| flight_surface_m(&r.grid, &settings, x, z);
            let trees = plants
                .as_deref()
                .map_or(0, |p| p.tile_place_ms(SizeClass::Tree).len());
            if tour.step == Step::LowPoise {
                *fly = low.at(0.0, surface);
                let settled = plants.as_deref().is_some_and(PlantTiles::settled);
                if settled || now - tour.since > LOW_POISE_SECS {
                    info!(
                        settled,
                        seconds = now - tour.since,
                        "region tour: flying the low path"
                    );
                    tour.step = Step::LowFly;
                    tour.low_frame = 0;
                    tour.low_trees_placed = trees;
                }
                return;
            }
            tour.low_frame += 1;
            let t = tour.low_frame as f32 / 60.0;
            let obstacles = near.as_deref().map_or(&[][..], |n| &n.0);
            let tops = tops.as_deref().map_or(&[][..], |t| &t.0);
            let (next, _) = follow_low_path(&low, *fly, t, 1.0 / 60.0, surface, obstacles, tops);
            *fly = next;
            if let Some(p) = plants.as_deref()
                && trees > tour.low_trees_placed
            {
                let c = DVec2::new(fly.pos_m.x, fly.pos_m.z);
                let mut landed: Vec<_> = p
                    .placed()
                    .filter(|t| t.key.class == SizeClass::Tree)
                    .collect();
                landed.sort_by_key(|t| std::cmp::Reverse(t.order));
                for tile in landed.iter().take(trees - tour.low_trees_placed) {
                    let r = tile.key.rect();
                    let min = DVec2::new(r.min_m[0], r.min_m[1]);
                    let near_m = c.distance(c.clamp(min, min + r.size_m));
                    info!(
                        t = format!("{t:.2}"),
                        agl_m = format!("{:.1}", fly.pos_m.y - surface(fly.pos_m.x, fly.pos_m.z)),
                        near_m = format!("{near_m:.0}"),
                        next_shot = tour.low_shot_n,
                        "region tour tree tile landed"
                    );
                }
                tour.low_trees_placed = trees;
            }
            let (from, to) = tour.low_shots;
            if t >= from && tour.low_frame.is_multiple_of(LOW_SHOT_FRAMES) {
                let name = format!("low-{:03}", tour.low_shot_n);
                shoot(&mut commands, &tour, &name);
                tour.low_shot_n += 1;
            }
            if t >= to {
                tour.step = Step::Done;
                tour.frames = 0;
            }
        }
        Step::Done => {
            // Let the screenshots reach the disk: the readback and the PNG encode take more
            // than WIRE_FRAMES frames when frames are fast.
            if tour.frames >= DONE_FRAMES && !tour.batch {
                exit.write(AppExit::Success);
            }
        }
    }
}

/// The `hop` mode's steps, each hop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HopStep {
    Place,
    Before,
    Out,
    Swap,
    Settle,
    After,
    Same,
}

/// The `hop` mode's state.
#[derive(Resource)]
struct HopTour {
    hops: u32,
    hop: u32,
    step: HopStep,
    frames: u32,
    shot: bool,
    /// The `before` shot's pose and the region it was in.
    before: Option<(FlyState, RegionFrame)>,
}

/// Logs a hop step: the phase, the cloud, the fly and the region, for the report.
fn log_hop(label: &str, hop: u32, nav: &Navigation, fly: &FlyState, region: Option<&ActiveRegion>) {
    let centre = region.map(|r| {
        timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(r.frame.center))
    });
    let ground = region.map_or(0.0, |r| {
        timefly_core::terrain::blended_height_m(&r.grid, fly.pos_m.x, fly.pos_m.z)
    });
    info!(
        label,
        hop,
        phase = ?nav.phase,
        density = nav.density,
        x_m = fly.pos_m.x,
        y_m = fly.pos_m.y,
        z_m = fly.pos_m.z,
        ground_m = ground,
        yaw = fly.yaw,
        centre_lat = centre.map(|c| c.0),
        centre_lon = centre.map(|c| c.1),
        "region tour hop"
    );
}

/// The `hop` mode (see the module docs): each hop's shots on both sides of its cloud.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn hop_tour(
    mut drive: ResMut<Drive>,
    mut hop: ResMut<HopTour>,
    mut tour: ResMut<Tour>,
    nav: Res<Navigation>,
    mut fly: ResMut<FlyState>,
    region: Option<Res<ActiveRegion>>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    if tour.step != Step::Hop {
        return;
    }
    hop.frames += 1;
    let n = hop.hop + 1;
    let region = region.as_deref();
    let ground = |r: &ActiveRegion, x: f32, z: f32| {
        timefly_core::terrain::blended_surface_m(&r.grid, f64::from(x), f64::from(z))
    };
    if hop.frames > HOP_GIVE_UP_FRAMES {
        error!(step = ?hop.step, phase = ?nav.phase, "region tour: the hop never finished");
        exit.write(AppExit::error());
        return;
    }
    match hop.step {
        HopStep::Place => {
            drive.cruise(0.0);
            let Some(r) = region else {
                return;
            };
            let x = timefly_core::flight::hop::EDGE_M - HOP_START_M;
            *fly = FlyState {
                pos_m: Vec3::new(x, ground(r, x, 0.0) + tour.agl_m, 0.0).as_dvec3(),
                yaw: -std::f32::consts::FRAC_PI_2,
                ..default()
            };
            hop.before = Some((*fly, r.frame));
            log_hop("placed", n, &nav, &fly, region);
            hop.step = HopStep::Before;
            hop.frames = 0;
        }
        HopStep::Before => {
            if hop.frames == HOP_PLACE_FRAMES {
                log_hop("before", n, &nav, &fly, region);
                shoot(&mut commands, &tour, &format!("hop{n}-before"));
            } else if hop.frames > HOP_PLACE_FRAMES + WIRE_FRAMES {
                hop.step = HopStep::Out;
                hop.frames = 0;
                hop.shot = false;
            }
        }
        HopStep::Out => {
            drive.cruise(1.0);
            if !hop.shot && nav.density >= HOP_CLOUD_SHOT_DENSITY {
                log_hop("cloud", n, &nav, &fly, region);
                shoot(&mut commands, &tour, &format!("hop{n}-cloud"));
                hop.shot = true;
            }
            if matches!(nav.phase, NavPhase::Hopping { swapped: true, .. }) {
                drive.cruise(0.0);
                log_hop("swapped", n, &nav, &fly, region);
                hop.step = HopStep::Swap;
                hop.frames = 0;
            } else if matches!(
                nav.phase,
                NavPhase::Hopping {
                    turned_back: true,
                    ..
                }
            ) {
                error!("region tour: the neighbour failed; the fly was turned back");
                exit.write(AppExit::error());
            }
        }
        HopStep::Swap => {
            if hop.frames == SWAP_SHOT_FRAMES {
                shoot(&mut commands, &tour, &format!("hop{n}-swap"));
            } else if hop.frames > WIRE_FRAMES {
                hop.step = HopStep::Settle;
                hop.frames = 0;
            }
        }
        HopStep::Settle => {
            if nav.phase == NavPhase::Flying && nav.density == 0.0 {
                log_hop("settled", n, &nav, &fly, region);
                hop.step = HopStep::After;
                hop.frames = 0;
            }
        }
        HopStep::After => {
            if hop.frames == 2 * WIRE_FRAMES {
                log_hop("after", n, &nav, &fly, region);
                shoot(&mut commands, &tour, &format!("hop{n}-after"));
            } else if hop.frames > 3 * WIRE_FRAMES
                && let (Some(r), Some((before, from))) = (region, hop.before)
            {
                // The `before` shot's place and heading, in the neighbour's frame, at the same
                // height above its ground.
                let (q, yaw) = timefly_core::flight::hop::carry_pose(
                    &from,
                    &r.frame,
                    before.pos_m,
                    before.yaw,
                );
                let (x, z) = (q.x as f32, q.z as f32);
                *fly = FlyState {
                    pos_m: Vec3::new(x, ground(r, x, z) + tour.agl_m, z).as_dvec3(),
                    yaw,
                    pitch: before.pitch,
                    ..Default::default()
                };
                hop.step = HopStep::Same;
                hop.frames = 0;
            }
        }
        HopStep::Same => {
            if hop.frames == HOP_PLACE_FRAMES {
                log_hop("same", n, &nav, &fly, region);
                shoot(&mut commands, &tour, &format!("hop{n}-same"));
            } else if hop.frames > HOP_PLACE_FRAMES + WIRE_FRAMES {
                hop.hop += 1;
                hop.frames = 0;
                if hop.hop >= hop.hops {
                    tour.step = Step::Done;
                    tour.frames = 0;
                } else {
                    hop.step = HopStep::Place;
                }
            }
        }
    }
}

/// The `dive` mode's steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DiveStep {
    WaitGlobe,
    Above,
    Descend,
    DiveCloud,
    DiveSwap,
    Below,
    BelowDown,
    Climb,
    ClimbCloud,
    ClimbSwap,
    After,
    Done,
}

/// The `dive` mode's state.
#[derive(Resource)]
struct DiveTour {
    region: timefly::args::RegionArg,
    backspace: bool,
    step: DiveStep,
    since: f32,
    frames: u32,
    shot: bool,
    /// The view's pitch before the `region-down` shot turned it down, to restore after.
    pitch_before: Option<f32>,
}

/// Logs where both flies are and the cloud, for the report.
fn log_dive(label: &str, nav: &Navigation, fly: &FlyState, flight: &GlobeFlight, time: &GlobeTime) {
    let (lat, lon) = timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(
        timefly_core::geo::RenderDir(flight.dir),
    ));
    info!(
        label,
        phase = ?nav.phase,
        density = nav.density,
        globe_lat = lat,
        globe_lon = lon,
        globe_altitude_km = flight.altitude_km,
        region_x_m = fly.pos_m.x,
        region_y_m = fly.pos_m.y,
        region_z_m = fly.pos_m.z,
        region_yaw = fly.yaw,
        years = time.years().0,
        "region tour dive"
    );
}

/// The `dive` mode: the globe above the cloud, the dive, the region below it, the climb, and
/// the globe again, with shots on each side of each cloud.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn dive_tour(
    mut drive: ResMut<Drive>,
    mut dive: ResMut<DiveTour>,
    tour: Res<Tour>,
    real: Res<Time<Real>>,
    status: Option<Res<GlobeRenderStatus>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    nav: Res<Navigation>,
    worlds: (
        ResMut<FlyState>,
        ResMut<GlobeFlightState>,
        ResMut<GlobeLook>,
        GlobeTimeWriter,
    ),
    scene: Option<Res<GlobeScene>>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    let (mut fly, mut flight, mut look, mut time) = worlds;
    let now = real.elapsed_secs();
    dive.frames += 1;
    if now > GIVE_UP_SECS * 2.0 && dive.step != DiveStep::Done {
        error!(step = ?dive.step, phase = ?nav.phase, "region tour: the dive tour timed out");
        exit.write(AppExit::error());
        return;
    }
    let next = |dive: &mut DiveTour, step: DiveStep| {
        dive.step = step;
        dive.since = now;
        dive.frames = 0;
        dive.shot = false;
    };
    match dive.step {
        DiveStep::WaitGlobe => {
            if matches!(status.as_deref(), Some(GlobeRenderStatus::Failed(_))) {
                error!("region tour: the globe failed");
                exit.write(AppExit::error());
            } else if matches!(
                status.as_deref(),
                Some(GlobeRenderStatus::Interactive { .. })
            ) {
                next(&mut dive, DiveStep::Above);
            }
        }
        DiveStep::Above => {
            // Held over the place, just above the cloud, until the shot is taken.
            let r = dive.region;
            time.set(YearsBp(r.years), TimeChangeCause::Capture);
            flight.0 = GlobeFlight {
                altitude_km: CLOUD_TOP_KM + ABOVE_CLOUD_KM,
                ..GlobeFlight::start(r.lat_deg, r.lon_deg)
            };
            look.offset_deg = 0.0;
            // The handoff paint (the era's biomes) comes with the era's water pass: wait for it,
            // up to PAINT_WAIT_SECS, so the shot shows the globe as a dive meets it.
            let painted = scene
                .as_deref()
                .is_some_and(|s| s.paint_stop() == Some(nearest_stop(YearsBp(r.years))));
            let settled = now - dive.since >= SETTLE_SECS;
            if !dive.shot && settled && (painted || now - dive.since >= PAINT_WAIT_SECS) {
                if !painted {
                    warn!(
                        "region tour: the globe's handoff paint is not ready; shooting without it"
                    );
                }
                log_dive("globe above the cloud", &nav, &fly, &flight.0, &time);
                shoot(&mut commands, &tour, "globe-above");
                dive.shot = true;
                dive.frames = 0;
            } else if dive.shot && dive.frames >= WIRE_FRAMES {
                next(&mut dive, DiveStep::Descend);
            }
        }
        DiveStep::Descend => {
            drive.climb(-1.0);
            if matches!(nav.phase, NavPhase::Diving { .. }) {
                drive.climb(0.0);
                log_dive("dive committed", &nav, &fly, &flight.0, &time);
                next(&mut dive, DiveStep::DiveCloud);
            }
        }
        DiveStep::DiveCloud => {
            if !dive.shot && nav.density == 1.0 && matches!(nav.phase, NavPhase::Diving { .. }) {
                log_dive("in the cloud over the globe", &nav, &fly, &flight.0, &time);
                shoot(&mut commands, &tour, "dive-cloud");
                dive.shot = true;
            }
            if matches!(
                nav.phase,
                NavPhase::Emerging {
                    world: World::Region,
                    ..
                }
            ) {
                next(&mut dive, DiveStep::DiveSwap);
            } else if matches!(nav.phase, NavPhase::Globe | NavPhase::Emerging { .. }) {
                error!(phase = ?nav.phase, "region tour: the dive did not reach the region");
                exit.write(AppExit::error());
            }
        }
        DiveStep::DiveSwap => {
            if !dive.shot && dive.frames >= SWAP_SHOT_FRAMES {
                log_dive("the dive's swap", &nav, &fly, &flight.0, &time);
                shoot(&mut commands, &tour, "dive-swap");
                dive.shot = true;
            }
            if nav.phase == NavPhase::Flying {
                next(&mut dive, DiveStep::Below);
            }
        }
        DiveStep::Below => {
            if !dive.shot && now - dive.since >= SETTLE_SECS {
                log_dive("region below the cloud", &nav, &fly, &flight.0, &time);
                shoot(&mut commands, &tour, "region-below");
                dive.shot = true;
                dive.frames = 0;
            } else if dive.shot && dive.frames >= WIRE_FRAMES {
                dive.pitch_before = Some(fly.pitch);
                fly.pitch = MIN_PITCH_DEG.to_radians();
                next(&mut dive, DiveStep::BelowDown);
            }
        }
        DiveStep::BelowDown => {
            if !dive.shot && now - dive.since >= SETTLE_SECS {
                log_dive("region below, looking down", &nav, &fly, &flight.0, &time);
                shoot(&mut commands, &tour, "region-down");
                dive.shot = true;
                dive.frames = 0;
            } else if dive.shot && dive.frames >= WIRE_FRAMES {
                if let Some(pitch) = dive.pitch_before.take() {
                    fly.pitch = pitch;
                }
                next(&mut dive, DiveStep::Climb);
            }
        }
        DiveStep::Climb => {
            if dive.backspace {
                if dive.frames == 1 {
                    keys.press(LEAVE_KEY);
                } else {
                    keys.release(LEAVE_KEY);
                }
            } else {
                drive.climb(1.0);
            }
            if matches!(nav.phase, NavPhase::Climbing { .. }) {
                drive.climb(0.0);
                log_dive("climb started", &nav, &fly, &flight.0, &time);
                next(&mut dive, DiveStep::ClimbCloud);
            }
        }
        DiveStep::ClimbCloud => {
            if !dive.shot && nav.density == 1.0 && matches!(nav.phase, NavPhase::Climbing { .. }) {
                log_dive("in the cloud over the region", &nav, &fly, &flight.0, &time);
                shoot(&mut commands, &tour, "climb-cloud");
                dive.shot = true;
            }
            if matches!(
                nav.phase,
                NavPhase::Emerging {
                    world: World::Globe,
                    ..
                }
            ) {
                next(&mut dive, DiveStep::ClimbSwap);
            }
        }
        DiveStep::ClimbSwap => {
            if !dive.shot && dive.frames >= SWAP_SHOT_FRAMES {
                log_dive("the climb's swap", &nav, &fly, &flight.0, &time);
                shoot(&mut commands, &tour, "climb-swap");
                dive.shot = true;
            }
            if nav.phase == NavPhase::Globe {
                next(&mut dive, DiveStep::After);
            }
        }
        DiveStep::After => {
            if !dive.shot && now - dive.since >= AFTER_CHANGE_SECS {
                log_dive("globe after the climb", &nav, &fly, &flight.0, &time);
                shoot(&mut commands, &tour, "globe-after");
                dive.shot = true;
                dive.frames = 0;
            } else if dive.shot && dive.frames >= WIRE_FRAMES {
                next(&mut dive, DiveStep::Done);
            }
        }
        DiveStep::Done => {
            if dive.frames >= DONE_FRAMES {
                exit.write(AppExit::Success);
            }
        }
    }
}

/// The `globebug` and `--from-shot` modes' steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShotStep {
    /// Waiting for the globe (`globebug`) or the restored pose (`--from-shot`) and the
    /// offscreen image.
    Wait,
    Settle,
    /// `globebug`: `F12` is pressed; waiting for the game's shot.
    Shooting,
    /// `globedescent`: descending; the first shot, then the second.
    Descending,
    DescendingB,
    Done,
}

/// The `globebug` and `--from-shot` modes.
#[derive(Resource)]
struct ShotTour {
    /// `globebug`: where to put the fly (lat, lon, age, km); `None` for `--from-shot`.
    globe: Option<(f64, f64, f64, f64)>,
    /// `globedescent`: descend with the view dragged up and shoot, instead of `F12`.
    descend: bool,
    step: ShotStep,
    since: f32,
    frames: u32,
}

/// `globebug`: the fly over `lat, lon` facing [`BUG_HEADING_DEG`]; `--from-shot`: the game
/// restores the pose. Then, after the settle, `F12` or the repro's own shot.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn shot_tour(
    mut drive: ResMut<Drive>,
    mut shot: ResMut<ShotTour>,
    mut tour: ResMut<Tour>,
    real: Res<Time<Real>>,
    status: Option<Res<GlobeRenderStatus>>,
    restore: Option<Res<ShotRestore>>,
    held: Option<Res<HeldCamera>>,
    files: Res<FilesIn>,
    last_shot: Res<LastShot>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut globe: (GlobeTimeWriter, ResMut<GlobeFlightState>, ResMut<GlobeLook>),
    seen: (Res<FlyPose>, Query<&Transform, With<GlobeCamera>>),
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    let now = real.elapsed_secs();
    shot.frames += 1;
    if now - tour.started > GIVE_UP_SECS && matches!(shot.step, ShotStep::Wait) {
        error!("region tour: the globe or the shot's pose never appeared");
        fail(&mut tour, &mut exit);
        shot.step = ShotStep::Done;
        return;
    }
    match shot.step {
        ShotStep::Wait => {
            if tour.target.is_none() {
                return;
            }
            let ready = match shot.globe {
                Some((lat, lon, years, km)) => {
                    let interactive = matches!(
                        status.as_deref(),
                        Some(GlobeRenderStatus::Interactive { .. })
                    );
                    if interactive {
                        let (time, flight, look) = &mut globe;
                        time.set(YearsBp(years), TimeChangeCause::Capture);
                        let mut f = GlobeFlight::start(lat, lon);
                        f.altitude_km = km.max(GLOBE_MIN_ALTITUDE_KM);
                        let east = f.heading.cross(f.dir).normalize();
                        let h = BUG_HEADING_DEG.to_radians();
                        f.heading = (f.heading * h.cos() + east * h.sin()).normalize();
                        flight.0 = f;
                        // `globedescent`: dragged up as far as it goes (the step clamps it to
                        // the altitude's range).
                        look.offset_deg = if shot.descend { -1_000.0 } else { 0.0 };
                    }
                    interactive
                }
                None => restore.is_some_and(|r| r.placed()),
            };
            if ready {
                info!("region tour: settling for the shot");
                shot.step = ShotStep::Settle;
                shot.since = now;
            }
        }
        ShotStep::Settle => {
            if now - shot.since < SETTLE_SECS || !files.ready(shot.since, now) {
                return;
            }
            if shot.descend {
                info!("region tour: descending over the globe");
                drive.climb(-1.0);
                shot.step = ShotStep::Descending;
            } else if shot.globe.is_some() {
                info!("region tour: pressing the bug-shot key");
                keys.press(SHOT_KEY);
                shot.step = ShotStep::Shooting;
            } else {
                // The camera must still be the shot's.
                if held.is_none() {
                    error!("region tour: the repro's camera was released before its shot");
                    fail(&mut tour, &mut exit);
                    shot.step = ShotStep::Done;
                    return;
                }
                shoot(&mut commands, &tour, "repro");
                shot.step = ShotStep::Done;
            }
            shot.since = now;
            shot.frames = 0;
        }
        ShotStep::Shooting => {
            keys.release(SHOT_KEY);
            if last_shot.saved {
                info!(png = ?last_shot.png, "region tour: bug shot saved");
                shot.step = ShotStep::Done;
                shot.frames = 0;
            } else if now - shot.since > SHOT_GIVE_UP_SECS {
                error!("region tour: the bug shot was never written");
                fail(&mut tour, &mut exit);
                shot.step = ShotStep::Done;
            }
        }
        ShotStep::Descending | ShotStep::DescendingB => {
            // Still dragged up as far as the altitude allows.
            globe.2.offset_deg = -1_000.0;
            let (pose, cameras) = &seen;
            let wings = |label: &str| {
                if let Ok(camera) = cameras.single() {
                    log_wings(label, pose, camera, globe.1.0.up().as_vec3());
                }
                info!(
                    label,
                    altitude_km = globe.1.0.altitude_km,
                    "region tour globe descent"
                );
            };
            if shot.step == ShotStep::Descending && now - shot.since >= GLOBE_DESCENT_SECS {
                wings("globe-descent");
                shoot(&mut commands, &tour, "globe-descent");
                shot.step = ShotStep::DescendingB;
                shot.frames = 0;
            } else if shot.step == ShotStep::DescendingB && shot.frames == DESCENT_SHOT_GAP {
                wings("globe-descent-b");
                shoot(&mut commands, &tour, "globe-descent-b");
                drive.climb(0.0);
                shot.step = ShotStep::Done;
                shot.frames = 0;
            }
        }
        ShotStep::Done => {
            if shot.frames >= DONE_FRAMES && !tour.batch {
                exit.write(AppExit::Success);
            }
        }
    }
}

/// Holds the cloud's density at the tour's pin, after navigation has raised it this frame.
fn pin_cloud(tour: Res<Tour>, mut density: ResMut<CloudDensity>) {
    if let Some(pin) = tour.pin
        && density.0 != pin
    {
        density.0 = pin;
    }
}

/// `time` mode: the GPU frame times read while timing.
fn record_gpu_frames(mut tour: ResMut<Tour>, mut frames: MessageReader<GpuFrameMeasured>) {
    let timing = tour.step == Step::Timing;
    for frame in frames.read() {
        if timing {
            tour.gpu_ms.push(frame.ms);
        }
    }
}

/// Count the settled block-tier slots once per timing run. Stay inside the nominal range of
/// each building's band so its end crossfade cannot be mistaken for a missing slot.
fn report_block_slots(
    tour: Res<Tour>,
    tiles: Res<SettlementTiles>,
    view: Option<Res<timefly::scene::PlantView>>,
    visibility: Query<&Visibility>,
    mut reported: Local<bool>,
) {
    if *reported || tour.step != Step::Timing || tour.frame_ms.len() < 120 || !tiles.settled() {
        return;
    }
    let Some(view) = view else { return };
    let mut drawn = [0_u32; 3];
    let mut missing = [0_u32; 3];
    let mut tallest_drawn = 0.0_f32;
    let mut tallest_missing = 0.0_f32;
    for (_, tile) in tiles.shown() {
        for (placed, slot) in tile.layout.buildings.iter().zip(&tile.block) {
            let [x, z] = placed.building.footprint.centre;
            let distance =
                view.camera_local_m
                    .distance(bevy::math::DVec3::new(x, placed.ground_m.into(), z))
                    as f32;
            let (inner, outer) = placed.band.block_reach();
            if distance <= inner || distance >= outer {
                continue;
            }
            let height = placed.building.height_m;
            let band = usize::from(height > timefly_settlement::ranking::CAP_HEIGHT_M)
                + usize::from(height >= timefly_core::settlement::city::skyline::TOWER_M);
            if slot
                .and_then(|entity| visibility.get(entity).ok())
                .is_some_and(|v| *v != Visibility::Hidden)
            {
                drawn[band] += 1;
                tallest_drawn = tallest_drawn.max(height);
            } else {
                missing[band] += 1;
                tallest_missing = tallest_missing.max(height);
            }
        }
    }
    println!(
        "region tour block slots (<=12 m, 12–45 m, >=45 m): drawn {drawn:?}, missing {missing:?}, tallest drawn {tallest_drawn:.1} m, tallest missing {tallest_missing:.1} m"
    );
    *reported = true;
}

/// `time` mode: the terrain patches drawn each frame while timing, and the region camera's
/// height above the ground under it (what the terrain selects by).
fn record_patches(
    mut tour: ResMut<Tour>,
    scene: Option<Res<TerrainScene>>,
    origin: Res<RenderOrigin>,
    cameras: Query<&Transform, With<RegionCamera>>,
    patches: Query<&Visibility, With<TerrainPatch>>,
) {
    if tour.step != Step::Timing {
        return;
    }
    let Some(scene) = scene else {
        return;
    };
    if let Ok(camera) = cameras.single() {
        let local = origin.to_local(camera.translation);
        tour.camera_agl_m = (local.y - ground_under_m(&scene.grid, local)) as f32;
    }
    let shown = patches.iter().filter(|v| **v != Visibility::Hidden).count();
    tour.patches.push(shown);
}

/// `--no-water`: keeps the region's water hidden, so a scene without it can be timed.
fn hide_water(water: Option<Res<RegionWater>>, mut visibility: Query<&mut Visibility>) {
    if let Some(drawn) = water.as_ref().and_then(|w| w.drawn.as_ref())
        && let Ok(mut v) = visibility.get_mut(drawn.entity)
        && *v != Visibility::Hidden
    {
        *v = Visibility::Hidden;
    }
}

/// How far `--eye-agl` looks down (degrees).
const EYE_PITCH_DEG: f32 = 20.0;

/// `--eye-agl=M`: the region camera held `M` metres above the drawn ground under it, looking
/// along its heading [`EYE_PITCH_DEG`] down. Runs after the chase camera, before the terrain
/// selects its patches (PostUpdate), so the selection and every pass see the lowered eye.
#[derive(Resource, Copy, Clone)]
struct EyeAgl(f32);

fn lower_eye(
    eye: Res<EyeAgl>,
    scene: Option<Res<TerrainScene>>,
    origin: Res<RenderOrigin>,
    mut cameras: Query<&mut Transform, With<RegionCamera>>,
) {
    let Some(scene) = scene else {
        return;
    };
    let Ok(mut camera) = cameras.single_mut() else {
        return;
    };
    let mut local = origin.to_local(camera.translation);
    // Over water, above its surface.
    let water = timefly_core::terrain::blended_surface_m(&scene.grid, local.x, local.z);
    local.y = ground_under_m(&scene.grid, local).max(f64::from(water)) + f64::from(eye.0);
    let translation = origin.to_render(local);
    let forward = camera.forward().as_vec3();
    let heading = Vec3::new(forward.x, 0.0, forward.z).normalize_or(Vec3::NEG_Z);
    let pitch = EYE_PITCH_DEG.to_radians();
    let look = heading * pitch.cos() - Vec3::Y * pitch.sin();
    *camera = Transform::from_translation(translation).looking_to(look, Vec3::Y);
}

/// `--plant=KIND,D[,AZ[,K]]`: the region camera held by a plant of `kind`. Runs after the chase
/// camera, as [`lower_eye`] does.
#[derive(Resource, Copy, Clone)]
struct ByPlant {
    kind: PlantKind,
    distance_m: f64,
    azimuth_deg: f64,
    nth: usize,
}

fn eye_by_plant(
    view: Res<ByPlant>,
    plants: Res<PlantTiles>,
    scene: Option<Res<TerrainScene>>,
    origin: Res<RenderOrigin>,
    mut cameras: Query<(&mut Transform, &mut Projection), With<RegionCamera>>,
) {
    let (Some(scene), Ok((mut camera, mut projection))) = (scene, cameras.single_mut()) else {
        return;
    };
    let mut found: Vec<DVec3> = plants
        .placed()
        .filter(|t| t.key.class == view.kind.class())
        .flat_map(|t| t.plants.iter())
        .filter(|p| p.kind == view.kind)
        .map(|p| p.local_m)
        .collect();
    found.sort_by(|a, b| a.xz().length().total_cmp(&b.xz().length()));
    let Some(&plant) = found.get(view.nth) else {
        return;
    };
    let (sin, cos) = view.azimuth_deg.to_radians().sin_cos();
    let mut eye = plant + DVec3::new(sin, 0.0, -cos) * view.distance_m;
    let up = 0.2 * view.distance_m;
    eye.y = ground_under_m(&scene.grid, eye).max(plant.y) + up;
    *camera = Transform::from_translation(origin.to_render(eye))
        .looking_at(origin.to_render(plant + DVec3::Y * (0.25 * up)), Vec3::Y);
    let near = timefly::fly_camera::region_near_m(view.distance_m, 0.0);
    if let Projection::Perspective(p) = &mut *projection
        && p.near != near
    {
        p.near = near;
        p.near_clip_plane.w = -near;
    }
}

/// Takes `--plant=` out of `argv`.
fn parse_plant(argv: &mut Vec<String>) -> Result<Option<ByPlant>, String> {
    let Some(i) = argv.iter().position(|a| a.starts_with("--plant=")) else {
        return Ok(None);
    };
    let flag = argv.remove(i);
    let bad = || format!("bad {flag:?}: want --plant=<kind>,<metres>[,<degrees>[,<which>]]");
    let raw: Vec<&str> = flag["--plant=".len()..].split(',').collect();
    let number = |k: usize, or: f64| match raw.get(k) {
        None => Some(or),
        Some(v) => v.parse::<f64>().ok().filter(|v| v.is_finite()),
    };
    let kind = PlantKind::ALL
        .into_iter()
        .find(|k| format!("{k:?}") == raw[0]);
    let nth = raw.get(3).map_or(Some(0), |v| v.parse().ok());
    match (kind, number(1, 0.0), number(2, 180.0), nth) {
        (Some(kind), Some(distance_m), Some(azimuth_deg), Some(nth))
            if distance_m > 0.0 && raw.len() <= 4 =>
        {
            Ok(Some(ByPlant {
                kind,
                distance_m,
                azimuth_deg,
                nth,
            }))
        }
        _ => Err(bad()),
    }
}

/// How far above the fly's horizon `--macro` looks from (degrees).
const MACRO_ELEVATION_DEG: f32 = 25.0;

/// `--macro=D[,AZ]`: the region camera held `D` metres from the fly, [`MACRO_ELEVATION_DEG`]
/// up and `AZ` degrees round from behind it, looking at it. Runs after the chase camera.
#[derive(Resource, Copy, Clone)]
struct Macro {
    distance_m: f32,
    azimuth_deg: f32,
}

fn macro_eye(
    view: Res<Macro>,
    pose: Res<FlyPose>,
    mut cameras: Query<(&mut Transform, &mut Projection), With<RegionCamera>>,
) {
    let Ok((mut camera, mut projection)) = cameras.single_mut() else {
        return;
    };
    // In the fly's heading frame (−z forward, +y up): behind is +z, turned toward its right.
    let (az, el) = (
        view.azimuth_deg.to_radians(),
        MACRO_ELEVATION_DEG.to_radians(),
    );
    let local = Vec3::new(az.sin() * el.cos(), el.sin(), az.cos() * el.cos());
    let eye = pose.translation + pose.rotation * local * view.distance_m;
    *camera = Transform::from_translation(eye).looking_at(pose.translation, Vec3::Y);
    let near = timefly::fly_camera::region_near_m(f64::from(view.distance_m), 0.0);
    if let Projection::Perspective(p) = &mut *projection
        && p.near != near
    {
        p.near = near;
        p.near_clip_plane.w = -near;
    }
}

/// `--boat=D[,AZ[,TYPE[,moored]]]`: the fly held `D` metres from the region's boat nearest its
/// centre (of vessel type or entry `TYPE`, any when empty; a moored one with `moored`), `AZ` degrees round from
/// astern and `0.35 D` above its waterline, facing it.
#[derive(Resource, Clone)]
struct BoatFollow {
    distance_m: f64,
    azimuth_deg: f64,
    vessel: Option<String>,
    moored: bool,
    /// The batch's shot it is for (0 alone): a new shot chooses its boat afresh.
    shot: usize,
    /// When (real seconds) the fly was first held by its boat. The shaded shot waits for it:
    /// a region's boats come only once its routes are traced, in slices over many frames, and
    /// the 1950 Channel shot (2026-12-17) was saved before any boat was on the water.
    posed_at: Option<f32>,
}

/// After the fly is first held by its boat, the seconds the shaded shot waits for the ground
/// round its new place to stream in.
const BOAT_SETTLE_SECS: f32 = 3.0;

impl BoatFollow {
    /// Whether the fly has been held by its boat long enough for the shaded shot.
    fn ready(&self, now: f32) -> bool {
        self.posed_at.is_some_and(|at| now - at >= BOAT_SETTLE_SECS)
    }
}

#[allow(clippy::too_many_arguments)]
fn follow_boat(
    mut follow: ResMut<BoatFollow>,
    real: Res<Time<Real>>,
    ships: Res<timefly::ships::Ships>,
    boats: Query<&timefly::ships::Ship>,
    moored: Query<(Entity, &timefly::ships::harbour::Moored)>,
    boating: Res<timefly::ships::boating::Boating>,
    rounds: Query<(Entity, &timefly::ships::boating::OnRound)>,
    time: Res<Time<Virtual>>,
    fly: Option<ResMut<FlyState>>,
    mut logged: Local<bool>,
    mut chosen: Local<Option<(usize, u32)>>,
    mut chosen_moored: Local<Option<Entity>>,
    mut chosen_round: Local<Option<Entity>>,
    mut for_shot: Local<usize>,
) {
    if *for_shot != follow.shot {
        *for_shot = follow.shot;
        *logged = false;
        *chosen = None;
        *chosen_moored = None;
        *chosen_round = None;
    }
    let (Some(mut fly), Some(grid)) = (fly, ships.grid()) else {
        return;
    };
    let vessels = timefly_core::maritime::shipped_vessels();
    let wanted = |s: &&timefly::ships::Ship| {
        follow.vessel.as_deref().is_none_or(|t| {
            ships
                .shown()
                .get(s.route)
                .is_some_and(|r| vessels[r.vessel].type_id == t || vessels[r.vessel].id == t)
        })
    };
    // The boat nearest the region's centre when the boats first show, where the terrain is
    // drawn in full (the first boat of a long route can sit near the region's edge); kept after.
    let elapsed = time.elapsed_secs_f64();
    let pose_of = |ship: &timefly::ships::Ship| {
        let shown = ships.shown().get(ship.route)?;
        let v = &vessels[shown.vessel];
        Some(timefly::ships::boat_pose(
            grid,
            &shown.path,
            v,
            ship,
            elapsed,
        ))
    };
    let of_type = |k: usize| {
        follow
            .vessel
            .as_deref()
            .is_none_or(|t| vessels[k].type_id == t || vessels[k].id == t)
    };
    let pose = if follow.moored {
        if chosen_moored.is_none_or(|e| moored.get(e).is_err()) {
            *chosen_moored = moored
                .iter()
                .filter(|(_, m)| of_type(m.vessel))
                .min_by(|a, b| a.1.berth.at_m.length().total_cmp(&b.1.berth.at_m.length()))
                .map(|(e, _)| e);
        }
        chosen_moored
            .and_then(|e| moored.get(e).ok())
            .map(|(_, m)| timefly::ships::harbour::moored_pose(grid, m, elapsed))
    } else {
        if chosen.is_none_or(|c| !boats.iter().any(|s| (s.route, s.slot) == c)) {
            *chosen = boats
                .iter()
                .filter(wanted)
                .filter_map(|s| pose_of(s).map(|p| ((s.route, s.slot), p.at_m.xz().length())))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(c, _)| c);
        }
        chosen
            .and_then(|c| {
                boats
                    .iter()
                    .find(|s| (s.route, s.slot) == c)
                    .and_then(pose_of)
            })
            .or_else(|| {
                // A boating place's, by the same rule.
                let on_round = |b: &timefly::ships::boating::OnRound| {
                    let shown = boating.shown().get(b.shown)?;
                    let pose = timefly::ships::boating::round_pose(grid, shown, b, elapsed)?.0;
                    of_type(shown.vessel).then_some(pose)
                };
                if chosen_round.is_none_or(|e| rounds.get(e).is_err()) {
                    *chosen_round = rounds
                        .iter()
                        .filter_map(|(e, b)| Some((e, on_round(b)?.at_m.xz().length())))
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(e, _)| e);
                }
                let (_, boat) = rounds.get((*chosen_round)?).ok()?;
                on_round(boat)
            })
    };
    let Some(pose) = pose else {
        return;
    };
    let az = follow.azimuth_deg.to_radians();
    // Astern is −heading; turning toward starboard (the heading's right, +z in the hull's axes).
    let astern = -pose.heading;
    let starboard = DVec2::new(-pose.heading.y, pose.heading.x);
    let out = astern * az.cos() + starboard * az.sin();
    let at = DVec3::new(
        pose.at_m.x + out.x * follow.distance_m,
        pose.at_m.y + 0.35 * follow.distance_m,
        pose.at_m.z + out.y * follow.distance_m,
    );
    let look = -out;
    fly.pos_m = at;
    // The fly's yaw: about +y from north (−z), positive turning west.
    fly.yaw = (-look.x).atan2(-look.y) as f32;
    if follow.posed_at.is_none() {
        follow.posed_at = Some(real.elapsed_secs());
    }
    if !*logged {
        *logged = true;
        let dir = grid.spec.frame().local_to_dir(pose.at_m.x, pose.at_m.z);
        let (lat, lon) = timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(dir));
        info!(lat, lon, local = ?pose.at_m, "region tour boat");
    }
}

/// What the camera may be beside.
type Subjects<'w> = (
    Res<'w, Buses>,
    Res<'w, Cyclists>,
    Res<'w, Trucks>,
    Res<'w, Docks>,
    Res<'w, FarmWork>,
    Res<'w, WindDrawn>,
    Res<'w, SolarDrawn>,
    Res<'w, PowerDrawn>,
);
type Sights<'a> = (
    &'a Buses,
    &'a Cyclists,
    &'a Trucks,
    &'a Docks,
    &'a FarmWork,
    &'a WindDrawn,
    &'a SolarDrawn,
    &'a PowerDrawn,
);

/// `--airship=D[,AZ[,ID]]`, `--warplane=D[,AZ[,ID]]` or `--balloon=D[,AZ]`: the fly held `D`
/// metres from an aircraft that flies by the clock, a little below it and facing it. Or
/// `--bus=D[,AZ]`, `--car=D[,AZ]`, `--cyclist=D[,AZ]`, `--truck=D[,AZ[,K]]`, `--farm=D[,AZ[,WHAT]]` or
/// `--wind=D[,AZ[,WHAT]]`, `--solar=D[,AZ[,WHAT]]` or `--power=D[,AZ[,WHAT]]`: from a bus, a car, a
/// truck, what is on a field, what stands in the wind, some of a solar farm or a pylon, and above it.
#[derive(Resource, Clone, Debug, PartialEq)]
struct AloftFollow {
    craft: Craft,
    distance_m: f64,
    azimuth_deg: f64,
    /// When (real seconds) the fly was first held by it.
    posed_at: Option<f32>,
}

#[derive(Clone, Debug, PartialEq)]
enum Craft {
    /// The airship of this id (the region's first, if none), its azimuth round from astern.
    Airship(Option<String>),
    /// The balloon nearest the region's centre, its azimuth clockwise from north.
    Balloon,
    /// The leader of the military flight of this id (the region's first, if none), its azimuth
    /// round from astern.
    Warplane(Option<String>),
    /// The first tank on the training ground of this id (the region's first, if none), its azimuth
    /// round from astern.
    Tank(Option<String>),
    /// The bus of this number, once one is chosen, its azimuth round from astern.
    Bus(Option<u32>),
    /// The same for the truck of this number, of those with a livery.
    Truck(Option<u32>, Option<usize>),
    /// The same for the car of this number on a highway.
    Car(Option<u32>),
    /// The same for the rider of this number.
    Cyclist(Option<u32>),
    /// The middle crane of the working berth nearest the region's centre, its azimuth from
    /// straight out over the water.
    Crane,
    /// The machine or the bales on a field, once chosen by where they are.
    Farm(Option<DVec3>, OnField),
    /// The turbine or windmill, by where it stands once chosen, and the kind wanted.
    Wind(Option<Vec3>, Option<String>),
    /// The same for some of a solar farm.
    Solar(Option<DVec3>, Option<String>),
    /// The same for a pylon or a yard.
    Power(Option<Vec3>, Option<String>),
}

/// What `--farm` looks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OnField {
    Any,
    Tractor,
    Combine,
    Bales,
}

impl OnField {
    fn parse(what: Option<&str>) -> Option<OnField> {
        Some(match what {
            None => OnField::Any,
            Some("tractor") => OnField::Tractor,
            Some("combine") => OnField::Combine,
            Some("bales") => OnField::Bales,
            Some(_) => return None,
        })
    }

    fn is(self, sight: &Sight) -> bool {
        use timefly_core::settlement::farm_work::Work;
        match self {
            OnField::Any => true,
            OnField::Tractor => matches!(sight.work, Work::Tillage(_)),
            OnField::Combine => matches!(sight.work, Work::Harvest(..)),
            OnField::Bales => matches!(sight.work, Work::Cut(_)),
        }
    }
}

/// The one of `poses` with the number `chosen`, or the one nearest the region's centre, whose
/// number is `chosen` from then on. Its middle, and its yaw.
fn on_road(
    chosen: &mut Option<u32>,
    poses: impl Iterator<Item = (u32, DVec3, DVec3)> + Clone,
) -> Option<(DVec3, f64)> {
    let held = poses.clone().find(|(id, ..)| Some(*id) == *chosen);
    let far = |p: &(u32, DVec3, DVec3)| p.1.xz().length();
    let (id, at, ahead) = held.or_else(|| poses.min_by(|a, b| far(a).total_cmp(&far(b))))?;
    *chosen = Some(id);
    Some((at, (-ahead.z).atan2(ahead.x)))
}

impl AloftFollow {
    /// The argument that asks for one, if `arg` is that.
    fn parse(arg: &str) -> Option<Result<AloftFollow, String>> {
        let (kind, value) = arg.strip_prefix("--")?.split_once('=')?;
        let kinds = [
            "airship", "warplane", "balloon", "bus", "car", "tank", "truck", "crane", "farm",
            "wind", "solar", "power", "cyclist",
        ];
        if !kinds.contains(&kind) {
            return None;
        }
        let raw: Vec<&str> = value.split(',').collect();
        let number = |k: usize| {
            raw.get(k)
                .map(|v| v.parse::<f64>().ok().filter(|v| v.is_finite()))
        };
        let id = raw.get(2).map(|id| id.to_string());
        let (craft, most, azimuth) = match kind {
            "airship" => (Craft::Airship(id), 3, 60.0),
            "warplane" => (Craft::Warplane(id), 3, 60.0),
            "tank" => (Craft::Tank(id), 3, 60.0),
            "bus" => (Craft::Bus(None), 2, 60.0),
            "car" => (Craft::Car(None), 2, 60.0),
            "cyclist" => (Craft::Cyclist(None), 2, 60.0),
            "crane" => (Craft::Crane, 2, 40.0),
            "truck" => {
                let livery = id.map(|k| k.parse::<usize>().map_err(|_| ()));
                let Ok(livery) = livery.transpose() else {
                    return Some(Err(format!("bad {arg:?}: a livery is a number")));
                };
                (Craft::Truck(None, livery), 3, 60.0)
            }
            "farm" => {
                let Some(what) = OnField::parse(id.as_deref()) else {
                    return Some(Err(format!("bad {arg:?}: want tractor, combine or bales")));
                };
                (Craft::Farm(None, what), 3, 60.0)
            }
            "wind" => (Craft::Wind(None, id), 3, 40.0),
            "solar" => (Craft::Solar(None, id), 3, 35.0),
            "power" => (Craft::Power(None, id), 3, 35.0),
            _ => (Craft::Balloon, 2, 0.0),
        };
        let distance = number(0).flatten().filter(|d| *d > 0.0);
        Some(match (distance, number(1).unwrap_or(Some(azimuth))) {
            (Some(distance_m), Some(azimuth_deg)) if raw.len() <= most => Ok(AloftFollow {
                craft,
                distance_m,
                azimuth_deg,
                posed_at: None,
            }),
            _ => Err(format!(
                "bad {arg:?}: want --airship=<metres>[,<degrees>[,<id>]], \
                     --warplane=<metres>[,<degrees>[,<id>]], --balloon=<metres>[,<degrees>], \
                     --tank=<metres>[,<degrees>[,<ground>]], --bus=<metres>[,<degrees>], \
                     --car=<metres>[,<degrees>], --cyclist=<metres>[,<degrees>], --crane=<metres>[,<degrees>], \
                     --truck=<metres>[,<degrees>[,<livery>]] or \
                     --farm=<metres>[,<degrees>[,<what>]] or \
                     --wind=<metres>[,<degrees>[,<what>]] or \
                     --solar=<metres>[,<degrees>[,<what>]] or \
                     --power=<metres>[,<degrees>[,<what>]]"
            )),
        })
    }

    /// Whether the fly has been held by it long enough for the shaded shot.
    fn ready(&self, now: f32) -> bool {
        self.posed_at.is_some_and(|at| now - at >= BOAT_SETTLE_SECS)
    }

    /// Where the craft is at `now` (s), and the level way out from it to the fly.
    fn pose(
        &mut self,
        grid: &RegionGrid,
        (buses, cyclists, trucks, docks, farms, wind, solar, power): Sights,
        now: f64,
    ) -> Option<(DVec3, DVec3)> {
        let ground = |p: DVec2| f64::from(blended_surface_m(grid, p.x, p.y));
        let azimuth = self.azimuth_deg.to_radians();
        let (at, turn) = match &mut self.craft {
            Craft::Airship(id) => {
                let round = timefly_core::aviation::airships::rounds(&grid.spec)
                    .into_iter()
                    .find(|r| id.as_ref().is_none_or(|id| *id == r.ship.id))?;
                let pose = round.pose(now);
                let at = pose.position(round.height_m(ground));
                (at, pose.yaw + std::f64::consts::PI + azimuth)
            }
            Craft::Warplane(id) => {
                let circuit = timefly_core::aviation::warplanes::circuits(&grid.spec)
                    .into_iter()
                    .find(|c| id.as_ref().is_none_or(|id| *id == c.sortie.id))?;
                let pose = circuit.pose(now);
                let at = pose.position(circuit.height_m(ground), DVec3::ZERO);
                (at, pose.yaw + std::f64::consts::PI + azimuth)
            }
            Craft::Tank(id) => {
                let drive = timefly_core::transport::tanks::drives(&grid.spec)
                    .into_iter()
                    .find(|d| id.as_ref().is_none_or(|id| *id == d.ground))?;
                let pose = drive.pose(now, 0, ground);
                let ahead = pose.turn * DVec3::X;
                let yaw = (-ahead.z).atan2(ahead.x);
                let middle = pose.at + DVec3::Y * 1.2;
                (middle, yaw + std::f64::consts::PI + azimuth)
            }
            Craft::Balloon => {
                let near = timefly_core::aviation::balloons::balloons(&grid.spec)
                    .into_iter()
                    .min_by(|a, b| a.at(0.0).length().total_cmp(&b.at(0.0).length()))?;
                let at = near.position(now, near.top_ground_m(ground));
                (at, std::f64::consts::FRAC_PI_2 - azimuth)
            }
            Craft::Bus(chosen) => {
                let poses = buses.poses().map(|(id, p)| (id, p.at, p.ahead));
                let (at, yaw) = on_road(chosen, poses)?;
                (at, yaw + std::f64::consts::PI + azimuth)
            }
            Craft::Car(chosen) => {
                let poses = trucks.cars().map(|(id, p)| (id, p.at, p.ahead));
                let (at, yaw) = on_road(chosen, poses)?;
                (at, yaw + std::f64::consts::PI + azimuth)
            }
            Craft::Cyclist(chosen) => {
                let ahead = |way: DVec2| DVec3::new(way.x, 0.0, way.y);
                let riders = cyclists.riders();
                let (at, yaw) = on_road(chosen, riders.map(|r| (r.id, r.at, ahead(r.ahead))))?;
                (at + DVec3::Y * 0.8, yaw + std::f64::consts::PI + azimuth)
            }
            Craft::Truck(chosen, livery) => {
                let ours = |shown: usize| livery.is_none_or(|k| k == shown);
                let poses = trucks.poses().filter(|(_, shown, _)| ours(*shown));
                // Its middle is behind the pin its trailer turns on.
                let poses = poses.map(|(id, _, p)| (id, p.at - p.ahead * 3.0, p.ahead));
                let (at, yaw) = on_road(chosen, poses)?;
                (at, yaw + std::f64::consts::PI + azimuth)
            }
            Craft::Crane => {
                let busy = docks.berths().filter(|b| !b.empty);
                let far = |b: &&Berth| b.origin.length();
                let berth = busy.min_by(|a, b| far(a).total_cmp(&far(b)))?;
                let out = (-berth.out.y).atan2(berth.out.x);
                let at = DVec3::new(berth.origin.x, 14.0, berth.origin.y);
                (at, out + azimuth)
            }
            Craft::Wind(chosen, what) => {
                use timefly_core::settlement::wind::Engine;
                let name = |engine: Engine| match engine {
                    Engine::Mill(mill) => format!("{mill:?}").to_lowercase(),
                    turbine => format!("{turbine:?}").to_lowercase(),
                };
                let from = chosen.unwrap_or(Vec3::ZERO);
                let far = |p: &&Placed| p.at.xz().distance(from.xz());
                let wanted = |p: &&Placed| what.as_ref().is_none_or(|w| *w == name(p.engine));
                let near = wind.standing().filter(wanted);
                let placed = near.min_by(|a, b| far(a).total_cmp(&far(b)))?;
                *chosen = Some(placed.at);
                let up = match placed.engine {
                    Engine::Mill(mill) if mill.pumps() => 6.,
                    Engine::Mill(_) => 9.,
                    _ => 0.75 * placed.hub_m,
                };
                let at = placed.at.as_dvec3() + DVec3::Y * f64::from(up);
                (at, f64::from(placed.yaw) + azimuth)
            }
            Craft::Solar(chosen, what) => {
                let name = |s: &SunFarm| match s.kind {
                    _ if s.sheep == Some(Doing::Grazing) => "sheep".into(),
                    _ if s.sheep.is_some() => "resting".into(),
                    Some(kind) => format!("{kind:?}").to_lowercase(),
                    None => "tower".into(),
                };
                let from = chosen.unwrap_or(DVec3::ZERO).xz();
                let far = |s: &SunFarm| s.at.xz().distance(from);
                let wanted = |s: &SunFarm| match what {
                    Some(what) => *what == name(s),
                    None => s.kind.is_some() && s.sheep.is_none(),
                };
                let near = solar.sights().filter(wanted);
                let sight = near.min_by(|a, b| far(a).total_cmp(&far(b)))?;
                *chosen = Some(sight.at);
                let up = match name(&sight).as_str() {
                    "tower" => 90.,
                    "sheep" | "resting" => 0.6,
                    _ => 1.5,
                };
                let yaw = f64::from((-sight.facing.y).atan2(sight.facing.x));
                (sight.at + DVec3::Y * up, yaw + azimuth)
            }
            Craft::Power(chosen, what) => {
                let from = chosen.unwrap_or(Vec3::ZERO).xz();
                let far = |p: &&PlacedPylon| p.stood.at.xz().distance(from);
                let wanted = |p: &&PlacedPylon| match what.as_deref() {
                    None => !p.shared && p.yard.is_none(),
                    Some("yard") => p.yard.is_some(),
                    Some(kind) => {
                        let own = format!("{:?}", p.line.pylon).to_lowercase();
                        !p.shared && p.yard.is_none() && own == kind
                    }
                };
                let near = power.standing().filter(wanted);
                let placed = near.min_by(|a, b| far(a).total_cmp(&far(b)))?;
                *chosen = Some(placed.stood.at);
                let up = f64::from(placed.stood.height) * 0.6;
                let yaw = placed.yard.map_or(placed.stood.yaw, |y| y.yaw);
                let at = placed.stood.at.as_dvec3() + DVec3::Y * up;
                (at, f64::from(yaw) + azimuth)
            }
            Craft::Farm(chosen, what) => {
                let from = chosen.unwrap_or(DVec3::ZERO).xz();
                let far = |s: &Sight| s.at.xz().distance(from);
                let sights = farms.sights().filter(|s| what.is(s));
                let sight = sights.min_by(|a, b| far(a).total_cmp(&far(b)))?;
                *chosen = Some(sight.at);
                let yaw = (-sight.ahead.z).atan2(sight.ahead.x);
                (sight.at + DVec3::Y, yaw + std::f64::consts::PI + azimuth)
            }
        };
        Some((at, DVec3::new(turn.cos(), 0.0, -turn.sin())))
    }
}

fn follow_aloft(
    mut follow: ResMut<AloftFollow>,
    real: Res<Time<Real>>,
    time: Res<Time<Virtual>>,
    scene: Option<Res<timefly::terrain::TerrainScene>>,
    (buses, cyclists, trucks, docks, farms, wind, solar, power): Subjects,
    fly: Option<ResMut<FlyState>>,
) {
    let (Some(mut fly), Some(scene)) = (fly, scene) else {
        return;
    };
    let sights = (
        &*buses, &*cyclists, &*trucks, &*docks, &*farms, &*wind, &*solar, &*power,
    );
    let Some((at, out)) = follow.pose(&scene.grid, sights, time.elapsed_secs_f64()) else {
        return;
    };
    let rise = match follow.craft {
        Craft::Cyclist(_) => 0.15,
        Craft::Bus(_) | Craft::Car(_) | Craft::Tank(_) | Craft::Truck(..) | Craft::Farm(..) => 0.25,
        Craft::Crane => 0.35,
        Craft::Wind(..) | Craft::Power(..) => 0.06,
        Craft::Solar(..) => 0.2,
        _ => -0.1,
    };
    fly.pos_m = at + (out + DVec3::Y * rise) * follow.distance_m;
    // The fly's yaw: about +y from north (−z), positive turning west.
    fly.yaw = out.x.atan2(out.z) as f32;
    if follow.posed_at.is_none() {
        follow.posed_at = Some(real.elapsed_secs());
        info!(craft = ?follow.craft, local = ?at, "region tour aloft");
    }
}

/// How far (m) from the region's centre `--camp` looks for one, in turn.
const CAMP_REACH_M: [f64; 4] = [10_000.0, 20_000.0, 40_000.0, 80_000.0];

/// `--camp=D[,AZ]`: the fly held `D` metres from the camp nearest the region's centre, `AZ`
/// degrees clockwise from north of it, facing it; `--village=D[,AZ]`: from the nearest settlement
/// that isn't one.
#[derive(Resource, Clone)]
struct CampFollow {
    /// Whether it looks for a camp, and not for a village.
    camp: bool,
    distance_m: f64,
    azimuth_deg: f64,
    /// The shot's region: in a batch the last shot's stays up until this one's is ready.
    region: RegionRequested,
    /// The fly's place and yaw once the camp is found.
    pose: Option<(DVec3, f32)>,
    /// When (real seconds) the fly was first held by its camp.
    posed_at: Option<f32>,
}

impl CampFollow {
    /// Whether the fly has been held by its camp long enough for the shaded shot.
    fn ready(&self, now: f32) -> bool {
        self.posed_at.is_some_and(|at| now - at >= BOAT_SETTLE_SECS)
    }
}

fn follow_camp(
    mut follow: ResMut<CampFollow>,
    real: Res<Time<Real>>,
    settlements: Option<Res<SettlementTiles>>,
    fly: Option<ResMut<FlyState>>,
) {
    use timefly_core::settlement::{SiteTile, Tier};
    let Some(mut fly) = fly else {
        return;
    };
    if follow.pose.is_none() {
        let ours = |spec: &RegionSpec| {
            spec.snapshot == follow.region.snapshot
                && spec.center.0.distance(follow.region.era_dir.0) < 1e-4
        };
        let Some(source) = settlements
            .as_deref()
            .filter(|s| s.settled())
            .and_then(SettlementTiles::source)
            .filter(|s| ours(&s.grid.spec))
        else {
            return;
        };
        let basis = source.grid.spec.frame().basis();
        let near = CAMP_REACH_M.iter().find_map(|&reach| {
            source
                .sites_in(SiteTile {
                    min_m: [-reach; 2],
                    size_m: 2.0 * reach,
                })
                .into_iter()
                .filter(|s| (s.tier == Tier::Camp) == follow.camp)
                .filter_map(|s| basis.dir_to_local(s.centre).map(|(x, z)| DVec2::new(x, z)))
                .min_by(|a, b| a.length().total_cmp(&b.length()))
        });
        let Some(camp) = near else {
            return;
        };
        let az = follow.azimuth_deg.to_radians();
        let out = DVec2::new(az.sin(), -az.cos());
        let xz = camp + out * follow.distance_m;
        let mut at = DVec3::new(xz.x, 0.0, xz.y);
        at.y = ground_under_m(&source.grid, at) + 0.35 * follow.distance_m;
        follow.pose = Some((at, out.x.atan2(out.y) as f32));
        follow.posed_at = Some(real.elapsed_secs());
        let dir = source.grid.spec.frame().local_to_dir(camp.x, camp.y);
        let (lat, lon) = timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(dir));
        info!(lat, lon, local = ?camp, "region tour camp");
    }
    if let Some((at, yaw)) = follow.pose {
        fly.pos_m = at;
        fly.yaw = yaw;
    }
}

/// Which party of ducks `--duck` looks for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Flotilla {
    /// The nearest but so many.
    Nth(usize),
    Of(Duck),
    WithDucklings,
    /// With some on the bank, which it looks at.
    OnBank,
}

impl Flotilla {
    fn named(name: &str) -> Option<Self> {
        let duck = || Duck::ALL.into_iter().find(|d| format!("{d:?}") == name);
        match name {
            "Ducklings" => Some(Self::WithDucklings),
            "Bank" => Some(Self::OnBank),
            _ => name
                .parse()
                .ok()
                .map(Self::Nth)
                .or_else(|| duck().map(Self::Of)),
        }
    }

    /// Where the fly looks at `party` at `t` (s), if it is one of these.
    fn sight(self, party: &Party, t: f64) -> Option<QuarrySight> {
        let has = |role: DuckRole| party.members.iter().any(|m| m.role == role);
        let ours = match self {
            Self::Nth(_) => true,
            Self::Of(kind) => party.kind == kind,
            Self::WithDucklings => has(DuckRole::Duckling),
            Self::OnBank => party.members.iter().any(|m| m.rests.is_some()),
        };
        let bank = self == Self::OnBank;
        let all = party.members.iter().enumerate();
        let poses: Vec<_> = all
            .filter(|(_, m)| m.rests.is_some() == bank)
            .map(|(i, _)| party.pose(i, t))
            .collect();
        let first = poses.first().filter(|_| ours)?;
        let middle = poses.iter().map(|p| p.at).sum::<DVec3>() / poses.len() as f64;
        let faces = Quat::from_rotation_y(first.yaw as f32) * Vec3::X;
        Some((middle + DVec3::Y * 0.1, faces, 0.22))
    }
}

/// What `--flock`, `--dumpster`, `--climber`, `--kiosk`, `--hydrant`, `--transformer`, `--duck` and `--squirrel` look for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Quarry {
    Flock(Option<WireBird>),
    /// The nearest dumpster with raccoons but so many.
    Dumpster(usize),
    /// The nearest climber on a wall but so many.
    Climber(usize),
    /// The nearest LinkNYC kiosk with screens but so many.
    Kiosk(usize),
    /// The nearest fire hydrant but so many.
    Hydrant(usize),
    /// The nearest transformer on a street's pole but so many.
    Transformer(usize),
    /// A party of ducks, and the time (s) it is held at.
    Ducks(Flotilla, f64),
    /// The nearest pod of hippos but so many, and the time (s) it is held at.
    Hippos(usize, f64),
    /// The nearest troop of monkeys but so many, and how long (s) past the middle of its way.
    Monkeys(usize, f32),
    /// The nearest leap but so many, and how long (s) past its middle.
    Squirrel(usize, f32),
    /// Somebody's head, the nearest but so many ([`follow_person`]).
    Person(usize),
}

/// `--flock=D[,AZ[,BIRD]]`: the fly held `D` metres from the flock on the telephone wires nearest
/// the region's centre, `AZ` degrees round from where its first bird faces, facing it; and
/// `--dumpster`, `--climber`, `--kiosk` (from before one of its screens), `--hydrant` and `--squirrel` likewise.
#[derive(Resource, Clone)]
struct FlockFollow {
    distance_m: f64,
    azimuth_deg: f64,
    quarry: Quarry,
    /// The shot's region: in a batch the last shot's stays up until this one's is ready.
    region: RegionRequested,
    /// The fly's place and yaw once the flock is found.
    pose: Option<(DVec3, f32)>,
    /// When (real seconds) the fly was first held by its flock.
    posed_at: Option<f32>,
}

impl FlockFollow {
    /// Whether the fly has been held by its flock long enough for the shaded shot.
    fn ready(&self, now: f32) -> bool {
        self.posed_at.is_some_and(|at| now - at >= BOAT_SETTLE_SECS)
    }
}

/// `--flock`'s flag, or `--dumpster`'s or `--squirrel`'s, taken out of the arguments.
fn take_flock_flag(argv: &mut Vec<String>) -> Result<Option<(f64, f64, Quarry)>, String> {
    const FLAGS: [&str; 11] = [
        "--person=",
        "--flock=",
        "--dumpster=",
        "--climber=",
        "--kiosk=",
        "--hydrant=",
        "--transformer=",
        "--duck=",
        "--hippo=",
        "--monkey=",
        "--squirrel=",
    ];
    let ours = |a: &String| FLAGS.iter().any(|f| a.starts_with(f));
    let Some(i) = argv.iter().position(ours) else {
        return Ok(None);
    };
    let flag = argv.remove(i);
    let bad = || {
        format!(
            "bad {flag:?}: want --flock=<metres>[,<degrees>[,<bird>]], \
             --dumpster=<metres>[,<degrees>[,<k>]], --climber=<metres>[,<degrees>[,<k>]], \
             --kiosk=<metres>[,<degrees>[,<k>]], --hydrant=<metres>[,<degrees>[,<k>]], \
             --transformer=<metres>[,<degrees>[,<k>]], \
             --person=<metres>[,<degrees>[,<k>]], --duck=<metres>[,<degrees>[,<k or \
             kind>[,<s>]]] or --hippo, --monkey or \
             --squirrel=<metres>[,<degrees>[,<k>[,<s>]]]"
        )
    };
    let (name, values) = flag.split_once('=').ok_or_else(bad)?;
    let raw: Vec<&str> = values.split(',').collect();
    let number = |i: usize, usual: Option<f64>| match raw.get(i) {
        Some(v) => v.parse().ok().filter(|v: &f64| v.is_finite()),
        None => usual,
    };
    let nth = || match raw.get(2) {
        Some(k) => k.parse().ok(),
        None => Some(0),
    };
    let away = number(0, None).filter(|d| *d > 0.0);
    let (most, usual_deg, quarry) = match name {
        "--flock" => {
            let named = |v: &&str| (WireBird::ALL.into_iter()).find(|b| format!("{b:?}") == **v);
            let bird = match raw.get(2) {
                Some(name) => Some(named(name).ok_or_else(bad)?),
                None => None,
            };
            (3, 50.0, Some(Quarry::Flock(bird)))
        }
        "--dumpster" => (3, 25.0, nth().map(Quarry::Dumpster)),
        "--climber" => (3, 25.0, nth().map(Quarry::Climber)),
        "--kiosk" => (3, 25.0, nth().map(Quarry::Kiosk)),
        "--hydrant" => (3, 25.0, nth().map(Quarry::Hydrant)),
        "--transformer" => (3, 25.0, nth().map(Quarry::Transformer)),
        "--person" => (3, 30.0, nth().map(Quarry::Person)),
        "--duck" => {
            let which = Flotilla::named(raw.get(2).copied().unwrap_or("0"));
            let held = which.zip(number(3, Some(0.0)));
            (4, 60.0, held.map(|(which, t)| Quarry::Ducks(which, t)))
        }
        other => {
            let held = nth().zip(number(3, Some(0.0)));
            let (usual_deg, quarry): (f64, fn(usize, f64) -> Quarry) = match other {
                "--hippo" => (60.0, Quarry::Hippos),
                "--monkey" => (80.0, |k, s| Quarry::Monkeys(k, s as f32)),
                _ => (90.0, |k, s| Quarry::Squirrel(k, s as f32)),
            };
            (4, usual_deg, held.map(|(k, s)| quarry(k, s)))
        }
    };
    let round = number(1, Some(usual_deg));
    match (away, round, quarry) {
        (Some(away), Some(round), Some(quarry)) if raw.len() <= most => {
            Ok(Some((away, round, quarry)))
        }
        _ => Err(bad()),
    }
}

/// A place to look at (region-local, m), the way it faces, and how steeply down on it the fly
/// looks (rise over run).
type QuarrySight = (DVec3, Vec3, f64);

/// The sight of `seen` that is nearest the region's centre but `k`.
fn nearest_sight(seen: impl Iterator<Item = QuarrySight>, k: usize) -> Option<QuarrySight> {
    let mut seen: Vec<QuarrySight> = seen.collect();
    seen.sort_by(|a, b| a.0.xz().length().total_cmp(&b.0.xz().length()));
    if !seen.is_empty() {
        info!(found = seen.len(), "region tour quarry");
    }
    seen.into_iter().nth(k)
}

/// The transformers on the streets' poles, each as one of its logos faces.
fn hung(survey: &timefly_settlement::survey::Survey) -> impl Iterator<Item = QuarrySight> {
    use timefly_settlement::street_detail::transformers;
    use timefly_settlement::survey::CHUNK_M;
    survey.chunks.iter().flat_map(|(&(cx, cz), chunk)| {
        let origin = (DVec2::new(cx.into(), cz.into()) + 0.5) * CHUNK_M;
        transformers(&chunk.street, origin).map(move |(middle, [facing, _])| {
            let at = middle.as_dvec3() + DVec3::new(origin.x, 0.0, origin.y);
            (at, Quat::from_rotation_y(facing) * Vec3::X, 0.05)
        })
    })
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn follow_flock(
    mut commands: Commands,
    mut follow: ResMut<FlockFollow>,
    real: Res<Time<Real>>,
    (settlements, scene): (Option<Res<SettlementTiles>>, Option<Res<TerrainScene>>),
    (rounds, bands): (
        Query<&timefly::SquirrelRounds>,
        Query<&timefly::MonkeyBands>,
    ),
    (ducks, hippos): (Option<Res<timefly::Ducks>>, Option<Res<timefly::Hippos>>),
    fly: Option<ResMut<FlyState>>,
    mut waited: Local<u32>,
) {
    use timefly_core::settlement::city::wire_birds::wire_birds;
    use timefly_settlement::street_detail::Piece;
    use timefly_settlement::street_detail::wire_birds::perch;
    let Some(mut fly) = fly.filter(|_| !matches!(follow.quarry, Quarry::Person(_))) else {
        return;
    };
    if follow.pose.is_none() {
        let ours = |spec: &RegionSpec| {
            spec.snapshot == follow.region.snapshot
                && spec.center.0.distance(follow.region.era_dir.0) < 1e-4
        };
        // Wild animals need no town.
        let wild = matches!(follow.quarry, Quarry::Hippos(..) | Quarry::Monkeys(..));
        let settled = settlements
            .as_deref()
            .filter(|s| s.settled())
            .and_then(|s| s.source().map(|source| (s, &*source.grid)))
            .filter(|_| !wild);
        let grid = match (settled, scene.as_deref()) {
            (Some((_, grid)), _) => grid,
            (None, Some(scene)) if wild => &scene.grid,
            _ => return,
        };
        if !ours(&grid.spec) {
            return;
        }
        let spec = &grid.spec;
        let chunks = settled
            .into_iter()
            .flat_map(|(tiles, _)| tiles.shown())
            .flat_map(|(_, tile)| tile.layout.survey.chunks.values());
        let facing = |yaw: f32| Quat::from_rotation_y(yaw) * Vec3::X;
        let sight = match follow.quarry {
            Quarry::Flock(wanted) => {
                let geo = render_to_geo(spec.frame().local_to_dir(0.0, 0.0));
                let birds = wire_birds(geo, spec.snapshot.date());
                let flocks = chunks
                    .flat_map(|chunk| perch(&chunk.street, birds))
                    .filter(|b| b.leads && wanted.is_none_or(|kind| kind == b.bird))
                    .map(|b| (b.at.as_dvec3() + DVec3::Y * 0.15, facing(b.yaw), 0.12));
                nearest_sight(flocks, 0)
            }
            Quarry::Dumpster(k) => {
                let dumpsters = chunks.flat_map(|c| &c.street).filter_map(|p| match p {
                    Piece::Dumpster(d) if !d.raccoons().is_empty() => {
                        Some((d.at.as_dvec3() + DVec3::Y * 1.25, facing(d.facing), 0.3))
                    }
                    _ => None,
                });
                nearest_sight(dumpsters, k)
            }
            Quarry::Climber(k) => {
                let climbers = chunks.flat_map(|c| &c.street).filter_map(|p| match p {
                    Piece::Climber(c) => {
                        let middle = c.at.as_dvec3() + DVec3::Y * (0.5 * f64::from(c.height));
                        Some((middle, facing(c.facing), 0.1))
                    }
                    _ => None,
                });
                nearest_sight(climbers, k)
            }
            Quarry::Kiosk(k) => {
                let kiosks = chunks.flat_map(|c| &c.street).filter_map(|p| match p {
                    Piece::LinkKiosk(kiosk) => {
                        let [screen, _] = kiosk.screens()?;
                        let out = Quat::from_rotation_y(screen.facing) * Vec3::Z;
                        let middle = screen.at.with_y(kiosk.at.y + 1.6).as_dvec3();
                        Some((middle, out, 0.05))
                    }
                    _ => None,
                });
                nearest_sight(kiosks, k)
            }
            Quarry::Hydrant(k) => {
                let hydrants = chunks.flat_map(|c| &c.street).filter_map(|p| match p {
                    Piece::Hydrant(h) => {
                        Some((h.at.as_dvec3() + DVec3::Y * 0.45, facing(h.facing), 0.25))
                    }
                    _ => None,
                });
                nearest_sight(hydrants, k)
            }
            Quarry::Transformer(k) => {
                let tiles = settled.into_iter().flat_map(|(tiles, _)| tiles.shown());
                nearest_sight(tiles.flat_map(|(_, tile)| hung(&tile.layout.survey)), k)
            }
            Quarry::Ducks(which, t) => {
                commands.insert_resource(timefly::HoldDucks(t));
                let parties = ducks.iter().flat_map(|d| d.parties());
                let k = match which {
                    Flotilla::Nth(k) => k,
                    _ => 0,
                };
                nearest_sight(parties.filter_map(|p| which.sight(p, t)), k)
            }
            Quarry::Hippos(k, t) => {
                commands.insert_resource(timefly::HoldHippos(t));
                let pods = hippos.iter().flat_map(|h| h.pods());
                let sights = pods.map(|pod| {
                    let faces = pod.rests(0, t).turn.as_quat() * Vec3::X;
                    (pod.home, faces, 0.3)
                });
                nearest_sight(sights, k)
            }
            Quarry::Monkeys(k, past) => {
                commands.insert_resource(timefly::HoldMonkeys(past));
                let troops = bands.iter().flat_map(|b| &b.0).map(|band| {
                    let (at, ahead) = band.midway(past);
                    (at, ahead, -0.05)
                });
                nearest_sight(troops, k)
            }
            Quarry::Squirrel(k, past) => {
                commands.insert_resource(timefly::HoldSquirrels(past));
                let leaps = rounds.iter().flat_map(|r| &r.0).map(|round| {
                    let (at, ahead) = round.leap();
                    (at, ahead, 0.05)
                });
                nearest_sight(leaps, k)
            }
            Quarry::Person(_) => None,
        };
        let Some((at, faces, steep)) = sight else {
            // Wild animals are only looked for near the fly: it winds out from the middle.
            let every = match follow.quarry {
                Quarry::Hippos(..) => 12,
                Quarry::Monkeys(..) => 90,
                _ => return,
            };
            *waited += 1;
            if (*waited).is_multiple_of(every) {
                let place = f64::from(*waited / every);
                let to = DVec2::from_angle(2.4 * place) * 170.0 * place.sqrt();
                let ground_m = f64::from(timefly_core::terrain::blended_height_m(grid, to.x, to.y));
                fly.pos_m = DVec3::new(to.x, ground_m + 30.0, to.y);
            }
            return;
        };
        let turn = f64::from((-faces.z).atan2(faces.x)) - follow.azimuth_deg.to_radians();
        let out = DVec3::new(turn.cos(), steep, -turn.sin());
        let eye = at + out * follow.distance_m;
        follow.pose = Some((eye, out.x.atan2(out.z) as f32));
        follow.posed_at = Some(real.elapsed_secs());
        info!(quarry = ?follow.quarry, local = ?at, "region tour flock");
    }
    if let Some((at, yaw)) = follow.pose {
        fly.pos_m = at;
        fly.yaw = yaw;
    }
}

/// How long (s) people are given to come before `--person` chooses one.
const PEOPLE_COME_SECS: f32 = 6.0;
/// How near (m) the fly they must be.
const PEOPLE_WITHIN_M: f32 = 400.0;

/// Whom `--person` follows, and the way they faced in their body's space when they were chosen.
type Followed = (Entity, Vec3);

/// `--person`: the fly held by somebody's head, wherever they go.
fn follow_person(
    mut follow: ResMut<FlockFollow>,
    real: Res<Time<Real>>,
    origin: Res<RenderOrigin>,
    faces: Query<(Entity, &GlobalTransform, &ChildOf), With<Face>>,
    bodies: Query<&GlobalTransform>,
    fly: Option<ResMut<FlyState>>,
    (mut came, mut chosen): (Local<Option<f32>>, Local<Option<Followed>>),
) {
    let (Quarry::Person(k), Some(mut fly)) = (follow.quarry, fly) else {
        return;
    };
    let now = real.elapsed_secs();
    if follow.posed_at.is_none() {
        *chosen = None;
        let from = origin.to_render(fly.pos_m);
        let far = |at: &GlobalTransform| at.translation().distance(from);
        let mut all: Vec<_> = (faces.iter())
            .filter(|(_, at, _)| far(at) < PEOPLE_WITHIN_M)
            .collect();
        if all.is_empty() {
            *came = None;
            return;
        }
        if now - *came.get_or_insert(now) < PEOPLE_COME_SECS {
            return;
        }
        *came = None;
        all.sort_by(|a, b| far(a.1).total_cmp(&far(b.1)));
        info!(found = all.len(), "region tour people");
        let Some((entity, at, body)) = all.get(k) else {
            return;
        };
        let Ok(body) = bodies.get(body.parent()) else {
            return;
        };
        let ahead = body.rotation().inverse() * (at.rotation() * Vec3::X);
        *chosen = Some((*entity, ahead.with_y(0.0).normalize_or(Vec3::X)));
        follow.posed_at = Some(now);
    }
    let Some((entity, ahead)) = *chosen else {
        return;
    };
    let Ok((_, at, body)) = faces.get(entity) else {
        // Gone from sight: whoever is there next.
        follow.posed_at = None;
        return;
    };
    let Ok(body) = bodies.get(body.parent()) else {
        return;
    };
    let ahead = body.rotation() * ahead;
    let turn = f64::from((-ahead.z).atan2(ahead.x)) - follow.azimuth_deg.to_radians();
    let out = DVec3::new(turn.cos(), 0.1, -turn.sin());
    // The middle of the head is a little over the foot of the neck.
    let head = origin.to_local(at.translation()) + DVec3::Y * 0.2;
    fly.pos_m = head + out * follow.distance_m;
    fly.yaw = out.x.atan2(out.z) as f32;
}

/// What `--home` shows.
#[derive(Copy, Clone, Debug, PartialEq)]
enum HomeSight {
    Room(Role),
    Mirror,
    Fitting(Fitting),
    /// Someone at this.
    Person(AtHome),
    /// An open window, from outside.
    Window,
    /// A shop's window from the street, of any trade or of one.
    Shop(Option<Trade>),
    /// A shop open to the street, from within.
    Stall,
    /// A saloon's half doors, from between them.
    HalfDoors,
    /// A saloon's sign, from the street.
    Sign,
}

/// `--home=ROOM[,K]`: the fly held in a room of an open home, or before its looking glass, its
/// bathtub or one of its open windows.
#[derive(Resource, Clone, Debug, PartialEq)]
struct HomeView {
    what: HomeSight,
    /// Whether it is outside this frame, on its way in and out through half doors.
    out: bool,
    /// Which of them, by nearness to the region's centre.
    nth: usize,
    /// The fly's place and yaw once it is in.
    pose: Option<(DVec3, f32)>,
    /// When (real seconds) it went in.
    posed_at: Option<f32>,
}

impl HomeView {
    /// How long (s) the homes nearby are given to open before one is chosen.
    const OPENING_SECS: f32 = 6.0;
    /// How high (m) the fly comes in over the floor, and from how far outside.
    const ENTERS_UP_M: f64 = 1.15;
    const ENTERS_FROM_M: f64 = 2.0;
    /// How far (m) before a glass the fly is held.
    const BEFORE_GLASS_M: f64 = 0.45;
    /// How far (m) before a shop's window it is held.
    const BEFORE_SHOP_M: f64 = 2.4;
    /// How far (m) into an open shop it is held: the eye is behind it.
    const IN_STALL_M: f64 = 1.5;
    /// How far (m) before a saloon's doors the fly is held for its sign, and how high.
    const BEFORE_SIGN_M: f64 = 12.0;
    const SIGN_UP_M: f64 = 3.4;

    fn ready(&self, now: f32) -> bool {
        self.pose.is_some() && self.posed_at.is_some_and(|at| now - at >= BOAT_SETTLE_SECS)
    }

    /// Where the fly is held in `home`, and what it faces.
    fn poses(&self, home: &HomeRooms) -> Vec<(DVec3, DVec3)> {
        let role = match self.what {
            HomeSight::Room(role) => role,
            HomeSight::Fitting(what) => {
                let those = home.fittings.iter().filter(|(f, ..)| *f == what);
                return those.map(|(_, at, to)| (*at, *to)).collect();
            }
            HomeSight::Person(what) => {
                let those = home.people.iter().filter(|(d, ..)| *d == what);
                return those.map(|(_, at, to)| (*at, *to)).collect();
            }
            HomeSight::HalfDoors | HomeSight::Sign => Role::Saloon,
            HomeSight::Window => return home.windows.clone(),
            HomeSight::Shop(_) | HomeSight::Stall => return Vec::new(),
            HomeSight::Mirror => {
                return (home.glasses.iter())
                    .map(|(middle, front)| {
                        let front = front.as_dvec3();
                        let aside = front.cross(DVec3::Y) * 0.12;
                        let at = *middle + front * Self::BEFORE_GLASS_M + aside;
                        (at - DVec3::Y * 0.05, *middle)
                    })
                    .collect();
            }
        };
        let rooms = home.rooms.iter().filter(|(r, _)| *r == role);
        if self.what == HomeSight::Sign {
            return rooms
                .map(|(_, r)| {
                    let into = (r.ends[0] - r.ends[1]).normalize_or_zero();
                    let up = DVec3::Y * Self::SIGN_UP_M;
                    (r.ends[1] - into * Self::BEFORE_SIGN_M + up, r.ends[1] + up)
                })
                .collect();
        }
        if self.what == HomeSight::HalfDoors {
            return rooms
                .map(|(_, r)| {
                    // Just past the hinges, so that it holds the doors open before it.
                    let into = (r.ends[0] - r.ends[1]).normalize_or_zero();
                    let at = r.ends[1] + into * 0.2 + DVec3::Y * Self::ENTERS_UP_M;
                    (at, r.ends[0])
                })
                .collect();
        }
        let views = home.views.iter().filter(|(r, ..)| *r == role);
        views.map(|(_, at, to)| (*at, *to)).collect()
    }

    /// Where the fly is held before `shop`'s window, and what it faces, if that is what is shown.
    fn before(&self, shop: &ShopWindow) -> Option<(DVec3, DVec3)> {
        let trade = match self.what {
            HomeSight::Shop(trade) => trade,
            HomeSight::Stall if shop.open => {
                let into = -shop.front.as_dvec3();
                let at = shop.glass + into * Self::IN_STALL_M + DVec3::Y * 0.4;
                return Some((at, at + into));
            }
            _ => return None,
        };
        let at = shop.glass + shop.front.as_dvec3() * Self::BEFORE_SHOP_M;
        trade
            .is_none_or(|t| t == shop.trade)
            .then_some((at, shop.glass))
    }
}

/// `--home`'s flag, taken out of the arguments.
fn take_home_flag(argv: &mut Vec<String>) -> Result<Option<HomeView>, String> {
    let Some(i) = argv.iter().position(|a| a.starts_with("--home=")) else {
        return Ok(None);
    };
    let flag = argv.remove(i);
    let bad = || format!("bad {flag:?}: want --home=<room>[,<which>]");
    let raw = &flag["--home=".len()..];
    let (room, nth) = raw.split_once(',').unwrap_or((raw, "0"));
    let what = match room {
        "shop" => HomeSight::Shop(None),
        "mirror" => HomeSight::Mirror,
        "tub" => HomeSight::Fitting(Fitting::Bathtub),
        "toilet" => HomeSight::Fitting(Fitting::Toilet),
        "towel" => HomeSight::Fitting(Fitting::TowelRack),
        "stove" => HomeSight::Fitting(Fitting::WoodStove),
        "fireplace" => HomeSight::Fitting(Fitting::Fireplace),
        "great-stove" => HomeSight::Fitting(Fitting::GreatStove),
        "tv" => HomeSight::Fitting(Fitting::Television),
        "window" => HomeSight::Window,
        "living" => HomeSight::Room(Role::Living),
        "kitchen" => HomeSight::Room(Role::Kitchen),
        "bed" => HomeSight::Room(Role::Bed),
        "bath" => HomeSight::Room(Role::Bath),
        "hall" => HomeSight::Room(Role::Hall),
        "one" => HomeSight::Room(Role::One),
        "saloon" => HomeSight::Room(Role::Saloon),
        "half-doors" => HomeSight::HalfDoors,
        "sign" => HomeSight::Sign,
        // From within a shop open to the street.
        "stall" => HomeSight::Stall,
        _ if AtHome::ALL.iter().any(|d| d.name() == room) => {
            let what = AtHome::ALL.into_iter().find(|d| d.name() == room);
            HomeSight::Person(what.ok_or_else(bad)?)
        }
        _ => {
            let named = |t: &Trade| format!("{t:?}").eq_ignore_ascii_case(room);
            let trade = Trade::ALL.into_iter().find(named).ok_or_else(bad)?;
            HomeSight::Shop(Some(trade))
        }
    };
    Ok(Some(HomeView {
        what,
        out: false,
        nth: nth.parse().map_err(|_| bad())?,
        pose: None,
        posed_at: None,
    }))
}

fn stay_at_home(
    mut view: ResMut<HomeView>,
    real: Res<Time<Real>>,
    settlements: Option<Res<SettlementTiles>>,
    homes: Query<&HomeRooms>,
    fly: Option<ResMut<FlyState>>,
) {
    let Some(mut fly) = fly else {
        return;
    };
    let now = real.elapsed_secs();
    if view.pose.is_none() {
        let Some(settlements) = settlements else {
            return;
        };
        // A shop is gone to as soon as its street is up: its room is made once the fly is there.
        let shops: Vec<_> = match view.what {
            HomeSight::Shop(_) | HomeSight::Stall => ShopWindow::all(&settlements),
            _ => Vec::new(),
        };
        let shops: Vec<_> = shops.iter().filter_map(|s| view.before(s)).collect();
        if shops.is_empty() && (homes.is_empty() || !settlements.settled()) {
            return;
        }
        let since = *view.posed_at.get_or_insert(now);
        if now - since < HomeView::OPENING_SECS {
            return;
        }
        let mut poses: Vec<(DVec3, DVec3)> = homes.iter().flat_map(|h| view.poses(h)).collect();
        poses.extend(shops);
        let far = |p: &(DVec3, DVec3)| p.0.xz().length();
        poses.sort_by(|a, b| far(a).total_cmp(&far(b)));
        let Some(&(at, to)) = poses.get(view.nth) else {
            return;
        };
        let out = at - to;
        view.pose = Some((at, out.x.atan2(out.z) as f32));
        view.posed_at = Some(now);
        info!(of = poses.len(), local = ?at, "region tour home");
    }
    if let Some((at, yaw)) = view.pose {
        // In and out through the doors at first, then held in them.
        let settling = view
            .posed_at
            .is_some_and(|t| now - t < BOAT_SETTLE_SECS / 2.0);
        view.out = view.what == HomeSight::HalfDoors && settling && !view.out;
        let from = DVec3::new(f64::from(yaw).sin(), 0.0, f64::from(yaw).cos());
        fly.pos_m = at
            + if view.out {
                from * HomeView::ENTERS_FROM_M
            } else {
                DVec3::ZERO
            };
        fly.yaw = yaw;
    }
}

/// How far (m) from the region's centre `--stream` looks for one.
const STREAM_REACH_M: f64 = 60_000.0;
/// The steps (m) it looks for a river's middle in.
const STREAM_STEP_M: f64 = 4.0;
/// How far (m) up the river it looks for the way the water comes from.
const STREAM_LOOK_M: f64 = 40.0;
/// Of this many stretches of river, the nearest the centre, it takes the steepest.
const STREAM_CHOICES: usize = 40;

/// `--stream=AGL[,HALF_WIDTH[,rapids]]`: the fly held `agl_m` over the middle of a brisk river
/// near the region's centre ([`find_stream`]), looking upstream.
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
struct StreamView {
    agl_m: f64,
    half_width_m: f32,
    rapids: bool,
}

/// `--stream`'s flag, taken out of the arguments.
fn take_stream_flag(argv: &mut Vec<String>) -> Result<Option<StreamView>, String> {
    let Some(i) = argv.iter().position(|a| a.starts_with("--stream=")) else {
        return Ok(None);
    };
    let flag = argv.remove(i);
    let raw: Vec<&str> = flag["--stream=".len()..].split(',').collect();
    let metres = |k: usize, default: f64| {
        raw.get(k).map_or(Some(default), |v| {
            v.parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0)
        })
    };
    match (metres(0, 0.0), metres(1, 15.0), raw.get(2), raw.len()) {
        (Some(agl_m), Some(half_width), None | Some(&"rapids"), 1..=3) => Ok(Some(StreamView {
            agl_m,
            half_width_m: half_width as f32,
            rapids: raw.len() == 3,
        })),
        _ => Err(format!(
            "bad {flag:?}: want --stream=<metres>[,<half width in metres>[,rapids]]"
        )),
    }
}

/// The middle of the river `view` asks for (region-local `x`, `z`): the point furthest from the
/// banks near a brisk texel, or a rapid's boulder, on the steepest of the [`STREAM_CHOICES`]
/// stretches nearest the region's centre.
fn find_stream(scene: &TerrainScene, view: StreamView) -> Option<DVec2> {
    let grid = &scene.grid;
    let field = &grid.inner;
    let frame = grid.spec.frame();
    let mut near: Vec<DVec2> = if view.rapids {
        grid.boulders
            .iter()
            .filter_map(|b| frame.dir_to_local(RenderDir(b.dir)).map(DVec2::from))
            .collect()
    } else {
        (0..field.res())
            .flat_map(|row| (0..field.res()).map(move |col| (row, col)))
            .map(|(row, col)| DVec2::from(field.local_of(row, col)))
            .filter(|at| at.length() < STREAM_REACH_M && scene.brisk.at(field, at.x, at.y))
            .collect()
    };
    near.sort_by(|a, b| a.length().total_cmp(&b.length()));
    let steps = (0.5 * field.spacing_m() / STREAM_STEP_M) as i32;
    let middle = |at: DVec2| {
        (-steps..=steps)
            .flat_map(|i| (-steps..=steps).map(move |j| (i, j)))
            .map(|(i, j)| at + DVec2::new(f64::from(i), f64::from(j)) * STREAM_STEP_M)
            .map(|p| (p, blended_water(grid, p.x, p.y)))
            .filter(|(_, w)| {
                (1.0..RIBBON_NONE_M as f32).contains(&w.ribbon_m)
                    && w.half_width_m <= view.half_width_m
                    && w.thickness_m > 0.0
            })
            .max_by(|(_, a), (_, b)| a.ribbon_m.total_cmp(&b.ribbon_m))
            .map(|(p, _)| p)
    };
    near.into_iter()
        .filter_map(middle)
        .take(STREAM_CHOICES)
        .max_by(|a, b| upstream(grid, *a).1.total_cmp(&upstream(grid, *b).1))
}

/// The way up the river from its middle at `at`, toward the highest water round it that is still
/// the river's, and how high that stands (m) over the water at `at`.
fn upstream(grid: &RegionGrid, at: DVec2) -> (DVec2, f32) {
    let level = blended_water(grid, at.x, at.y).level_m;
    (0..72)
        .map(|i| DVec2::from_angle(f64::from(i) * TAU / 72.0))
        .map(|d| (d, at + d * STREAM_LOOK_M))
        .map(|(d, p)| (d, blended_water(grid, p.x, p.y)))
        .filter(|(_, w)| (0.0..RIBBON_NONE_M as f32).contains(&w.ribbon_m))
        .max_by(|(_, a), (_, b)| a.level_m.total_cmp(&b.level_m))
        .map_or((DVec2::NEG_Y, 0.0), |(d, w)| (d, w.level_m - level))
}

/// The view and the region a stream was looked for in, and where the fly goes: its place and the
/// way it looks, if there is one.
type FoundStream = (StreamView, RegionSpec, Option<(DVec3, DVec2)>);

fn hold_over_stream(
    view: Res<StreamView>,
    scene: Option<Res<TerrainScene>>,
    fly: Option<ResMut<FlyState>>,
    mut found: Local<Option<FoundStream>>,
) {
    let (Some(scene), Some(mut fly)) = (scene, fly) else {
        return;
    };
    let spec = scene.grid.spec;
    if found
        .as_ref()
        .is_none_or(|(v, at, _)| *v != *view || *at != spec)
    {
        let pose = find_stream(&scene, *view).map(|at| {
            let (look, rise_m) = upstream(&scene.grid, at);
            let water = blended_water(&scene.grid, at.x, at.y);
            let dir = scene.grid.spec.frame().local_to_dir(at.x, at.y);
            let (lat, lon) =
                timefly_core::geo::geo_to_latlon(timefly_core::geo::render_to_geo(dir));
            let heading = look.x.atan2(-look.y).to_degrees();
            info!(lat, lon, local = ?at, level = water.level_m, half_width_m = water.half_width_m, rise_m, heading, "region tour stream");
            (DVec3::new(at.x, f64::from(water.level_m) + view.agl_m, at.y), look)
        });
        if pose.is_none() {
            warn!(view = ?*view, "region tour stream: none near the region's centre");
        }
        *found = Some((*view, spec, pose));
    }
    if let Some((_, _, Some((at, look)))) = *found {
        fly.pos_m = at;
        // The fly's yaw: about +y from north (−z), positive turning west.
        fly.yaw = (-look.x).atan2(-look.y) as f32;
    }
}

/// `--under=DEPTH[,FROTH_S]`: the fly held under the water as the nymph.
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
struct UnderView {
    depth_m: f64,
    froth_s: Option<f64>,
    /// Look along the longest open water, as no heading was asked for.
    look_along: bool,
}

/// `--under`'s flag, taken out of the arguments.
fn take_under_flag(argv: &mut Vec<String>) -> Result<Option<UnderView>, String> {
    let Some(i) = argv.iter().position(|a| a.starts_with("--under=")) else {
        return Ok(None);
    };
    let flag = argv.remove(i);
    let raw: Vec<Option<f64>> = flag["--under=".len()..]
        .split(',')
        .map(|v| v.parse::<f64>().ok().filter(|v| v.is_finite() && *v != 0.0))
        .collect();
    match raw[..] {
        [Some(depth_m)] => Ok(Some(UnderView {
            depth_m,
            froth_s: None,
            look_along: false,
        })),
        [Some(depth_m), Some(froth_s)] if depth_m > 0.0 && froth_s > 0.0 => Ok(Some(UnderView {
            depth_m,
            froth_s: Some(froth_s),
            look_along: false,
        })),
        _ => Err(format!(
            "bad {flag:?}: want --under=<metres>[,<seconds into the dive>]"
        )),
    }
}

/// `--beside=ANIMAL,M`: the nymph kept beside an animal under the water.
#[derive(Resource, Clone, Debug, PartialEq)]
struct Beside {
    animal: String,
    away_m: f64,
}

/// `--beside`'s flag, taken out of the arguments.
fn take_beside_flag(argv: &mut Vec<String>) -> Result<Option<Beside>, String> {
    let Some(i) = argv.iter().position(|a| a.starts_with("--beside=")) else {
        return Ok(None);
    };
    let flag = argv.remove(i);
    let bad = || format!("bad {flag:?}: want --beside=<animal>,<metres>");
    let (animal, away) = flag["--beside=".len()..].split_once(',').ok_or_else(bad)?;
    let away_m = away.parse::<f64>().ok().filter(|m| *m > 0.0 && *m < 1e3);
    Ok(Some(Beside {
        animal: animal.to_owned(),
        away_m: away_m.ok_or_else(bad)?,
    }))
}

/// When (real seconds) the nymph first came beside its animal.
#[derive(Resource, Clone, Copy, Debug, Default)]
struct BesideMet(Option<f32>);

impl BesideMet {
    /// Whether it has been there long enough for what lives round it to come in.
    fn ready(self, now: f32) -> bool {
        self.0.is_some_and(|at| now - at >= 2.0 * BOAT_SETTLE_SECS)
    }
}

/// The nearest home of a swimmer called `animal` to `from` (region-local m), but for one that wants
/// plants or a colony.
fn nearest_home(
    animal: &str,
    from: DVec2,
    scene: &TerrainScene,
    canals: Option<&Canals>,
    biome: BiomeClass,
) -> Option<DVec2> {
    /// How far (m) it looks for one of the common ones and for one of the rare.
    const COMMON_M: f64 = 1_500.0;
    const RARE_M: f64 = 6_000.0;
    let grid = &scene.grid;
    let kind = (Swimmer::ALL.into_iter()).find(|kind| format!("{kind:?}") == animal)?;
    let waters = Waters::new(grid, None, from).with_canals(canals);
    let here = |p: DVec2| {
        let dir = grid.spec.frame().local_to_dir(p.x, p.y);
        let (lat_deg, lon_deg) = geo_to_latlon(render_to_geo(dir));
        let water = waters.kind(p);
        Habitat {
            water,
            age: grid.spec.snapshot,
            biome,
            lat_deg,
            lon_deg,
            clear: true,
            brisk: scene.brisk.at(&grid.inner, p.x, p.y),
            tidal: water == Water::Sea && tidal_rivers::holds(grid.spec.snapshot, lat_deg, lon_deg),
        }
    };
    let column = |p| waters.column(p);
    let homes: Vec<Shoal> = if Swimmer::ROAMERS.contains(&kind) {
        roamers(from - RARE_M, 2.0 * RARE_M, here, column)
    } else {
        let lo = ((from - COMMON_M) / HOME_M).floor().as_ivec2();
        let hi = ((from + COMMON_M) / HOME_M).floor().as_ivec2();
        (lo.y..=hi.y)
            .flat_map(|y| (lo.x..=hi.x).map(move |x| IVec2::new(x, y)))
            .flat_map(|tile| {
                let here = here((tile.as_dvec2() + 0.5) * HOME_M);
                shoals(tile, &here, false, column, |_| Vec::new())
            })
            .collect()
    };
    let homes = homes.into_iter().filter(|s| s.kind == kind);
    let away = |p: &DVec2| p.distance_squared(from);
    (homes.map(|s| s.home)).min_by(|a, b| away(a).total_cmp(&away(b)))
}

/// Where turtles nest round the region's middle, nearest first.
fn turtles_round(scene: &TerrainScene) -> Vec<DVec3> {
    use timefly_core::fauna::modern::Animal;
    use timefly_core::fauna::sightings::Sight;
    const CELLS: i32 = 6;
    let land = timefly_wildlife::Land {
        grid: &scene.grid,
        settings: &scene.settings,
        leaves: |_, _| &[],
    };
    let mut nests: Vec<DVec3> = (-CELLS..CELLS)
        .flat_map(|x| (-CELLS..CELLS).map(move |z| IVec2::new(x, z)))
        .filter_map(|cell| timefly_wildlife::sightings::scan(&land, cell))
        .filter(|s| s.sight == Sight::Shore(Animal::Turtle))
        .map(|s| s.at)
        .collect();
    nests.sort_unstable_by(|a, b| a.xz().length_squared().total_cmp(&b.xz().length_squared()));
    nests
}

/// Places on the sand from which a crab could walk into the water, [`APART_M`] apart, nearest the
/// region's middle first.
fn beaches_round(scene: &TerrainScene) -> Vec<DVec3> {
    use timefly_core::shore_walk::{CRAB, drawn_spot, seek};
    use timefly_core::vegetation::place::beach_sand;
    const APART_M: f64 = 40.0;
    const LOOK_M: f64 = 5.0;
    const REACH: i32 = 120;
    let (grid, settings) = (&scene.grid, &scene.settings);
    let mut places: Vec<DVec2> = (-REACH..=REACH)
        .flat_map(|x| (-REACH..=REACH).map(move |z| IVec2::new(x, z).as_dvec2() * LOOK_M))
        .filter(|p| beach_sand(grid, p.x, p.y))
        .collect();
    places.sort_unstable_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
    let mut kept: Vec<DVec3> = Vec::new();
    for p in places {
        if kept.iter().all(|k| k.xz().distance(p) >= APART_M)
            && drawn_spot(grid, settings, p).level_m.is_none()
            && seek(p, &CRAB, |q| Some(drawn_spot(grid, settings, q))).is_some()
        {
            kept.push(p.extend(drawn_spot(grid, settings, p).ground_m).xzy());
        }
    }
    kept
}

/// Takes the nymph [`hold_under`] has put under the water to the animal `--beside` names.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn keep_beside(
    beside: Res<Beside>,
    under: Res<UnderView>,
    scene: Option<Res<TerrainScene>>,
    canals: Option<Res<Canals>>,
    origin: Option<Res<RenderOrigin>>,
    fly: Option<ResMut<FlyState>>,
    dive: Option<ResMut<DiveState>>,
    animals: Query<(&Name, &GlobalTransform, &InheritedVisibility, Option<&Aabb>)>,
    // Where the one it is with was last: the animals change places in their pool of entities.
    mut chosen: Local<Option<DVec3>>,
    mut looked: Local<u32>,
    mut beaches: Local<Option<Vec<DVec3>>>,
    (sky, real, mut met): (Option<Res<RegionSky>>, Res<Time<Real>>, ResMut<BesideMet>),
) {
    /// How many frames it waits at a place for an animal to come in, and how far (m) the places
    /// it looks at wind out from the first.
    const WAIT: u32 = 12;
    /// Those of the shore come in more slowly.
    const WAIT_ASHORE: u32 = 60;
    const WIND_M: f64 = 25.0;
    const PLACES: u32 = 40;
    // Another shot of the batch looks afresh.
    if beside.is_changed() {
        (*chosen, *looked, *beaches) = (None, 0, None);
        *met = BesideMet(None);
    }
    let (Some(scene), Some(mut fly), Some(mut dive)) = (scene, fly, dive) else {
        return;
    };
    let afar = under.depth_m > 0.0 && beside.away_m > 20.0;
    let canals = canals.as_deref();
    let origin = origin.as_deref().copied().unwrap_or_default();
    let ashore = beside.animal.ends_with(" ashore");
    let place = *looked / if ashore { WAIT_ASHORE } else { WAIT };
    let turn = DVec2::from_angle(2.4 * f64::from(place)) * WIND_M * f64::from(place).sqrt();
    let mut held = fly.pos_m + DVec3::new(turn.x, 0.0, turn.y);
    // What walks on the shore is looked for along the beaches nearest the region's middle.
    if ashore {
        let beach = beaches.get_or_insert_with(|| match beside.animal.as_str() {
            "SeaTurtle ashore" => turtles_round(&scene),
            _ => beaches_round(&scene),
        });
        if let Some(at) = beach.get(place as usize) {
            held = *at - under.depth_m * DVec3::Y;
        }
    }
    let seen = animals
        .iter()
        .filter(|(name, _, shown, _)| name.as_str() == beside.animal && shown.get())
        .map(|(_, at, _, shape)| {
            // Half its beam (m).
            let beam = shape.map_or(0.0, |s| s.half_extents.z * at.scale().z);
            (at, f64::from(beam), origin.to_local(at.translation()))
        });
    // The one it is with already, else the nearest.
    let near = chosen.unwrap_or(held);
    let away = |at: &DVec3| at.distance_squared(near);
    let found = seen.min_by(|(_, _, a), (_, _, b)| away(a).total_cmp(&away(b)));
    // From afar only its mark shows: the nymph stays where it can see that.
    let there = chosen.filter(|_| afar && met.0.is_some());
    let found = (found.map(|(turned, beam_m, at)| (turned.right(), beam_m, at)))
        .or(there.map(|at| (Dir3::X, 0.0, at)));
    let Some((right, beam_m, at)) = found else {
        // One that was here comes back while the nymph waits for it.
        let aloft = under.depth_m < 0.0;
        if let Some(at) = *chosen
            && (aloft || *looked < 20 * WAIT)
        {
            *looked += 1;
            if aloft {
                met.0.get_or_insert(real.elapsed_secs());
            }
            swim_at(&mut fly, &mut dive, &scene.grid, canals, at, under.depth_m);
            return;
        }
        *chosen = None;
        *looked += 1;
        if place < PLACES {
            fly.pos_m = held;
        }
        // It waits at the nearest home it knows of.
        if let Some(sky) = sky.filter(|_| *looked % WAIT == 1)
            && let Some(home) = nearest_home(&beside.animal, held.xz(), &scene, canals, sky.biome)
            && let Some(column) = Waters::new(&scene.grid, None, home)
                .with_canals(canals)
                .column(home)
        {
            info!(
                animal = beside.animal,
                ?home,
                ?column,
                "region tour's nearest home"
            );
            *chosen = Some(home.extend(column.level_m).xzy());
        }
        if let Some(at) = *chosen {
            swim_at(&mut fly, &mut dive, &scene.grid, canals, at, under.depth_m);
        }
        return;
    };
    // Off its flank and a little ahead, looking at it past the nymph's own side. From afar, for its
    // mark, the nymph stays where it is as the animal turns, and so it does beside a little one,
    // whose quick turns the camera can't follow.
    let ahead = if afar || beside.away_m < 1.5 {
        DVec3::X
    } else {
        (right.as_dvec3().with_y(0.0)).normalize_or(DVec3::X)
    };
    let flank = DVec3::new(-ahead.z, 0.0, ahead.x);
    let to = at + flank * (beam_m + 0.94 * beside.away_m) + ahead * 0.34 * beside.away_m;
    if under.depth_m < 0.0 {
        // From the air, looking down at it on the shore or in the shallows.
        met.0.get_or_insert(real.elapsed_secs());
        if chosen.is_none() || *looked > 0 {
            info!(animal = beside.animal, local = ?at, "region tour beside, from the air");
            *looked = 0;
        }
        *chosen = Some(at);
        let to = at + (flank + 0.5 * DVec3::Y) * beside.away_m;
        let look = (at - to).normalize();
        fly.pos_m = to;
        fly.yaw = (-look.x).atan2(-look.z) as f32;
        fly.pitch = look.y.asin() as f32;
        *dive = default();
        return;
    }
    let waters = Waters::new(&scene.grid, None, to.xz()).with_canals(canals);
    let Some(column) = waters.column(to.xz()) else {
        return;
    };
    met.0.get_or_insert(real.elapsed_secs());
    let deep = at.y.min(column.level_m - under.depth_m);
    let y = deep.max(column.bed_m + 0.1);
    let look = (at - to).normalize_or(DVec3::NEG_Z);
    if chosen.is_none() || *looked > 0 {
        info!(animal = beside.animal, local = ?at, ?column, "region tour beside");
        *looked = 0;
    }
    *chosen = Some(at);
    fly.pos_m = DVec3::new(to.x, y, to.z);
    fly.yaw = (-look.x).atan2(-look.z) as f32 + 0.12;
    dive.set_if_neq(DiveState {
        dive: Dive::Under { held_s: 0.0 },
        water: Some(WaterHere::new(column, waters.kind(to.xz()), y)),
        ..default()
    });
}

/// Takes the UI off the view while `--beside` shows an animal, or `--home` a room.
fn hide_ui(mut roots: Query<&mut Node, Without<ChildOf>>) {
    for mut root in &mut roots {
        if root.display != Display::None {
            root.display = Display::None;
        }
    }
}

/// Holds the nymph `depth_m` under the water at `at`, or the fly over it (see `--beside`).
fn swim_at(
    fly: &mut FlyState,
    dive: &mut DiveState,
    grid: &RegionGrid,
    canals: Option<&Canals>,
    at: DVec3,
    depth_m: f64,
) {
    let waters = Waters::new(grid, None, at.xz()).with_canals(canals);
    let Some(column) = waters.column(at.xz()) else {
        return;
    };
    if depth_m < 0.0 {
        fly.pos_m = at.with_y(column.level_m - depth_m) - 1.5 * depth_m * DVec3::Z;
        fly.yaw = 0.0;
        fly.pitch = -(1.0f32 / 1.5).atan();
        *dive = default();
        return;
    }
    let y = (column.level_m - depth_m).max(column.bed_m + 0.1);
    fly.pos_m = at.with_y(y);
    *dive = DiveState {
        dive: Dive::Under { held_s: 0.0 },
        water: Some(WaterHere::new(column, waters.kind(at.xz()), y)),
        ..default()
    };
}

/// How far (m) from the region's centre `--under` looks for water, and between its looks.
const UNDER_REACH_M: f64 = 40_000.0;
const UNDER_STEP_M: f64 = 25.0;
/// The water `--under` keeps below the nymph (m).
const UNDER_BED_M: f64 = 0.8;

/// From lower over it than this (m), `--under` looks into water whose bed shows.
const LOW_OVER_M: f64 = 4.0;
/// How deep that is (m).
const SEEN_INTO_M: [f64; 2] = [0.3, 0.42];

/// The water nearest the centre with room for a nymph `depth_m` down and a little below it, or,
/// low over the water, the nearest shallows.
fn find_water(waters: &Waters, depth_m: f64) -> Option<(DVec2, Column)> {
    let deep_enough = |c: &Column| {
        if (-LOW_OVER_M..0.0).contains(&depth_m) {
            (SEEN_INTO_M[0]..=SEEN_INTO_M[1]).contains(&c.depth_m())
        } else {
            c.divable() && c.depth_m() >= depth_m.max(0.0) + UNDER_BED_M
        }
    };
    let rings = (UNDER_REACH_M / UNDER_STEP_M) as u32;
    (0..rings).find_map(|ring| {
        let r = f64::from(ring) * UNDER_STEP_M;
        let looks = (8 * ring).clamp(1, 720);
        (0..looks).find_map(|k| {
            let at = DVec2::from_angle(f64::from(k) * TAU / f64::from(looks)) * r;
            waters
                .column(at)
                .filter(deep_enough)
                .filter(|_| depth_m < 0.0 || waters.ebbed(at).is_some_and(|c| c.divable()))
                .map(|c| (at, c))
        })
    })
}

/// The way the water at `at` goes on furthest at `depth_m` (a fly's yaw): along a canal or a river.
fn along_water(waters: &Waters, at: DVec2, depth_m: f64) -> f32 {
    let open = |yaw: f64| {
        let ahead = DVec2::new(-yaw.sin(), -yaw.cos());
        (1..=60)
            .take_while(|m| {
                let there = waters.column(at + ahead * f64::from(*m));
                there.is_some_and(|c| c.depth_m() >= depth_m)
            })
            .count()
    };
    let ways = (0..72).map(|k| f64::from(k) * TAU / 72.0);
    ways.max_by_key(|yaw| open(*yaw)).unwrap_or(0.0) as f32
}

/// `--under` with `--boat` or `--hippo`: the nymph held that deep where [`follow_boat`] or
/// [`follow_flock`] holds the fly.
fn dive_beside(
    view: Res<UnderView>,
    boat: Option<Res<BoatFollow>>,
    flock: Option<Res<FlockFollow>>,
    scene: Option<Res<TerrainScene>>,
    pools: Option<Res<ClearPools>>,
    fly: Option<ResMut<FlyState>>,
    dive: Option<ResMut<DiveState>>,
) {
    let (Some(scene), Some(mut fly), Some(mut dive)) = (scene, fly, dive) else {
        return;
    };
    let at = fly.pos_m.xz();
    let waters = Waters::new(&scene.grid, None, at);
    let posed =
        boat.is_some_and(|b| b.posed_at.is_some()) || flock.is_some_and(|f| f.posed_at.is_some());
    let Some(column) = waters.column(at).filter(|_| posed) else {
        return;
    };
    let y = (column.level_m - view.depth_m).max(column.bed_m + UNDER_BED_M);
    fly.pos_m.y = y;
    let water = WaterHere::new(column, waters.kind(at), y);
    dive.set_if_neq(DiveState {
        dive: Dive::Under { held_s: 0.0 },
        water: Some(pools.map_or(water, |pools| pools.clear(water, at))),
        ..default()
    });
}

/// The view and the region water was looked for in, whether it had canals to dive into, and where
/// the nymph goes and looks, if there is any.
type FoundWater = (UnderView, RegionSpec, bool, Option<(DVec3, f32, DiveState)>);

fn hold_under(
    view: Res<UnderView>,
    scene: Option<Res<TerrainScene>>,
    canals: Option<Res<Canals>>,
    fly: Option<ResMut<FlyState>>,
    dive: Option<ResMut<DiveState>>,
    mut found: Local<Option<FoundWater>>,
) {
    let (Some(scene), Some(mut fly), Some(mut dive)) = (scene, fly, dive) else {
        return;
    };
    let spec = scene.grid.spec;
    let has_canals = canals.as_ref().is_some_and(|c| !c.channels.is_empty());
    if found
        .as_ref()
        .is_none_or(|(v, at, canals, _)| *v != *view || *at != spec || *canals != has_canals)
    {
        let waters = Waters::new(&scene.grid, None, DVec2::ZERO).with_canals(canals.as_deref());
        let held = find_water(&waters, view.depth_m).map(|(at, column)| {
            let y = column.level_m - view.depth_m;
            let kind = waters.kind(at);
            info!(local = ?at, ?column, ?kind, "region tour under");
            let under = DiveState {
                dive: match view.froth_s {
                    Some(elapsed_s) => Dive::GoingUnder { elapsed_s },
                    None => Dive::Under { held_s: 0.0 },
                },
                water: Some(WaterHere::new(column, kind, y)),
                ..default()
            };
            // Over the water it still flies.
            let state = if view.depth_m > 0.0 { under } else { default() };
            (
                DVec3::new(at.x, y, at.y),
                along_water(&waters, at, view.depth_m.max(0.5)),
                state,
            )
        });
        if held.is_none() {
            warn!(view = ?*view, "region tour under: no water near the region's centre");
        }
        *found = Some((*view, spec, has_canals, held));
    }
    if let Some((_, _, _, Some((at, yaw, state)))) = *found {
        fly.pos_m = at;
        if view.look_along {
            fly.yaw = yaw;
        }
        dive.set_if_neq(state);
    }
}

/// `time` mode: vsync off, as `--region-bench` sets it, so frame times show the real cost.
fn uncap_frames(mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    for mut window in &mut windows {
        window.present_mode = PresentMode::AutoNoVsync;
    }
}

/// The settings a whole run shares, fixed when the app is built. Every line of a batch gives the
/// same ones.
#[derive(Clone, Debug, PartialEq)]
struct RunSettings {
    /// The window's logical size, and the offscreen image's pixels.
    size: (u32, u32),
    no_dunes: bool,
    night: bool,
    noise: NoiseMode,
    render_scale: Option<RenderScaleArg>,
    offscreen: bool,
    minimap: bool,
    no_rivers: bool,
    no_water: bool,
    web_plants: Option<u32>,
    /// `--show-window`: open the window shown and focused, as before the background default.
    show_window: bool,
    /// `--game-cache`: files the assets folder lacks come from the game's cache or the network.
    game_cache: bool,
}

const GAME_CACHE_FLAG: &str = "--game-cache";
/// The flags a batch's own command line may hold; they go to every line.
const BATCH_FLAGS: [&str; 2] = ["--show-window", GAME_CACHE_FLAG];

/// One shot: a `region_tour` command line, or one line of a batch.
#[derive(Clone)]
struct ShotSpec {
    settings: RunSettings,
    out: PathBuf,
    region: timefly::args::RegionArg,
    prefix: String,
    mode: Mode,
    agl_m: f32,
    later_s: Option<f32>,
    timed_cloud: Option<f32>,
    skim_time: bool,
    eye_agl: Option<EyeAgl>,
    drift_m: Option<f32>,
    heading_deg: Option<f32>,
    at_m: [f64; 2],
    require_water: bool,
    pitch_deg: Option<f32>,
    boat_follow: Option<BoatFollow>,
    aloft_follow: Option<AloftFollow>,
    camp_follow: Option<CampFollow>,
    flock_follow: Option<FlockFollow>,
    home: Option<HomeView>,
    stream: Option<StreamView>,
    under: Option<UnderView>,
    beside: Option<Beside>,
    macro_view: Option<Macro>,
    plant_view: Option<ByPlant>,
    low_shots: (f32, f32),
    from_shot: Option<String>,
    shot_pose: Option<ShotPose>,
}

/// The usage line.
const USAGE: &str = "usage: region_tour [--night] [--no-dunes] [--noise=full|simple] [--render-scale=S] [--offscreen] [--no-rivers] [--no-water] [--require-water] [--show-window] [--game-cache] [--eye-agl=M] [--plant=KIND,D[,AZ[,K]]] [--flock=D[,AZ[,BIRD]]] [--dumpster=D[,AZ[,K]]] [--climber=D[,AZ[,K]]] [--duck=D[,AZ[,K|KIND[,T]]]] [--hippo=D[,AZ[,K[,T]]]] [--monkey=D[,AZ[,K[,T]]]] [--squirrel=D[,AZ[,K[,T]]]] [--person=D[,AZ[,K]]] [--home=ROOM[,K]] [--stream=AGL[,HALF_WIDTH[,rapids]]] [--under=DEPTH[,FROTH_S]] [--beside=ANIMAL,M] [--heading=DEG] [--at=EAST,SOUTH] [--pitch=DEG] <out_dir> [WxH] [LAT,LON,AGE_YEARS] [prefix] \
     [shaded|high|fly|cruise|cloud|descent|time|cloudtime|cloudtime1|skimtime|skim|lowpath|dive|divekey|lowclimb|hop|hop1|bugshot|globebug|globedescent] [AGL_M] [LATER_S] \
     [--from-shot <json>]\n   or: region_tour --batch <shots.txt> [--show-window] [--game-cache]";

/// Reads one shot's arguments (a command line's, or a batch line's).
fn parse_shot(mut argv: Vec<String>) -> Result<ShotSpec, String> {
    // The flags and `--from-shot <json>` may come anywhere; the rest are positional.
    const FLAGS: [&str; 9] = [
        "--require-water",
        "--night",
        "--no-dunes",
        "--offscreen",
        "--no-rivers",
        "--no-water",
        "--minimap",
        "--show-window",
        GAME_CACHE_FLAG,
    ];
    let mut eye_agl = None;
    if let Some(i) = argv.iter().position(|a| a.starts_with("--eye-agl=")) {
        let flag = argv.remove(i);
        match flag["--eye-agl=".len()..].parse::<f32>() {
            Ok(v) if v.is_finite() && v > 0.0 => eye_agl = Some(EyeAgl(v)),
            _ => return Err(format!("bad {flag:?}: want --eye-agl=<positive metres>")),
        }
    }
    let plant_view = parse_plant(&mut argv)?;
    let mut drift_m = None;
    if let Some(i) = argv.iter().position(|a| a.starts_with("--drift=")) {
        let flag = argv.remove(i);
        match flag["--drift=".len()..].parse::<f32>() {
            Ok(v) if v.is_finite() => drift_m = Some(v),
            _ => return Err(format!("bad {flag:?}: want --drift=<metres>")),
        }
    }
    let mut heading_deg = None;
    if let Some(i) = argv.iter().position(|a| a.starts_with("--heading=")) {
        let flag = argv.remove(i);
        match flag["--heading=".len()..].parse::<f32>() {
            Ok(v) if v.is_finite() => heading_deg = Some(v),
            _ => {
                return Err(format!(
                    "bad {flag:?}: want --heading=<degrees clockwise from north>"
                ));
            }
        }
    }
    let mut at_m = [0.0; 2];
    if let Some(i) = argv.iter().position(|a| a.starts_with("--at=")) {
        let flag = argv.remove(i);
        let read: Option<Vec<f64>> = flag["--at=".len()..]
            .split(',')
            .map(|v| v.parse().ok().filter(|v: &f64| v.is_finite()))
            .collect();
        at_m = read
            .and_then(|v| v.try_into().ok())
            .ok_or_else(|| format!("bad {flag:?}: want --at=<metres east>,<metres south>"))?;
    }
    let mut pitch_deg = None;
    if let Some(i) = argv.iter().position(|a| a.starts_with("--pitch=")) {
        let flag = argv.remove(i);
        match flag["--pitch=".len()..].parse::<f32>() {
            Ok(v) if (MIN_PITCH_DEG..=INDOOR_MAX_PITCH_DEG).contains(&v) => pitch_deg = Some(v),
            _ => {
                return Err(format!(
                    "bad {flag:?}: want --pitch=<degrees from {MIN_PITCH_DEG} (looking down) \
                     to {INDOOR_MAX_PITCH_DEG} (looking up)>"
                ));
            }
        }
    }
    let mut boat_follow = None;
    if let Some(i) = argv.iter().position(|a| a.starts_with("--boat=")) {
        let flag = argv.remove(i);
        let raw: Vec<&str> = flag["--boat=".len()..].split(',').collect();
        let number = |k: usize| {
            raw.get(k)
                .and_then(|v| v.parse::<f64>().ok())
                .filter(|v| v.is_finite())
        };
        match (number(0), raw.len()) {
            (Some(d), 1..=4)
                if d > 0.0
                    && (raw.len() < 2 || number(1).is_some())
                    && raw.get(3).is_none_or(|m| *m == "moored") =>
            {
                boat_follow = Some(BoatFollow {
                    distance_m: d,
                    azimuth_deg: number(1).unwrap_or(30.0),
                    vessel: raw.get(2).filter(|t| !t.is_empty()).map(|t| t.to_string()),
                    moored: raw.len() == 4,
                    shot: 0,
                    posed_at: None,
                })
            }
            _ => {
                return Err(format!(
                    "bad {flag:?}: want --boat=<metres>[,<degrees>[,<vessel type>[,moored]]]"
                ));
            }
        }
    }
    let aloft = argv
        .iter()
        .enumerate()
        .find_map(|(i, a)| Some((i, AloftFollow::parse(a)?)));
    let aloft_follow = match aloft {
        Some((i, follow)) => {
            argv.remove(i);
            Some(follow?)
        }
        None => None,
    };
    let mut camp_follow = None;
    let sought = |a: &String| a.starts_with("--camp=") || a.starts_with("--village=");
    if let Some(i) = argv.iter().position(sought) {
        let flag = argv.remove(i);
        let camp = flag.starts_with("--camp=");
        let raw: Vec<Option<f64>> = flag[flag.find('=').map_or(0, |k| k + 1)..]
            .split(',')
            .map(|v| v.parse().ok().filter(|v: &f64| v.is_finite()))
            .collect();
        camp_follow = match raw[..] {
            [Some(d)] if d > 0.0 => Some((camp, d, 180.0)),
            [Some(d), Some(az)] if d > 0.0 => Some((camp, d, az)),
            _ => return Err(format!("bad {flag:?}: want <metres>[,<degrees>]")),
        };
    }
    let flock_follow = take_flock_flag(&mut argv)?;
    let home = take_home_flag(&mut argv)?;
    let stream = take_stream_flag(&mut argv)?;
    let under = take_under_flag(&mut argv)?.map(|under| UnderView {
        look_along: heading_deg.is_none(),
        ..under
    });
    let beside = take_beside_flag(&mut argv)?;
    let noise = take_noise_flag(&mut argv);
    let mut web_plants = None;
    if let Some(i) = argv.iter().position(|a| a.starts_with("--web-plants")) {
        let flag = argv.remove(i);
        match flag
            .strip_prefix("--web-plants")
            .map(|v| v.strip_prefix('=').unwrap_or(v))
        {
            Some("") => web_plants = Some(1),
            Some(v) => match v.parse::<u32>() {
                Ok(d) if d > 0 => web_plants = Some(d),
                _ => {
                    return Err(format!(
                        "bad {flag:?}: want --web-plants[=<positive divisor>]"
                    ));
                }
            },
            None => unreachable!(),
        }
    }
    let mut low_shots = (6.0f32, 15.0f32);
    if let Some(i) = argv.iter().position(|a| a.starts_with("--low-shots=")) {
        let flag = argv.remove(i);
        let parsed = flag["--low-shots=".len()..]
            .split_once(',')
            .and_then(|(a, b)| {
                Some((a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?))
            });
        match parsed {
            Some((a, b)) if a >= 0.0 && b > a => low_shots = (a, b),
            _ => return Err(format!("bad {flag:?}: want --low-shots=<from s>,<to s>")),
        }
    }
    let render_scale = take_render_scale_flag(&mut argv)?;
    let mut macro_view = None;
    if let Some(i) = argv.iter().position(|a| a.starts_with("--macro=")) {
        let flag = argv.remove(i);
        let mut parts = flag["--macro=".len()..].split(',').map(str::parse::<f32>);
        match (parts.next(), parts.next().unwrap_or(Ok(0.0)), parts.next()) {
            (Some(Ok(d)), Ok(az), None) if d.is_finite() && d > 0.0 && az.is_finite() => {
                macro_view = Some(Macro {
                    distance_m: d,
                    azimuth_deg: az,
                });
            }
            _ => {
                return Err(format!(
                    "bad {flag:?}: want --macro=<positive metres>[,<degrees>]"
                ));
            }
        }
    }
    let mut from_shot = None;
    if let Some(i) = argv.iter().position(|a| a.starts_with("--from-shot")) {
        let flag = argv.remove(i);
        from_shot = match flag.strip_prefix("--from-shot=") {
            Some(path) => Some(path.to_string()),
            None if flag == "--from-shot" && i < argv.len() => Some(argv.remove(i)),
            None => return Err("--from-shot wants the sidecar's path".into()),
        };
    }
    let shot_pose = match from_shot
        .as_deref()
        .map(|p| load_shot(std::path::Path::new(p)))
    {
        Some(Ok(pose)) => Some(pose),
        Some(Err(e)) => return Err(format!("--from-shot: {e}")),
        None => None,
    };
    let (flags, args): (Vec<String>, Vec<String>) =
        argv.into_iter().partition(|a| FLAGS.contains(&a.as_str()));
    let flag = |name: &str| flags.iter().any(|f| f == name);
    let noise = noise?;
    if let Some(unknown) = args.iter().find(|a| a.starts_with("--")) {
        return Err(format!("unknown flag {unknown:?}\n{USAGE}"));
    }
    let Some(out) = args.first().map(PathBuf::from) else {
        return Err(USAGE.to_string());
    };
    let size = args
        .get(1)
        .and_then(|s| parse_window_size(s))
        // The shot's logical size: the tour's `WxH` is the window's logical size and the
        // offscreen image's pixels, as when its own bug shots were taken.
        .or(shot_pose.as_ref().and_then(|p| p.window.logical_size()))
        .unwrap_or((1280, 720));
    // A repro takes its place from the shot: the region argument is not read.
    let region_text = match (&shot_pose, args.get(2)) {
        (None, Some(text)) => text.as_str(),
        _ => "46.5,10,0",
    };
    let Some(region) = parse_region(region_text) else {
        return Err(format!(
            "bad region {:?}: want LAT,LON,AGE_YEARS",
            args.get(2)
        ));
    };
    let prefix = args.get(3).cloned().unwrap_or_else(|| "cdlod".to_string());
    let timed_cloud = match args.get(4).map(String::as_str) {
        Some("cloudtime") => Some(TIMED_CLOUD_DENSITY),
        Some("cloudtime1") => Some(TIMED_OPAQUE_DENSITY),
        _ => None,
    };
    let mode = match args.get(4).map(String::as_str) {
        Some("shaded") => Mode::Shaded,
        Some("high") => Mode::High,
        Some("fly") => Mode::Fly,
        Some("cruise") => Mode::Cruise,
        Some("cloud") => Mode::Cloud,
        Some("descent") => Mode::Descent,
        Some("time" | "cloudtime" | "cloudtime1" | "skimtime") => Mode::Time,
        Some("skim") => Mode::Skim,
        Some("lowpath") => Mode::LowPath,
        Some("lowclimb") => Mode::LowClimb,
        Some("dive") => Mode::Dive { backspace: false },
        Some("divekey") => Mode::Dive { backspace: true },
        Some("hop") => Mode::Hop { hops: 2 },
        Some("hop1") => Mode::Hop { hops: 1 },
        Some("bugshot") => Mode::Bug { globe: false },
        Some("globebug") => Mode::Bug { globe: true },
        Some("globedescent") => Mode::GlobeDescent,
        _ => Mode::Wire,
    };
    let mode = if shot_pose.is_some() {
        Mode::FromShot
    } else {
        mode
    };
    let agl_m = match args.get(5) {
        None if mode == (Mode::Bug { globe: true }) => (GLOBE_BUG_ALTITUDE_KM * 1000.0) as f32,
        None if mode == Mode::GlobeDescent => (GLOBE_MAX_ALTITUDE_KM * 1000.0) as f32,
        None => CAMERA_START_ALTITUDE_M,
        Some(s) => match s.parse::<f32>() {
            Ok(v) if v.is_finite() && v > 0.0 => v,
            Ok(v) if v.is_finite() && v < 0.0 && mode == Mode::High => v,
            _ => {
                return Err(format!(
                    "bad AGL_M {s:?}: want a positive number of metres, or in the high mode a \
                     negative one in a mine"
                ));
            }
        },
    };
    let later_s = match args.get(6) {
        None => None,
        Some(s) => match s.parse::<f32>() {
            Ok(v) if v.is_finite() && v > 0.0 => Some(v),
            _ => {
                return Err(format!(
                    "bad LATER_S {s:?}: want a positive number of seconds"
                ));
            }
        },
    };
    if args.len() > 7 {
        return Err(format!("too many arguments: {:?}\n{USAGE}", &args[7..]));
    }
    if flag("--require-water")
        && (!matches!(mode, Mode::High | Mode::Shaded | Mode::Time)
            || flag("--no-water")
            || flag("--no-rivers")
            || from_shot.is_some())
    {
        return Err(
            "--require-water needs a high, shaded or timing flight with water enabled".into(),
        );
    }
    let camp_follow = camp_follow.map(|(camp, distance_m, azimuth_deg)| CampFollow {
        camp,
        distance_m,
        azimuth_deg,
        region: launch_request(&region),
        pose: None,
        posed_at: None,
    });
    let flock_follow = flock_follow.map(|(distance_m, azimuth_deg, quarry)| FlockFollow {
        distance_m,
        azimuth_deg,
        quarry,
        region: launch_request(&region),
        pose: None,
        posed_at: None,
    });
    Ok(ShotSpec {
        settings: RunSettings {
            size,
            no_dunes: flag("--no-dunes"),
            night: flag("--night"),
            noise,
            render_scale,
            offscreen: flag("--offscreen"),
            minimap: flag("--minimap"),
            no_rivers: flag("--no-rivers"),
            no_water: flag("--no-water"),
            web_plants,
            show_window: flag("--show-window"),
            game_cache: flag(GAME_CACHE_FLAG),
        },
        out,
        region,
        prefix,
        mode,
        agl_m,
        later_s,
        timed_cloud,
        skim_time: args.get(4).is_some_and(|m| m == "skimtime"),
        plant_view,
        eye_agl,
        drift_m,
        heading_deg,
        at_m,
        require_water: flag("--require-water"),
        pitch_deg,
        boat_follow,
        aloft_follow,
        camp_follow,
        flock_follow,
        home,
        stream,
        under,
        beside,
        macro_view,
        low_shots,
        from_shot,
        shot_pose,
    })
}

/// Splits a batch line into arguments: blanks separate them, and single or double quotes keep
/// blanks inside one (a path with spaces). A `#` outside quotes starts a comment.
fn split_line(line: &str) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    let mut current: Option<String> = None;
    let mut quote = None;
    for c in line.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => current.get_or_insert_default().push(c),
            None if c == '\'' || c == '"' => {
                quote = Some(c);
                current.get_or_insert_default();
            }
            None if c == '#' && current.is_none() => break,
            None if c.is_whitespace() => args.extend(current.take()),
            None => current.get_or_insert_default().push(c),
        }
    }
    if quote.is_some() {
        return Err("unclosed quote".into());
    }
    args.extend(current);
    Ok(args)
}

/// Reads a batch file: one shot per line, as a `region_tour` command line's arguments (no
/// program name), with blank lines and `#` comments skipped. `extra` (the batch command line's
/// own [`BATCH_FLAGS`]) is added to every line. Each shot is returned with its line number.
fn parse_batch(text: &str, extra: &[String]) -> Result<Vec<(usize, ShotSpec)>, String> {
    let mut shots = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        let mut argv = split_line(line).map_err(|e| format!("line {n}: {e}"))?;
        if argv.is_empty() {
            continue;
        }
        if argv.iter().any(|a| a == GAME_CACHE_FLAG) {
            // The tables are loaded before any line is read.
            return Err(format!(
                "line {n}: {GAME_CACHE_FLAG} goes on the command line, beside --batch"
            ));
        }
        argv.extend(extra.iter().cloned());
        let shot = parse_shot(argv).map_err(|e| format!("line {n}: {e}"))?;
        shots.push((n, shot));
    }
    let Some((_, first)) = shots.first() else {
        return Err("the batch has no shots".into());
    };
    let settings = first.settings.clone();
    for (n, shot) in &shots {
        if !shot.mode.batchable() {
            return Err(format!(
                "line {n}: this mode runs alone: the timing run (time, cloudtime, cloudtime1, \
                 skimtime), dive, divekey, hop and hop1 are not batched"
            ));
        }
        if shot.settings != settings {
            return Err(format!(
                "line {n}: a batch shares one window size and one set of scene flags \
                 (--night, --no-dunes, --noise, --render-scale, --no-rivers, --no-water, \
                 --minimap, --web-plants); this line's {:?} differ from line {}'s {:?}. \
                 Give each line the same, or split the batch",
                shot.settings, shots[0].0, settings
            ));
        }
    }
    Ok(shots)
}

/// Takes `--batch <file>` (or `--batch=<file>`) out of the arguments, wherever it is.
fn take_batch_flag(argv: &mut Vec<String>) -> Result<Option<PathBuf>, String> {
    let Some(i) = argv.iter().position(|a| a.starts_with("--batch")) else {
        return Ok(None);
    };
    let flag = argv.remove(i);
    match flag.strip_prefix("--batch=") {
        Some(path) if !path.is_empty() => Ok(Some(PathBuf::from(path))),
        None if flag == "--batch" && i < argv.len() => Ok(Some(PathBuf::from(argv.remove(i)))),
        _ => Err("--batch wants the shot list's path".into()),
    }
}

/// The tour's state for a shot. `batch` shots start `started` real seconds into the run.
fn tour_for(shot: &ShotSpec, batch: bool, started: f32) -> Tour {
    Tour {
        out: shot.out.clone(),
        prefix: shot.prefix.clone(),
        size: shot.settings.size,
        target: None,
        mode: shot.mode,
        requested: launch_request(&shot.region),
        agl_m: shot.agl_m,
        later_s: shot.later_s,
        burst: 0,
        drift_m: shot.drift_m,
        heading_deg: shot.heading_deg,
        at_m: shot.at_m,
        require_water: shot.require_water,
        pitch_deg: shot.pitch_deg,
        drifted: false,
        shot_at: 0.0,
        step: Step::WaitRegion,
        changing: false,
        shot_taken: false,
        since: 0.0,
        frames: 0,
        left_generating: false,
        frame_ms: Vec::new(),
        gpu_ms: Vec::new(),
        patches: Vec::new(),
        camera_agl_m: 0.0,
        noise_label: String::new(),
        noise_reduction: 0.0,
        noise_tally: NoiseTally::default(),
        scale_label: String::new(),
        scale_now: 1.0,
        scale_tally: ScaleTally::default(),
        pin: shot.timed_cloud,
        offscreen: shot.settings.offscreen,
        skim_time: shot.skim_time,
        skim_trunk: None,
        skim_shots: 0,
        bumps: 0,
        low: (shot.mode == Mode::LowPath).then(LowPath::plan),
        low_frame: 0,
        low_shots: shot.low_shots,
        low_shot_n: 0,
        low_trees_placed: 0,
        batch,
        started,
        failed: false,
    }
}

/// The [`ShotTour`] of a shot that has one (`globebug`, `globedescent`, `--from-shot`).
fn shot_tour_for(shot: &ShotSpec) -> Option<ShotTour> {
    shot.mode.uses_shot_tour().then(|| ShotTour {
        descend: shot.mode == Mode::GlobeDescent,
        globe: (shot.mode != Mode::FromShot).then_some((
            shot.region.lat_deg,
            shot.region.lon_deg,
            shot.region.years,
            f64::from(shot.agl_m) / 1000.0,
        )),
        step: ShotStep::Wait,
        since: 0.0,
        frames: 0,
    })
}

/// Keeps the tour at the user's priority while it runs. macOS gives a process with no visible
/// window App Nap's background tier once it has run a while: after a batch's first shot, every
/// later one loaded about 6x slower (the same Paris region twice: tiles settled in 15 s, then
/// 76 s; terrain sampling went from 530 to 3,200 ns a call, 2026-12-18), so the timings and
/// settle waits of every shot but the first were the throttle's, not the game's.
struct KeepAwake {
    #[cfg(target_os = "macos")]
    _activity:
        objc2::rc::Retained<objc2::runtime::ProtocolObject<dyn objc2::runtime::NSObjectProtocol>>,
}

impl KeepAwake {
    fn begin() -> Self {
        #[cfg(target_os = "macos")]
        {
            use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};
            let reason = NSString::from_str("region_tour renders and times its shots");
            let options = NSActivityOptions::UserInitiated | NSActivityOptions::LatencyCritical;
            Self {
                _activity: NSProcessInfo::processInfo()
                    .beginActivityWithOptions_reason(options, &reason),
            }
        }
        #[cfg(not(target_os = "macos"))]
        Self {}
    }
}

fn main() -> AppExit {
    let mut argv: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(not(target_arch = "wasm32"))]
    if argv.iter().any(|a| a == GAME_CACHE_FLAG)
        && let Err(e) = timefly::tables::native::prepare_for_tool(
            &bevy::asset::io::file::FileAssetReader::get_base_path().join("assets"),
        )
    {
        eprintln!("the world tables did not load: {}", e.detail());
        return AppExit::error();
    }
    let shots = match take_batch_flag(&mut argv) {
        Err(e) => {
            eprintln!("{e}");
            return AppExit::error();
        }
        Ok(Some(path)) => {
            if argv.iter().any(|a| !BATCH_FLAGS.contains(&a.as_str())) {
                eprintln!(
                    "--batch takes only {BATCH_FLAGS:?} beside it: put the rest on its lines"
                );
                return AppExit::error();
            }
            let parsed = std::fs::read_to_string(&path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))
                .and_then(|text| {
                    parse_batch(&text, &argv).map_err(|e| format!("{}: {e}", path.display()))
                });
            match parsed {
                Ok(shots) => shots.into_iter().map(|(_, shot)| shot).collect::<Vec<_>>(),
                Err(e) => {
                    eprintln!("{e}");
                    return AppExit::error();
                }
            }
        }
        Ok(None) => match parse_shot(argv) {
            Ok(shot) => vec![shot],
            Err(e) => {
                eprintln!("{e}");
                return AppExit::error();
            }
        },
    };
    let _capture = match capture_lock::acquire() {
        Ok(guard) => guard,
        Err(e) => {
            eprintln!("{e}");
            return AppExit::error();
        }
    };
    let _awake = KeepAwake::begin();
    let batch = shots.len() > 1;
    for shot in &shots {
        if let Err(e) = std::fs::create_dir_all(&shot.out) {
            eprintln!("cannot create {}: {e}", shot.out.display());
            return AppExit::error();
        }
    }
    let first = shots[0].clone();
    let settings = first.settings.clone();
    let mode = first.mode;
    // These start on the globe.
    let diving = matches!(
        mode,
        Mode::Dive { .. } | Mode::Bug { globe: true } | Mode::FromShot | Mode::GlobeDescent
    );
    // Every tour renders into an offscreen image but `time` (without `--offscreen`), which
    // draws to the window as the game does: the window stays hidden and never takes the focus.
    let background = !settings.show_window && (mode != Mode::Time || settings.offscreen);
    let session = diagnostics::start(LaunchArgs {
        window: Some(settings.size),
        // The dive starts on the globe.
        region: (!diving).then_some(first.region),
        no_dunes: settings.no_dunes,
        night: settings.night,
        noise: settings.noise,
        render_scale: settings.render_scale,
        from_shot: first
            .shot_pose
            .is_some()
            .then(|| first.from_shot.clone())
            .flatten(),
        background,
        game_cache: settings.game_cache,
        silent: true,
        ..default()
    });
    #[cfg(target_arch = "wasm32")]
    let Some(tables) = timefly_core::packed::installed_tables() else {
        return AppExit::error();
    };
    let mut app = timefly::app(
        &session,
        #[cfg(target_arch = "wasm32")]
        tables,
    );
    app.world_mut()
        .resource_mut::<PlantTiles>()
        .record_placement_times();
    app.init_resource::<Drive>().add_systems(
        Update,
        apply_drive
            .after(FlightInputSystems::Gather)
            .before(NavigationSystems),
    );
    // `TIMEFLY_TOUR_THROTTLES=CRUISE,CLIMB` holds the throttles at those multiples, to look at
    // the HUD's throttle lines (the tour otherwise drives `FlightIntent`, not `Throttles`).
    if let Ok(spec) = std::env::var("TIMEFLY_TOUR_THROTTLES") {
        let parsed: Option<(f32, f32)> = spec
            .split_once(',')
            .and_then(|(c, l)| Some((c.trim().parse().ok()?, l.trim().parse().ok()?)));
        let Some((cruise, climb)) = parsed else {
            eprintln!("bad TIMEFLY_TOUR_THROTTLES {spec:?}: want CRUISE,CLIMB");
            return AppExit::error();
        };
        // Every frame, after the gather: a world change (globe to region) stops the throttles.
        app.add_systems(
            Update,
            (move |mut throttles: ResMut<timefly::flight_input::Throttles>| {
                throttles.set(cruise, climb);
            })
            .after(FlightInputSystems::Gather)
            .before(FlySystems::Step)
            .before(timefly::globe_flight::GlobeFlightSystems::Step),
        );
    }
    if settings.no_rivers {
        app.insert_resource(HydroSettings {
            enabled: false,
            ..default()
        });
    }
    if settings.no_water {
        app.add_systems(
            PostUpdate,
            hide_water.before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
        );
    }
    if batch {
        // One tour or shot tour per shot; then the batch moves to the next shot.
        app.insert_resource(Batch {
            shots: shots.clone(),
            current: 0,
            leaving_since: None,
            failed: Vec::new(),
            finished: false,
        })
        .add_systems(
            PreUpdate,
            (
                tour.run_if(tour_drives_shot),
                shot_tour.run_if(resource_exists::<ShotTour>),
                run_batch,
            )
                .chain()
                .after(bevy::input::InputSystems),
        );
        if let Some(shot) = shot_tour_for(&first) {
            app.insert_resource(shot);
        }
    } else if mode == Mode::Time {
        // The game adds the GPU frame timer (it feeds the quality ladder).
        app.add_systems(Startup, uncap_frames).add_systems(
            Update,
            (
                tour.after(FlySystems::Step).before(FlySystems::Apply),
                record_gpu_frames,
                report_block_slots,
            ),
        );
    } else if let Mode::Dive { backspace } = mode {
        app.insert_resource(DiveTour {
            region: first.region,
            backspace,
            step: DiveStep::WaitGlobe,
            since: 0.0,
            frames: 0,
            shot: false,
            pitch_before: None,
        })
        .add_systems(PreUpdate, dive_tour.after(bevy::input::InputSystems));
    } else if let Mode::Hop { hops } = mode {
        app.insert_resource(HopTour {
            hops,
            hop: 0,
            step: HopStep::Place,
            frames: 0,
            shot: false,
            before: None,
        })
        .add_systems(
            PreUpdate,
            (tour, hop_tour).chain().after(bevy::input::InputSystems),
        );
    } else if let Some(shot) = shot_tour_for(&first) {
        app.insert_resource(shot)
            .add_systems(PreUpdate, shot_tour.after(bevy::input::InputSystems));
    } else {
        app.add_systems(PreUpdate, tour.after(bevy::input::InputSystems));
    }
    // The per-shot camera holds run while their resource is in (a batch swaps them per shot).
    app.add_systems(
        Update,
        (
            lower_eye
                .run_if(resource_exists::<EyeAgl>)
                .after(FlySystems::Apply),
            macro_eye
                .run_if(resource_exists::<Macro>)
                .after(FlySystems::Apply),
            eye_by_plant
                .run_if(resource_exists::<ByPlant>)
                .after(FlySystems::Apply),
            follow_boat
                .run_if(resource_exists::<BoatFollow>)
                .before(FlySystems::Step),
            follow_aloft
                .run_if(resource_exists::<AloftFollow>)
                .before(FlySystems::Step),
            follow_camp
                .run_if(resource_exists::<CampFollow>)
                .before(FlySystems::Step),
            follow_flock
                .run_if(resource_exists::<FlockFollow>)
                .before(FlySystems::Step),
            follow_person
                .run_if(resource_exists::<FlockFollow>)
                .before(FlySystems::Step),
            stay_at_home
                .run_if(resource_exists::<HomeView>)
                .before(FlySystems::Step),
            hold_over_stream
                .run_if(resource_exists::<StreamView>)
                .before(FlySystems::Step),
            // After the dive's own step, which it overrides.
            dive_beside
                .run_if(
                    |boat: Option<Res<BoatFollow>>, flock: Option<Res<FlockFollow>>| {
                        boat.is_some() || flock.is_some()
                    },
                )
                .run_if(resource_exists::<UnderView>)
                .after(FlySystems::Step)
                .before(FlySystems::Apply),
            hold_under
                .run_if(resource_exists::<UnderView>)
                .run_if(not(resource_exists::<BoatFollow>))
                .run_if(not(resource_exists::<FlockFollow>))
                .after(FlySystems::Step)
                .before(FlySystems::Apply),
            keep_beside
                .run_if(resource_exists::<Beside>)
                .run_if(resource_exists::<UnderView>)
                .after(hold_under)
                .before(FlySystems::Apply),
        ),
    );
    if let Some(eye) = first.eye_agl {
        app.insert_resource(eye);
    }
    if let Some(view) = first.plant_view {
        app.insert_resource(view);
    }
    if let Some(view) = first.macro_view {
        app.insert_resource(view);
    }
    if let Some(follow) = first.boat_follow.clone() {
        app.insert_resource(follow);
    }
    if let Some(follow) = first.aloft_follow.clone() {
        app.insert_resource(follow);
    }
    if let Some(follow) = first.camp_follow.clone() {
        app.insert_resource(follow);
    }
    if let Some(follow) = first.flock_follow.clone() {
        app.insert_resource(follow);
    }
    if let Some(view) = first.home.clone() {
        app.insert_resource(view);
    }
    if let Some(view) = first.stream {
        app.insert_resource(view);
    }
    if let Some(view) = first.under {
        app.insert_resource(view);
    }
    if let Some(beside) = first.beside.clone() {
        app.insert_resource(beside);
    }
    if matches!(mode, Mode::Bug { .. }) {
        // The game's shots go to the tour's folder.
        app.insert_resource(ShotFolder(Some(first.out.clone())));
    }
    app.init_resource::<FilesIn>()
        .add_systems(First, watch_files.after(bevy::time::TimeSystems));
    app.init_resource::<BesideMet>();
    app.add_systems(
        PostUpdate,
        hide_ui
            .run_if(|beside: Option<Res<Beside>>, home: Option<Res<HomeView>>| {
                beside.is_some() || home.is_some()
            })
            .after(bevy::ui::UiSystems::Content)
            .before(bevy::ui::UiSystems::Layout),
    );
    app.insert_resource(tour_for(&first, batch, 0.0))
        .add_systems(
            Update,
            (render_offscreen, record_patches, record_noise, record_scale),
        )
        .add_systems(Update, pin_cloud.after(NavigationSystems));
    if let Some(div) = settings.web_plants {
        app.insert_resource(PlantSettings {
            tier: PlantTier::Web,
            mode: GenMode::Budgeted {
                budget: web_plant_budget() / div,
            },
            caps: PlantTier::Web.caps(),
            crowds: false,
        });
    }
    if settings.minimap {
        app.insert_resource(timefly::ui::minimap::MinimapShown(true));
    }
    let exit = app.run();
    session.finish(&exit);
    exit
}

/// Seconds a batch waits for the fly to be back over the globe after leaving a shot's region.
const LEAVE_GIVE_UP_SECS: f32 = 120.0;

/// `--batch`: the shots, the one being taken, and how the run is going.
#[derive(Resource)]
struct Batch {
    shots: Vec<ShotSpec>,
    current: usize,
    /// The region was left for the next shot at this real time; waiting for the globe.
    leaving_since: Option<f32>,
    /// The prefixes of the shots that failed.
    failed: Vec<String>,
    /// The exit is written.
    finished: bool,
}

/// Whether the tour system drives this shot (the [`ShotTour`] shots have their own).
fn tour_drives_shot(tour: Res<Tour>) -> bool {
    !tour.mode.uses_shot_tour()
}

/// What the batch resets and starts between shots.
#[derive(bevy::ecs::system::SystemParam)]
struct NextShot<'w> {
    time: GlobeTimeWriter<'w>,
    requests: MessageWriter<'w, RegionRequested>,
    leave: MessageWriter<'w, RegionLeaveRequested>,
    keys: ResMut<'w, ButtonInput<KeyCode>>,
    drive: ResMut<'w, Drive>,
    last_shot: ResMut<'w, LastShot>,
    terrain: Option<ResMut<'w, TerrainSettings>>,
}

/// `--batch`: once a shot is done (or has failed), leaves its region and, back over the globe,
/// starts the next as its own run would start; after the last, exits (an error if any shot
/// failed, naming them).
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn run_batch(
    mut batch: ResMut<Batch>,
    mut tour: ResMut<Tour>,
    shot: Option<Res<ShotTour>>,
    real: Res<Time<Real>>,
    state: Res<State<RegionState>>,
    nav: Res<Navigation>,
    mut next: NextShot,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    if batch.finished {
        return;
    }
    let now = real.elapsed_secs();
    let on_globe = *state.get() == RegionState::Globe && nav.phase == NavPhase::Globe;
    if let Some(since) = batch.leaving_since {
        if on_globe {
            batch.leaving_since = None;
            start_shot(&mut batch, &mut tour, now, &mut next, &mut commands);
        } else if now - since > LEAVE_GIVE_UP_SECS {
            error!("region tour batch: the region was never left for the next shot");
            batch.finished = true;
            exit.write(AppExit::error());
        }
        return;
    }
    let done = tour.failed
        || if tour.mode.uses_shot_tour() {
            shot.is_some_and(|s| s.step == ShotStep::Done && s.frames >= DONE_FRAMES)
        } else {
            tour.step == Step::Done && tour.frames >= DONE_FRAMES
        };
    if !done {
        return;
    }
    let (n, total) = (batch.current + 1, batch.shots.len());
    let seconds = now - tour.started;
    if tour.failed {
        error!(
            shot = n,
            total,
            prefix = tour.prefix,
            "region tour batch: shot failed"
        );
        println!(
            "region tour batch: shot {n} of {total} ({}) FAILED",
            tour.prefix
        );
        let prefix = tour.prefix.clone();
        batch.failed.push(prefix);
    } else {
        info!(
            shot = n,
            total,
            prefix = tour.prefix,
            seconds,
            "region tour batch: shot done"
        );
        println!(
            "region tour batch: shot {n} of {total} ({}) done in {seconds:.0} s",
            tour.prefix
        );
    }
    if n == total {
        batch.finished = true;
        if batch.failed.is_empty() {
            println!("region tour batch: all {total} shots done");
            exit.write(AppExit::Success);
        } else {
            println!(
                "region tour batch: {} of {total} shots failed: {}",
                batch.failed.len(),
                batch.failed.join(", ")
            );
            exit.write(AppExit::error());
        }
        return;
    }
    batch.current += 1;
    if on_globe {
        start_shot(&mut batch, &mut tour, now, &mut next, &mut commands);
    } else {
        next.leave.write(RegionLeaveRequested);
        batch.leaving_since = Some(now);
    }
}

/// Starts the batch's current shot over the globe: what the last shot held is let go, the
/// shot's own holds go in, and its region is asked for (or its shot tour starts).
fn start_shot(
    batch: &mut Batch,
    tour: &mut Tour,
    now: f32,
    next: &mut NextShot,
    commands: &mut Commands,
) {
    let shot = &batch.shots[batch.current];
    let target = tour.target.take();
    *tour = tour_for(shot, true, now);
    tour.target = target;
    commands.remove_resource::<ShotTour>();
    commands.remove_resource::<ShotRestore>();
    commands.remove_resource::<HeldCamera>();
    commands.remove_resource::<EyeAgl>();
    commands.remove_resource::<Macro>();
    commands.remove_resource::<ByPlant>();
    commands.remove_resource::<BoatFollow>();
    commands.remove_resource::<AloftFollow>();
    commands.remove_resource::<CampFollow>();
    commands.remove_resource::<FlockFollow>();
    commands.remove_resource::<timefly::HoldSquirrels>();
    commands.remove_resource::<timefly::HoldDucks>();
    commands.remove_resource::<timefly::HoldHippos>();
    commands.remove_resource::<timefly::HoldMonkeys>();
    commands.remove_resource::<HomeView>();
    commands.remove_resource::<StreamView>();
    commands.remove_resource::<UnderView>();
    commands.remove_resource::<Beside>();
    next.keys.release_all();
    *next.drive = Drive::default();
    *next.last_shot = LastShot::default();
    if let Some(terrain) = next.terrain.as_deref_mut() {
        terrain.wireframe = false;
    }
    if let Some(eye) = shot.eye_agl {
        commands.insert_resource(eye);
    }
    if let Some(view) = shot.plant_view {
        commands.insert_resource(view);
    }
    if let Some(view) = shot.macro_view {
        commands.insert_resource(view);
    }
    if let Some(view) = &shot.home {
        commands.insert_resource(view.clone());
    }
    if let Some(view) = shot.stream {
        commands.insert_resource(view);
    }
    if let Some(view) = shot.under {
        commands.insert_resource(view);
    }
    if let Some(follow) = &shot.aloft_follow {
        commands.insert_resource(follow.clone());
    }
    if let Some(follow) = &shot.camp_follow {
        commands.insert_resource(follow.clone());
    }
    if let Some(follow) = &shot.flock_follow {
        commands.insert_resource(follow.clone());
    }
    if let Some(beside) = &shot.beside {
        commands.insert_resource(beside.clone());
    }
    if let Some(follow) = &shot.boat_follow {
        commands.insert_resource(BoatFollow {
            shot: batch.current,
            ..follow.clone()
        });
    }
    if matches!(shot.mode, Mode::Bug { .. }) {
        commands.insert_resource(ShotFolder(Some(shot.out.clone())));
    }
    if let Some(shot_tour) = shot_tour_for(shot) {
        commands.insert_resource(shot_tour);
    }
    if let Some(pose) = &shot.shot_pose {
        // The game's repro, as `--from-shot` starts it: the era, then the region or the globe.
        commands.insert_resource(ShotRestore::new(pose.clone()));
    } else if !shot.mode.uses_shot_tour() {
        let request = launch_request(&shot.region);
        next.time.set(request.snapshot, TimeChangeCause::Capture);
        next.requests.write(request);
    }
    info!(
        shot = batch.current + 1,
        total = batch.shots.len(),
        prefix = shot.prefix,
        "region tour batch: starting the shot"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::region::grid::{Field, RegionGrid, RegionSpec};

    fn timing_app(agl_m: f32, ground: f32) -> App {
        let request = launch_request(&parse_region("0,0,0").unwrap());
        let spec = RegionSpec::new(request.era_dir, request.snapshot, 0);
        let mut field = Field::dry(2, 1000.0, vec![ground; 4], vec![[0; 4]; 4]);
        if ground < 0.0 {
            // Below sea level, the sea: its texels' water stands at 0, as generated.
            field.water_level_m_mut().fill(0.0);
        }
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<RegionEntered>()
            .add_message::<FlyBumped>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<GlobeTime>()
            .init_resource::<FlyState>()
            .init_resource::<LastShot>()
            .init_resource::<FlyPose>()
            .insert_resource(Navigation {
                phase: NavPhase::Flying,
                ..default()
            })
            .insert_resource(State::new(RegionState::InRegion))
            .insert_resource(ActiveRegion {
                frame: spec.frame(),
                grid: RegionGrid {
                    spec,
                    inner: field.clone(),
                    apron: field,
                    boulders: Vec::new(),
                }
                .into(),
            })
            .insert_resource(Tour {
                out: PathBuf::new(),
                prefix: "test".into(),
                size: (800, 600),
                target: None,
                mode: Mode::Time,
                requested: request,
                agl_m,
                later_s: None,
                burst: 0,
                drift_m: None,
                heading_deg: None,
                at_m: [0.0; 2],
                require_water: false,
                pitch_deg: None,
                drifted: false,
                shot_at: 0.0,
                step: Step::Timing,
                changing: false,
                shot_taken: false,
                since: 0.0,
                frames: 0,
                left_generating: false,
                frame_ms: Vec::new(),
                gpu_ms: Vec::new(),
                patches: Vec::new(),
                camera_agl_m: 0.0,
                noise_label: String::new(),
                noise_reduction: 0.0,
                noise_tally: NoiseTally::default(),
                scale_label: String::new(),
                scale_now: 1.0,
                scale_tally: ScaleTally::default(),
                pin: None,
                offscreen: false,
                skim_time: false,
                skim_trunk: None,
                skim_shots: 0,
                bumps: 0,
                low: None,
                low_frame: 0,
                low_shots: (6.0, 15.0),
                low_shot_n: 0,
                low_trees_placed: 0,
                batch: false,
                started: 0.0,
                failed: false,
            })
            .init_resource::<Drive>()
            .add_systems(Update, tour);
        app
    }

    fn line(text: &str) -> Vec<String> {
        split_line(text).unwrap()
    }

    #[test]
    fn batch_lines_split_on_blanks_keep_quoted_blanks_and_drop_comments() {
        assert_eq!(
            line("out 800x600  1,2,0 p shaded 300 # a comment"),
            ["out", "800x600", "1,2,0", "p", "shaded", "300"]
        );
        assert_eq!(
            line(r#"--from-shot "/Users/a/Pictures/Time Fly/x.json" 'my out'"#),
            ["--from-shot", "/Users/a/Pictures/Time Fly/x.json", "my out"]
        );
        assert_eq!(line("a#b"), ["a#b"]);
        assert_eq!(line(r#"a "" b"#), ["a", "", "b"]);
        assert!(line("   # only a comment").is_empty());
        assert!(line("").is_empty());
        assert!(split_line(r#"out "unclosed"#).is_err());
    }

    #[test]
    fn an_airship_is_named_by_its_id_or_left_to_the_region_and_a_balloon_is_the_nearest() {
        let parse = |arg: &str| AloftFollow::parse(arg).unwrap();
        let near = parse("--airship=120").unwrap();
        assert_eq!((near.azimuth_deg, near.craft), (60.0, Craft::Airship(None)));
        let named = parse("--airship=90,-30,graf-zeppelin").unwrap();
        assert_eq!((named.distance_m, named.azimuth_deg), (90.0, -30.0));
        assert_eq!(named.craft, Craft::Airship(Some("graf-zeppelin".into())));
        let balloon = parse("--balloon=40,90").unwrap();
        assert_eq!((balloon.azimuth_deg, balloon.craft), (90.0, Craft::Balloon));
        let jet = parse("--warplane=40,20,blue-angels").unwrap();
        assert_eq!(jet.craft, Craft::Warplane(Some("blue-angels".into())));
        let bus = parse("--bus=25").unwrap();
        assert_eq!((bus.azimuth_deg, bus.craft), (60.0, Craft::Bus(None)));
        let car = parse("--car=9,150").unwrap();
        assert_eq!((car.azimuth_deg, car.craft), (150.0, Craft::Car(None)));
        let rider = parse("--cyclist=4").unwrap();
        assert_eq!(rider.craft, Craft::Cyclist(None));
        let tank = parse("--tank=20,-60,kubinka").unwrap();
        assert_eq!(tank.craft, Craft::Tank(Some("kubinka".into())));
        let truck = parse("--truck=30,-70,2").unwrap();
        assert_eq!(truck.craft, Craft::Truck(None, Some(2)));
        let farm = parse("--farm=12,-40,combine").unwrap();
        assert_eq!(farm.craft, Craft::Farm(None, OnField::Combine));
        let any = parse("--farm=12").unwrap();
        assert_eq!(any.craft, Craft::Farm(None, OnField::Any));
        let mill = parse("--wind=40,20,smock").unwrap();
        assert_eq!(mill.craft, Craft::Wind(None, Some("smock".into())));
        for bad in [
            "--wind=30,40,smock,2",
            "--farm=30,40,cow",
            "--truck=30,40,red",
            "--bus=25,40,11",
            "--airship=",
            "--airship=0",
            "--airship=80,x",
            "--airship=80,90,a,b",
            "--balloon=40,90,a",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        assert_eq!(AloftFollow::parse("--boat=40"), None);
    }

    #[test]
    fn a_camp_is_looked_for_in_the_shots_own_region() {
        let spec =
            |flag: &str| parse_batch(&format!("out 800x600 -2,34,300000 a shaded {flag}"), &[]);
        let camp = |flag: &str| spec(flag).unwrap()[0].1.camp_follow.clone().unwrap();
        let near = camp("--camp=80");
        assert_eq!((near.distance_m, near.azimuth_deg), (80.0, 180.0));
        assert_eq!(near.region.snapshot, YearsBp(300_000.0));
        assert_eq!(camp("--camp=40,90").azimuth_deg, 90.0);
        assert!(near.camp && !camp("--village=60").camp);
        for bad in ["--camp=", "--camp=0", "--camp=80,x", "--camp=80,90,1"] {
            assert!(spec(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_plant_is_found_by_its_kind() {
        let spec = |flag: &str| parse_batch(&format!("out 800x600 5,117,0 a shaded {flag}"), &[]);
        let plant = |flag: &str| spec(flag).unwrap()[0].1.plant_view.unwrap();
        let giant = plant("--plant=ButtressTree,20");
        assert_eq!(giant.kind, PlantKind::ButtressTree);
        assert_eq!(
            (giant.distance_m, giant.azimuth_deg, giant.nth),
            (20.0, 180.0, 0)
        );
        let third = plant("--plant=Mushroom,0.5,90,2");
        assert_eq!(
            (third.distance_m, third.azimuth_deg, third.nth),
            (0.5, 90.0, 2)
        );
        for bad in [
            "--plant=",
            "--plant=Tree,3",
            "--plant=Palm",
            "--plant=Palm,0",
            "--plant=Palm,3,x",
        ] {
            assert!(spec(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_home_is_entered_by_its_room() {
        let spec = |flag: &str| parse_batch(&format!("out 800x600 48,2,0 a shaded {flag}"), &[]);
        let home = |flag: &str| spec(flag).unwrap()[0].1.home.clone().unwrap();
        let bath = home("--home=bath");
        assert_eq!((bath.what, bath.nth), (HomeSight::Room(Role::Bath), 0));
        let doors = home("--home=half-doors,1");
        assert_eq!((doors.what, doors.nth), (HomeSight::HalfDoors, 1));
        assert_eq!(home("--home=sign").what, HomeSight::Sign);
        let glass = home("--home=mirror,2");
        assert_eq!((glass.what, glass.nth), (HomeSight::Mirror, 2));
        assert_eq!(home("--home=shop,3").what, HomeSight::Shop(None));
        let baker = home("--home=baker");
        assert_eq!(baker.what, HomeSight::Shop(Some(Trade::Baker)));
        let cook = home("--home=cook,1");
        assert_eq!((cook.what, cook.nth), (HomeSight::Person(AtHome::Cook), 1));
        for bad in ["--home=", "--home=attic", "--home=bed,x"] {
            assert!(spec(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_flock_is_looked_for_by_its_bird() {
        let spec =
            |flag: &str| parse_batch(&format!("out 800x600 40.7,-74,0 a shaded {flag}"), &[]);
        let flock = |flag: &str| {
            let follow = spec(flag).unwrap()[0].1.flock_follow.clone().unwrap();
            (follow.distance_m, follow.azimuth_deg, follow.quarry)
        };
        assert_eq!(flock("--flock=3"), (3.0, 50.0, Quarry::Flock(None)));
        let crows = (4.0, 90.0, Quarry::Flock(Some(WireBird::HouseCrow)));
        assert_eq!(flock("--flock=4,90,HouseCrow"), crows);
        let second = (3.0, 25.0, Quarry::Dumpster(1));
        assert_eq!(flock("--dumpster=3,25,1"), second);
        let rose = (6.0, 25.0, Quarry::Climber(0));
        assert_eq!(flock("--climber=6"), rose);
        let third = (5.0, 40.0, Quarry::Kiosk(2));
        assert_eq!(flock("--kiosk=5,40,2"), third);
        let plug = (2.0, 25.0, Quarry::Hydrant(1));
        assert_eq!(flock("--hydrant=2,25,1"), plug);
        let first = (3.0, 25.0, Quarry::Transformer(0));
        assert_eq!(flock("--transformer=3"), first);
        let second = (3.0, 30.0, Quarry::Person(1));
        assert_eq!(flock("--person=3,30,1"), second);
        let landing = (2.0, 90.0, Quarry::Squirrel(0, 0.2));
        assert_eq!(flock("--squirrel=2,90,0,0.2"), landing);
        let hens = Quarry::Ducks(Flotilla::WithDucklings, 12.5);
        assert_eq!(flock("--duck=2,40,Ducklings,12.5"), (2.0, 40.0, hens));
        let mallards = Quarry::Ducks(Flotilla::Of(Duck::Mallard), 0.0);
        assert_eq!(flock("--duck=2,40,Mallard"), (2.0, 40.0, mallards));
        let pod = (9.0, 60.0, Quarry::Hippos(1, 20.0));
        assert_eq!(flock("--hippo=9,60,1,20"), pod);
        let troop = (4.0, 80.0, Quarry::Monkeys(0, 0.4));
        assert_eq!(flock("--monkey=4,80,0,0.4"), troop);
        for bad in [
            "--hippo=x",
            "--duck=2,40,Goose",
            "--dumpster=3,0,-1",
            "--squirrel=x",
            "--squirrel=2,0,0,0,0",
        ] {
            assert!(spec(bad).is_err(), "{bad}");
        }
        for bad in ["--flock=", "--flock=0", "--flock=3,x", "--flock=3,90,Dodo"] {
            assert!(spec(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_batch_reads_each_line_as_a_command_line() {
        let text = "\
# the Taj from two heights
out 800x600 27.175,78.042,0 taj-high high 1500 --heading=200 --require-water

out 800x600 27.175,78.042,0 taj-low shaded 200 --eye-agl=40 --pitch=-10
";
        let shots = parse_batch(text, &[]).unwrap();
        assert_eq!(shots.iter().map(|(n, _)| *n).collect::<Vec<_>>(), [2, 4]);
        let (_, high) = &shots[0];
        assert_eq!(high.mode, Mode::High);
        assert_eq!(high.prefix, "taj-high");
        assert_eq!(high.agl_m, 1500.0);
        assert_eq!(high.heading_deg, Some(200.0));
        assert!(high.require_water);
        assert_eq!(high.settings.size, (800, 600));
        let (_, low) = &shots[1];
        assert_eq!(low.mode, Mode::Shaded);
        assert_eq!(low.eye_agl.map(|e| e.0), Some(40.0));
        assert_eq!(low.pitch_deg, Some(-10.0));
        assert_eq!(low.heading_deg, None);
        assert_eq!(low.at_m, [0.0; 2]);
        let field =
            |flag: &str| parse_batch(&format!("out 800x600 48,34,0 a shaded 5 {flag}"), &[]);
        assert_eq!(field("--at=190,-135").unwrap()[0].1.at_m, [190.0, -135.0]);
        assert!(field("--at=190").is_err() && field("--at=1,x").is_err());
        assert!(!low.settings.show_window);
        // Only the high mode goes under the ground, into a mine.
        let mine = |mode: &str| parse_batch(&format!("out 800x600 5,-74,0 mine {mode} -60\n"), &[]);
        assert_eq!(mine("high").unwrap()[0].1.agl_m, -60.0);
        assert!(mine("shaded").is_err());
        // The batch command line's own flags go to every line.
        assert!(!low.settings.game_cache);
        let both = parse_batch(text, &BATCH_FLAGS.map(String::from)).unwrap();
        assert!(
            both.iter()
                .all(|(_, s)| s.settings.show_window && s.settings.game_cache)
        );
        assert!(parse_batch("--game-cache out 800x600 1,2,0 a shaded\n", &[]).is_err());
    }

    #[test]
    fn a_shot_waits_for_its_downloads_and_longer_after_a_failure_but_not_for_ever() {
        let mut files = FilesIn::default();
        files.note(false, 0, 10.0);
        assert!(files.ready(10.0, 10.0), "no download, no wait");
        files.note(true, 0, 12.0);
        assert!(!files.ready(10.0, 12.0 + FILES_QUIET_SECS - 0.1));
        assert!(files.ready(10.0, 12.0 + FILES_QUIET_SECS));
        files.note(false, 1, 20.0);
        assert!(!files.ready(10.0, 20.0 + FILES_RETRY_SECS - 0.1));
        // The same failure is not waited out twice.
        files.note(false, 1, 40.0);
        assert!(files.ready(10.0, 40.0));
        let late = 10.0 + SETTLE_SECS + FILES_WAIT_SECS;
        files.note(true, 1, late);
        assert!(!files.ready(11.0, late) && files.ready(10.0, late));
    }

    #[test]
    fn the_beside_flag_reads_an_animal_and_a_distance() {
        let take = |flag: &str| take_beside_flag(&mut vec!["out".to_owned(), flag.to_owned()]);
        let want = Beside {
            animal: "SeaTurtle".into(),
            away_m: 2.5,
        };
        assert_eq!(take("--beside=SeaTurtle,2.5"), Ok(Some(want)));
        assert_eq!(take("--under=3"), Ok(None));
        for bad in ["--beside=SeaTurtle", "--beside=Crab,x", "--beside=Crab,0"] {
            assert!(take(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_under_flag_reads_its_depth_and_froth() {
        let take = |arg: &str| {
            let mut argv = vec!["out".to_string(), arg.to_string()];
            take_under_flag(&mut argv).map(|v| v.map(|v| (v.depth_m, v.froth_s)))
        };
        assert_eq!(take("--under=6"), Ok(Some((6.0, None))));
        assert_eq!(take("--under=6,0.3"), Ok(Some((6.0, Some(0.3)))));
        assert_eq!(take("--under=-9"), Ok(Some((-9.0, None))));
        for bad in [
            "--under=",
            "--under=0",
            "--under=-1,0.3",
            "--under=2,x",
            "--under=1,2,3",
        ] {
            assert!(take(bad).is_err(), "{bad}");
        }
        assert_eq!(take_under_flag(&mut vec!["out".into()]), Ok(None));
    }

    #[test]
    fn the_stream_flag_reads_its_height_width_and_rapids() {
        let take = |flag: &str| {
            let mut argv = vec!["out".to_string(), flag.into()];
            let view = take_stream_flag(&mut argv);
            assert_eq!(argv, ["out"]);
            view.map(|v| v.map(|v| (v.agl_m, v.half_width_m, v.rapids)))
        };
        assert_eq!(take("--stream=2"), Ok(Some((2.0, 15.0, false))));
        assert_eq!(take("--stream=1.5,6"), Ok(Some((1.5, 6.0, false))));
        assert_eq!(take("--stream=3,40,rapids"), Ok(Some((3.0, 40.0, true))));
        for bad in [
            "--stream=",
            "--stream=-1",
            "--stream=2,x",
            "--stream=2,6,falls",
            "--stream=2,6,rapids,1",
        ] {
            assert!(take(bad).is_err(), "{bad}");
        }
        assert_eq!(take_stream_flag(&mut vec!["out".into()]), Ok(None));
    }

    #[test]
    fn a_batch_shares_its_window_and_scene_flags_and_runs_no_lone_modes() {
        let err = |text: &str| parse_batch(text, &[]).err().unwrap();
        assert!(err("").contains("no shots"));
        assert!(err("# nothing\n\n").contains("no shots"));
        let size = err("out 800x600 1,2,0 a shaded\nout 640x480 1,2,0 b shaded\n");
        assert!(size.starts_with("line 2:"), "{size}");
        let night = err("out 800x600 1,2,0 a shaded\n--night out 800x600 1,2,0 b shaded\n");
        assert!(night.starts_with("line 2:"), "{night}");
        for lone in ["time", "cloudtime", "dive", "divekey", "hop", "hop1"] {
            let e = err(&format!(
                "out 800x600 1,2,0 a shaded\nout 800x600 1,2,0 b {lone}\n"
            ));
            assert!(
                e.starts_with("line 2:") && e.contains("alone"),
                "{lone}: {e}"
            );
        }
        let bad = err("out 800x600 1,2,0 a shaded --heading=north\n");
        assert!(bad.starts_with("line 1: bad \"--heading=north\""), "{bad}");
        let unknown = err("out 800x600 1,2,0 a shaded --hedding=10\n");
        assert!(
            unknown.contains("unknown flag \"--hedding=10\""),
            "{unknown}"
        );
        // The scene flags may sit anywhere on a line, as on the command line.
        let ok = "--night out 800x600 1,2,0 a shaded\nout 800x600 --night 1,2,0 b high 900\n";
        assert_eq!(parse_batch(ok, &[]).unwrap().len(), 2);
    }

    #[test]
    fn the_batch_flag_takes_its_path_from_anywhere() {
        let mut argv: Vec<String> = ["--show-window", "--batch", "shots.txt"]
            .map(String::from)
            .into();
        assert_eq!(
            take_batch_flag(&mut argv),
            Ok(Some(PathBuf::from("shots.txt")))
        );
        assert_eq!(argv, ["--show-window"]);
        let mut eq: Vec<String> = vec!["--batch=a b.txt".into()];
        assert_eq!(take_batch_flag(&mut eq), Ok(Some(PathBuf::from("a b.txt"))));
        let mut none: Vec<String> = vec!["out".into()];
        assert_eq!(take_batch_flag(&mut none), Ok(None));
        for bad in [&["--batch"][..], &["--batch="][..]] {
            let mut argv: Vec<String> = bad.iter().map(|a| a.to_string()).collect();
            assert!(take_batch_flag(&mut argv).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_failed_batch_shot_is_done_and_a_lone_run_exits() {
        let mut app = timing_app(400.0, 0.0);
        app.world_mut().resource_mut::<Tour>().batch = true;
        app.add_systems(
            Update,
            |mut tour: ResMut<Tour>, mut exit: MessageWriter<AppExit>| {
                fail(&mut tour, &mut exit);
            },
        );
        app.update();
        let tour = app.world().resource::<Tour>();
        assert!(tour.failed && tour.step == Step::Done);
        assert_eq!(app.should_exit(), None);
    }

    #[test]
    fn the_noise_flag_is_taken_from_anywhere_and_bad_values_are_errors() {
        let mut argv: Vec<String> = ["out", "--noise=simple", "800x600"]
            .map(String::from)
            .into();
        assert_eq!(take_noise_flag(&mut argv), Ok(NoiseMode::Simple));
        assert_eq!(argv, ["out", "800x600"]);
        let mut none: Vec<String> = vec!["out".into()];
        assert_eq!(take_noise_flag(&mut none), Ok(NoiseMode::Adaptive));
        for bad in ["--noise=medium", "--noise", "--noise="] {
            let mut argv: Vec<String> = vec![bad.into()];
            assert!(take_noise_flag(&mut argv).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_noise_report_line_has_the_agreed_shape() {
        let mut tally = NoiseTally::default();
        for r in [0.0, 0.2, 1.0, 1.0] {
            tally.record(r);
        }
        assert_eq!(
            noise_tour_line("cdlod", "adaptive", &tally),
            "region tour noise: cdlod: mode adaptive, simplified 75% of timed frames, mean reduction 0.55, 1 switches"
        );
        assert_eq!(
            noise_shot_note("pinned at 0.37", 0.37),
            "noise pinned at 0.37, reduction 0.37"
        );
    }

    #[test]
    fn the_render_scale_flag_is_taken_from_anywhere_and_bad_values_are_errors() {
        let mut argv: Vec<String> = ["out", "--render-scale=0.75", "800x600"]
            .map(String::from)
            .into();
        assert_eq!(
            take_render_scale_flag(&mut argv).map(|s| s.map(RenderScaleArg::get)),
            Ok(Some(0.75))
        );
        assert_eq!(argv, ["out", "800x600"]);
        let mut none: Vec<String> = vec!["out".into()];
        assert_eq!(take_render_scale_flag(&mut none), Ok(None));
        for bad in ["--render-scale=0.1", "--render-scale", "--render-scale=x"] {
            let mut argv: Vec<String> = vec![bad.into()];
            assert!(take_render_scale_flag(&mut argv).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_scale_report_line_has_the_agreed_shape() {
        let mut tally = ScaleTally::default();
        for s in [1.0, 0.8, 0.75, 0.75] {
            tally.record(s);
        }
        assert_eq!(
            scale_tour_line("amazon", "dynamic", &tally),
            "region tour scale: amazon: mode dynamic, over timed frames min 0.75, median 0.75, max 1.00, 2 switches"
        );
        assert_eq!(
            scale_shot_note("pinned at 0.75", 0.75),
            "render scale pinned at 0.75, 0.75"
        );
    }

    #[test]
    fn timed_scales_are_tallied_and_other_steps_only_update_the_state() {
        let mut app = timing_app(400.0, 0.0);
        app.insert_resource(RenderScale::new(Some(0.6)))
            .add_systems(Update, record_scale);
        app.update();
        app.update();
        let tour = app.world().resource::<Tour>();
        assert_eq!(
            (tour.scale_label.as_str(), tour.scale_now),
            ("pinned at 0.60", 0.6)
        );
        assert_eq!(tour.scale_tally.frames(), 2);
        app.world_mut().resource_mut::<Tour>().step = Step::Settle;
        app.update();
        assert_eq!(app.world().resource::<Tour>().scale_tally.frames(), 2);
    }

    #[test]
    fn timed_frames_are_tallied_and_other_steps_only_update_the_state() {
        let mut app = timing_app(400.0, 0.0);
        app.insert_resource(NoiseQuality::new(NoiseMode::Simple))
            .add_systems(Update, record_noise);
        app.update();
        app.update();
        let tour = app.world().resource::<Tour>();
        assert_eq!(tour.noise_label, "simple (pinned)");
        assert_eq!(tour.noise_tally.frames(), 2);
        assert_eq!(tour.noise_tally.simplified_percent(), 100.0);
        app.world_mut().resource_mut::<Tour>().step = Step::Settle;
        app.update();
        assert_eq!(app.world().resource::<Tour>().noise_tally.frames(), 2);
    }

    #[test]
    fn interrupted_timing_exits_before_recording_another_sample() {
        let interruptions: [fn(&mut App); 5] = [
            |app| app.world_mut().resource_mut::<Navigation>().phase = NavPhase::Globe,
            |app| {
                app.world_mut().remove_resource::<ActiveRegion>();
            },
            |app| {
                app.insert_resource(State::new(RegionState::Generating));
            },
            |app| {
                let mut region = app.world_mut().resource_mut::<ActiveRegion>();
                std::sync::Arc::make_mut(&mut region.grid).spec.center =
                    launch_request(&parse_region("10,20,0").unwrap()).era_dir;
            },
            |app| {
                let mut region = app.world_mut().resource_mut::<ActiveRegion>();
                std::sync::Arc::make_mut(&mut region.grid).spec.snapshot =
                    launch_request(&parse_region("0,0,1000").unwrap()).snapshot;
            },
        ];
        for interrupt in interruptions {
            let mut app = timing_app(400.0, 0.0);
            app.update();
            assert_eq!(app.world().resource::<Tour>().frame_ms.len(), 1);
            interrupt(&mut app);
            app.update();
            assert_eq!(app.should_exit(), Some(AppExit::error()));
            assert_eq!(app.world().resource::<Tour>().frame_ms.len(), 1);
        }
    }

    #[test]
    fn requested_height_must_be_renderable_at_the_region_centre() {
        for (agl, ground, expected_y) in [
            (0.2, 0.0, None),
            (299_001.0, 1000.0, None),
            (299_000.0, 1000.0, Some(CAMERA_CEILING_M)),
            (FLY_CLEARANCE_M, -500.0, Some(FLY_CLEARANCE_M)),
        ] {
            let mut app = timing_app(agl, ground);
            app.update();
            if let Some(y) = expected_y {
                assert_eq!(app.should_exit(), None);
                assert_eq!(app.world().resource::<FlyState>().pos_m.y, f64::from(y));
            } else {
                assert_eq!(app.should_exit(), Some(AppExit::error()));
                assert!(app.world().resource::<Tour>().frame_ms.is_empty());
            }
        }
    }
}
