# Time Fly

![A dragonfly arcs over a globe of Pangaea beside the gold rim of a clock.](.github/social-preview.jpg)

Explore the last 540 million years of Earth's history as a dragonfly flying over an interactive 3D globe. Move the time slider to watch continents drift, coastlines shift, and ice sheets retreat, and descend from the globe into a region to fly low over its terrain.

[Play Time Fly in a WebGPU browser](https://adsouza.github.io/time-fly/).

## Keyboard and mouse controls

- `W` / `↑` flies forward and `S` / `↓` flies backward. `A` / `D` fly sideways. Hold `Shift` while flying forward to speed up.
- `←` / `→` turn the dragonfly. With `Shift` held, they fly sideways instead.
- `Space` or `E` climbs. `Q` descends, as does `Option` on a Mac or `Ctrl` in the desktop app on Windows and Linux; in a browser away from a Mac only `Q` descends, since `Ctrl` + `W` closes the tab. Hold `Shift` while descending to descend four times as fast. Descend from the globe to enter a region, or climb from a region to return to the globe.
- Drag with the left mouse button to turn the dragonfly and tilt the camera.
- Over the globe, scroll to descend or climb.
- `[` and `]` step to the next older or younger snapshot in time.
- `Backspace` climbs out of a region back to the globe.
- `Esc` shows or hides the dataset credits.
- `F12`, or the camera button, saves a screenshot with a record of where you are, for bug reports.

## Touchscreen controls

- Drag with one finger to turn the dragonfly and tilt the camera.
- Spread two fingers to fly forward. Pinch them together to fly backward.
- Drag with two fingers to fly sideways, climb (drag up), or descend (drag down). Descend from the globe to enter a region, or climb from a region to return to the globe.
- Double-tap the globe or terrain within the current region to fly toward that spot at boosted speed. Touch the screen again to take over.

## Run from source

Time Fly uses Rust and Bevy. With `rustup` and `uv` installed, run these commands from the repository root to fetch the datasets (about 650 MB), bake the globe, the region tiles and the past climate, and launch the desktop app. The climate bake streams only the parts of its source file it needs, so it downloads about 40 MB more.

```sh
cd tools/bake
uv run --locked timefly-fetch --sources ../../data/sources.json --raw ../../data/raw
uv run --locked timefly-bake --raw ../../data/raw --out ../../crates/timefly/assets/data/globe
uv run --locked timefly-bake tiles --raw ../../data/raw --out ../../crates/timefly/assets/data/tiles
uv run --locked timefly-bake climate --sources ../../data/sources.json --out ../../crates/timefly/assets/data/climate
cd ../..
cargo run --locked -p timefly
```

To run the same build in a WebGPU browser, run the following from the repository root after baking, and open the URL printed in the terminal.

```sh
cargo install --locked wasm-server-runner
cd crates/timefly
cargo run --locked --profile web-release --target wasm32-unknown-unknown -p timefly
```

[data/README.md](data/README.md) describes each dataset and what each bake step writes.

[Architecture](ARCHITECTURE.md) · [Datasets and credits](data/README.md) · [License](LICENSE)
