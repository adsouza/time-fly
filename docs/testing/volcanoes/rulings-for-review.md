# Volcano implementation decisions for review

The [milestone plan](../../superpowers/plans/2026-12-07-volcanoes.md) records owner decisions V1–V4.

## Catalog migration

Use the visible state at the first eligible stop for eruption captions. For example,
the temporary 1927 Krakatau island had washed away by late 1929, and Hunga’s
2015 land bridge was gone by Present. Retain both events in the historical data.

## Deposit recovery and ice

- Sparse vegetation uses 20% of normal density. Wet-tropical recovery applies in
  Köppen Af and Am. Existing cinder and breached profiles use a schematic deposit
  inside 58% of the dated extent, limited to the north side for St. Helens.
- Compare Kilimanjaro at 1929, 1991 and Present. The earlier shapes approximate
  1912 and 1989 areas, while Present uses the 2021–22 survey. Check small glacier
  fragments from low altitude. See the [data notes](../../../data/volcanoes/README.md).

## Two coastal reconstructions

The Heimaey bake without stamps put the 1991 Eldfell rim at 41 m west and
33 m east, with the centre at 37 m. The published cone rises to about 200 m.
Use the mapped local bed fallback from D3 at Eldfell and Rangitoto. Laki uses the signed Gaussian correction on the local DEM, with the
2022 dataset edition as a proxy for survey time. Its regression test checks
that the correction is applied once before adding the dated vents. Neither site's
earlier bed has an independently surveyed vertical error bound yet.

- Eldfell uses a schematic 32 m pre-eruption terrace, a 105 m crater radius,
  48 m depth and a 530 m cone radius. The harbour lobe replaces an estimated
  18 m water depth with 36 m of land. Check the harbour entrance from the north.
- Rangitoto uses a schematic 14 m water depth and a representative 1450 CE
  transition. Check the summit depression and the passage east of the island.
  The GNS width and elevation constrain the island. The crater and shoreline
  are approximations.

The real-tile LOD 0 east and west rim probes on 2026-12-07 differed from
the authored summit by at most 0.38 m at Eldfell (1991 and Present) and
0.24 m at Rangitoto (1526 and Present). The earlier centre heights were
31.95 m and −14.36 m respectively. These measure reproduction of the authored
model. Shoreline accuracy still needs a comparison with historical charts.

## Composite basins

The catalog uses ordered local landforms for the inner walls and cones. Offsets,
slopes, wall profiles and depths without a survey are schematic. The water
mask uses four neighbours with a midpoint bed check on each crossing. Sampling
is at most 25 m apart for basins up to 9.6 km in radius, with 384 intervals
per radius for larger basins. Sub-cell channels still need a field check.

- Batur uses the 1,717 m rim and 686 m lake-to-summit difference. Compare
  the two rims and fly south-east to the water.
- Rinjani places the origin in the basin, west of the modern high point.
  The 1944 Rombongan dome and the two later lake margins use schematic lobes.
- Paektu keeps a smaller depression before 946. The earlier lake level is
  unknown. The current reconstruction leaves that depression dry.
- Ngorongoro uses a shallow seasonal lake at a single representative level.
  Atitlán follows the basin authority's reported elevation. Aso uses a
  schematic central cone group and a persistent fumarole.

## Fissures and deposits

- Laki represents the 27 km fissure with four schematic segments and 113
  individual cones. The Skaftá field shows a representative valley corridor.
  No surveyed vent coordinates or complete flow perimeter are implied.
- Batur's 1926 and 1963 flows and Piton's eastern lava fields are schematic.
  Their thicknesses, the 1912 valley deposit and the earlier Dolomieu floor
  are estimates. Check that the newest exposed deposit controls plant recovery.
- Katmai's 1929 lake is an estimate at 1,030 m after the reported 1923
  drainage, bounded by the 1917 and 1951 surveys. For 1991 interpolate to
  approximately 1,255 m. Present uses the 2010 proxy of about 1,280 m.
  Compare the dome and the caldera 10 km east separately.

## Collapse and coastal checks

- The original St. Helens expression runs only in the frozen fixture. The
  oriented collapse matches its entire probe grid exactly on the Mac.
- Bandai's width comes from JMA. The three dammed lakes are schematic
  basins with estimated beds and stages. Check the dam and outlet positions.
- Deception's coast is surveyed (SCAR ADD, see below). Its sea depths and
  the Telefon Bay margin are schematic. The 1967 and 1970 changes share the
  1991 stop.
- Yasur uses the VMGD summit dimensions and historical activity interval.
  The three vent sizes and spacing are schematic.

## Regional sites

- Capelinhos and Rabaul use schematic historical margins. Nishinoshima uses
  a schematic interpretation of the GSI survey summary. No GSI map geometry
  is redistributed. Check the surviving islet and the post-2013 shoreline.
- Dome and lava margins are approximate. Unzen's partial dome is visible at
  1991. The western flank of Arenal retains the separate reservoir work.
- Plumes and lakes need six of the decade's ten years (owner, 2026-12-08).
  Records of one kind at one vent add up, so Nyiragongo's lake counts the
  spells before and after its 2021 drainage. Masaya's 2015–24 lake shows at
  Present; Ambrym's lakes, which ended in 2018, don't. Kīlauea's summit plume
  (2016–18 and 2020–25) shows at Present, its lake (five years) doesn't.
  Villarrica's lake is too intermittent in the GVP record to count.
- The last measured Mount Kenya margin is the 2021–22 proxy. The Ruiz ice
  cap uses a circular approximation with the summit crater excluded, sized
  to IDEAM's 2024 area. Earlier margins and Baker's ice are schematic.
  Check the Lagunilla corridor and the placement exclusion at Armero.

## Plugs, necks and crater lakes

- The column and dike approximations sharpen Devils Tower, Shiprock and
  Salisbury Crags below the spacing of the height grid. Inspect steep faces
  and the ends of the walls at low altitude.
- The three Kelimutu palettes use representative colours. The November 1989
  GVP account guides 1991. NASA's 2016 imagery illustrates variability for
  the modern proxy. The RGB values are artistic estimates. Earlier stops use
  ordinary lake water. The acid lake at Ijen has a steady turquoise tint.
  The blue sulfur glow is visible after dusk.
- Maug's three island outlines approximate a flooded rim. Check the passages,
  and compare Cleveland's eastern coast against the connecting land.
- Fogo's 2014–15 lava is Copernicus EMS's mapped extent of 28 December 2014
  (EMSR111 MONIT14, COSMO-SkyMed), simplified to 20 m. The buried area is
  EMS's pre-eruption built-up area of Chã das Caldeiras inside that lava.
  Both are surveyed. The eruption went on to February 2015, so the last
  weeks' margins are missing.

## Regional night lighting

The standard regional sun stays at 7,000 lux. Use an opt-in `--night` view
to inspect the crater lights under a fixed cool 550 lux key light, a darkened
sky and matching fog. This is an artistic lighting preset. It leaves the
globe, historical stops and default afternoon unchanged.

## Review fixes (2026-12-08)

- Plymouth's burial is a schematic 1.3 × 0.9 km ellipse over the town, from
  1997 (29 years before 2026). It sits past Soufrière Hills' edifice, so the
  site keeps its 3.8 km edifice (`edifice_m`) and reaches 5.2 km for the
  deposit only. The deposit adds no height: today's DEM already holds it.
- Eruption lines that share a stop at one site join, oldest first, under the
  oldest event's id.

## Checks added after the review (2026-12-08)

- Laki's cones read the same from a region with the fissure 120–150 km from
  its centre and from one centred on it, to within 5 cm (f32 region
  coordinates near an edge resolve about 8 mm). Cones in the Laki,
  Tolbachik and Chaîne des Puys rows each keep a crater floor below the rim
  and a saddle below their neighbour's rim.
- D3 accuracy limits stay open. Eldfell and Rangitoto use authored local
  beds, and no openly licensed pre-1973 Heimaey chart or pre-1400 Hauraki
  Gulf survey was found to set a vertical or shoreline bound against.
- Iceland's open 1:600,000 geological map (Náttúrufræðistofnun) was checked
  for Laki and Eldfell. It is accurate to 500 m and merges Laki's 1783 lava
  with Eldgjá's tenth-century lava under one "historic" class, so it can't
  replace the schematic outlines. GSI (Nishinoshima) and USGS (Katmai) data
  remain to be fetched from a machine whose network reaches them.

## Tongariro keeps its surveyed massif (2026-12-08)

- A bug shot 3,115 years ago showed Blue Lake's water hanging in the air
  beside a lone tan cone. Tongariro's stamp replaced the ground out to 6 km
  with a flat 1,140 m base, so the Blue Lake crater stood as a 640 m spike
  and its lake filled one 293 m texel beside 1,140 m ground. Blending the
  water between those texels spread it past the rim.
- Nothing on the massif changes within the timeline at the inner field's
  resolution, so the site now covers only Ngauruhoe's summit crater
  (1 km) and the DEM supplies the rest, Blue Lake and the Tongariro craters
  included. The 2012 Te Maari pits are smaller than a texel, so that event
  no longer counts as changing the land and has no caption.
- A new check rejects any catalog crater lake whose ground one texel past
  its rim stands more than 300 m below the lake.
- GNS dates Ngauruhoe's cone to about 9,000 years ago; the catalog still
  shows it back to 26,000. Removing it before then needs a reconstructed
  saddle and is left open.

## Deception follows the surveyed coast (2026-12-08)

- A bug shot 3,115 years ago showed Deception as a perfectly round ring with
  a sawtooth island beside it. The round caldera was centred on the GVP
  point, which lies on the island's south coast about 4.5 km from Port
  Foster's centre, so the analytic ring, its entrance and Telefon Bay all
  sat 4 to 5 km south of the real ones. The real north of the island showed
  past the 7.8 km outline, cut along it texel by texel.
- The site is now centred on Port Foster (62.960° S, 60.638° W). Its coast
  is the SCAR Antarctic Digital Database high resolution polygon (v7.13,
  CC BY 4.0), simplified to 30 m, with Neptune's Bellows as the 516 m gap
  between its arms.
- Heights come from the distance to that coast instead of the analytic
  caldera: land rises 0.24 m per metre inland up to 540 m (Mount Pond is
  542 m), and the sea deepens 0.12 m per metre to Port Foster's 160 m
  floor. Past 2.7 km from the coast the sea bed fades into the DEM, which
  it reaches at 4.5 km. Port Foster is never more than 2.3 km from shore,
  so it stays wholly in the stamp.
- The Telefon Bay patch keeps its schematic size and now sits on the real
  bay, half over land the 1967–70 eruptions built. Before 1967 it is sea at
  48 m; after, it keeps the surveyed coast.
- The white blobs on the sea in the same shot are the sea ice floes and
  bergs drawn for that latitude, not part of the volcano.
