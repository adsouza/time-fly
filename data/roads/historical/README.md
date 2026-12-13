# Dated roads from OpenHistoricalMap

[Fetch the OpenHistoricalMap packs](../../historical/) for offline use and tests. The local packs under `crates/timefly/assets/` are ignored by Git. [Publish rebuilt geometry](../../historical/README.md#publishing-new-geometry) in Time Fly Data before updating the game pins.

The worldwide December 11, 2026 planet supplies 1,188,200 eligible road and path ways. Another 10,677 route relations use their members' geometry. The source ledger records the tags, membership and disposition of each candidate, including 68,883 skipped records. The common skips are missing, ambiguous or reversed dates. The compact index identifies regional bundles. Each bundle has independently compressed frames with spatial and temporal bounds. [Snapshot](https://planet.openhistoricalmap.org/planet/planet-261211_0000.osm.pbf) · [Disposition counts and checksum](audit.json) · [Source ledger](sources.jsonl.gz) · [OpenHistoricalMap test feature exclusions](../../README.md#openhistoricalmap-test-features)

A way's intervals include their start and exclude their end. Missing starts may be bounded by a dated survey or route membership. A survey alone covers the precision of the observation. The last supported year is 2026. An open-ended lifecycle tag with an unknown removal date is skipped. EDTF ranges use the inner bound and the ledger retains original qualifiers. A dated member keeps its own chronology. Overlapping memberships of an otherwise undated way combine without filling gaps. Route geometry follows the available member ways. Width uses a documented measurement when available and otherwise an estimate by class. The ledger retains the original surface, width, name, license and source tags.

Download the pinned planet and run the following with osmium installed. The baker verifies its checksum before extracting the features. OpenHistoricalMap contributors supply the data. The default dedication is CC0. Individual source and attribution terms are in the ledger. [Attribution and licensing](https://www.openhistoricalmap.org/copyright)

```sh
uv run packaging/bake_ohm_roads.py planet-261211_0000.osm.pbf
```

In flight, nearby road frames are selected by both date and location. The road mesh samples terrain along each segment. Bridge strips clear the local surface, fords follow it and tunnels stay underground. The travelled width reserves ground from generated buildings and vegetation. Road edges clip to settlement tiles with a shared boundary. Regional materials estimate the appearance of unspecified surfaces; uncertain alignments use a muted colour. Bridge decks use an estimated clearance, and an eligible road without measured width uses a class estimate.
