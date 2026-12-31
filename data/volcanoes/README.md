# Regional volcanoes

Each site in [volcanoes.json](volcanoes.json) cites its sources. The Smithsonian
Global Volcanism Program (GVP), *Volcanoes of the World*, supplies identifiers
and reference locations. Parícutin uses the field's number and the individual
cone's location from the Universidad Michoacana. The figures below distinguish
source measurements from modelling choices.

The game measures age back from 2026. Select the first state whose inclusive
upper age covers the requested age. Past the last state the underlying DEM
stands. These cutoffs bound the reconstruction and are approximate. The game
doesn't add stops. An eruption caption appears at the first eligible stop
following the event, inside the site's footprint, when `changes_land` marks a
visible change that survives at that stop. Keep site and event IDs stable across
renames and date corrections. The optional GVP number can cover several sites.

- Fuji uses NASA's 500 m summit crater diameter and 250 m depth. The 17 ka
  cutoff approximates the start of the major lava effusions. Older Fuji
  retains the underlying DEM.
- St. Helens uses the USGS pre-collapse peak and the GVP modern elevation.
  The crater's width and depth approximate the 1980 USGS survey. A northward
  opening represents the breach. The modern lava domes are omitted. The old
  cone is a schematic Holocene reconstruction through 12 ka.
- Parícutin uses the published 2,808.6 m summit and 424 m relief rounded to
  metres. The crater diameter approximates the USGS survey. The 100 m depth
  is an estimate. Earlier stops use the surrounding valley elevation.
- Mazama uses the NPS estimate of 3,700 m before collapse, with 5700 BCE as
  the approximate transition. The 10 by 8 km caldera has a simplified rim at
  the GVP summit height, a 1,883 m water surface and 594 m maximum depth.
  Filling is immediate at stop resolution. Wizard Island is omitted.

Outer radii, base elevations away from Parícutin, flank gradients, the north
breach taper and gullies are art parameters. The default 26 ka cutoff covers the ICE-6G terrain window. It is a model
limit rather than an estimate of the age of each mountain. Where the catalog
has no reconstruction, the underlying DEM remains. The upper 68% of a radius
controls local drainage, except at Yellowstone where the existing hydrography
is retained. Continental routing stays unchanged.

## Full catalog

The 51 original systems form the migration fixture. The 47 additions complete the [planned list](../../docs/superpowers/plans/2026-12-03-volcanoes-and-landmarks.md), but for Arthur’s Seat: its schematic cone, stamped on the 293 m grid, drew as faceted shelves, and the surveyed hill ([`../landmarks/hills.json`](../landmarks/hills.json)) now draws it from Copernicus GLO-30 (2026-12-11).
Coordinates, summit references and event years were checked against the
[Smithsonian GVP web services](https://volcano.si.edu/database/webservices.cfm)
using the Holocene and Pleistocene volcano layers and the Holocene eruption
layer. The game compiles the selected records into its binary. It has no
runtime network dependency on these services.

- Sakurajima, Tarawera, Surtsey, Parícutin and Teide use the GVP identifiers
  for Aira, Okataina, Vestmannaeyjar, Michoacán-Guanajuato and Tenerife.
  Teide and Bromo sit inside larger depressions. Taal and Toba have schematic
  central islands. The caldera axes and island footprints are approximations.
- Only Sakurajima, Krakatau, Hunga Tonga–Hunga Haʻapai, Santorini and
  Surtsey can change the sea mask. The isthmus, remnant islands and changing
  cone footprints approximate the documented transitions. Intermediate states
  such as Hunga's 2015 island can be sampled directly between slider stops.
- NASA's pre-1815 Tambora estimate is 4,000 m. The current GVP records give
  6,879 m for Ojos del Salado and 5,881 m for Kilimanjaro. The Taupō caption
  uses the GVP eruption year of about 233 CE. The 1600 BCE Minoan date is
  approximate. Pinatubo uses the USGS post-eruption lake survey midpoint.
  The late 1991 floor gives 15 m of water at the centre as a proxy for the
  [USGS estimate of 10–20 m average depth](https://pubs.usgs.gov/pinatubo/campita/).
  At Anak Krakatau the [1929 island](https://doi.org/10.1007/s00445-026-01974-w)
  had disappeared by July. Use open water at the end of 1929 and approximate
  the permanent island from 1930 with the pre-collapse profile.
- Small summit profiles use the shared flight and shader model. Wide basins,
  shields, domes, rifts and the St. Helens breach use the sampled grid. On
  Hawaiʻi the smaller features blend into Mauna Loa. Ordering is significant
  where footprints overlap. The [flight list](../../docs/testing/volcanoes/playtest.md) covers 98 groups.

## Composite relief

The site frame uses metres east and south. The outer state is resolved first.
Ordered `landforms` contain nested calderas, cones, domes, columns and dikes.
A `collapse` uses a clockwise bearing from north, half-width, runout, floor
and downhill grade. Each `vent_chains` segment includes both endpoints.
The terrain and collision shaders share a spatial index of small craters,
columns and dikes. Ordered `features` refer to WGS84 polygons by file stem
and feature ID. Deposits stack in metres and the youngest exposed material
governs recovery. Burial survives later deposits. At mapped coastal sites
a polygon authorizes land and seabed changes. Outside the polygons the
original bed and sea mask stand. The five original coast profiles retain
their legacy boundaries.

Coordinates, documented dates and summit references come from the linked
site sources. The new polygons marked schematic, local offsets, depths,
thicknesses, grades, extents and profile radii are modeling estimates unless
the notes identify a measurement. `reference_bed_m` is the expected model
height at the group origin for regression testing. See the
[reconstruction notes](../../docs/testing/volcanoes/rulings-for-review.md)
for survey gaps. Every GeoJSON file is embedded at build time.

A feature is active at ages up to and including `from_years_ago` and ends
when the next state takes over. In years before 2026 the predicate is
`until_years_ago < age <= from_years_ago`, with a missing lower bound
including Present. Activity intervals are calendar years. An effect needs at least six years
of coverage in the decade centred on the stop, capped at 2026. Separate spells
of the same activity at the same vent count together.

### Lava fountains

Approaching an active eruption plume within 5 km starts a repeating lava
fountain. Ash-bearing plumes throw fewer fragments over a wider area. Active
lava lakes splash within 2.5 km and take precedence at shared vents. Each
source fades over the outer quarter of its range, resets on departure and
follows the selected region and date. Fumaroles, sulfur and event captions
alone do not trigger lava. Active vents use the fresh lava or ash material
to keep the crater floor clear of vegetation, preserving existing ice and
other deposits that already exclude plants.

The catalog determines where and when a vent is active. The heights, spray
patterns and short repeat periods are illustrative for flybys. Fragments
rise under their launch velocity, drift with the wind, cool and fall back
under gravity. The surface hides them on impact. They leave no lasting flow.

### Lava lakes

The lake and the spatter source have separate radii. At active dates the
terrain and collision model share a level bed under each pool, with a
smooth transition back to the original crater wall. Otherwise the 293 m
terrain samples can meet at a single low point, hiding most of the lake.
The irregular mesh has a mean diameter of 1.74 times its outer radius.
A lake uses a representative size throughout its activity intervals, so
a historical view is an illustration, even when the site has modern survey data.
Each lake's outer radius is its `lake_radius_m` in the catalogue.

Kīlauea's and Ambrym's lakes show at no stop today: they lay between the 1991 and Present
stops, and filled too few years of either one's decade (Kīlauea five of 2016–2026, Ambrym
two). They stay in the catalogue for a stop that may fall in their time.

| Site | Approximate model diameter | Reference for scale |
| --- | ---: | --- |
| Nyiragongo | 244 m | [2010–2011 field campaigns](https://agupubs.onlinelibrary.wiley.com/doi/full/10.1002/2013JB010895) estimated an area of about 46,550 square metres. |
| Kīlauea | 223 m | The [2016 summit lake](https://pubs.usgs.gov/sir/2018/5008/sir20185008.pdf) covered about 39,000 square metres. |
| Erta Ale | 111 m | The [1992 active pit](https://volcano.si.edu/showreport.cfm?doi=10.5479%2Fsi.GVP.BGVN199211-221080) exceeded 100 m across. Its width serves as a proxy. |
| Ambrym | 94 m | Both vents use the scale of the [roughly 100 m Marum lake](https://volcano.si.edu/volcano.cfm?vn=257040&vtab=Bulletin). Benbow has sometimes been smaller. |
| Erebus | 56 m | Stylised for visibility, slightly wider than the [roughly 40 m Ray lake](https://ediss.sub.uni-hamburg.de/bitstream/ediss/3614/1/Dissertation_Alexander_Gerst_2010__400dpi.pdf#page=112). |
| Masaya | 49 m | The [Santiago lake](https://acp.copernicus.org/articles/21/3371/2021/) was about 40 m by 40 m. |

### Summit vegetation and exposed ground

The [landscape profiles](../../crates/timefly_core/src/region/volcano/landscape.rs)
apply while the catalog has a terrain state for the site. The inner field
samples them at roughly 293 m intervals in the volcano's own frame. Bare
rock, ash and ice exclude plants. Sparse margins admit low plants at reduced
density and keep trees out. Unmarked slopes use the region's vegetation for
that era. Existing ice, burial and fresh deposits take priority.

These are visual reconstructions. The sources guide the distribution of
vegetation, the directions of deposits and selected event dates. Widths,
treelines, recovery times and the edges of old flows are estimates. The
model carries persistent high ground and climate bands back with the
edifice where no older observation is available. It does not reconstruct
individual prehistoric eruptions. The vegetation rules leave elevations unchanged. A scar can
remain visible when the vent is quiet.

| System | Landscape cues and dating references |
| --- | --- |
| Sakurajima | [Low plants near the summit and succession](https://www.mlit.go.jp/tagengo-db/H30-01413.html) on the [1914 and 1946 flows](https://www.env.go.jp/park/kirishima/Phenology%20Calendar%2C%20Sakurajima%20%20%28English%29%20.pdf). The model allows trees back onto the 1914 flows after 30 years. |
| Merapi | Exposed dome and scars along the [2010 Gendol drainage](https://www.iagi.or.id/web/digital/9/2012_IAGI_Yogyakarta_Stratigraphy-of-The-2010-Pyroclastic.pdf) and below the [2021 southwest dome](https://volcano.si.edu/showreport.cfm?gvpvar=GVP.WVAR20210224-263250). |
| Kīlauea | [Forested east rim and dry southwest](https://irma.nps.gov/DataStore/FileSource/Get/2186770?filename=HAVO_Crater_Rim_CLI.pdf#page=55) around the [caldera formed around 1500 CE](https://www.usgs.gov/volcanoes/kilauea/science/geology-and-history-kilauea). The [Puʻuʻōʻō flow field](https://www.usgs.gov/volcanoes/kilauea/science/puuoo-eruption-lasted-35-years) persists after 2018. |
| Popocatépetl | The [Mexican volcanic belt treeline](https://estudiosgeograficos.revistas.csic.es/index.php/estudiosgeograficos/article/download/1047/1244?inline=1) gives way to low alpine vegetation and exposed summit slopes. |
| Etna | Bare summit and sparse upper slopes. The eastern [Valle del Bove](https://parcoetna.it/wp-content/uploads/2025/07/Site_ITA070016.pdf) begins [roughly 9,300 years ago](https://www.ingv.it/en/urp-press/Press-office/Press-releases/Etna-discovered-the-age-of-the-Valle-del-Bove). |
| Stromboli | [Exposed summit and eastern flank](https://www.nature.com/articles/s41597-025-04856-6), scrub below and the [Sciara del Fuoco](https://rischi.protezionecivile.gov.it/en/approfondimento/stromboli-0/) to the northwest. |
| Nyiragongo | Dark lava floor, sparse rim and [southern outflows in 2002 and 2021](https://agupubs.onlinelibrary.wiley.com/doi/full/10.1029/2021JB023858). |
| Erta Ale | Arid shield, dark caldera and [southeast fissure flows from 2017](https://science.nasa.gov/earth/earth-observatory/the-smoking-mountain-152150/). |
| Erebus | [Exposed rock amid Antarctic snow and ice](https://science.nasa.gov/earth/earth-observatory/mount-erebus-antarctica-87444/). |
| Yasur | [Bare scoria cone](https://www.vmgd.gov.vu/geohazards/volcanoes/yasur) and a northwest ash plain during the [last roughly 800 years of sustained activity](https://volcano.si.edu/volcano.cfm?vn=257100). |
| Santa María | The [1902 scar and Santiaguito domes from 1922](https://volcano.si.edu/volcano.cfm?vn=342030) interrupt forest on the southwest flank. |
| Fuego and Acatenango | The separate upper cones have different cover. The [2018 Las Lajas flow](https://volcano.si.edu/gallery/ShowImage.cfm?photo=GVP-12773) runs southeast from Fuego. |
| Masaya | Bare crater chain with a [west-southwest gas shadow](https://volcano.si.edu/volcano.cfm?vn=344100) modelled from the mid-19th century. |
| Ambrym | The [caldera ash plain and east-southeast fissure](https://volcano.si.edu/volcano.cfm?vn=257040) surround [Benbow and Marum](https://www.vmgd.gov.vu/geohazards/volcanoes/benbow-and-marum). The central plain begins roughly 1,900 years ago and remains after lake drainage. |

## Ice caps and runouts

A site's `ice` list holds dated caps, youngest first. The first cap whose
`through_years_ago` covers the age applies. A cap is a ring in the site's
tangent plane (`outer_m`, optional `inner_m`) less bare `holes` and a `notch`
opening towards `bearing_deg` (0 is north). A cap with `glaciers` clips the
named outline collection, which carries its own dates and survey kinds.

- Ruiz's rings follow IDEAM's areas at Present, 1991 and 1929. Older stops
  reuse the 1929 ring as a lower bound: Little Ice Age ice was larger.
- Redoubt's notch is the north breach of its crater. Mount Baker's hole is
  Sherman Crater. Both caps are schematic.

`runout: true` fades long landforms back into the valley past their own
reach rather than to the edifice base (Ruiz, Tolbachik, Bandai, Novarupta).

## Kilimanjaro ice

The [outlines](outlines/kilimanjaro.geojson) adapt the central estimate in
Hinzmann, Mölg, Braun, Cullen, Hardy, Kaser and Prinz (2024),
[Manual detection of glacier extents on Kilimanjaro, Mount Kenya, and in the
Rwenzori Range in 2021/2022](https://doi.org/10.1594/PANGAEA.963210),
PANGAEA, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
Present uses their 2021–22 observation as a proxy. Dissolve the Kili_Glacier_Extents
polygons, simplify at 10 m and round to six decimal degrees.

The 1929 and 1991 shapes are schematic. Buffer the dissolved geometry in local
metres until it covers the [USGS historical areas](https://eros.usgs.gov/earthshots/the-glaciers-of-kilimanjaro)
of 12.1 km² (1912) and 3.3 km² (1989) before simplification. Uniform buffering
cannot recover individual vanished glaciers or the actual position of the ice front.
Earlier stops use climate snow. Small fragments can fall between regional samples.

## Mount Kenya ice

[Mount Kenya](outlines/mount-kenya.geojson) uses the same Hinzmann et al.
(2024) [PANGAEA dataset](https://doi.org/10.1594/PANGAEA.963210) and CC BY
4.0 terms as Kilimanjaro. The central estimate comes from
`Mount_Kenia_Glaciers.shp` (MD5 `8e126b39930f21e973a9fa41946da68e`).
Dissolve and simplify as above. The schematic earlier buffers target the
approximate [historical areas plotted by Kaser et al.](https://web-static-aws.seas.harvard.edu/climate/eli/Courses/global-change-debates/Sources/Mountain-glaciers/more/Older-debate-Kilimanjaro/Kaser-etal-2004-Kilimanjaro.pdf)
of 1.6 km² around 1900 and 0.42 km² around 1993. These are proxies for 1929
and 1991. Only the 2021–22 perimeter is survey-derived.

## Geysers

The [geyser catalog and animation](../../crates/timefly_landforms/src/volcano/geyser.rs)
use a separate clock for each nearby vent. Fly within 2 km to start a cycle.
The spray fades in over the outer 500 m. Leaving range resets the clock.
Generated vegetation and loose boulders stay clear of each vent. The
20–72 m clearing radii are visual estimates scaled to the jet height.
The 10–36 second periods and initial delays let a passing player see the
water rise and fall. Each site shows a representative eruption, even for
dormant Great Geysir and the rare major eruptions of Steamboat. The start
years limit the reconstruction to roughly the era of recorded observations.
Individual interruptions and changes in plumbing are omitted.

- The Yellowstone Research Coordination Network gives vent locations for
  [Old Faithful](https://rcn.montana.edu/Features/Detail.aspx?id=9909),
  [Castle](https://rcn.montana.edu/Features/Detail.aspx?id=9910),
  [Grand](https://rcn.montana.edu/Features/Detail.aspx?id=9119) and
  [Steamboat](https://rcn.montana.edu/Features/Detail.aspx?id=6268).
  The first three use approximate 1870s expedition dates. Steamboat uses
  the [NPS major eruption record](https://www.nps.gov/yell/learn/nature/steamboat-geyser.htm).
- In Iceland, [Great Geysir](https://en.wikipedia.org/wiki/Geysir) uses a
  historic eruption height. Nearby [Strokkur](https://mapoficeland.is/geysers/strokkur/)
  appears from its [1963 reopening](https://doi.org/10.1029/2019GL085266).
- Rotorua's [Pōhutu](https://mapcarta.com/28793800) uses an
  [early 1900s photograph](https://teara.govt.nz/en/photograph/23170/pohutu-geyser)
  and [Te Puia's height estimate](https://www.tepuia.com/faqs/).
- At El Tatio, El Jefe, Vega Rinconada and El Cobreloa use the field locations in
  [Muñoz-Saez et al., figure 1](https://seismo.berkeley.edu/~manga/munoz-saezetal2015b.pdf).
  Heights of 2–4 m are illustrative within the [field range](https://iugs-geoheritage.org/geoheritage_sites/el-tatio-geothermal-field/).
- Velikan uses the [Kamchatka inventory, table 1, entry 7](https://repository.geologyscience.ru/server/api/core/bitstreams/2fc44f00-cdd6-43e3-ad13-05a4ebdd6c98/content)
  and the [GOSA field account, section 7b-1](https://gosa.org/wp-content/uploads/2022/02/GOSA_Transactions_Kamchatka.pdf)
  for its typical height and southward angle.

### Geyser landscapes

Run `uv run tools/bakers/bake_geyser_basins.py` to rebuild the six shared
surveys in `basins/`. Each file contains the following little-endian data.

- Centre latitude and longitude in degrees (two f64s).
- 65 × 65 surface elevations in whole metres (i16) from the southwest,
  sampled every 100 m from [Copernicus GLO-30](https://registry.opendata.aws/copernicus-dem/).
  These blend into the existing region lattice over the outer 800 m.
  The surface includes trees and buildings. Existing wet taps are preserved.
- 256 × 256 cover samples at 10 m from the northwest, centre at (128, 128).
  Each byte holds four cells from low to high bits. The classes are
  bare (0), low vegetation (1), trees (2) and other (3).
  Derived from [Zanaga et al., ESA WorldCover 2021 v200](https://doi.org/10.5281/zenodo.7254221)
  under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
  Contains modified Copernicus Sentinel data (2021) processed by the ESA
  WorldCover consortium.

Modern land cover stands in for the recorded eras. The game uses the
survey to constrain generated vegetation. It cannot resolve individual
trees, narrow channels or vents. The vent footprints, sinter mounds, colours, pool sizes
and runoff patterns are illustrations. Scrub near Pōhutu uses a low
height cap informed by [regional geothermal vegetation surveys](https://www.waikatoregion.govt.nz/assets/WRC/TR202322.pdf#page=153). Their references include the
[Upper Basin aerial view](https://commons.wikimedia.org/wiki/File:Aerial_view_of_Old_Faithful_Geyser_and_Old_Faithful_Lodge_(13931227900).jpg),
[Castle](https://www.nps.gov/places/000/castle-geyser.htm),
[Grand](https://www.nps.gov/places/000/grand-geyser.htm),
[Steamboat](https://www.nps.gov/features/yell/slidefile/history/1946_1999/npsemployees/Images/05730.jpg),
[Haukadalur](https://ust.is/english/visiting-iceland/protected-areas/south/geysir-area/nature-and-geology/),
[Whakarewarewa](https://www.walkmyworld.com/posts/pohutu-geyser-pohaturoa-track),
[Velikan](https://www.kamchatsky-krai.ru/fotografii-kamchatki/dolina-geyzerov/133-141.htm)
and the El Tatio field study above.
