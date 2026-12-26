# Golf courses

The game draws every golf course mapped in OpenStreetMap, 38,498 of them, where it lies: its rough, fairways, greens, tees, bunkers and ponds. Where a course is mapped as an outline alone (13,894 are), the bake lays holes side by side inside it.

`modern-golf/{N}.glf` packs hold the courses (30 MB in all). They stream by area with the [other surveys](../modern/), so a flight fetches only the packs round it. [`index.json`](index.json) gives each pack's bounds and years; it is one of the game's startup tables. Byte layouts are in the [bake script](../../tools/bakers/bake_golf_courses.py)'s docstring.

## Years

A course appears in its opening year. OpenStreetMap or Wikidata gives one for 1,193 courses. A club's founding year can be older than its present course, so [`course_years.json`](course_years.json) holds years checked by hand for the oldest and best-known courses, and they win.

A course with no known year appears at the first stop by which most of its country's courses stood: 1974 in the United States, Britain, Ireland, Canada, Australia, New Zealand, South Africa and Argentina, 1991 in Japan, France, Sweden, Italy, Denmark and India, and the Present elsewhere. The groups follow the courses with a known year in each country. The bake records the group (`COHORTS`), and `undated_from` in `crates/timefly_core/src/settlement/city/golf.rs` gives each group its year, so changing the rule needs no new bake.

## Rebuild

```sh
uv run --script tools/bakers/bake_golf_courses.py fetch CACHE_DIR
uv run --script tools/bakers/bake_golf_courses.py bake CACHE_DIR crates/timefly/assets
```

Then follow [Updating the data](../modern/README.md#updating-the-data).

## Credits

Shapes: © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright), [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), via [Overture Maps](https://overturemaps.org), base theme, release 2026-11-18.0. Years: OpenStreetMap and [Wikidata](https://www.wikidata.org) (CC0). Countries: Natural Earth 5.1.2 (public domain).
