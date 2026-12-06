# Regional architecture review

Task 21B adds 58 procedural forms and 12 finishes. These are interpretations for
generated settlements. The dates below exercise the selection rules at fixed
coordinates. They do not establish that a town existed on a particular plot or
that a specific monument stood there. Named landmark reconstruction belongs to M6.

| Group | Example place and year | What to look for |
|---|---|---|
| Japan | Kyoto, 1026 CE | Minka, five-tier pagodas and temple halls, or shrines with torii. Large towns can draw keeps from 1570. |
| China | Chang'an, 750 CE | Broad tiled roofs, gates, palace halls and tiered towers |
| India | Tiruchirappalli, 1526 CE | Gopurams and temple towers. Earlier periods include stupas. Later northern towns can draw domes with minarets. |
| Khmer | Angkor area, 1026 CE | Central tower and four satellite towers |
| Egypt | Giza area, 2260 BCE | Smooth-sided pyramids. Later temple sites use pylons and obelisks. |
| Maya and Aztec | Tikal, 750 CE and central Mexico, 1450 CE | Single and twin summit sanctuaries, stairs and ball courts |
| Greece | Athens, 450 BCE | Columned halls and open theatres |
| Rome | Rome, 250 CE | Basilicas, arenas, domes and arcades |
| Persia | Isfahan, 1526 CE | Glazed domes, high portals and wind towers |
| Byzantine and Ottoman | Central Anatolia, 750 CE and western Anatolia, 1526 CE | Half-domes and later paired minarets |
| Mali and Songhai | Djenné, 1526 CE | Battered earth walls, towers and projecting timbers |
| Inca | Cusco, 1526 CE | Stone courts and tiered platforms |
| Korea | Seoul area, 1026 CE | Hanok, palace gates and stone pagodas |
| Bagan | Bagan, 1200 CE | Spired brick stupas |
| Medieval Europe | Paris, 1026 CE | Romanesque churches, later Gothic towers or castles, timber-framed houses |
| Indigenous North America | Chaco, Cahokia, Great Lakes and Missouri valley | Pueblo terraces, platform mounds, woodland longhouses and earth lodges |
| Scandinavia | Western Norway, 1200 CE | Stave churches, turf houses and earlier longhouses |
| Ethiopia | Lalibela area, 1250 CE | Cruciform church shapes, earlier stelae and later circular churches |
| Java and Bali | Central Java, 850 CE and Bali, 1526 CE | Terraced stupas, split gates and stacked shrine roofs |
| Great Zimbabwe | Zimbabwe plateau, 1300 CE | Stone enclosures and tapered towers |

## Selection and limits

The [rules](../../../crates/timefly_core/src/settlement/architecture.rs) intersect
the existing [culture polygons](../../../data/culture/regions.json) with date
windows and smaller geographic ranges. For the underlying housing and chronology
references see [settlement coverage](coverage.md) and the
[material kits](../../../data/culture/kits.json). The Japanese temple and shrine
distinction draws on [UNESCO's Nara inventory](https://whc.unesco.org/en/list/870).

Market towns and towns receive up to two special buildings. A seeded subset of
villages can receive small sanctuaries. Houses vary where there is a residential
design. Camps, modern and colonial layouts, and dedicated city plans keep their
existing forms. The underlying site may be absent or a plot may be lost to water.
The first two buildings use the layout's existing order, including civic plots
where present. No new sites, road networks or extra buildings are introduced.

The [mesh components](../../../crates/timefly/src/settlement/meshes/regional.rs)
use closed solids and the existing 160-triangle limit. Colour and surface
variation use the shared texture arrays. The distant tier retains its boxes.
Rock-cut, cliff and terrace forms model the superstructure only. They do not
excavate terrain. The Khmer towers do not add water to the hydrology grid.
Aqueducts represent short arcades on one plot. Gate passages and ball courts
have separate side colliders. Other forms generally use a conservative box.

## Verification

Run the focused core tests matching `architecture_`, the app's settlement mesh
tests and the two app tests matching `regional_`. The core fixtures use synthetic
settlements on the shipped geography to separate art selection from population
density. For visual review, fly to eligible sites in the historical period,
compare the nearby and block tiers, and check the passages at low altitude.
Record captures and hardware timings separately from synthetic test results.
