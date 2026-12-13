# Modern surveys

[Time Fly Data](https://github.com/adsouza/time-fly-data/tree/2f6c9dff486a61bbc6ea06f3d0982d456355e4c4/sources/modern) distributes the [buildings](../buildings/modern/), [streets](../roads/modern/) and [piers](../README.md#modern-waterfront-piers) for 225 survey windows. The game keeps the spatial indexes and the road coverage mask locally. [revision.txt](revision.txt) selects one immutable data commit for the three layers, independent of [historical OSM](../osm/history/). [packs.json](packs.json) lists the byte count and SHA-256 digest of each pack.

The browser requests nearby geometry from that commit. Desktop builds use installed files first, then the verified cache, then the same commit when online. The full Linux package includes every pack. The slim package keeps modern streets and piers locally and downloads buildings as needed.

## Offline use and testing

Run these commands from the game checkout. The fetch requires Git and replaces the numbered modern packs after verifying all three layers. Refresh local copies when the revision changes. Preserve any unpublished local bakes before fetching.

```sh
python3 packaging/fetch_modern.py crates/timefly/assets
python3 packaging/fetch_modern.py --check crates/timefly/assets
python3 packaging/fetch_historical.py crates/timefly/assets
python3 packaging/check_survey_bundles.py crates/timefly/assets --remote-osm
```

## Updating the data

1. Rebuild the affected layers. Fit buildings against the final street packs. Update the indexes, audits, coverage and source records in this checkout.
2. Check the bundles and regenerate the manifest with `python3 packaging/fetch_modern.py crates/timefly/assets --write-pins`.
3. Publish the numbered packs in `modern-buildings/`, `modern-roads/` and `modern-piers/` in the data repository. Include the manifest, source records and updated attribution under `sources/modern/`. Keep the revision reachable for older clients.
4. Set `revision.txt` to the full published commit and update the source link above. Verify a clean fetch before shipping the game indexes and pins together.
