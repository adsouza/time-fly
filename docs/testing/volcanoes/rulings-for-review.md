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
Use the mapped local bed fallback from D3 at Eldfell and Rangitoto. The Gaussian
tests check the signed correction on synthetic surveys only. Neither site's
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
