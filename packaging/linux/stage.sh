#!/usr/bin/env bash
# Builds the install tree shared by the .deb and the Flatpak:
#
#   lib/time-fly/time-fly                    the game binary
#   lib/time-fly/assets/data/globe/...       baked globe data (bake.log and other files left out)
#   lib/time-fly/assets/data/tiles/...       baked region tiles: manifest, overview, listed tiles
#   lib/time-fly/assets/data/climate/...     baked past climate: manifest and its 35 grids
#   lib/time-fly/assets/tables/...           external world tables for offline startup
#   lib/time-fly/assets/landuse/...          HYDE land use: manifest and its 27 steps
#   lib/time-fly/assets/sounds/...           recorded sounds and the music's instruments
#   bin/time-fly                             wrapper: exec <dir>/time-fly "$@"
#   share/applications/io.github.adsouza.TimeFly.desktop
#   share/icons/hicolor/scalable/apps/io.github.adsouza.TimeFly.svg
#   share/metainfo/io.github.adsouza.TimeFly.metainfo.xml
#   share/doc/time-fly/{copyright,README,GSHHG-COPYING,GSHHG-COPYING.LESSER}
#
# Bevy's file asset reader resolves `assets/` against the directory of the running executable
# (bevy_asset 0.20 `get_base_path`: BEVY_ASSET_ROOT, else CARGO_MANIFEST_DIR, else
# `current_exe().parent()`), so the binary and `assets/` live together and the wrapper execs the
# real path. The wrapper written here finds the binary relative to itself (`../lib/time-fly`),
# which is right for the Flatpak (/app/bin, /app/lib/time-fly); build-deb.sh writes its own for
# /usr/bin -> /opt/time-fly.
#
# Usage: stage.sh BINARY ASSETS_DIR OUT_DIR    (OUT_DIR must not exist or be empty)
# Requires bash, uv, Python 3 and coreutils-style tools (checked on macOS too).
set -euo pipefail

APP_ID=io.github.adsouza.TimeFly
die() { echo "stage.sh: $*" >&2; exit 1; }

[ $# -eq 3 ] || die "usage: stage.sh BINARY ASSETS_DIR OUT_DIR"
binary=$1 assets=$2 out=$3
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
globe="$assets/data/globe"
tiles="$assets/data/tiles"
climate="$assets/data/climate"

[ -f "$binary" ] && [ -x "$binary" ] || die "binary not found or not executable: $binary"
[ -f "$globe/manifest.json" ] || die "no baked data: $globe/manifest.json (run timefly-bake)"
[ -f "$tiles/manifest.json" ] || die "no baked tiles: $tiles/manifest.json (run timefly-bake tiles)"
[ -f "$climate/manifest.json" ] || die "no baked climate: $climate/manifest.json (run timefly-bake climate)"
[ -f "$assets/credits.txt" ] || die "missing $assets/credits.txt"
if [ -e "$out" ] && [ -n "$(ls -A "$out")" ]; then die "output directory is not empty: $out"; fi

lib="$out/lib/time-fly"
mkdir -p "$lib/assets/data/globe/frames" "$lib/assets/data/tiles" "$out/bin" \
  "$out/share/applications" "$out/share/icons/hicolor/scalable/apps" \
  "$out/share/metainfo" "$out/share/doc/time-fly"

install -m 0755 "$binary" "$lib/time-fly"

# Runtime assets, by allowlist: what the game loads (`data.rs`: the manifest, the frames it
# lists, the plate footprints and rotations). Shaders and credits.txt are compiled into the
# binary; bake.log is a build log.
n_frames=$(python3 - "$globe" "$lib/assets/data/globe" <<'PYTHON'
import json
from pathlib import Path
import re
import shutil
import sys

source, dest = map(Path, sys.argv[1:])
manifest = (source / "manifest.json").read_bytes()
data = json.loads(manifest)
frames = {f["file"] for f in data["frames"]}
if not frames:
    sys.exit("manifest has no frames")
# Accept both numbered legacy assets and content-addressed bakes.
digest = r"(?:\.[0-9a-f]{64})?"


def copy(name, pattern):
    if not re.fullmatch(pattern, name):
        sys.exit(f"invalid manifest asset name {name!r}")
    shutil.copyfile(source / name, dest / name)
    (dest / name).chmod(0o644)


copy(data["footprints"], "plates" + digest + r"\.tfplates")
copy(data["rotations"], "rotations" + digest + r"\.tfrot")
for frame in frames:
    copy(frame, r"frames/f[0-9]+" + digest + r"\.tfgrid")
(dest / "manifest.json").write_bytes(manifest)
print(len(frames))
PYTHON
)

# Region tiles, by the same allowlist rule: the tile manifest, the overview and every tile it
# lists (`region/tiles.rs`), each checked against the manifest's size. bake.log is left out.
n_tiles=$(python3 "$root/packaging/stage_tiles.py" "$tiles" "$lib/assets/data/tiles")

# Past climate (`hydro/climate.rs`): the manifest and every grid it lists, size- and
# SHA-256-checked, and all 35 of them; without them the game runs on the zonal climate.
# bake.log is left out.
n_climate=$(python3 "$root/packaging/stage_climate.py" "$climate" "$lib/assets/data/climate")

# Land use (`landuse.rs`): HYDE 3.3's baked steps, committed in assets/landuse (CI can't download
# HYDE, ruling R21): the manifest and every step it lists, size- and SHA-256-checked; without
# them every region stays natural.
n_landuse=$(python3 "$root/packaging/stage_landuse.py" "$assets/landuse" "$lib/assets/landuse")

# Stage the same required set that the browser loads. The slim variant omits it.
python3 "$root/packaging/stage_tables.py" "$root/data" "$lib/assets/tables"

# The game loads numbered road and survey bundles using its external indexes.
python3 "$root/packaging/fetch_osm_history.py" --check "$assets"
python3 "$root/packaging/fetch_modern.py" --check "$assets"
python3 "$root/packaging/fetch_historical.py" --check "$assets"
mkdir -p "$lib/assets/modern-roads"
cp "$assets"/modern-roads/*.rds "$lib/assets/modern-roads/"
cp "$root/data/roads/modern/audit.json" "$root/data/roads/modern/tiles.json" "$lib/assets/modern-roads/"
mkdir -p "$lib/assets/modern-streets"
cp "$assets"/modern-streets/*.sds "$lib/assets/modern-streets/"
mkdir -p "$lib/assets/modern-golf"
cp "$assets"/modern-golf/*.glf "$lib/assets/modern-golf/"
mkdir -p "$lib/assets/modern-power"
cp "$assets"/modern-power/*.pwl "$lib/assets/modern-power/"
mkdir -p "$lib/assets/modern-buildings"
cp "$assets"/modern-buildings/*.ohb "$root/data/buildings/modern/audit.json" "$lib/assets/modern-buildings/"
for layer in roads buildings; do
  mkdir -p "$lib/assets/osm-$layer"
  cp "$assets/osm-$layer/"* "$root/data/osm/history/$layer/audit.json" "$lib/assets/osm-$layer/"
done
mkdir -p "$lib/assets/historical-roads"
cp "$assets"/historical-roads/*.rds "$lib/assets/historical-roads/"
cp "$root/data/roads/historical/audit.json" "$root/data/roads/historical/sources.jsonl.gz" "$lib/assets/historical-roads/"
mkdir -p "$lib/assets/ohm-political"
cp "$assets"/ohm-political/* "$lib/assets/ohm-political/"
cp "$root"/data/culture/political/{features.jsonl.gz,credits.jsonl.gz,audit.json} "$lib/assets/ohm-political/"
mkdir -p "$lib/assets/today-districts"
cp "$assets"/today-districts/*.tdp "$root/data/culture/districts/audit.json" "$lib/assets/today-districts/"
mkdir -p "$lib/assets/ohm-landuse"
cp "$root"/data/landuse/ohm/{sources.jsonl.gz,members.jsonl.gz,skipped.jsonl.gz,audit.json} "$lib/assets/ohm-landuse/"
mkdir -p "$lib/assets/ohm-waterways"
cp "$root"/data/hydrology/ohm/{sources.jsonl.gz,members.jsonl.gz,audit.json} "$lib/assets/ohm-waterways/"
mkdir -p "$lib/assets/modern-piers"
cp "$assets"/modern-piers/*.ohb "$root"/data/industry/modern/{audit.json,sources.jsonl.gz} "$lib/assets/modern-piers/"
mkdir -p "$lib/assets/ohm-industry"
cp "$assets"/ohm-industry/*.ohb "$root"/data/industry/ohm/*json* "$lib/assets/ohm-industry/"
mkdir -p "$lib/assets/ohm-buildings"
cp "$assets"/ohm-buildings/*.ohb "$lib/assets/ohm-buildings/"
cp "$root"/data/landmarks/ohm/*json* "$lib/assets/ohm-buildings/"
python3 "$root/packaging/check_survey_bundles.py" "$lib/assets"

uv run --script "$root/packaging/stage_railways.py" "$assets/railways" "$lib/assets/railways"

# The Great Wall's course (`landmarks/wall_scene.rs`), a separate ODbL database.
mkdir -p "$lib/assets/landmarks"
install -m 0644 "$assets/landmarks/great_wall.tfl" "$lib/assets/landmarks/"
# The canal courses are compiled in; the separate ODbL database ships beside them.
install -m 0644 "$assets/landmarks/canals.tfc2" "$lib/assets/landmarks/"
# The Sistine Chapel's frescoes and the Guggenheim's parodies (`landmarks/paintings.rs`).
mkdir -p "$lib/assets/landmarks/paintings"
cp "$assets"/landmarks/paintings/*.jpg "$lib/assets/landmarks/paintings/"
# The recorded sounds and the instruments of the music (`audio/`): every file in the ledger.
n_sounds=$(python3 "$root/packaging/stage_sounds.py" "$root/data/sounds/manifest.json" \
  "$assets/sounds" "$lib/assets/sounds")

cat >"$out/bin/time-fly" <<'WRAPPER'
#!/bin/sh
# Runs Time Fly from its install directory, where Bevy finds assets/ beside the binary.
here=$(dirname "$(readlink -f "$0")")
exec "$here/../lib/time-fly/time-fly" "$@"
WRAPPER
chmod 0755 "$out/bin/time-fly"

install -m 0644 "$here/$APP_ID.desktop" "$out/share/applications/$APP_ID.desktop"
install -m 0644 "$here/$APP_ID.svg" "$out/share/icons/hicolor/scalable/apps/$APP_ID.svg"
install -m 0644 "$here/$APP_ID.metainfo.xml" "$out/share/metainfo/$APP_ID.metainfo.xml"

doc="$out/share/doc/time-fly"
{
  cat <<'HEAD'
Time Fly
Source: https://github.com/adsouza/time-fly

Copyright 2026 Antonio D'souza <275832+adsouza@users.noreply.github.com>
License: AGPL-3.0-or-later

The game is free software: you can redistribute it and/or modify it under the terms of the
GNU Affero General Public License as published by the Free Software Foundation, either
version 3 of the License, or (at your option) any later version (full text at the end of
this file).

The baked globe data in assets/data/globe, the region tiles in assets/data/tiles, the past
climate in assets/data/climate and the land use in assets/landuse are derived from the datasets credited below. Each is redistributed in baked form only, under the
terms stated with it; the original files are not included. Provenance, checksums and licence notes: data/README.md in the source.

================================================================================
HEAD
  cat "$assets/credits.txt"
  printf '\n================================================================================\n'
  printf 'GNU AFFERO GENERAL PUBLIC LICENSE, version 3\n\n'
  cat "$root/LICENSE"
} >"$doc/copyright"
chmod 0644 "$doc/copyright"
install -m 0644 "$root"/crates/timefly/fonts/{OFL-Unifont.txt,OFL-Noto.txt,LICENSE-HanaMin.txt} "$doc/"
install -m 644 "$root/data/hydrology/attribution/gshhg/COPYING" "$doc/GSHHG-COPYING"
install -m 644 "$root/data/hydrology/attribution/gshhg/COPYING.LESSER" "$doc/GSHHG-COPYING.LESSER"

cat >"$doc/README" <<'README'
Time Fly: Earth through deep time, from 540 million years ago to the present.

RUN
  Debian package:   time-fly            (or Time Fly in the application menu)
  Flatpak:          flatpak run io.github.adsouza.TimeFly
  Force Vulkan:     WGPU_BACKEND=vulkan time-fly
                    flatpak run --env=WGPU_BACKEND=vulkan io.github.adsouza.TimeFly
  Scrub benchmark:  time-fly --scrub-bench --target-fps 60 --window 2560x1440
  Region benchmark: time-fly --region-bench --target-fps 60 --window 2560x1440
                    (a benchmark stops at its first failed gate; add --keep-going to run on)
  Crash probe:      time-fly --diagnostics-probe=panic   (then launch normally)

  Flight: W A S D move, drag to look, Space / E climb, Ctrl / Q descend, Shift boosts.
  On the globe, fly over a place and descend below 1,200 km to enter its region. Scrolling
  up descends and scrolling down climbs. In a region, Backspace returns to the globe.
  Time: [ steps older and ] steps younger. Esc opens the credits.

LOGS
  Each run writes a session directory with its log:
  Debian package:   ~/.local/state/time-fly/logs/   ($XDG_STATE_HOME/time-fly/logs if set)
  Flatpak:          ~/.var/app/io.github.adsouza.TimeFly/.local/state/time-fly/logs/
  After a crash, the next launch shows a notice with the log's location and a Show log button.

FILES
  Debian package:   /opt/time-fly (binary and assets), /usr/bin/time-fly (launcher)
  Flatpak:          /app/lib/time-fly inside the sandbox

Licences and data citations: copyright (this directory).
README
chmod 0644 "$doc/README"

echo "stage.sh: staged $(basename "$binary") with $n_frames frames, $n_tiles tiles, $n_climate climate grids, $n_landuse land-use steps and $n_sounds sounds into $out"
