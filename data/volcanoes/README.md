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
including Present. Activity intervals are calendar years. The rendering
rule requires coverage of the whole ten-year window.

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
