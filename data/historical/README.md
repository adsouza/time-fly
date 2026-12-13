# OpenHistoricalMap surveys

[Time Fly Data](https://github.com/adsouza/time-fly-data/tree/c54ea090228a561df132ed09d73288d1353a52c7/sources/historical) stores geometry for [roads](../roads/historical/), [buildings](../landmarks/ohm/), [industry](../industry/ohm/) and [political boundaries and names](../culture/political/). The game keeps the indexes, attribution and [pack checksums](packs.json). [revision.txt](revision.txt) pins the data commit independently of modern and dated OpenStreetMap surveys.

Web players stream the packs as needed. Desktop players use installed files first, then verified cached copies, then the pinned data repository when online. The full Linux package includes all four layers. The slim package downloads building packs on demand.

## Offline play and tests

Run the following from the game checkout with Git and Python 3 installed. Save unpublished local bakes first. The fetch verifies all packs before replacing local copies. Repeat it after the data revision changes.

```sh
python3 packaging/fetch_historical.py crates/timefly/assets
python3 packaging/fetch_historical.py crates/timefly/assets --check
```

For political bake tests, add `--with-inputs` to both commands. This also installs and checks the [three polygon shards](political-inputs.json) under `data/culture/political/`. The game never needs those rebuild inputs or the [screenshot archive](https://github.com/adsouza/time-fly-data/tree/main/screenshots).

## Publishing new geometry

1. Fetch the complete set with inputs, then run the relevant bakers and review the updated indexes and attribution.
2. Run `python3 packaging/fetch_historical.py crates/timefly/assets --write-pins --with-inputs` to regenerate both manifests.
3. Publish the new packs in the matching top-level directories of Time Fly Data. Update the manifests, source ledgers and any changed polygon shards under `sources/historical/` there.
4. After the data PR merges, put its full commit ID in `revision.txt`, fetch again and run the checks above. Commit the manifests, revision, indexes and updated ledgers in the game.
