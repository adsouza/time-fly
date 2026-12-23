# Passenger aerialways

[lines.bin](lines.bin) is a separate database derived from © OpenStreetMap contributors,
available under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).
See [OpenStreetMap copyright and attribution](https://www.openstreetmap.org/copyright).

The global extract contains 3,141 ways (not necessarily whole lines), 327 with dates.
A dated way appears from its opening year. A way without an opening year appears
only at the present stop. These are present alignments, even for historical views.
The layer does not reconstruct previous alignments, rolling stock, service hours or
temporary closures. OSM mapping and tagging vary. For example, the Providência
gondola appears from the mapped 2024 reopening.

## Sources and conventions

Ways carry passenger gondolas, aerial trams or mixed lifts (shown as gondolas).
The bake excludes marked construction, proposals, disused and abandoned works,
areas, very short ways and unreviewed closed loops. Ocean Park maps both directions
of each of its two loops. Each gets one row of towers and two modelled cables.
Way ends, stations and deflection stations anchor the route. The bake uses tagged
pylons and treats each way as a separate operating section. The station indices for
TransMiCable and Cablebús 3 come from untagged vertices at the stops.

The bake takes ISO start or opening years from OSM. These references supplement
or check the featured lines.

- [Roosevelt Island](https://www.rioc.ny.gov/community/transportation/tram) opened in 1976.
  The [US DOT report](https://rosap.ntl.bts.gov/view/dot/11772/dot_11772_DS1.pdf#page=24)
  gives a 75 m middle tower. The outer tower heights are estimates.
- [Mi Teleférico operating statistics](https://adminweb.miteleferico.bo/uploads/Estadisticas_al_31_de_diciembre_de_2021_08152d7bb4.pdf#page=7)
  give La Paz's red, yellow and green lines in 2014, blue and orange in 2017,
  white, sky blue, purple and brown in 2018, and silver in 2019.
- [Sugarloaf](https://ri.bondinho.com.br/en/institucional) opened to Morro da Urca
  in 1912 and on to the summit in 1913.
- Hong Kong's [Ocean Park](https://www.emsd.gov.hk/minisites/symposium/2011/session/fullpaper/M5_Full%20Paper_%20William%20Shum.pdf)
  began operation in 1977 and [Ngong Ping](https://www.np360.com.hk/en/about-np360/overview) in 2006.
- Mexico City's [Cablebús 1 and 2](https://www.semovi.cdmx.gob.mx/storage/app/media/Publicaciones/Movilidad_integrada_una-ciudad_un-sistema.pdf#page=81)
  opened in 2021 and [line 3](https://aao.cdmx.gob.mx/archivos/gobierno/PROGAO%202427%20Version%20publica.pdf#page=139) in 2024.
- Bogotá's [Monserrate](https://monserrate.co/es/sobre-monserrate/history/) opened in 1955
  and [Ciudad Bolívar TransMiCable](https://bogota.gov.co/mi-ciudad/movilidad/bogota-celebra-seis-anos-de-operacion-de-transmicable-ciudad-bolivar) in 2018.

Pylon heights default to 27 m for gondolas and 40 m for trams where OSM lacks a
usable height. Towns and mountains share stylized station and vehicle models.
The renderer adjusts support heights for sampled terrain and water clearance.
Paint follows mapped colours where available, with a small curated palette and
stable fallbacks. Speeds come from approximate route length and mapped duration
where available. Sag, cabin spacing and travel times are illustrative.

## Rebuilding

The input files are Overpass JSON exports from the worldwide OSM database
(via maps.mail.ru/osm/tools/overpass/api/interpreter). For each of `cable_car`,
`gondola` and `mixed_lift`, substitute the literal value for KIND. Save the results
as `KIND.json` and `KIND-nodes.json` respectively. The way exports and gondola
nodes used the 2026-12-13T01:58:01Z base. The remaining node exports used
2026-12-13T01:59:01Z. Use a server with historical data to replay those times.

```
[out:json][date:"2026-12-13T01:58:01Z"][timeout:100];way[aerialway=KIND];out geom qt;
[out:json][date:"2026-12-13T01:59:01Z"][timeout:115];way[aerialway=KIND];node(w)[aerialway];out body qt;
```

Run `python3 tools/bakers/bake_aerialways.py EXPORT_DIRECTORY` from the repository root.
The committed bake is 311,436 bytes with SHA-256
`77d208f69efeb02c04b0c181aad3f1717103eead239986d33308b02ad2e66e38`.

Each little-endian record starts with the OSM way ID (u32), opening year (u16,
0 for unknown), tram flag (u8), RGB (3 bytes), speed in tenths of m/s (u8) and
point count (u8). Each point has latitude and longitude in ten-millionths of a
degree (two i32s), then height in metres (u8, 0 for a station).

## Seeing the lines

For a close view along La Paz's red line, take two frames three seconds apart
with the normal region assets installed.

```sh
cargo run -p timefly --example region_tour -- /tmp/ropeways 1280x720 -16.49799,-68.15873,0 red shaded 42 3 --heading=59 --pitch=-18 --render-scale=1
```

The two runs should move in opposite directions. Repeat with ages 12 and 13
(years before the 2026 present) to compare opening year with the year before.
