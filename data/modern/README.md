# Modern surveys

[Time Fly Data](https://github.com/adsouza/time-fly-data/tree/0350a692c4d1c6ed76bd6ec66342cab7d4edd496/sources/modern) distributes the [buildings](../buildings/modern/), [streets](../roads/modern/) and [piers](../README.md#modern-waterfront-piers) for 225 survey windows. The game keeps the spatial indexes and the road coverage mask locally. [revision.txt](revision.txt) selects one immutable data commit for the three layers, independent of [dated OSM](../osm/history/) and [OpenHistoricalMap](../historical/). [packs.json](packs.json) lists the byte count and SHA-256 digest of each pack.

The 225 windows comprise 109 flight approaches and 116 [additional districts](../buildings/modern/districts.json). Of those districts, 92 cover 3 km × 3 km and the newest 24 cover 10 km × 10 km. [The 24-district expansion](https://github.com/adsouza/time-fly/pull/532) increased modern pack size from 114.27 MB to 118.78 MB. That 4.51 MB increase covered the initial 3 km squares. [Widening the same 24 districts](https://github.com/adsouza/time-fly-data/pull/4) adds 24.72 MB to the subsequent 119.14 MB snapshot, bringing the total to 143.86 MB. The [storage table](../README.md#survey-storage) gives the full size of each collection.

The browser requests nearby geometry from that commit. Desktop builds use installed files first, then the verified cache, then the same commit when online. The full Linux package includes every pack. The slim package keeps modern streets and piers locally and downloads buildings as needed.

## Offline use and testing

Run these commands from the game checkout. The fetch requires Git and replaces the numbered modern packs after verifying all three layers. Refresh local copies when the revision changes. Preserve any unpublished local bakes before fetching.

```sh
python3 packaging/fetch_modern.py crates/timefly/assets
python3 packaging/fetch_modern.py --check crates/timefly/assets
```

The [cross-layer survey tests](../README.md#survey-tests) also need OpenHistoricalMap packs and polygon shards. Fetch those inputs before the tests. Skip the modern fetch if you are checking unpublished modern packs.

## Updating the data

1. Start with all three modern layers installed. Rebuild the affected layers. Fit buildings against the final street packs. Update the indexes, audits, coverage and source records in this checkout.
2. Check the bundles and regenerate the manifest with `python3 packaging/fetch_modern.py crates/timefly/assets --write-pins`.
3. Publish the numbered packs in `modern-buildings/`, `modern-roads/` and `modern-piers/` in the data repository. Include the manifest, source records and updated attribution under `sources/modern/`. Keep the revision reachable for older clients.
4. After the data PR merges, set `revision.txt` to the full published commit and update the source link above. Verify a clean fetch before shipping the game indexes and pins together.
