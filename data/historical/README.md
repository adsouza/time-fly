# OpenHistoricalMap surveys

[Time Fly Data](https://github.com/adsouza/time-fly-data/tree/467bae37a801fec2fd83d17031321c9545673e7e/sources/historical) stores geometry for [roads](../roads/historical/), [buildings](../landmarks/ohm/), [industry](../industry/ohm/) and [political boundaries and names](../culture/political/). [Today's districts](../culture/districts/), from Overture Maps under their own licences, travel with them because the same caption line reads both. The game keeps the indexes, attribution and [pack checksums](packs.json). [revision.txt](revision.txt) pins the data commit independently of modern and dated OpenStreetMap surveys.

Web players stream the packs as needed. Desktop players use installed files first, then verified cached copies, then the pinned data repository when online. The full Linux package includes every layer. The slim packages and the Mac download leave out the road, building and regional border packs. They fetch building packs on demand, and every road and border pack in the background during play, closest to the player first.

## Offline play and tests

Run the following from the game checkout with Git and Python 3 installed. Save unpublished local bakes first. The fetch verifies all packs before replacing local copies. Repeat it after the data revision changes.

```sh
python3 packaging/fetch_historical.py crates/timefly/assets
python3 packaging/fetch_historical.py crates/timefly/assets --check
```

For the [survey bundle tests](../README.md#survey-tests), political bake tests or a rebuild of the map from existing polygons, use these commands instead. They also install and check the [three polygon shards](political-inputs.json) under `data/culture/political/`.

```sh
python3 packaging/fetch_historical.py crates/timefly/assets --with-inputs
python3 packaging/fetch_historical.py crates/timefly/assets --with-inputs --check
```

Play and offline packages only need the runtime packs. The polygon shards and [reference screenshots](../../docs/testing/README.md#reference-screenshots) are separate.

## Publishing new geometry

1. Fetch the complete set with inputs, then run the relevant bakers and review the updated indexes and attribution.
2. Run `python3 packaging/fetch_historical.py crates/timefly/assets --write-pins --with-inputs` to regenerate both manifests.
3. Publish the new packs in the matching top-level directories of Time Fly Data. Update the manifests, source ledgers and any changed polygon shards under `sources/historical/` there.
4. After the data PR merges, put the full published commit ID in `revision.txt`, update the source link above, fetch again and run the checks above. Commit the manifests, revision, indexes and updated ledgers in the game.
