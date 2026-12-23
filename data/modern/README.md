# Modern surveys

[Time Fly Data](https://github.com/adsouza/time-fly-data/tree/ce3b841e7957d3ae5d9f1a3e86b362d88a8d7c72/sources/modern) distributes the [buildings](../buildings/modern/), [streets](../roads/modern/), [street detail](../roads/modern/README.md#street-detail) and [piers](../README.md#modern-waterfront-piers) for the present-day survey. The game keeps the spatial indexes and the road coverage mask locally. [revision.txt](revision.txt) selects one immutable data commit for the four layers, independent of [dated OSM](../osm/history/) and [OpenHistoricalMap](../historical/). [packs.json](packs.json) lists the byte count and SHA-256 digest of each pack.

The 1,264 street and building windows comprise 109 [surveyed-city](../../docs/testing/metros/README.md) windows, 116 [additional districts](../buildings/modern/districts.json), 682 [model surveys](../buildings/modern/README.md#model-coverage), 130 [travel surveys](../buildings/modern/travel.json), [six natural site surveys](../buildings/modern/natural.json), 11 [neighbourhood surveys](../buildings/modern/neighbourhoods.json), 31 [city gap surveys](../buildings/modern/city-gaps.json), 60 [historic-city surveys](../buildings/modern/historic-cities.json), three [later model surveys](../buildings/modern/model-additions.json), ten [rock art surveys](../buildings/modern/rock-art.json), [six more](../buildings/modern/rock-art-2.json), [nine after those](../buildings/modern/rock-art-3.json), [one for Cosquer](../buildings/modern/rock-art-4.json), [one for the University of Waterloo](../buildings/modern/waterloo.json), [one for Pisa](../buildings/modern/pisa.json), [one round the mine at Zipaquirá](../buildings/modern/mines.json), [one round the ossuary at Sedlec](../buildings/modern/sedlec.json), [four round more mines](../buildings/modern/mines-2.json), [three round the yogini temples](../buildings/modern/yogini.json) at Hirapur, Ranipur-Jharial and Bhedaghat, [ten round Greek and Cypriot sanctuaries](../buildings/modern/heritage-01.json), [twelve round ancient sites in Turkey](../buildings/modern/heritage-02.json), [twelve round ancient sites in Iran](../buildings/modern/heritage-03.json), [twelve round sites in Syria, Iraq and Lebanon](../buildings/modern/heritage-04.json), [eleven round sites in the Holy Land](../buildings/modern/heritage-05.json), [eleven round sites in Jordan, Sinai, Battir, Haifa and Tel Aviv](../buildings/modern/heritage-06.json), [ten round sites in North Africa and Sudan](../buildings/modern/heritage-07.json) and [one round the Blue Lagoon and Grindavík](../buildings/modern/heritage-07b.json). These additional squares each span 10 km × 10 km except for Cozumel at 14 km × 14 km. The pier survey retains the surveyed-city, district and port boundaries. Travel and natural site coverage adds 68.79 MB to the [previous collection](https://github.com/adsouza/time-fly-data/pull/6), bringing the total to 822.78 MB. The 11 neighbourhood surveys add 9.40 MB more, for 832.18 MB. The 31 city gap surveys add 33.95 MB, for 866.13 MB. The [storage table](../README.md#survey-storage) gives the full size of each collection.

The browser requests nearby geometry from that commit. Desktop builds use installed files first, then the verified cache, then the same commit when online. The full Linux package includes every pack. The slim package includes piers and downloads nearby streets, street detail and buildings on demand. It keeps the verified packs for offline use. Areas you have never visited may lack surveyed streets and buildings when offline.

## Offline use and testing

Run these commands from the game checkout. The fetch requires Git and replaces the numbered modern packs after verifying all four layers. Refresh local copies when the revision changes. Preserve any unpublished local bakes before fetching.

```sh
python3 packaging/fetch_modern.py crates/timefly/assets
python3 packaging/fetch_modern.py --check crates/timefly/assets
```

The [cross-layer survey tests](../README.md#survey-tests) also need OpenHistoricalMap packs and polygon shards. Fetch those inputs before the tests. Skip the modern fetch if you are checking unpublished modern packs.

## Updating the data

1. Start with all four modern layers installed. Rebuild the affected layers. Fit buildings against the final street packs, then bake the street detail packs from them. Update the indexes, audits, coverage and source records in this checkout.
2. Check the bundles and regenerate the manifest with `python3 packaging/fetch_modern.py crates/timefly/assets --write-pins`.
3. Publish the numbered packs in `modern-buildings/`, `modern-roads/`, `modern-streets/` and `modern-piers/` in the data repository. Include the manifest, source records and updated attribution under `sources/modern/`. Keep the revision reachable for older clients.
4. After the data PR merges, set `revision.txt` to the full published commit and update the source link above. Verify a clean fetch before shipping the game indexes and pins together.

For historic surveys beginning with Kairouan, the street detail layer uses historic-core extracts from [© OpenStreetMap contributors](https://www.openstreetmap.org/copyright) collected on 20–21 December 2026. The street and building surveys cover each full window. Detailed sidewalk tags and street furniture cover only the sampled cores.
