# Landmarks

The M6 landmark table ([plan](../../docs/superpowers/plans/2026-12-08-landmarks.md),
[catalog](../../docs/superpowers/plans/2026-12-03-volcanoes-and-landmarks.md#23-m6-landmark-catalog)),
compiled into the game by `timefly_core::landmarks`.

`landmarks.json` holds one entry per landmark. A catalog rank that covers a group (Giza's three
pyramids) has one entry per structure, all with that rank.

The [historical bridge approaches](sites/bridge_routes/README.md) list the dated street,
railway and tram connections that supplement the regional maps at individual crossings.

| Field | Meaning |
|---|---|
| `id` | Stable ID: lowercase letters, digits and hyphens |
| `outside_city` | Optional, defaults to false. Mark a standalone destination outside the city on the globe and during descent. Use the main structure of a complex and leave its subsidiary parts unmarked. Only stages with a visible footprint qualify. |
| `castle` | Optional, defaults to false. A castle, a fort or a citadel, not a palace or a town wall, marked with a little castle in place of the star. One entry of a complex has it. Without `outside_city` the mark shows over the region only, never on the globe |
| `rank`, `group` | Catalog rank (1 through `MAX_RANK`) and the scene group it is built with |
| `anchor` | `[lat, lon]` of the model origin and footprint centre, WGS84 degrees |
| `yaw_deg` | Bearing of the model’s local +X axis, clockwise from geographic north |
| `footprint.rect` | `[length, width]` in metres, centred on the anchor |
| `ground` | How the footprint's ground is shaped: `pad` (graded flat), with a feather `shoulder_m` and an optional surveyed `height_m`; `fixed` (left as drawn, the model standing at `height_m`); or `river` (left as drawn, a bridge standing on the river's drawn level under its deck). `halls_m` gives how far a mine's halls run underground beyond the footprint, so that it captions over all of them. `lawn` mows the cleared ground like a garden suburb; `paved` paves it like the city round it, as a desert city's hotels need |
| `tier` | Close-up detail (ruling L1): 1 for ranks 1–41, 2 otherwise |
| `kind` | `surveyed` (traced from a survey or plan) or `schematic` (from published sizes) |
| `part_of` | Optional: the entry whose scene this structure belongs to (Giza's queens' pyramids to Khufu's and Menkaure's). Drawn and reserved as its own entry, but not captioned on its own |
| `precinct` | Optional: open ground round the scene, `anchor`, `rect` and `yaw_deg` as above, with its `sources`. No field, painted canopy or house lies on it |
| `ruins` | Optional: ground where the modern survey maps an excavated site's walls and floors as buildings, `anchor`, `rect` and `yaw_deg` as above, with its `sources`. None of those outlines is raised as a house |
| `stages` | In date order. `from` is the calendar year it starts (negative BCE, no year zero); `state` is what happened then; `model` and `params` pick the shell's generator; `caption` is the stage phrase after the name (ruling L3); `sources` cite every number |

A stage lasts until the next one starts. The game shows a landmark at a stop in the stage that
had started by that stop's year, and nothing before its first stage.

Changes to dates in the catalog, and undated stages given a stand-in year, are logged in
[`CORRECTIONS.md`](CORRECTIONS.md).

Sources are facts with citations; the table itself is the project's own compilation.

The placement audit records the survey used for each entry, measured corrections and historical uncertainties. [Landmark placement audit](../../docs/testing/landmarks.md#placement-and-orientation)

## OpenHistoricalMap buildings

Dated footprints, building parts and point landmarks stream into settlement tiles worldwide. The import guide records the source pin, temporal and spatial rules, audit and flight examples. [OHM buildings](ohm/README.md)

## Surveyed sites

`sites/` holds a site's surveyed geometry when it is too large for a stage's `params`, named by
the stage's `site` param and read by its generator, the larger ones as [fetched tables](../fetched_tables.txt): `machu-picchu.json` (model
`terraces`) is Machu Picchu's ground grid (8 m, heights over the entry's `height_m`, a cover
letter per cell), its terrace and free-standing walls (`[x, z, top, bottom]` points) and its
houses (outline, floor, foot and gable box), in the entry's model frame, from OpenStreetMap
(ODbL, via Overture) and Copernicus GLO-30. The stages only say which roofs stand and whether
the forest has taken the site.
`las-vegas.json` is the outlines of the Strip's hotels, their podiums and their lakes, in metres
east and south of each entry's anchor, from OpenStreetMap (ODbL, via Overture). Where Bellagio's
fountains stand in the lake is laid out from the look of the show, since no plan is published.
`rikers-island.json` (model `footprint_blocks`) is Rikers Island's jail buildings: each outline
(`[x, z]` points, split round its courtyards), its roof height and its material, from
OpenStreetMap (ODbL, via Overture).

A date is written once. A stage's `from` dates it, and where a model changes from stage to stage
its params name a `phase` (`"phase": "garrisoned"`), never the year again. A landscape stage lists
the obelisks, halls and stupas standing on its outlines in `raised`. `hagia-sophia.json`,
`st-pauls.json` and `westminster.json` date what isn't a surveyed part in `features`, by the
calendar year each one appears and, where it was lost, the year it goes. Every such date inside
the slider's range needs a stage from the same year, or the game shows it late.

The surveyed outlines in `sites/landscapes.json` are a separate database under ODbL 1.0.
Each site's layers give the first phase shown, minimum detail, floor and top in metres,
material colour and whether the outline is solid. The web build fetches this table at startup.
Palm Jumeirah's coast, Palmanova's earthworks, the polder pumping stations and the Delta Works
use [OpenStreetMap contributor data](https://www.openstreetmap.org/copyright). The Afsluitdijk
uses the narrow-land causeway model in the ranked table. The three polder stations stand on
local banks fitted to the Dutch [BGT topographic survey](https://api.pdok.nl/lv/bgt/ogc/v1)
(Kadaster and the source authorities, CC BY 4.0). The models use its vegetation, paved
ground, roads and water limits. Yard heights are approximate. The six Delta closure dams take
their crest lines from Rijkswaterstaat's [National Road Database](https://api.pdok.nl/rws/nationaal-wegenbestand-wegen/ogc/v1/collections/wegvakken).
All thirteen Delta Works appear at their own sites. The land masks date newly enclosed
crossings and the excavated Bath canal independently of their concrete gates. The same database holds the Karnak
pylons, Borobudur terraces, Batad rice field limits, central Brasília and Fort Bourtange.
`borobudur-stupas.json` gives the OSM centres of the 72 openwork stupas.

`batad-ground.json` samples the Batad fields at 20 m spacing from Copernicus DEM GLO-30.
The drawn terraces follow 3.5 m survey contours. At runtime the mesh and the rice row
placements use the difference between this survey and the local terrain grid. Produced using
Copernicus WorldDEM-30 © DLR e.V. 2010–2014 and © Airbus Defence and Space GmbH 2014–2018,
provided under COPERNICUS by the European Union and ESA. All rights reserved.
[Copernicus DEM](https://spacedata.copernicus.eu/collections/copernicus-digital-elevation-model)

## Narrow land

`city_buildings.json` holds ordinary city buildings whose looks are far from the mix that the
mapped footprints (`data/culture/skylines/`) are drawn with: a brick apartment tower with balconies
among the glass ones. Each has a `world_site` model made from its lidar survey and photographs, stands
on a `pad` and never captions (rank 0, group `city-buildings`,
`timefly_core::landmarks::city_buildings`). Give its footprint `spots_m` that cover every mapped
piece of the building and none of its neighbours': the mapped pieces they touch give way. A
mapped building of an older city is tested by the box round it, which for a slanted one reaches
over its neighbours; `"by_outline": true` in any footprint tests its own outline instead.

`narrow_land.json` holds land narrower than the region terrain's texels (293 m apart), which the
terrain cannot draw: the Afsluitdijk drew as a line of dots and Roosevelt Island not at all. It
uses the landmark table's own form, but every entry is rank 0 in group `narrow-land` on fixed
ground, compiled by `timefly_core::landmarks::narrow_land` (`Table::parse_generic`). The entries
never caption. Dikes use the `causeway` model along their road (`"facing": "grass"`); a slim
island uses `footprint_blocks` with its whole shore as one `seawall` outline
(`sites/roosevelt-island.json`). Kai Tak's runway (`sites/kai-tak-runway.json`, its made land's
outline) stands from 1998, when the airport closed: until then the airport grades its own strip
(`aviation`, at the 1991 stop), and the terrain drew what is left of it as two oval islets.

A small island that carries buildings uses `narrow_island`: its shore, the height of its level ground
and a sea wall, a beach or a mole (`"edge": "mole"`: a stone face with paving on top, not lawn). The core reads the same shore, so surveyed buildings on it stand at that
height (`Works::island_ground_m`), and ships keep off it. Ellis Island has a stage for each time it
was enlarged, from 3.3 acres to 27.5. Keep the ground at least 2.5 m up: the sea is drawn 1 m or more
nearer the eye than it is, and at 1.2 m it covered part of the lawn. Such an island also needs a piece in
`../hydrology/made_land.json` made in 9999, which keeps the terrain under it open water: otherwise
the texels that do fall on it come up through its lawns.

## Lighthouses

[`lighthouses/`](lighthouses/) holds the lights of the English and Welsh coasts from the Middle Ages
to 1911, and which of them stand today. Its two tables have licences of their own (CC BY-NC-SA 4.0
and ODbL 1.0). `timefly_core::landmarks::lighthouses` compiles each light into a rank 0 landmark in
group `lighthouses` that never captions. The generic model stands on whatever the terrain draws
there: a tower on land, a rock or a pier in the sea.

## Shipwrecks

`wrecks.json` lists the famous wrecks the nymph can dive to, by the year they sank.
`timefly_core::landmarks::wrecks` reads it, and `timefly_underwater_models::wrecks` has a model for each.
Only wrecks within the nymph's 50 m are here: no *Titanic* and no *Andrea Doria* (owner's ruling,
2026-12-24).

Two are not ships but towns that sank, Canopus and Thonis-Heracleion (`Ship::town`): the ruins of the
two landmarks below, from the year each is gone. For them the hull is the part of the ruins that is
drawn, and `bow_deg` the bearing of its longest wall. Their beds are laid only once they have sunk.

Six are sculptures put down for divers (`Ship::is_art`): Christ of the Abyss, the two figures of
Christ of the Deep, Ocean Atlas, and two galleries of the Museo Subacuático de Arte. The first stage is the year each was placed, the bow is
the way it faces, and the length and beam are the ground it covers. They have a tiny statue for their
mark, caption *placed in* the year, and count as public art. `timefly_underwater_models::wrecks::art` has their models.

| Field | Meaning |
|---|---|
| `ship` | The model, a variant of `Ship` in kebab case |
| `anchor`, `moved_m` | `[lat, lon]` of the hull's middle, and how far (m) that is from the real place where the map has land or an abyss there |
| `bow_deg`, `list_deg` | The bow's bearing, and how far the ship leans to starboard (to port below 0) |
| `depth_m`, `falls_m` | The charted depth of the bed under the middle, and how much deeper the stern lies than the bow. The terrain is set to this along the hull, as the height map is far too coarse |
| `room_m` | How far round the hull the bed is laid flat, for what lies beside it |
| `length_m`, `beam_m` | The hull's size |
| `stages` | What the sea has left from each year on: `whole`, `broken`, `mound` or `dug` (its finds raised, the rest left there). The first is the sinking |
| `raised` | The year it was raised or dug up: it is gone from then on |
| `source` | Where the facts come from, and what is the game's own choice |

## Medieval monasteries

`monasteries/` holds the Cistercian abbeys and Franciscan friaries of Boranbay & Guerriero (2019).
The abbeys are generic landmarks. The friaries stand inside their towns. The authors' tables are
CC BY-NC-ND, so never edit them. [Monasteries guide](monasteries/README.md)

## Armories

`timefly_core::landmarks::armories` compiles each row of `armories.json` into a rank 0 landmark in
group `armories`: the castle-like armories that the older cities of the United States built for their
militias from 1879 on. One [model](../../crates/timefly_landmarks_civic/src/world/armory.rs) draws
them all. They never caption, and each takes the place of the mapped building on its ground.

| Field | Meaning |
|---|---|
| `id`, `name`, `city` | Stable ID (lowercase letters, digits, hyphens), its usual name and its city |
| `anchor`, `size_m` | Middle `[lat, lon]` of the footprint, and `[front to back, along the front]` in metres |
| `faces_deg` | The way the front looks, degrees clockwise from north |
| `built`, `gone` | The year it was finished, and the year it was pulled down |
| `masonry` | `brownstone` (red brick over rough brownstone), `red` (red brick with pale stone), `buff` (yellow brick), `grey` (granite or limestone) or `sandstone` (red sandstone) |
| `roof` | The drill hall's roof: `vault`, `gable` or `flat` |
| `head_m`, `floors` | How deep the head house on the street is, in metres, and its floors |
| `hall` | How much of the width the drill hall takes (1 when left out). 0 where it has been pulled down |
| `gate` | Where the gate stands, from -1 at the left end of the front as seen from the street to 1 at the right (0 when left out). It opens through the foot of a square tower that stands there |
| `gable` | What rises over the gate in place of battlements: `pointed`, `broad` (plain, a third of the front wide) or `stepped` |
| `hip` | `true` where the head house has a hipped roof with eaves, in place of battlements |
| `twin` | `true` where a second, equal head house closes the far end of the drill hall |
| `towers` | Its towers and turrets, as below. Leave it out where there are none, or no source describes them |
| `kind` | `surveyed` (outline from OpenStreetMap) or `schematic` (gone, its size from the block it filled) |
| `sources` | At least one, for its year and what it looks like |

| Tower field | Meaning |
|---|---|
| `plan` | `round`, `square` or `octagon` |
| `at` | `[along, back]`: along the front as for `gate`, and from 0 at the front to 1 at the back |
| `half_m`, `height_m` | Half its width, and the top of its walls |
| `from_m` | The height that a round or eight-sided turret is corbelled out of the wall at. 0 or left out, it stands on the ground |
| `cap` | `battlements` (when left out), or a steep roof: `cone` in slate, `copper` in green copper |
| `turrets` | `true` where a slender round turret climbs each corner of a square tower |

Check each tower against a photo or a written description before you add it. A tower that no source
shows stays out.

A surveyed footprint is the least rectangle round the OpenStreetMap outline (© OpenStreetMap
contributors, ODbL). What is estimated is in [CORRECTIONS.md](CORRECTIONS.md). An armory that never
looked like a castle, such as the 69th Regiment's in New York, doesn't belong in the table.

## Stadiums

`timefly_core::landmarks::stadiums` compiles each row of `stadiums.json` into a rank 0
landmark in group `stadiums`. These venues keep the usual grading and ground reservation
and never caption. The shell receives the stable ID as `venue` on every stage.

The [model plans](../../crates/timefly_landmarks_civic/src/stadium/plans.rs) give each venue its
own section. Modern plans specify the field, roof, outline exponent, heights of the four
stands in metres (+X, +Z, −X, −Z), seating and facade. Ancient plans give wall height,
bay count and arena proportions. Use the catalog footprint for scale and bearing. Treat
the other dimensions, finishes and stand orientations as visual estimates. A single
section represents the venue throughout its life unless a refit or ruin is recorded.
When adding a site, add its plan under the same ID. A refit also needs an original plan.

The renderer adds individual details such as [Wembley's arch](https://populous.com/showcases/wembley-stadium),
[Beijing's lattice](https://www.herzogdemeuron.com/projects/226-national-stadium/),
[Pula's towers](https://www.visitpula.hr/see-do/arena-pula/) and
[Pompeii's exterior stairs](https://pompeiisites.org/wp-content/uploads/A-Guide-to-the-Pompeii-Excavations-2.pdf#page=34).
Toronto's SkyDome uses the same renderer through its named entry beside the CN Tower.
The Colosseum keeps its separate dated landmark model.

| Field | Meaning |
|---|---|
| `id`, `city`, `name` | Stable ID (lowercase letters, digits, hyphens), the city it stands in, its usual name |
| `style` | `amphitheatre` and `circus` (Roman), `bowl` (open 20th-century bowl), `canopy` (ring roof over the seats), `dome` (fully roofed) |
| `anchor`, `yaw_deg`, `rect` | Centre `[lat, lon]`, length axis clockwise from north, `[length, width]` in metres |
| `built` | Year it opened (negative BCE, no year zero) |
| `refit` | Optional year a modern ground switches from the original plan to the later one. Sources identify the change. |
| `disused` | Ancient styles only: year it was abandoned and began to fall to ruin |
| `gone` | Year it was pulled down or built over; it is not drawn from then on |
| `capacity` | Seats, where known |
| `kind` | `surveyed` (outline from OpenStreetMap) or `schematic` (size from capacity) |
| `sources` | At least one: the Wikidata item, plus the OpenStreetMap way or relation for a surveyed outline |

Rules used to compile it:

- A surveyed `rect` is the minimum bounding rectangle of the OpenStreetMap outline. A schematic one
  is length 150 m + capacity / 1000, width 0.82 × length, yaw 0.
- Modern fallback style for unkeyed models: `dome` where the stadium is roofed, `canopy` if built in 1990 or later, else `bowl`.
- Undated Roman sites stand from 80 (amphitheatres) or 100 (circuses), never before 70 BCE. Undated
  abandonment: amphitheatres 435 in the west and 530 in the east, circuses 500 and 600. Amphitheatres
  still whole today (Verona, Nîmes, Arles, Pula, El Djem) are never ruined.
- A named landmark takes precedence over a nearby stadium. Brasília’s city plan leaves the
  national stadium site clear, so both appear despite the overlap of their bounding circles.

Outlines derived from OpenStreetMap are © OpenStreetMap contributors, available under the
[Open Database License](https://opendatacommons.org/licenses/odbl/). Dates and capacities come from
Wikidata (CC0).

## Surveyed hills

`hills.json` is not a landmark table: it raises city hills that the region terrain's
one-arc-minute grid averages away (Mount Royal drew as a 125 m swell, Sugarloaf as a 30 m rise).
Each hill has an `anchor` (`[lat, lon]`), its cited `summit_m`, and `knobs_m` in the landmark
relief's form (`[east, north, top, radius]`, metres from the anchor). The knobs are fitted to
Copernicus GLO-30 by [`tools/bakers/fit_hills.py`](../../tools/bakers/fit_hills.py), which lists the
hills and writes the whole file; rerun it rather than editing the knobs by hand. It fits them
over the game's own ground under each hill (`real_bake_region`'s `hill_base_dump`), greedily
from the crests and then all together, so they smooth into one hill rather than a cluster of
domes with hollows between (Mount Royal and Urca, 2026-12-11 renders). The list order is the
order the game raises them in. The sea never drops a hill's knob, only rivers and lakes do. Arthur's
Seat is drawn here, not as a volcano (its schematic cone faceted on the 293 m grid). The game adds
them to the ground in regions drawn from today's terrain (26 ka and younger), unless the hill
lies under an ice cap (`timefly_core::landmarks::hills`). Ridged massifs (Victoria Peak, Lion's
Head, Penang Hill, the Uetliberg, the Kahlenberg, Mount Coot-tha) are left out: round knobs
fill their valleys.


Hadrian’s Wall uses the numbered milecastle positions in `sites/hadrians-wall.json`
to stream the frontier between Wallsend and Bowness. Coordinates 0–79 come from
Wikidata (CC0). The western terminus is approximate. The wall between positions,
the modeled areas of surviving fabric and the turret spacing are schematic.
`sites/castle-nick.json` contains the Castle Nick outline and its adjoining mapped curtain, derived from [OpenStreetMap contributors](https://www.openstreetmap.org/way/273116758) and distributed under [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). The outline is in local east/south metres and both curtain runs are in latitude/longitude, ordered east to west.

The late north gate narrows in accordance with the excavated phase recorded in [Northumberland HER N6561](https://keystothepast.info/search-records/results-of-search/results-of-search-2/site-details/?PRN=N6561). The Castle Nick entry supplies its north gate and the adjoining milecastle.
The other compounds in task 29 use dated parts in `sites/`, in local metres.

**Task 42.** Shanghai, Chambord, the Gateway Arch, Spring Temple Buddha, the Space Needle, Burj Al Arab and Silbury Hill use schematic architecture from the sources in each entry. The Gateway Arch follows the weighted catenary with tapering triangular sections. Dubai's original island, later terrace and bridge follow OpenStreetMap contributors' geometry (ODbL, ways 10275924 and 10275944); the dated reclamation is also recorded in the hydrology table. Silbury uses the Environment Agency’s 1 m bare-earth LiDAR survey ([OGL 3.0](https://environment.data.gov.uk/dataset/13787b9a-26a4-4775-8523-806d13af58fc)), sampled at 4 m above a 148.8 m ODN datum in `sites/silbury-dtm.json`. The ungraded world elevation tile reads 166.5 m here. The surveyed mound varies from the 149 m ditch to a 187.5 m summit. The two mesh triangles in each cell also set the fly’s clearance. The prehistoric summit profile remains uncertain.

Chambord’s raised garden terrace and its two footbridges follow the Grand Canal and Petit Canal shorelines. The IGN bare-earth survey puts the terrace near 77.2 m and the palace courtyard at 77.8 m. The one-minute terrain reads 87.1 m near the garden. The 1684 terrace, 1734 parterres, simpler 19th-century lawns and modern restoration follow the [estate’s chronology](https://www.chambord.org/en/le-domaine/le-chateau-et-ses-abords/les-jardins-a-la-francaise).

**Channel Tunnel (131).** Castle Hill and Beussingue are separate terminal entries. Local x/z coordinates in `sites/channel-terminals.json` are metres east/south of the respective anchors. Surface tracks follow OpenStreetMap contributors' Getlink railway ways (ODbL) with 1.8 m line simplification. Covered loops and running tunnels end at their mapped mouths. Halls follow the mapped outlines. Platform faces and ramps approximate the surveyed track spacing. Historical layouts follow Transmanche Link's construction photographs and the UK and French investigators' overview. The mapped vehicle aprons and loading roads follow the OSM parking and service-road outlines. The suppressed edges in `sites/channel-buried-tracks.json` are the generalised RailGlobe segments that trace the two underwater bores and the covered ends of the shuttle yards. They use lexicographically ordered endpoint pairs in 1e-5 degrees [longitude, latitude]. Nearby public main lines continue to use the railway tiles.

The Beussingue portal cut and its hillside use IGN RGE ALTI, sampled on an 8 m grid from the [Géoplateforme elevation service](https://geoservices.ign.fr/services-geoplateforme-altimetrie). The track approach is about 3 m NGF and the ground climbs to 33 m above sea level behind the portals. Castle Hill uses a lower-resolution interpolation of Copernicus GLO-30 tile N51 E001. The grid rises toward the mapped hill and blends into the simulation ground over its outer rows at both sites. Concrete openings remain clear up to the back of each gallery.

**Castel dell’Ovo, Prague Castle and the Brandenburg Gate (132–134).** The Megaride rock, the castle footprint, the three causeway segments and the Prague castle perimeter follow the OpenStreetMap contributors' ways identified in the stage sources (ODbL). Naples has a separate harbour distance grid for the water beside its islet. The Angevin and Aragonese stages, Prague's successive churches and palaces, and Berlin's gate, Quadriga and border barriers are schematic. Prague's 1929 stop shows the completed, consecrated cathedral. Berlin's 1776 stop shows its earlier customs gate and 1991 shows the reopened roadway.

At St Louis the surveyed Mississippi replaces the Natural Earth line through downtown. In Berlin the Spree’s mapped bends replace the HydroRIVERS chord north of the Brandenburg Gate. Berlin Cathedral and the Pergamon Museum stand on their mapped outlines beside it (Overture Maps 2026-12-16). The corresponding water levels and shore widths are recorded in `data/hydrology/gorges.json` and the course joins in `data/hydrology/surveyed_reaches.json`.

## World architecture

The [site models](../../crates/timefly_landmarks/src/world) starting at rank 146 use
`world_site` and a stable `site` key. The optional `phase` selects an earlier form.
Sources in each stage identify the site, its history and references for the design.
These are schematic exterior reconstructions. Coordinates are approximate site centres.
Footprints, bearings, colours, subsidiary buildings and construction progress are visual
estimates. Dates represent the milestones depicted, including foundations for some works
that took decades. The game uses the last stage reached at a given stop.

Ranks 210–273 add eight groups of eight sites. Each group contains two parks,
two passenger stations, two mosques and two temples, in that order. For large
parks the model covers a focal area, such as the Supertree Grove in Singapore
or the terrace at Park Güell. The High Line covers a section in Chelsea.
Ground clearings follow those local footprints.

Philae shares rank 256 between two locations. The original island has a
`moved` stage during dismantling, so the game releases its footprint before
the Agilkia entry becomes visible in 1980. The flood stage represents a high
water view. Water levels, planting and cliff profiles within these models
are schematic. Approximate years such as 800 for Kailasa and 900 for the
later Palenque roofline distinguish historical periods. They do not date
particular structural changes to an exact year.

Ranks 274–277 cover the Registan, Ta Prohm, Bayon and Konark. Registan models
the three surviving madrasas as they join the square. The earlier khanaqah
and caravanserai are outside the reconstruction. The dome date of 1972 stands
for the early 1970s. Ta Prohm covers the inner three enclosures. Its 1600
stage represents gradual forest growth, and the 2022 stage restores the Hall
of Dancers. Bayon uses a single representative plan around 1200. Konark’s
lost tower is conjectural. The fragment reflects an 1837 view, and 1900
represents the subsequent ruin without assigning a precise collapse date.

Ranks 278–285 model selected university precincts from Oxford to Stanford.
Each date marks the appearance of the featured architecture, independent of
the university's founding. The plans, heights and intermediate phases are
schematic. A tower or hall used to locate the site can be off-centre within
the modeled footprint. UNAM uses an original pattern to suggest the palette
and scale of the library's stone mosaics. The Virginia and Stanford stages
distinguish the original roofs, damaged shells and rebuilt silhouettes.

Ranks 286–293 add a second set of university buildings. King’s College
gains the Gibbs Building and the later Front Court screen. At Otago the
tower precedes its clock. The Aula Magna model shows the roof and adjoining
plaza from outside. The interiors of these buildings are omitted.

Ranks 294–301 represent eight theme parks through individual attractions,
entrances or building shells. Dates refer to the featured structure. These
are static, schematic exteriors. The tracks suggest the characteristic
inversions and runouts, and the Star Flyer chairs are shown in motion at a
fixed height. The models omit branding, interiors and most park grounds.

### City landmarks

Ranks 302–893 use original schematic plans in `world/city`. The selection
and place names adapt the [Detailed City Experience inventory](https://en.wikipedia.org/w/index.php?title=Detailed_City_Experience&oldid=1388604165#List_of_landmarks)
by Wikipedia contributors (29 November 2026, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)).
The selection excludes existing models and limits the Bay Area to highlights.
No Apple geometry or textures are used.

Each stage represents one characteristic form. Its year identifies an opening,
completion or representative era. Some complexes combine later additions, and
districts, campuses and transport sites focus on a recognizable portion.
Dimensions, bearings and placements are approximate. The footprint encloses
all detail levels. Sources in each stage identify the place or location.

### Bridges

Ranks 894–925 use original schematic geometry in `world/crossings`. Bearings
and centres were checked against [OpenStreetMap contributors](https://www.openstreetmap.org/copyright).
The dates mark representative forms, including the reconstructed bridges at
Mostar, Iwakuni and Portugalete. Q’eswachaka represents the Inca tradition,
not the age of the current ropes. Moving bridges are shown at rest.

Dimensions, bank profiles and water levels are approximate. While a bridge
stands, its fixed datum also anchors the local banks, channel and approaches.
These features resolve sub-grid detail for the renderer and flight collision.
At Avignon and Kintai the channels persist between the loss of one bridge
and the construction of its successor. After Old London Bridge disappears,
the tidal channel stays marked for rock placement without grading the banks.
These sites have no landmark mesh, collision or reservation while absent.

Road and path connections use the deck ends in
`timefly_settlement/src/roads/grades/approaches.rs`. Keep these in sync
with curved decks, separate carriageways and dated changes of use. Each
approach looks for a ground street on the active map. In periods with
sparse coverage, short conjectural access lanes follow the bank. They
reserve generated lots without creating surveyed streets or addresses.
Rail-only crossings follow the track alignment separately.
The model and the landing profiles in
`timefly_worldgen/src/generate/surveyed_valleys/crossings.rs` use metres
along and across the same axis. Update both when changing the span.

Rebuild `sites/bridge-valleys.bin` with `uv run tools/bakers/bake_bridge_valleys.py`
after changing anchors or bearings. Each record holds the ID suffix (24 bytes,
zero padded), sample spacing in metres (u16), then 81 × 81 elevations (i16,
little endian, complemented on water). The bake uses Copernicus DEM GLO-30
and ESA WorldCover 2021 v200. The survey blends into the regional field.
Rialto and Old London Bridge retain the game's island and historic city
surfaces outside the local grading.

The Øresund model covers the bridge between Peberholm and Sweden. The
undersea tunnel is omitted. The double-decker living root bridge has an
estimated date. London’s changing shopfronts and Avignon’s successive losses
are condensed into representative stages. The Avignon remnant uses the
same alignment as the full crossing, with only its four surviving spans.

#### Original spans and city bridges

The bridge profiles in `crossings/originals.rs` cover the fixed-height city
bridges and selected older crossings. The Gardon and Arno already have
surveyed channels in `data/hydrology/gorges.json`. Keep their water levels.
The elevation file also includes the two valley surveys for Pont du Gard
and Millau, keyed by full site ID. The road on the east face of Pont du Gard
uses negative local Z. At Millau, the river crosses the curved road between
piers, about 570 m before the midpoint.

The December 13 flight pass used the shipped road and railway centrelines
to refine the catalogue bearings. These supersede the earlier placement
audit for Williamsburg (111.8°), Queensboro (119.85°), Triborough (150.1°),
Hell Gate (134.5°) and the Forth Bridge (344.7°). Each bearing runs clockwise
from north along model X. The San Diego–Coronado deck follows the midpoint
of the two mapped carriageways. Its cleared spots follow the same bend.
Keep the unoccupied parts of the bounding box available to other roads.

Landing heights and the shape of the banks are schematic. The small city
channels restore local water below the span between regional samples. They
do not survey the entire waterway. Check the two sides independently, and
look for a second road or railway crossing the opening. When a model owns
the track grade, use the same injected approach heights for its trains.

### Carthage

Ranks 926–927 show two parts of [ancient Carthage](https://whc.unesco.org/en/list/37/).
The [metalworking yards](https://www.sciencedirect.com/science/article/pii/S0305440316300036)
on Byrsa precede the late Punic courtyard homes and shops. After the siege
of 146 BCE the footings remain until Roman construction covers them. The
excavated quarter becomes visible again in the modern era. The [Antonine
Baths](https://www.patrimoinedetunisie.com.tn/en/monuments/the-antoninian-baths/overview/)
have paired bathing suites and vaulted halls. Their roofs fall in stages.

These models are schematic. Heights, colours, room layouts and the dates of
gradual changes are approximate. The [city history](../culture/cities/histories.json)
places the wider street grid and housing around Byrsa in two phases. The
break between 146 BCE and 29 BCE represents the loss of the dense city.
Scattered settlement and the short-lived colonial attempt are omitted.
Compare 36.853056° N, 10.323056° E at the 230 BCE, 250 CE and present
stops. The earlier workshops, Roman baths and excavated remains are visible
at those stops respectively. The slider steps over the late Punic houses
and the gap after the siege. Exact-year scenes can show those phases.

### Semuc Champey

Rank 928 models the [limestone bridge above the Río Cahabón](https://turismo-sigap.conap.gob.gt/rutas-turisticas/ruta-aventura-dentro-de-la-selva-verapaces/monumento-natural-semuc-champey/)
in Alta Verapaz, Guatemala. The [mapped pool outline](https://www.openstreetmap.org/relation/9303343)
from OpenStreetMap contributors (ODbL, via OpenFreeMap) guides the extent
and bearing. The [Guatemalan tourism guide](https://biblioteca.inguat.gob.gt/Digital/Doctos%20virtuales/Guia%20turistica%20Las%20Verapaces.pdf#page=8)
describes seven stepped pools. Pale green shelves surround deeper turquoise
centres. A small hillside channel feeds the first pool. The last drains
through a spill channel above the bridge, separate from the main river.
An overhanging ledge and mossy rocks frame the hillside source.
The drops, shorelines of individual pools and clear-water colours
are illustrative. The model uses the same form throughout the cultural stops.
It does not simulate seasonal runoff or the underground channel.

### Terraced waters

Ranks 929–934 use the `terraced_water` generator. The six models share a
cross-section format. Each row sets the water level, banks and number of
basins. Local palettes shade each pool from the centre to the rim. The
dimensions, depths, colours and drops are illustrative. Modelled water is
static and does not change the regional river network.

All seven sites use [short watercourses](../../crates/timefly_landmarks_art/src/watercourse.rs)
at the top and bottom. Each channel joins an opening in the end pool at
its water level. These are local interpretations of the flow. Their outer
ends, including the bays at Rotomahana, stop within the landmark footprint.
The spring heads, channel paths and water levels are approximate.

At Millpu and Semuc Champey, the stream extends under a rock shelf.
Huanglong, Pamukkale and the two silica terraces have shallow ledges
around a darker spring basin. At Sastavci, the source is a longer stretch
of open lake with wooded banks. The ledges and vegetation illustrate how
the water meets the surrounding land. The individual openings and vents
are artistic interpretations.

The [local valley profiles](../../crates/timefly_core/src/works/grade/terraces.rs)
supply the relief missing at regional grid resolution. Overlapping hills
and rounded channels shape the terrain under the banks, paths and trees.
The terrain and [pool models](../../crates/timefly_landmarks_art/src/terraces.rs)
share a height reference. The profiles are illustrative. When moving a
pool, check the ground clearance and vegetation footprint at its new position.

| Site | Latitude, longitude | Scene |
| --- | --- | --- |
| [Millpu](https://consultasenlinea.mincetur.gob.pe/fichaInventario/index.aspx?cod_Ficha=11029), Peru | −13.75035, −74.13197 | A lagoon and falls feed twenty representative pools and a winding canyon stream |
| [Huanglong](https://whc.unesco.org/en/list/638/), China | 32.72596, 103.83324 | A [spring-fed channel](https://www.swdzgcdz.com/cn/article/pdf/preview/20090123.pdf) through the golden-rimmed Five-Colour Ponds |
| [Pamukkale](https://whc.unesco.org/en/list/485/), Türkiye | 37.92361, 29.12083 | A thermal spring, wet and dry calcite shelves and a shallow runoff basin |
| [Sastavci](https://np-plitvicka-jezera.hr/wp-content/uploads/2023/04/Vodic-za-vodice.pdf#page=116), Croatia | 44.902983, 15.609318 | The end of Novakovića Brod and the cascades draining into the Korana |
| [Te Otukapuarangi](https://teara.govt.nz/en/photograph/6444/bathing-at-the-white-terrace), New Zealand | −38.2593, 176.4238 | Pink silica terrace before 1886 |
| [Te Tarata](https://teara.govt.nz/en/photograph/6444/bathing-at-the-white-terrace), New Zealand | −38.2563, 176.4329 | White silica terrace before 1886 |

The models use one representative form across cultural stops. Both
[silica terraces](https://teara.govt.nz/en/hot-springs-mud-pools-and-geysers/page-2)
descend from a hot spring to a short section of the old lakeshore. At Lake
Rotomahana both terraces disappear in 1886, the year of the [Tarawera
eruption](https://www.gns.cri.nz/news/scientists-reaffirm-earlier-findings-on-the-fate-of-pink-and-white-terraces/).
Compare 1850 CE with today. The [historic locations](https://doi.org/10.1080/03036758.2018.1474479)
are approximate. The models do not reconstruct the old lake basin or any
submerged remnants. Present-day paths and buildings for both locations
share a single [survey window](../buildings/modern/natural.json).

## Osaka Castle and Edo Castle

Two castles (ranks 1179–1180, [`world/japan/`](../../crates/timefly_landmarks_castles/src/world/japan/mod.rs))
share one kit of keeps, turrets, gates, walls, moats and bridges. Each is drawn from a dated plan
(`sites/osaka-castle.json`, `sites/edo-castle.json`), whose `phases` say until which year each
part stands:

- **Osaka** from 1585: Hideyoshi's black and gold keep, the burned site of 1615, the shogunate's
  rebuilding with its white keep of 1626, the castle without a keep from 1665 (and without two of its
  gatehouses from 1783 to 1848), the barracks years from 1868, and the concrete keep of 1931.
- **Edo** from 1607: the three great keeps of 1607, 1623 and 1638, the castle without one after
  the fire of 1657, and from 1868 the Imperial Palace, with today's palace of 1968.
- **Plans**: the moats, stone walls, bridges and surviving buildings are
  [OpenStreetMap contributors'](https://www.openstreetmap.org/copyright) (ODbL 1.0) by way of
  Overture Maps. The lost halls and mansions are schematic, laid out within the surviving wards;
  so is Hideyoshi's castle, whose walls lie buried under the shogunate's.
- **Osaka's lost outermost moat** (`canal_sources/osaka.json`, compiled into `canals.tfc2`): the
  Higashi-Yokobori, still water today, the Nekoma stream, filled by 1957, and the dry Karahori to
  the south, filled after the winter siege of 1614–1615.

## Isfahan's great square

Naqsh-e Jahan Square (rank 1185) and the Sheikh Lotfollah Mosque on its east side (rank 1186) join
the Shah Mosque at its south end ([`world/isfahan.rs`](../../crates/timefly_landmarks_west_asia/src/world/isfahan.rs)):

- **Stages**: the ground laid out from 1598 with one storey of shops and the palace's gatehouse;
  from 1619 two storeys, Ali Qapu's tower and terrace, the bazaar's gate, and the channel and
  trees Pietro della Valle described; then today's lawns and pool. No source here dates the lawns,
  so 1936 is an estimate from the square's restoration in the 1930s.
- **Plan**: the fronts of the ranges, the palace, the gate, the pool and the mosque's outline are
  [OpenStreetMap contributors'](https://www.openstreetmap.org/copyright) (ODbL 1.0) by way of
  Overture Maps. Heights and the shops' bays are the builder's.

## Historic Suzhou

Suzhou's historic city model combines continuous settlement records, sequential city walls, a
painted canal network and six multi-era landmarks (ranks 935–940,
[`world/suzhou.rs`](../../crates/timefly_landmarks_east_asia/src/world/suzhou.rs)):

- **Canals** (`canal_sources/suzhou.json`, baked by `tools/bakers/bake_suzhou.py`): painted
  reaches from [OpenStreetMap contributor data](https://www.openstreetmap.org/copyright) (ODbL
  1.0) via Overture Maps release `2026-11-18.0`, covering the 514 BCE Outer City Moat (`外城河`),
  Xujiang (`胥江`), Shangtang Canal (`上塘河`), the 825 CE Shantang Canal (`山塘河`), radiating
  approach waterways (`娄江`, `相门塘`, `葑门塘`, `西塘河`) and the internal Pingjiang-era
  canal grid skeletonized from elongated water polygons inside the moat.
- **City walls** (`data/culture/cities/walls.json` and `walls.tfl`): two sequential traced
  enclosures on the moat-inset circuit fitted to the surviving `barrier=city_wall` polygons, with
  openings at the nine historic gates — rammed earth (`suzhou-earth`, 514 BCE–922 CE) and brick
  ramparts (`suzhou-brick`, 922–1958 CE).
- **Landmarks** (`landmarks.json`, WGS84 anchors verified against OpenStreetMap / Overture Maps):
  Tiger Hill and Yunyan Pagoda (935), Beisi Pagoda at Bao’en Temple (936), Panmen Gate and Ruiguang
  Pagoda (937), the Humble Administrator’s Garden (938), Baodai Bridge (939), and Hanshan Temple
  with Maple Bridge (940).

## Historic Yazd and Badgirs

Yazd's historical model combines continuous settlement records, sequential earthen city walls,
city-wide custom rooftop windcatchers (*badgirs*), and seven multi-era landmarks (ranks 941–947,
[`world/yazd.rs`](../../crates/timefly_landmarks_west_asia/src/world/yazd.rs)) textured with triplanar PBR
finishes:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): corrects
  Chandler's `"Yadz"` spelling to `"Yazd"` (former name *Issatis* until 400 CE), bridges the
  1396–1800 observation gap, and anchors pre-1960 footprints on the UNESCO Historic City core
  (`[31.9005, 54.3685]`) while preserving `[31.89661, 54.36068]` for modern GHSL alignment.
- **City walls** (`data/culture/cities/walls.json` and `walls.tfl`): sequential adobe circuits
  with gate openings — the inner Kakuyid wall (`yazd-kakuyid`, 1040–1346 CE) enclosing Fahadan and
  the Jameh Mosque, and the expanded Muzaffarid outer rampart (`yazd-muzaffarid`, 1346–1935 CE)
  enclosing Amir Chakhmaq while leaving Dowlat Abad Garden outside the western wall.
- **Rooftop badgirs** (`crates/timefly_core/src/settlement/city/badgir.rs` and
  `Design::RoofBadgir`): sculpted mud-brick windcatchers with battered shafts, brick frieze
  collars, open corner piers, crossed louver baffles, and stepped Yazdi crowns placed across
  Yazd's historic fabric from 1000 CE onward (and retained across the UNESCO core today), plus
  neighbouring Iranian plateau desert towns (Meybod, Ardakan, Kerman, Kashan, and pre-2004 Bam).
- **Landmarks** (`landmarks.json`, ranks 941–947): Dowlat Abad Garden and its 33.8 m octagonal
  badgir (941), Shesh Badgir Ab Anbar (942: three badgirs in 1834, six in 1865), Jameh Mosque of
  Yazd (943: Kakuyid, Muzaffarid dome, and 52 m twin Safavid minarets), Amir Chakhmaq Complex
  (944), Fahadan Quarter & Ziya’iyya Madrasa (945), the twin Zoroastrian Towers of Silence (946),
  and Yazd Atash Behram (947).

## Historic Cairo

Historic Cairo's multi-era model closes the Roman/Byzantine gap between Memphis and Fustat,
replaces the generic procedural stone ring with traced Fatimid and Ayyubid ashlar walls, restores
the Khalij al-Misri canal and historic ponds, preserves UNESCO Historic Cairo under modern surveys,
and adds ten triplanar-PBR landmarks (ranks 948–957,
[`world/cairo.rs`](../../crates/timefly_landmarks_africa/src/world/cairo.rs)):

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): models Memphis's
  decline through 400 CE, adds Roman/Byzantine **Babylon** (30 BCE–641 CE, Old Cairo), bridges
  Fustat (641–970 CE), and names Cairo's Fatimid/Mamluk phase *al-Qahira* until 1517 CE.
- **City walls** (`data/culture/cities/walls.json` and `walls.tfl`): sequential cut-stone circuits
  with gate openings — Badr al-Jamali's Fatimid enclosure (`cairo-fatimid`, 1087–1176 CE) and
  Saladin's expanded Ayyubid ramparts (`cairo-ayyubid`, 1176–1870 CE).
- **Canal and ponds** (`canal_sources/cairo.json`, compiled into `canals.tfc2`): the painted
  **Khalij al-Misri** (100–1897 CE), traced from today's Port Said Street and smoothed, run west
  at its mouth to the Nile as the game draws it (about 1.3 km from the old bank), and followed on
  past the city through its fields to al-Khusus, where it thins out, **Birkat al-Fil** (970–1825
  CE), and **Birkat al-Azbakiyya** (1476–1869 CE).
- **Urban fabric** (`crates/timefly_core/src/settlement/city/cairo.rs`): dense neighbourhood mosque
  skyline (`CAIRO_MOSQUE_SHARE = 0.62`) from 970 CE onward, Khedivial Downtown transition to
  `Style::Modern` from 1870 CE, and UNESCO Historic Cairo core preservation (1950, 1991, and 2026
  including Present-day Overture surveys).
- **Landmarks** (`landmarks.json`, ranks 948–957): Citadel of Saladin & Mosque of Muhammad Ali
  (948), Mosque-Madrasa of Sultan Hassan & Al-Rifa’i (949), Al-Azhar Mosque (950), Qalawun Complex
  & Bayn al-Qasrayn (951), Bab al-Futuh & Al-Hakim Mosque (952), Bab Zuwayla & Al-Mu’ayyad Mosque
  (953), Mosque of Amr ibn al-As (954), Babylon Fortress & Hanging Church (955), Northern Cemetery
  (Faraj ibn Barquq & Sultan Qaytbay, 956), and the Egyptian Museum at Tahrir (957).

## Historic Alexandria

Historic Alexandria bridges the classical Ptolemaic/Roman polis, the medieval Arab enclosure,
Ottoman Turkish Town, and the Belle Époque Eastern Harbour Corniche:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): bridges the
  900–1150 CE Fatimid port gap (`1026 CE: 75,000`, `interpolate_gaps: true`) and adds alternate
  names *al-Iskandariyya* and *Alexandria ad Aegyptum*.
- **City walls** (`walls.json` and `walls.tfl`): sequential cut-stone circuits —
  `alexandria-ancient` (320 BCE–870 CE) and `alexandria-arab` (870–1855 CE, keeping Ottoman Turkish
  Town open on the isthmus).
- **Waterway** (`canal_sources/alexandria.json`, compiled into `canals.tfc2`): the ancient
  Khalij al-Iskandariyya (320 BCE, 14 m), Muhammad Ali's enlarged Mahmudiya Canal (1820 CE, 24 m),
  and culverted removal (2020 CE).
- **Urban fabric** (`crates/timefly_core/src/settlement/city/alexandria.rs`): Hellenistic
  Hippodamian / Roman Castrum `mediterranean-stone` grid (331 BCE–641 CE), Corniche Downtown
  modernization from 1860 CE, and Anfushi / Terbana Turkish Town preservation across 1950, 1991,
  and 2026 including Present-day Overture surveys.
- **Landmarks** (`landmarks.json`, ranks 982–987,
  [`world/alexandria.rs`](../../crates/timefly_landmarks_africa/src/world/alexandria.rs)): Pharos
  Lighthouse & Citadel of Qaitbay (982), Mouseion & Great Library (983), Caesareum & Cleopatra's
  Needles (984), Kom el-Dikka (985), Mosque of Abu al-Abbas al-Mursi (986), and Ras el-Tin Palace
  (987).

## Historic Damascus

Historic Damascus models the continuous Aramaean, classical, Umayyad, Ayyubid, Ottoman, Mandate,
and UNESCO Old City layers along the Barada River:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): bridges the
  Hellenistic/Roman gap (`-200 CE: 35,000`, `100 CE: 45,000`) and Abbasid/Fatimid gap
  (`950 CE: 65,000`), adding alternate names *Dimashq* and *al-Sham*.
- **City walls** (`walls.json` and `walls.tfl`): traced Roman-to-surviving ashlar circuit
  (`damascus-walls`, 64 BCE–present) with authentic gate openings.
- **River and canals** (`canal_sources/damascus.json`, compiled into `canals.tfc2`): the painted
  **Barada River** (1000 BCE–present), **Banyas Branch and Citadel Moat** (1000 BCE–1960 CE), and
  **Qanawat Irrigation Branch** (1000 BCE–1950 CE). The river follows its bed of today from
  the gorge to the Ghouta oasis, whose fields it waters, and thins out toward the lake of
  al-Utayba. The Banyas follows its open bed, then a guessed line past the Tekkiye to the river;
  the Qanawat follows today's Qanawat Street, with a guessed line from Rabweh, and ends at the
  old city's west wall, past which it went on in pipes.
- **Urban fabric** (`crates/timefly_core/src/settlement/city/damascus.rs`): classical
  Hippodamian / Castrum `mediterranean-stone` grid (332 BCE–636 CE), elevated mosque density
  (`DAMASCUS_MOSQUE_SHARE = 0.50`) from 705 CE, western Mandate boulevards from 1900 CE, and UNESCO
  Walled Old City preservation across 1950, 1991, and 2026 including Present-day Overture surveys.
- **Landmarks** (`landmarks.json`, upgraded `umayyad` rank 255 + ranks 988–993,
  [`world/damascus.rs`](../../crates/timefly_landmarks_west_asia/src/world/damascus.rs)): Temple of Hadad /
  Jupiter / St. John Cathedral / Umayyad Mosque (255), Citadel of Damascus (988), Azem Palace
  (989), Khan As'ad Pasha (990), Bab Sharqi & Straight Street Gate (991), Tekkiye Sulaymaniyya
  (992), and Hejaz Railway Station (993).

## Beijing (historic layers & monuments)

- **Urban history & successive centres** (`data/culture/cities/cities.json`, `histories.json`,
  `data/culture/sites/historical_centres.json`): extends Beijing back to the Yan capital at Ji
  (770 BCE) alongside the Western Zhou site at Liulihe (1045–770 BCE), models the 1215 Mongol sack
  of Zhongdu, relocates the urban core across Guang'anmen (Ji / Youzhou / Liao Nanjing), Jin
  Zhongdu (1153), Yuan Dadu (1267), and Ming–Qing Beijing (1368), and suppresses the misplaced
  pre-Ming OHM point at Tiananmen (node 8372709808).
- **City walls** (`walls.json`, `walls.tfl`): adds sequential traced circuits for Jin Zhongdu
  (`beijing-zhongdu`, 1153–1215) and Yuan Dadu (`beijing-dadu`, 1267–1368) alongside the Ming
  Inner (1420–1965) and Outer (1553–1957) walls.
- **Imperial waterways** (`canal_sources/beijing.json`, `canals.tfc2`): adds the Three Seas /
  Taiye Lake (1179, expanded 1267), Changhe canal (1292, widened 1750), Kunming Lake (1750), and
  the Ming Inner City Moat (1420).
- **Landmarks** (`landmarks.json`, ranks 958–966): Lugou / Marco Polo Bridge (958), Tiananmen Gate
  (959), Tiananmen Square (960), Drum and Bell Towers (961), Beihai White Dagoba (962), Yonghe
  Temple (963), Old Summer Palace / Yuanmingyuan (964), Zhengyangmen / Qianmen (965), and Ming
  Tombs Changling (966), plus the Kunming Lake apron on the Summer Palace and the 1959 Workers'
  Stadium (`stadiums.json`).

## Historic Hanoi

- **Urban history & precursor sites** (`data/culture/cities/cities.json`, `histories.json`,
  `data/culture/sites/historical_centres.json`): adds **Cổ Loa** (257–179 BCE and 939–944 CE) and
  **Long Biên (Tống Bình)** (111 BCE–866 CE) alongside **Đại La** (866–1010 CE), extends Hanoi's
  recorded capital history back to **1010 CE** (Thăng Long, including 1285 Mongol and 1407–1427
  Ming dips), and lowers Red River Delta ground-level timber/brick housing to 1010 CE
  (`crates/timefly_core/src/settlement/southeast_asia.rs`).
- **City walls** (`walls.json`, `walls.tfl`): adds **Đại La** (`hanoi-dai-la`, 866–1805), **Thăng
  Long Imperial Citadel** (`hanoi-thang-long`, 1010–1805), and the **Nguyễn Vauban Citadel**
  (`hanoi-nguyen-citadel`, 1805–1894).
- **Waterways & regional reservoir** (`canal_sources/hanoi.json`, `canals.tfc2`,
  `hoa-binh-reservoir.json`, `reservoir_lakes.bin`): adds **West Lake (Hồ Tây)**, **Trúc Bạch
  Lake** (1620), **Hoàn Kiếm Lake**, the **Tô Lịch River** (866), and **Hòa Bình Reservoir**
  (1988, GRanD 5782, 116.0 m).
- **Landmarks** (`landmarks.json`, ranks 958–967, [`world/hanoi.rs`](../../crates/timefly_landmarks_southeast_asia/src/world/hanoi.rs)):
  Cổ Loa Citadel (958), Imperial Citadel of Thăng Long (959), Temple of Literature / Văn Miếu
  (960), One Pillar Pagoda (961), Trấn Quốc Pagoda (962), Hoàn Kiếm & Turtle Tower (963), St.
  Joseph's Cathedral / Báo Thiên Pagoda (964), Long Biên Bridge (965), Hanoi Opera House (966),
  and Ho Chi Minh Mausoleum / Ba Đình Square (967), plus **Hàng Đẫy Stadium** (1934/1958,
  `stadiums.json`).

## Historic Xi'an

Ten multi-stage monuments (ranks 994–1003, [`world/xian.rs`](../../crates/timefly_landmarks_east_asia/src/world/xian.rs))
trace Chang'an and Xi'an from the Neolithic to the present: Banpo Neolithic Village (994), Han
Weiyang Palace Qiandian Hall (995), Tang Daming Palace Hanyuan Hall (996), Giant Wild Goose Pagoda
(997, 5-storey 652 CE → 7-storey 704 CE), Small Wild Goose Pagoda (998, 15-storey 709 CE → 13-storey
after 1556), Huaqing Palace (999), South Gate / Yongningmen (1000), Drum Tower (1001), Bell Tower
(1002, 1384 → 1582), and Terracotta Army Pit 1 Hall (1003). The Xi'an City Moat and Chang'an
imperial pools (`xian-qujiang-pool`, `xian-taiye-pool`, `xian-kunming-pool`) are registered in
`canal_sources/xian.json` and compiled into `canals.tfc2`. Heihe Jinpen Reservoir (2001) is omitted
from `reservoir_lakes.{json,bin}` because its Overture surface area (`3.67 km²`) falls well below
the `100 km²` global reservoir threshold and a single 3-arc-minute cell (~`25.6 km²`).

## Historic Ur

Historic Ur (Tell el-Muqayyar, Iraq) models the Sumerian, Ur III, Old Babylonian, Kassite, and
Neo-Babylonian city along its Euphrates paleochannel:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): continuous
  occupation from 3800 BCE to 400 BCE anchored on the walled mound core (`30.9615, 46.1052`).
- **City walls** (`walls.json` and `walls.tfl`): oval mud-brick rampart (`ur-rampart`,
  2100–400 BCE) pierced by the North Harbour, West Harbour, and SE land gate.
- **Waterways** (`canal_sources/ur.json`, compiled into `canals.tfc2`): painted Euphrates
  paleochannel, North & West Harbours, and interior city canal (3500–400 BCE).
- **Landmarks** (`landmarks.json`, existing `ziggurat-of-ur` rank 68 + ranks 1048–1050,
  [`world/mesopotamia/ur.rs`](../../crates/timefly_landmarks_west_asia/src/world/mesopotamia/ur.rs)): Temenos Courtyard & E-nun-mah
  (1048), Giparu & Ningal Temple (1049), and Royal Cemetery & Ur III Mausolea (1050).

## Historic Uruk

Historic Uruk (Unug/Warka/Orchoi, Iraq) models the Uruk, Early Dynastic, Ur III, Babylonian, and
Seleucid/Parthian city along its internal canal network:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): continuous
  occupation from 3800 BCE to 300 CE with former names *Unug* and *Orchoi*.
- **City walls** (`walls.json` and `walls.tfl`): the ~8.7 km mud-brick Wall of Gilgamesh
  (`uruk-gilgamesh-wall`, 2800 BCE–300 CE) traced from OpenStreetMap way `1046022672`.
- **Waterways** (`canal_sources/uruk.json`, compiled into `canals.tfc2`): five painted reaches
  representing the main north–south canal trunk, twin side branches, and north/south harbour basins
  (3500 BCE–300 CE).
- **Landmarks** (`landmarks.json`, ranks 1051–1053,
  [`world/mesopotamia/uruk.rs`](../../crates/timefly_landmarks_west_asia/src/world/mesopotamia/uruk.rs)): Anu Ziggurat & White
  Temple / Bit Resh (1051), Eanna Precinct & Ziggurat (1052), and Irigal Sanctuary (1053).

## Historic Babylon

Historic Babylon (Hillah, Iraq) models the Old Babylonian, Kassite, Neo-Babylonian, Hellenistic,
and Parthian city across both banks of the Euphrates:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): continuous
  occupation from 1894 BCE to 200 CE for Iraq's Babylon (leaving Egypt's Babylon untouched).
- **City walls** (`walls.json` and `walls.tfl`): double inner circuit (`babylon-inner`,
  1800 BCE–200 CE, OSM way `1230319334`) and Nebuchadnezzar II outer enclosure (`babylon-outer`,
  600 BCE–200 CE, OSM way `901146569`).
- **Waterways** (`canal_sources/babylon.json`, compiled into `canals.tfc2`): painted
  inner moat, Libil-hegalla canal, and outer moat.
- **Euphrates** (`../hydrology/`): along the west side of the inner wall until 200 CE (`rivers_past.json`), and in
  today's bed up to 450 m further west after that (`surveyed_reaches.json`, `babylon`).
- **Landmarks** (`landmarks.json`, ranks 1054–1058,
  [`world/mesopotamia/babylon.rs`](../../crates/timefly_landmarks_west_asia/src/world/mesopotamia/babylon.rs)): Etemenanki Ziggurat
  (1054), Esagila Temple (1055), Ishtar Gate & Processional Way (1056), Southern Palace of
  Nebuchadnezzar II (1057), and Greek Theatre of Babylon (1058). The Hanging Gardens (2105) are in
  [The missing wonders](#the-missing-wonders).

## Historic Nineveh

Historic Nineveh (Ninua / Kuyunjik, Mosul, Iraq) models the Bronze Age citadel and Neo-Assyrian
imperial capital along the Khosr River:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): continuous
  occupation from 2500 BCE to 612 BCE with former name *Ninua*.
- **City walls** (`walls.json` and `walls.tfl`): Kuyunjik citadel earthwork (`nineveh-citadel`,
  1800–700 BCE, OSM way `559435626`) and Sennacherib's 12 km limestone-faced wall
  (`nineveh-sennacherib`, 700–612 BCE, OSM way `202644722`, split at mapped gates and Khosr river
  crossings).
- **Waterways** (`canal_sources/nineveh.json`, compiled into `canals.tfc2`): Khosr River
  (continuous to present) and Sennacherib's eastern defensive moat (700–612 BCE).
- **Landmarks** (`landmarks.json`, ranks 1059–1062,
  [`world/mesopotamia/nineveh.rs`](../../crates/timefly_landmarks_west_asia/src/world/mesopotamia/nineveh.rs)): Southwest Palace of
  Sennacherib (1059), North Palace of Ashurbanipal (1060), Nebi Yunus & Ekal Masharti Arsenal
  (1061), and Nergal Gate (1062).

## Historic Hattusa

Historic Hattusa (Boğazkale, Turkey) models the Hittite capital from Hattusili I's refoundation to
its abandonment after the Bronze Age collapse:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): occupation from
  1650 BCE to 1180 BCE, centred between the Lower City and the Upper City (`40.0148, 34.617`).
- **City walls** (`walls.json` and `walls.tfl`): the stone-socled mud-brick casemate circuit
  (`hattusa-walls`, 1550–1180 BCE, masonry) round the Lower and Upper City, a schematic course
  split at the Lion, Sphinx (Yerkapı), and King's Gates.
- **Landmarks** (`landmarks.json`, ranks 1063–1067,
  [`world/hattusa.rs`](../../crates/timefly_landmarks_west_asia/src/world/hattusa.rs)): Büyükkale royal
  citadel (1063, Old Kingdom and Empire phases), Great Temple of the Storm God and Sun Goddess of
  Arinna (1064), Lion Gate (1065), Yerkapı rampart with its postern tunnel and Sphinx Gate (1066),
  and the Upper City temple quarter (1067). All stand ruined after 1180 BCE.

## Historic Thebes (Waset)

Historic Thebes (Luxor, Egypt) adds the New Kingdom and Late Period monuments of both banks beside
the existing `karnak` and `hatshepsut` (Deir el-Bahari) landmarks, which are unchanged:

- **Settlement history**: Waset's existing history (2054–662 BCE) already covers it.
- **Waterways** (`canal_sources/thebes.json`, compiled into `canals.tfc2`): Amenhotep III's
  Birket Habu harbour basin and its channel to the Nile, holding water for his jubilees
  (1361–1330 BCE) and gone after.
- **Landmarks** (`landmarks.json`, ranks 1068–1073,
  [`world/thebes.rs`](../../crates/timefly_landmarks_africa/src/world/thebes.rs)): Luxor Temple (1068,
  Amenhotep III's core, then Ramesses II's pylon, obelisks, and court; one obelisk gone to Paris
  from 1836), the 2.7 km Avenue of Sphinxes to Karnak (1069, Nectanebo I, buried, then restored and
  reopened in 2021), Medinet Habu (1070), the Ramesseum (1071), Malkata palace (1072), and the
  walled workmen's village of Deir el-Medina (1073).

## Zhengzhou Shang City

The Erligang-period Shang capital under modern Zhengzhou (Henan, China):

- **Settlement history**: the existing Zhengzhou phase (1599–1299 BCE) already covers it.
- **City walls** (`walls.json` and `walls.tfl`): the ~7 km rammed-earth inner wall
  (`zhengzhou-shang-wall`, 1550–1300 BCE, rampart) traced from its surviving sections mapped as
  OpenStreetMap `historic=city_wall` ways, with schematic joins across the lost stretches.
- **Landmarks** (`landmarks.json`, rank 1074,
  [`world/zhengzhou.rs`](../../crates/timefly_landmarks_east_asia/src/world/zhengzhou.rs)): the palace
  platforms in the north-east of the walled city (1074), thatched halls on rammed-earth
  foundations, ruined after 1300 BCE.

## Historic Linzi

Linzi (Zibo, Shandong, China), capital of the state of Qi:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): occupation from
  Duke Xian's move c. 859 BCE to the end of the Western Jin (300 CE), centred on the Great City
  (`36.87, 118.356`).
- **City walls** (`walls.json` and `walls.tfl`): the Great City rampart (`linzi-great-city`,
  550 BCE–300 CE) and the Tian Qi Small City (`linzi-small-city`, 386 BCE–300 CE) reaching into
  its south-west corner. Both courses are schematic.
- **Landmarks** (`landmarks.json`, ranks 1075–1076,
  [`world/linzi.rs`](../../crates/timefly_landmarks_east_asia/src/world/linzi.rs)): Huangongtai, the
  terraced palace platform in the Small City (1075), and the Jixia Academy halls by the west gate
  (1076).

## Historic Mari

Historic Mari (Tell Hariri, Syria), the planned circular city on the Euphrates:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): occupation from
  about 2900 BCE to Hammurabi's destruction in 1759 BCE, centred on the tell (`34.5502, 40.888`).
- **City walls** (`walls.json` and `walls.tfl`): the inner rampart (`mari-rampart`, rampart) and
  the outer flood dyke (`mari-dyke`, earth), both schematic rings (1.3 km and 1.9 km across) from
  2900 to 1759 BCE.
- **Landmarks** (`landmarks.json`, ranks 1077–1078,
  [`world/mesopotamia/mari.rs`](../../crates/timefly_landmarks_west_asia/src/world/mesopotamia/mari.rs)): the Great Royal Palace
  (1077, Early Dynastic, then Zimri-Lim's palace, burnt in 1759 BCE) and the Temple of Ishtar
  (1078).

## Historic Amarna (Akhetaten)

Akhenaten's capital, built from about 1346 BCE and left about 1332 BCE:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): occupation from
  1346 to 1332 BCE, centred on the Central City (`27.6465, 30.898`); the tabulated 1359 BCE
  population (before the foundation) is replaced by 30,000 in 1340 BCE.
- **City walls**: none; Akhetaten was an open city bounded by its stelae.
- **Landmarks** (`landmarks.json`, ranks 1079–1082,
  [`world/amarna.rs`](../../crates/timefly_landmarks_africa/src/world/amarna.rs)): the Great Aten Temple
  (1079) with its fields of offering tables, the Small Aten Temple (1080), the Great Palace and
  King's House with the bridge over the Royal Road (1081), and the North Palace (1082). All are
  foundations only after 1332 BCE.

## Caral

Caral (Supe valley, Peru), the oldest city of the Americas:

- **Settlement history** (`data/culture/cities/ancient_towns.json` and `cities.json`): a new
  plaza-style town of about 3,000 people from 2600 to 1800 BCE, drawn below the ancient population
  threshold because it is a documented planned centre.
- **Landmarks** (`landmarks.json`, ranks 1083–1085,
  [`world/caral.rs`](../../crates/timefly_landmarks_americas/src/world/caral.rs)): the Pirámide Mayor and
  its sunken circular plaza (1083), the Amphitheatre Temple (1084), and the Pyramid of the Gallery
  (1085), mounds after about 1800 BCE.

## Knossos

The Minoan palace town on Crete:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): occupation from
  1950 to 1100 BCE, centred on the palace (`35.2979, 25.1631`).
- **City walls**: none; Minoan Knossos was unwalled.
- **Landmarks** (`landmarks.json`, ranks 1086–1088,
  [`world/knossos.rs`](../../crates/timefly_landmarks_frangistan/src/world/knossos.rs)): the palace (1086;
  the First Palace from 1900 BCE, the Neopalatial palace from 1700 BCE, ruined about 1375 BCE,
  and Evans's concrete restorations from 1925), the Little Palace (1087), and the Theatral Area
  with the Royal Road (1088).

## Mycenae

The Late Bronze Age citadel in the Argolid:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): occupation from
  1650 to 1100 BCE, centred below the acropolis (`37.7304, 22.757`).
- **City walls** (`walls.json` and `walls.tfl`): the Cyclopean circuit (`mycenae-cyclopean`,
  masonry, 1350–468 BCE) traced from OpenStreetMap relation `5248579`, split at the Lion Gate
  and the North Gate.
- **Landmarks** (`landmarks.json`, ranks 1089–1092,
  [`world/mycenae.rs`](../../crates/timefly_landmarks_frangistan/src/world/mycenae.rs)): the Lion Gate (1089),
  Grave Circle A (1090, shaft graves from 1600 BCE, walled in about 1250 BCE), the palace megaron
  (1091), and the Treasury of Atreus (1092).

## Historic Nimrud (Kalhu)

The Assyrian capital from Ashurnasirpal II to the empire's fall:

- **Settlement history** (`data/culture/cities/histories.json` and `cities.json`): occupation from
  879 to 612 BCE, centred on the citadel (`36.099, 43.3289`).
- **City walls** (`walls.json` and `walls.tfl`): the citadel wall (`nimrud-citadel`, masonry,
  879–612 BCE) round the tell mapped as OpenStreetMap way `295528281`. The 7.5 km outer wall is
  not mapped and is left out.
- **Landmarks** (`landmarks.json`, ranks 1093–1094,
  [`world/mesopotamia/nimrud.rs`](../../crates/timefly_landmarks_west_asia/src/world/mesopotamia/nimrud.rs)): the Northwest Palace of
  Ashurnasirpal II (1093; ruined in 612 BCE, blown up in 2015) and the Ezida temple of Nabu (1094).

## Khorsabad (Dur-Sharrukin)

Sargon II's new capital, built 717–706 BCE and never more than sparsely populated:

- **Settlement history**: none. The city never held a significant population, so it has no
  population row; its walls and monuments stand on their own.
- **City walls** (`walls.json` and `walls.tfl`): the city and citadel walls (`khorsabad-walls`,
  masonry, 717–612 BCE) traced from OpenStreetMap ways `889522426`, `889522422`, and `889522425`,
  split at the seven gates and citadel gate A.
- **Landmarks** (`landmarks.json`, ranks 1095–1096,
  [`world/mesopotamia/khorsabad.rs`](../../crates/timefly_landmarks_west_asia/src/world/mesopotamia/khorsabad.rs)): Sargon II's palace
  on its 12 m terrace, with the temple quarter and the painted ziggurat (1095), and the temple of
  the Sebetti (1096).

## Çatalhöyük

The Neolithic proto-city on the Konya plain:

- **Settlement history** (`data/culture/cities/ancient_towns.json` and `cities.json`): a new
  packed-house town of about 6,000 people from 7500 to 5600 BCE.
- **Landmarks** (`landmarks.json`, ranks 1097–1098,
  [`world/catalhoyuk.rs`](../../crates/timefly_landmarks_west_asia/src/world/catalhoyuk.rs)): the East Mound
  (1097; roof-entered houses on a mound that grows into a 20 m tell, with today's excavation
  shelters) and the Chalcolithic West Mound (1098).

## Historic city ensembles (#825)

Each land ensemble reserves a separate pad so streets, squares and relief can continue
between monuments. Heights and plans are schematic. For recurring building types
the anchor locates a representative block. Stage dates for gradual construction,
abandonment and weathering are modelling boundaries within the cited periods.
The city table uses the same convention for its additional footprint estimates.
Surviving old quarters keep their local housing styles inside modern footprints.

The stage sources in [the catalogue](landmarks.json) describe the structures.
Locations and wall courses also use [© OpenStreetMap contributors](https://www.openstreetmap.org/copyright)
under the ODbL. The [wall table](../culture/cities/walls.json) lists the source
ways. [Historical towns](../culture/cities/historical_towns.json) records the
settlement assumptions used to regenerate the city table.

## Prehistoric rock art (ranks 1152–1177)

Twenty-four open-air sites and two caves, each a mass of modelled rock with flat walls that carry its
best-known figures ([`world/rock_art/`](../../crates/timefly_landmarks_art/src/world/rock_art/mod.rs)):

| Rank | Site | Made |
|---|---|---|
| 1152 | Dabous Giraffes, Niger | 6000 BCE |
| 1153 | Cueva de las Manos, Argentina | 7300 BCE, then 5000 BCE and 700 CE |
| 1154 | Fariseu in the Côa Valley, Portugal | 21,000 BCE |
| 1155 | Qurta, Egypt | 13,000 BCE |
| 1156 | Jebel Misma camels, Saudi Arabia | 10,800 BCE |
| 1157 | Sefar in the Tassili n’Ajjer, Algeria | 7000 BCE |
| 1158 | Laas Geel, Somaliland | 3500 BCE |
| 1159 | Fate Bell Shelter, Texas | 3500 BCE |
| 1160 | Vitlycke at Tanum, Sweden | 1700 BCE |
| 1161 | Lascaux, France | 19,500 BCE |
| 1162 | Huashan on the Ming River, China | 450 BCE, full by 200 BCE |
| 1163 | Cerro Pintado, Venezuela | 100 CE |
| 1164 | Cueva Pintada, Sierra de San Francisco, Mexico | 4100 BCE, full by 1 CE |
| 1165 | Bangudae, South Korea | 5000 BCE, full by 1500 BCE |
| 1166 | Cerro Azul, La Lindosa, Colombia | 8300 BCE, full by 3000 BCE |
| 1167 | Game Pass Shelter, Drakensberg, South Africa | 1000 BCE, full by 1000 CE |
| 1168 | Zoo Rock at Bhimbetka, India | 5500 BCE, full by 100 BCE |
| 1169 | Boqueirão da Pedra Furada, Serra da Capivara, Brazil | 9500 BCE |
| 1170 | Twyfelfontein, Namibia | 3900 BCE |
| 1171 | Rock 1 of Naquane, Val Camonica, Italy | 1350 BCE, full by 700 BCE |
| 1172 | Gobustan, Azerbaijan | 6800 BCE, full by 5500 BCE |
| 1173 | Tamgaly, Kazakhstan | 1350 BCE, full by 600 BCE |
| 1174 | Tsagaan Salaa, Mongolian Altai | 6000 BCE, full by 1300 BCE |
| 1175 | Manda Guéli, Ennedi, Chad | 2300 BCE, full by 600 CE |
| 1176 | Uan Muhuggiag, Tadrart Acacus, Libya | 5500 BCE, full by 1200 BCE |
| 1177 | Cosquer Cave, France | 20,500 BCE, half flooded by 2500 BCE |

Lascaux stands at ground level inside a low modelled hill, with no hole cut in the ground. The
entrance passage, the Hall of the Bulls and the Axial Gallery
([`rock_art/cave.rs`](../../crates/timefly_landmarks_art/src/world/rock_art/cave.rs)) are open to
the fly at every stop: past the fallen rock that choked the mouth from about 16,000 BCE, and
between the leaves of the bronze door since 1948.

Cosquer is one chamber in a limestone headland of its own, built with the same tools. It is dry at
its first two stages. From 2500 BCE the sea covers its floor and has washed the foot of its walls
bare.

The figures are redrawn by hand as coloured shapes. No photograph or tracing of rock art is in the game.
Art stays at every stop after it was made: colours start strong and weather toward the rock.

An entry in the category `rock art`, whatever its age, is marked with a small blue square in
place of the landmark star. The square grows on the way down, then fades from about 3 km and is
gone at 900 m, where the figures are drawn.

A mine the fly may enter (`world::mouth`) is marked with a black spade in place of the star, on the
globe and at every height over its region. From 2,500 m the spade comes down from the roof to stand
before the entrance, and an arrow bounces over it, pointing down. Both are gone at 80 m, just before
the mine's doors swing open at 75 m.

A mine with no way in (`is_open_mine`: every `open_pit`, and the collieries at Zollverein and
Loos-en-Gohelle) has a black spade too, but never an arrow. The spade hangs over the middle of the
works and is gone once the fly is among them. Unlike a star, a mine's spade shows on the globe
even inside a city (without `outside_city`).

A castle, a fort or a citadel (`castle`) is marked with a little castle in place of the star (owner's
request, 2026-12-29). Outside a city it shows on the globe and over the region. Inside one it shows
over the region only, because the city's own mark leads there from the globe. It fades out as the
model comes into view, as a star does.

Stages may start as early as 26 ka, the oldest age that keeps modern coordinates.

**The Sistine Chapel (rank 1178)** stands north of St. Peter's Basilica from 1483
([`world/sistine.rs`](../../crates/timefly_landmarks_sacred/src/world/sistine.rs)). The fly enters by the
east door, 10 m up, over a terrace that stands for the palace rooms there. Its stages follow the
paintings: the walls under a blue vault with gold stars (1483), Michelangelo's ceiling (1512), his
Last Judgment (1541), and the entrance wall's two repainted scenes (1574).

Its frescoes are photographs, the first exception to the rule that no image file ships for a
building. They lie in `crates/timefly/assets/landmarks/paintings/`, and the game asks for them only
while the chapel's lamps burn, within 130 m of it, and lets them go after. [`paintings.json`](paintings.json) lists where each came from,
its licence and what was done to it. A test holds the files, that list, the models and the credits
to each other.

**The Guggenheim's paintings (rank 144)** are the second exception: parodies of famous paintings,
made up for the game, with its dragonfly in each
([`guggenheim_pictures.rs`](../../crates/timefly_landmarks_art/src/guggenheim_pictures.rs)). They hang
up the ramp in the order the originals were painted, each with its title on a plate and a lamp of
its own. Eight of the modern ones were made for the Tates and hang there too. The museum never held
this show. A parody paints over a photograph of the original, which
is in the public domain, or is drawn from nothing; `paintings.json` says which. The foot of each
picture file is its title plate, from `TITLE_FROM` of its height down.

**The Tates' paintings (ranks 412 and 2175)** (owner's request, 2026-12-30) are the third exception.
Tate Britain and Tate Modern hang 40 of the Guggenheim's parodies and 14 of their own (`tate-*`),
each only from the year its original was painted. The models are in
[`world/city/tates/`](../../crates/timefly_landmarks_civic/src/world/city/tates/mod.rs). The
Turbine Hall's floor lies under the street, so Tate Modern's pad is cut 4.3 m deep with walls.

**The Museum of Modern Art's paintings (rank 2176)** (owner's request, 2026-12-30) are the fourth.
It hangs 18 of the parodies above, by the modern painters in its own collection, and six of its own
(`moma-*`), drawn from nothing after works it really holds. The model is in
[`world/city/moma/`](../../crates/timefly_landmarks_civic/src/world/city/moma/mod.rs). The sculpture
garden and the two towers over the museum are entries of their own that are part of it. Each stage
clears its own ground (`spots_m`), so its neighbors stay up until the museum takes their lots.

**The tomb of Nefertari (rank 2259)** (owner's request, 2026-12-31) is the fifth: a tomb in the Valley
of the Queens that the fly goes down into
([`world/royal_tombs/`](../../crates/timefly_landmarks_africa/src/world/royal_tombs/mod.rs)). Its rooms
are dug and walled as a mine's are, from one list of halls, but an eye beckons there, not a spade
(`Model::tomb`). Every wall is painted. The 34 pictures (`nefertari-*`) were drawn for the game after
the published description of each wall, on the Egyptians' own grid of squares, and copy no
photograph. The long columns of signs repeat her names and set phrases: they are not the texts of
the tomb. The same pictures serve every stop, with patches of bare plaster over them since the salt
burst the walls. Daylight dies away behind the door on the pictures as on the rock (`Dusk`). Its
precinct is `wild`, which also keeps a mapped cemetery's lawn out of it: the whole valley is mapped
as one. Its relief's first knob lies under the valley's floor and raises nothing. Within any knob's
reach the ground is shaded from its slope over 8 m, and outside over a whole texel (293 m), which
drew the far hills' slopes on the level floor in squares.

**The tomb of Tutankhamun (rank 2260)** (owner's request, 2026-12-31) is the sixth, a kilometer and a
half away in the Valley of the Kings, and shares that code. Only its burial chamber is painted, with
four pictures (`tutankhamun-*`) drawn as Nefertari's were. The other rooms hold his goods: the beds,
the chariots, the two watchmen, the jackal on his shrine and the gold shrine of the jars.

## University of Waterloo (rank 1179)

The campus is five adjoining sites on one grid, 26.6° off north like its first buildings: the core
inside the Ring Road, the engineering buildings across the railway, the lake shore, the church
colleges, and Student Village 1. `sites/waterloo.json` holds the outlines, floors, trees, creek and
paths, from [© OpenStreetMap contributors](https://www.openstreetmap.org/copyright) (ODbL 1.0)
through Overture Maps. Rebuild it with `tools/bakers/bake_waterloo.py fetch CACHE`, then `bake CACHE`.

[`world/waterloo.rs`](../../crates/timefly_landmarks_civic/src/world/waterloo.rs) raises each building from
its floors and dresses its walls by kind. Dana Porter Library, the Davis Centre's glass vault, the
Quantum-Nano Centre's lattice and the gymnasium's space frame have parts of their own. Each building
stands from the year in the script's table. A stage's `phase` is its year. The last stage has none,
and leaves the roads and paths to the street survey, which draws them at Present.

**The Salt Cathedral of Zipaquirá (rank 1183)** is the first mine the fly can enter
([`world/salt_cathedral.rs`](../../crates/timefly_landmarks_mines/src/world/salt_cathedral.rs)), at the
present stop only. A tunnel 386 m long runs west from its square, past the fourteen stations of the
cross, to the dome, the choir and three naves under the hill.

A mine is a list of halls ([`mine.rs`](../../crates/timefly_landmarks_kit/src/mine.rs)): the rock's
face, the walls the fly bounces off and the rooms it may be in all come from it. `Model::rooms`
lists those rooms and `Model::dusk` says where daylight ends. While the fly is in a room, that
room's floor stands in for the ground, for the camera too, and the trees and houses on the hill
above are left out. The fly gets in only by the mouth, where the terrain shader leaves the ground
out (`mouth` in `lib.rs`), so a dive onto the hill ends on the hill. The rooms must stay under the
game's own hill, and a test holds them to it.

**The Wieliczka Salt Mine (rank 1187)** is entered down a shaft
([`world/wieliczka.rs`](../../crates/timefly_landmarks_mines/src/world/wieliczka.rs)). A shaft is a hall
whose head stands in the mine's porch, the house over it, and `Mine::sky` says where the rock stops
being carved. The mine grows with its dates: the shaft and an old chamber (1640), St Anthony's
Chapel (1698), the way down to the Michałowice Chamber (1803), St Kinga's Chapel and the lake (1896)
and Copernicus in salt (1973).

**The Sedlec Ossuary (rank 1188)** is a chapel under a chapel
([`world/sedlec/`](../../crates/timefly_landmarks_sacred/src/world/sedlec/mod.rs)). The ground's `cut_m` and
`clear_m` dig a pit the size of the lower chapel's inside, whose banks lie within its walls. The way
in is a porch on the churchyard with stairs down from it. The bones follow the stages: loose heaps
(1400), six pyramids (1511), Santini's porch and stucco round them (1710), and four pyramids behind
grilles with Rint's chandelier, candelabra, garlands and coat of arms (1870). `bones.rs` draws a
skull, a long bone and a stack of bone ends, and `rint.rs` strings them.

**Five more mines (ranks 1189 to 1193)** share the parts in
[`world/mining.rs`](../../crates/timefly_landmarks_kit/src/world/mining.rs): the yard cut into the
slope, the portal, doors, rails, stairs, crystals and lamps.

* The Khewra Salt Mine (`world/khewra.rs`) leads past a mosque of salt bricks and over a bridge of
  salt to the Assembly Hall, 75 m high.
* The Turda Salt Mine (`world/turda.rs`) has a hall whose walls lean in and a bell 90 m high
  (`Roof::Leaning` and `Roof::Bell`), since 2010 with a big wheel and a boating lake.
* The Hallstatt Salt Mine (`world/hallstatt.rs`) is an Iron Age hall until 350 BCE and, from 1719, a
  gallery with two slides and a salt lake.
* The Old Timers Mine (`world/old_timers.rs`) and the Church of St Elijah (`world/st_elijah.rs`) lie
  1.4 km apart at Coober Pedy. The ground opens at two mouths in one region at most (`MOUTHS` in the
  terrain's material).

A hall at least 30 m high and wide is carved in cells of 2 m, which keeps the great ones cheap.

**Six more kinds of mine (ranks 2070 to 2075)**: three to fly through, and three to see from above.

* Naica (`world/naica.rs`), the Cerro Rico (`world/potosi.rs`) and Llechwedd (`world/llechwedd.rs`)
  are mines of halls like those above. Hills fitted to the Copernicus heights give each its mountain.
* Falun's Great Pit and Kimberley's Big Hole are an `open_pit` with `sheer`: no benches, one sweep
  down to a flat floor. The ground takes the same profile (`crater_level`), and
  [`old_pits.rs`](../../crates/timefly_landmarks_mines/src/old_pits.rs) lays the rock over it and stands the
  `works` round it: `windlasses`, `slide`, `headgears`, `idle` or `platform`. `water_m` is the lake's
  depth under the rim. A sheer pit is round, so its first two sizes are the same.
* Zollverein (`world/zollverein.rs`) and Falun's Creutz shaft (`world/falun.rs`) are groups of
  buildings on their mapped plans.

**The yogini temples (ranks 1194 to 1196)** at Hirapur, Ranipur-Jharial and Bhedaghat are ring walls
round a court open to the sky, with a goddess in every niche or bay of the inner face. They share
[`world/yogini/`](../../crates/timefly_landmarks_south_asia/src/world/yogini/mod.rs):

* `laid.rs` lays a wall block by block on any face and sweeps a ring of slabs with one section.
* `figure.rs` carves a goddess from her stance, head, number of arms and mount, whole or broken. The
  tables in `hirapur.rs` and `bhedaghat.rs` give these for each of Hirapur's sixty and Bhedaghat's
  eighty-one, from the published descriptions.
* `ranipur.rs` also has the pavilion of the dancing Shiva and the three small shrines on the rock.
* `bhedaghat.rs` also has the pillared gallery of 84 bays, and the Gauri-Shankar temple with its
  curved first tower and its stepped later one.

**Greek sanctuaries (ranks 1197 to 1214)** are the first group of World Heritage sites: Delphi,
Olympia, Epidaurus, Delos, Bassae, Samos, Aigai, Philippi, Choirokoitia and the chapel near the top
of Mount Olympus. They share [`world/greek/`](../../crates/timefly_landmarks_kit/src/world/greek/mod.rs):

* `order.rs` cuts Doric and Ionic columns, whole, broken or fallen in rows of drums.
* `temple.rs` builds a temple from its columns, steps, beams, gables and tiles (`Dress`), and its ruin
  from the columns that still stand (`Ruin`).
* `round.rs` does the same for a tholos, a round building in a ring of columns.
* `theatre.rs` steps rows of seats down to an open floor (`Tier`), whole, worn or buried (`Seats`).

A temple rebuilt at another date takes the same table with other values, so later groups can reuse
the kit. Mount Olympus also has a box in `data/terrain/fine_relief.bin`, as the coarse ground draws
it as a smooth dome.

**Ancient Anatolia (ranks 1215 to 1235)** is the second group: Ephesus, Pergamon, Troy, Nemrut Dağ,
Aphrodisias, Sardis, Xanthos and Letoon, Gordion, Arslantepe, Ani, Göreme and Divriği. The models are in
[`world/anatolia/`](../../crates/timefly_landmarks_west_asia/src/world/anatolia/mod.rs) and build their temples and
theatres with the Greek kit. `mod.rs` adds parts later groups can reuse: `mound` and `heap` for solid
hills of any profile, `relief` for shapes standing out from a wall, `arch` for round and pointed
openings, and `placed` for anything turned to a bearing.

**The Persian empires (ranks 1236 to 1249)** are the third group: Persepolis, the Tomb of Cyrus, Bisotun,
Susa, Chogha Zanbil, Firuzabad, Takht-e Soleyman, Shushtar, Hegmataneh, Shahr-i Sokhta, Kaldar Cave and
Bam. The models are in [`world/persia/`](../../crates/timefly_landmarks_west_asia/src/world/persia/mod.rs). `mod.rs`
adds parts for mud-brick places that later groups can reuse: `room` for a room with doors in any wall,
`teeth` for stepped battlements, `climb` for flights of steps, `cupola`, `bay` for deep arched niches and
`pierced` for a wall with an opening of any outline.

**Syria, Iraq and Lebanon (ranks 1250 to 1265)** are the fourth group: Palmyra, Bosra, Aleppo, Saint
Simeon, Hatra, Ashur, Erbil, Byblos, Anjar, the Cedars of God, the fair at Tripoli and Beaufort Castle.
The models are in [`world/levant/`](../../crates/timefly_landmarks_west_asia/src/world/levant/mod.rs). `mod.rs` adds
parts for towns on hills that later groups can reuse: `hill` for a flat-topped mound with any outline,
`houses` for rows of flat-roofed houses with a rule for where they may stand, `strewn` for fallen blocks
and `reach` for how far an outline lies in any direction. A theatre's bank of earth now has its own colour.

**The Holy Land (ranks 1266 to 1277)** is the fifth group: Masada, Acre, Avdat, Megiddo, the bell caves of
Bet Guvrin, Bet She'arim, the caves of Mount Carmel, the Church of the Nativity, Hebron, Sebastia and Saint
Hilarion. The models are in [`world/levant/`](../../crates/timefly_landmarks_west_asia/src/world/levant/mod.rs).
`mod.rs` adds `crag` for rock that rises in bands with a rough edge, `rooms_left` for the low walls of a dug
building and `yard_house` for rooms round a yard. The cave tools `rock_skin` and `solid_rock` now live beside
[Kaldar's cave](../../crates/timefly_landmarks_west_asia/src/world/persia/kaldar.rs), for every cave to use.

**Jordan, Sinai and nearby (ranks 1278 to 1288)** is the sixth group: Quseir Amra, Um er-Rasas, Umm
al-Jimal, the Baptism Site, As-Salt, Wadi Rum, Aqaba's reef, Saint Catherine's Monastery, Battir, the Shrine
of the Báb and Dizengoff Square. The models are in
[`world/jordan/`](../../crates/timefly_landmarks_west_asia/src/world/jordan/mod.rs). `mod.rs` adds `half_round` for
vaults seen from inside and out, and `lights` for rows of round-headed windows. The reef stands on the sea
(`fixed` at 0 m) and only its top shows, as the game's water hides what is under it.

**North Africa and Sudan (ranks 1289 to 1298)** is the seventh group: Timgad, Djémila, the Royal Mausoleum
of Mauretania, Sabratha, Cyrene, Dougga, Volubilis, Kerkuane, Abu Mena and Gebel Barkal. The models are in
[`world/classical_africa/`](../../crates/timefly_landmarks_africa/src/world/classical_africa/mod.rs). `mod.rs` adds `gateway` for arches
through a wall, `smooth_column` and `stump` for columns whole and broken, and `bow` for curved rows.

**The Blue Lagoon (rank 1299)** is four adjoining sites on one level: the lagoon with its spa and
hotels, the Svartsengi power plant, and the north and west stretches of the earth barrier with the
new lava behind it. [`tools/bakers/bake_blue_lagoon.py`](../../tools/bakers/bake_blue_lagoon.py)
bakes `sites/blue-lagoon.json` from OpenStreetMap through Overture Maps, the Copernicus 30 m
heights and a Landsat scene of May 1992. Rebuild it with `fetch CACHE`, then `bake CACHE`.

* `world/blue_lagoon/ground.rs` draws lava, silica and water on one 5 m lattice. The survey holds
  each corner's distance to the shore, and the triangles are cut along it, so the shoreline is
  smooth. The white silica and the water's depth bands are cut in the same way.
* `works.rs` has the low dark buildings, the pale power halls, pipes, footpaths and boardwalks.
* A stage's `phase` names its ground: `1987` or `today`. All sites are cut from one lattice, so the
  ground runs on over the lines between them, and a test holds them to it.
* `steam_m` on a stage lists where steam rises, in metres along and across the footprint from its
  centre. The game draws and sounds each one as a fumarole.

**Roman and Etruscan Italy (ranks 1300 to 1310)** is the eighth group: the Maritime Theatre and the Canopus
of Hadrian's Villa, the Villa Romana del Casale, Cerveteri, Aquileia, three buildings of Ravenna, Barumini,
Montessu and Santa Sofia at Benevento. The models are in
[`world/italy/`](../../crates/timefly_landmarks_frangistan/src/world/italy/mod.rs). `mod.rs` adds `Church`, a church
with a high nave between two aisles, and `apse` for its round end.

**The Romans in the west and the Balkans (ranks 1311 to 1324)** is the ninth group: the theatre of Orange, the
Maison Carrée, Diocletian's Palace, Gamzigrad, Pécs, two buildings of Butrint, two of Chersonese, Las Médulas,
Sarmizegetusa Regia, the tombs of Kazanlak and Sveshtari and the Madara Rider. The models are in
[`world/romans/`](../../crates/timefly_landmarks_frangistan/src/world/romans/mod.rs). Split, Gamzigrad and Sarmizegetusa
draw the surveyed outlines kept in [`sites/roman-provinces.json`](sites/roman-provinces.json).

**The Maya and Central America (ranks 1325 to 1336)** is the tenth group: Copán, Quiriguá, Structures I and II of
Calakmul, Tak'alik Ab'aj, Joya de Cerén, the stone spheres of Finca 6, three buildings of Antigua Guatemala, León
Viejo and León's cathedral. The models are in
[`world/maya/`](../../crates/timefly_landmarks_americas/src/world/maya/mod.rs).

**Mexico (ranks 1337 to 1346)** is the eleventh group: the Pyramid of the Niches at El Tajín, the feathered serpents
of Xochicalco, Paquimé, Mitla, Yagul, the aqueduct of Padre Tembleque, the Purrón Dam, the Hospicio Cabañas, Luis
Barragán's house and the distillery at Tequila. The models are in
[`world/anahuac/`](../../crates/timefly_landmarks_americas/src/world/anahuac/mod.rs). The Wixárika Route is left out: the
people whose sacred way it is ask that visits to it be strictly regulated.

**The Andes before the Inca (ranks 1347 to 1357)** is the twelfth group: Chavín de Huántar, the fort and the thirteen
towers of Chankillo, the statues of San Agustín, the painted tombs of Tierradentro, the carved rock of Samaipata, a
Chinchorro camp and cemetery at Arica, Gran Pajatén, the Pucará de Tilcara, the giant puyas of Huascarán and the
petroglyphs of Pusharo in Manú. The models are in
[`world/andes/`](../../crates/timefly_landmarks_americas/src/world/andes/mod.rs), but for Pusharo, which is with the rock art.
Chankillo's hills and Tilcara's are raised with `relief` knobs, as the game's own ground there is a smooth plain.

**The Indus and Gujarat (ranks 1358 to 1369)** is the thirteenth group: Moenjodaro, Dholavira, the Dharmarajika stupa and
the town of Sirkap at Taxila, Takht-i-Bahi, a tomb of Makli, the Alamgiri Gate and the Shalimar Gardens of Lahore, the
Sohail Gate of Rohtas Fort, the great mosques of Champaner and Ahmedabad and the stepwell Rani-ki-Vav. The models are in
[`world/indus/`](../../crates/timefly_landmarks_south_asia/src/world/indus/mod.rs). Dholavira's tanks and the stepwell go down into
the ground: each stands in a walled cut (`cut_m`). Takht-i-Bahi's hill is raised with `relief` knobs.

**Buddhist India and Nepal (ranks 1370 to 1379)** is the fourteenth group: the Great Stupa of Sanchi, the Mahabodhi
Temple, Sarnath, Nalanda, the Ajanta Caves, Lumbini and Paharpur, and three later places in the same country: the
Moidams of Charaideo, the glass hall of Santiniketan and the Sixty Dome Mosque. The models are in
[`world/stupas/`](../../crates/timefly_landmarks_south_asia/src/world/stupas/mod.rs). Ajanta's gorge stands in a walled cut
(`cut_m`), and its larger caves are real rooms behind their doors.

**Hindu temples of India, and Goa (ranks 1380 to 1391)** is the fifteenth group: Khajuraho, two temples at Hampi, the
Great Temple of Thanjavur, the Shore Temple and Five Rathas of Mahabalipuram, Pattadakal, the great cave of Elephanta,
Somanathapura, Ramappa, and Old Goa's Bom Jesus and Sé Cathedral. The models are in
[`world/mandirs/`](../../crates/timefly_landmarks_south_asia/src/world/mandirs/mod.rs). Elephanta's cave is one room under a hill
of its own, open on three sides. Mahabalipuram's beach has a shore box in `islands.json`, as the coarse coast put the
Shore Temple in the sea.

**Rajasthan, Assam and India's hill railways (ranks 1392 to 1401)** is the sixteenth group: the mosque and palace of
Fatehpur Sikri, Jaipur's Hawa Mahal and Jantar Mantar, Sindhudurg's sea fort, the Batasia Loop, the bridge at Kanoh, and
the parks of Keoladeo, Kaziranga and Manas. The models are in
[`world/rajput/`](../../crates/timefly_landmarks_south_asia/src/world/rajput/mod.rs). Sindhudurg draws its whole islet, as Alcatraz
does. The Batasia Loop and the bridge at Kanoh draw their own rails, so the surveyed track there is left out
(`rajput::TRACKS`). Raised ground shapes the ravine under the bridge and the hill at Manas.

**Sri Lanka and Sri Ksetra (ranks 1402 to 1412)** is the seventeenth group: two stupas of Anuradhapura, the quadrangle and
rock Buddhas of Polonnaruwa, the caves of Dambulla, the Temple of the Tooth, Galle's walls and lighthouse, the Bawbawgyi
stupa in Burma, Adam's Peak and Sinharaja. The models are in
[`world/lanka/`](../../crates/timefly_landmarks_south_asia/src/world/lanka/mod.rs). Dambulla's five caves are rooms to fly into, under
a rock that the model draws. Raised ground shapes the hill round it and the whole of Adam's Peak. Galle's headland has its
own shore box.

**The Khmer and Cham temples (ranks 1413 to 1422)** is the eighteenth group: Preah Vihear's summit and its first gate,
Sambor Prei Kuk, Koh Ker, Vat Phou, My Son, the stupa of Si Thep, Phu Phrabat's rock tower, the Plain of Jars and the
memorial at Choeung Ek. The models are in
[`world/khmer_cham/`](../../crates/timefly_landmarks_southeast_asia/src/world/khmer_cham/mod.rs). Raised ground shapes Preah Vihear's
cliff, Vat Phou's mountain and the hills round My Son. Vat Phou's hillside is part of its model. The cave at the Plain of
Jars is a room to fly into, and out of through its roof.

**Siam and Vietnam (ranks 1423 to 1432)** is the nineteenth group: two temples at Ayutthaya, Wat Mahathat at Sukhothai,
Wat Phra Mahathat at Nakhon Si Thammarat, Ban Chiang's graves, the Citadel of the Hồ, a river cave at Trang An, the bronze
pagoda of Yên Tử, the Fighting Cocks in Hạ Long Bay and Hang Sơn Đoòng. The models are in
[`world/siam_viet/`](../../crates/timefly_landmarks_southeast_asia/src/world/siam_viet/mod.rs). Raised ground shapes Yên Tử's mountain and
the limestone hills round both caves. Hang Cả and Sơn Đoòng are caves to fly through, each in a hill that is part of its
model.

**Island Southeast Asia (ranks 1433 to 1444)** is the twentieth group: the Taman Sari pools and the round mosque Sumur
Gumuling at Yogyakarta, Pura Taman Ayun on Bali, the coal silos of Sawahlunto, the beds of Sangiran, the Dutch square of
Melaka, Khoo Kongsi in George Town, a cave at Lenggong, the West Mouth of Niah, the forest institute at Kepong, the
cathedral of Vigan and the bandstand of the Singapore Botanic Gardens. The models are in
[`world/nusantara/`](../../crates/timefly_landmarks_southeast_asia/src/world/nusantara/mod.rs). Raised ground shapes the hills round both
caves, and the fly can go into each. George Town's shore is cut from the map (`penang` in
[`islands.json`](../hydrology/islands.json)).

**Forests of South and Southeast Asia (ranks 1445 to 1454)** is the twenty-first group: the falls of Haew Narok and
Pala-U, the flowers of the Kaas plateau, Kasara Durbar at Chitwan, the temple of Shangchul Mahadev at Shangarh, a salt
lick at Huai Kha Khaeng, giant flowers at Kerinci Seblat, the dragon walk on Rinca, the Carstensz Glacier and the pygmy
forest of Mount Hamiguitan. The models are in
[`world/rain_forest/`](../../crates/timefly_landmarks_southeast_asia/src/world/rain_forest/mod.rs). Both falls are cut into the ground
and their water moves (`Finish::Falls`). The glacier shrinks from stop to stop.

**Cave temples and holy mountains of China (ranks 1455 to 1466)** is the twenty-second group: the nine-storey tower of
the Mogao caves, the Fengxian shrine at Longmen, Cave 20 at Yungang, Great Buddha Bend at Baodingshan, two temples of
Mount Wutai, the Golden Hall on Wudang, the South Gate to Heaven on Mount Tai, the pagoda of Songyue, the observatory at
Gaocheng, Shaolin's Pagoda Forest and the Fish Mouth at Dujiangyan. The models are in
[`world/china/`](../../crates/timefly_landmarks_east_asia/src/world/china/mod.rs); its carved figures are one shape
(`colossus.rs`) in four poses. The Min is held on its mapped course beside the Fish Mouth
([`surveyed_reaches.json`](../hydrology/surveyed_reaches.json)).

**Palaces and tombs of China (ranks 1467 to 1474)** is the twenty-third group: Putuo Zongcheng at Chengde, the palace of
Yinxu, the palace hill of Liangzhu, the Muqing Pavilion of Xanadu, Tomb 3 of the Western Xia, the Tomb of the General at
Ji'an, the cave of Peking Man at Zhoukoudian and the Leifeng Pagoda. The models are in
[`world/china/`](../../crates/timefly_landmarks_east_asia/src/world/china/mod.rs). Hangzhou gains its West Lake
([`historical_lakes.json`](../hydrology/historical_lakes.json)), which is too small for the lake map: Su Shi's causeway
crosses it from 1089, and its islands rise in 1607 and 1800.

**Old towns of southern China (ranks 1475 to 1485)** is the twenty-fourth group: the pavilion on Lijiang's Black Dragon
Pool, the round houses of Tianluokeng, the towers of Zili, Hongcun's South Lake, the front of St Paul's in Macao, the
Bagua Mansion on Kulangsu, Quanzhou's twin pagodas, the gate of Tangya, the imperial kilns of Jingdezhen, the rice
terraces of Duoyishu and the village of Wengji. The models are in
[`world/china/south/`](../../crates/timefly_landmarks_east_asia/src/world/china/south/mod.rs). Kulangsu and Xiamen gain their
shores in [`islands.json`](../hydrology/islands.json).

**Korean palaces and forts (ranks 1486 to 1497)** is the twenty-fifth group: the throne hall of Changdeokgung, Jongmyo's
main hall, the north gate of Hwaseong, the command post of Namhansanseong, the pagodas of Mireuksa, the tomb of King
Taejo, Haeinsa's library of printing blocks, the wooden pagoda of Beopjusa, the school of Byeongsan, a house in Hahoe,
the dolmen of Bugeun-ri and the Gaya tombs of Jisan-dong. The models are in
[`world/korea/`](../../crates/timefly_landmarks_east_asia/src/world/korea/mod.rs).

**Northern Korea and Mongolia (ranks 1498 to 1504)** is the twenty-sixth group: the tomb of King Tongmyong, Kaesong's south
gate, the Kuryong Falls, the monastery of Erdene Zuu on the site of Karakorum's palace, the deer stones of Uushigiin Ovor,
the ovoos of the Threshold Pass and a Xiongnu tomb at Gol Mod II. The models are in
[`world/korea/`](../../crates/timefly_landmarks_east_asia/src/world/korea/mod.rs) and
[`world/steppe/`](../../crates/timefly_landmarks_central_asia/src/world/steppe/mod.rs).

**Japan's shrines and temples (ranks 1505 to 1513)** is the twenty-seventh group: Itsukushima, Horyu-ji, Tosho-gu at
Nikko, the golden hall of Chuson-ji, the Nachi Falls, the Ishibutai grave at Asuka, Hetsu-miya at Munakata, Shuri Castle
and the Jomon village of Sannai-Maruyama. The models are in
[`world/japan/`](../../crates/timefly_landmarks_east_asia/src/world/japan/mod.rs), with the roofs of
[`world/japan_roof.rs`](../../crates/timefly_landmarks_kit/src/world/japan_roof.rs). Itsukushima has a box in
[`harbours.json`](../hydrology/harbours.json), because the strait before it was drawn as land.

**Modern and rural Japan (ranks 1514 to 1520)** is the twenty-eighth group: the Hiroshima Peace Memorial, the thatched
village of Ogimachi, the Tomioka Silk Mill, the coal island of Hashima, the Ryugenji mine at Iwami Ginzan, the split
hill of the Sado gold mine and Oura Cathedral at Nagasaki. The models are in
[`world/japan/meiji/`](../../crates/timefly_landmarks_east_asia/src/world/japan/meiji/mod.rs). The mine is a real tunnel, built
with the kit of the other mines ([`mine.rs`](../../crates/timefly_landmarks_kit/src/mine.rs)).

**Islamic Iran (ranks 1521 to 1533)** is the twenty-ninth group: the Jameh Mosque of Isfahan, the dome of Soltaniyeh, the
shrine of Sheikh Safi, the bazaar of Tabriz, Gonbad-e Qabus, the Edifice of the Sun in the Golestan Palace, the monastery
of Saint Thaddeus, the inn of Deyr-e Gachin, the cave village of Maymand, the qanat of Gonabad, Alamut, Uraman Takht and
the Veresk Bridge. The models are in
[`world/persia/`](../../crates/timefly_landmarks_west_asia/src/world/persia/mod.rs). The qanat is a real tunnel, built
with the kit of the mines ([`mine.rs`](../../crates/timefly_landmarks_kit/src/mine.rs)), and a fly can go into the dome of
Soltaniyeh.

**The Silk Road's oases (ranks 1534 to 1546)** are the thirtieth group: Po-i-Kalyan in Bukhara, Ak-Saray, the tomb of
Sultan Sanjar in Merv, the minaret of Kutlug Timur, Old Nisa, the mausoleum of Khoja Ahmed Yasawi, Rabat-i Malik, Sarazm,
the palace of Hulbuk, the minaret of Jam, the mosque on Sulaiman-Too, the rock mosque of Shakpak-Ata and the Chorsu
bazaar in Tashkent. The models are in
[`world/oases/`](../../crates/timefly_landmarks_central_asia/src/world/oases/mod.rs). A fly can go into the
tombs of Sanjar and Yasawi, Old Nisa's round hall, Shakpak-Ata and the bazaar.

**Old Arabia (ranks 1547 to 1557)** is the thirty-first group: the tower houses of Sana'a, Shibam, the Great Mosque of
Zabid, the Barran temple at Marib, the Nasseef House in Jeddah, Salwa Palace at At-Turaif, Qasr al-Farid at Hegra,
Qaryat al-Faw, Qasr Ibrahim in Hofuf and the carved rocks of Jubbah and Hima. The towns are in
[`world/arabia/`](../../crates/timefly_landmarks_west_asia/src/world/arabia/mod.rs), Shibam and Salwa
from their real plans, and the rocks in
[`world/rock_art/arabian.rs`](../../crates/timefly_landmarks_art/src/world/rock_art/arabian.rs). A fly can go into Qasr al-Farid.

**The Gulf and Oman (ranks 1558 to 1569)** are the thirty-second group: Bahla Fort, the beehive tombs of Al-Ayn,
Sumhuram, Falaj Daris, the tomb of Bibi Maryam at Qalhat, Qal'at al-Bahrain, Bu Mahir Fort at the start of the pearling
path, a royal mound at A'ali, Al Zubarah Fort, the Grand Tomb at Hili, the rock shelter of Jebel Faya and the falls of
Wadi Wurayah. The models are in
[`world/gulf/`](../../crates/timefly_landmarks_west_asia/src/world/gulf/mod.rs), the big forts and
Sumhuram from their real outlines.

**Towns of the Maghreb (ranks 1570 to 1581)** are the thirty-third group: Aït Benhaddou, Bab Mansour in Meknes, the
Hassan tower in Rabat, the harbour fort of Essaouira, Tétouan's Bab el-Okla, the cistern of Mazagan, the Ketchaoua
mosque in Algiers, Ghardaïa, the great mosque of the Beni Hammad, the Zaytuna mosque in Tunis, the ribat of Sousse and
Sidi Bou Saïd. The models are in
[`world/maghreb/`](../../crates/timefly_landmarks_africa/src/world/maghreb/mod.rs). Essaouira's
fort and the houses of Ghardaïa and Sidi Bou Saïd stand on their real outlines. A fly can go into the cistern, by its
door or through the round hole in its roof.

**Ottoman towns and the Balkans (ranks 1583 to 1593, and 2001)** are the thirty-fourth group: the great mosque of
Bursa, the houses of Safranbolu, the Eşrefoğlu mosque at Beyşehir, the bridge of Višegrad, Mangalem in Berat, the
castle of Gjirokastër, St John at Kaneo, the stećci of Radimlja, Kotor's cathedral, and the monasteries of Sopoćani,
Studenica and Gračanica. The models are in
[`world/rumelia/`](../../crates/timefly_landmarks_frangistan/src/world/rumelia/mod.rs). A fly can go
into the Eşrefoğlu mosque. The Bay of Kotor, the Drina's valley at Višegrad and Gjirokastër's ridge have boxes in
[`fine_relief.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/fine_relief.bin); the bay has its real shore in
[`harbours.json`](../hydrology/harbours.json), and the Drina its real course in
[`surveyed_reaches.json`](../hydrology/surveyed_reaches.json).

**The Caucasus (ranks 1594 to 1605)** is the thirty-fifth group: Svetitskhoveli and Jvari at Mtskheta, Gelati,
Chazhashi in Ushguli, Haghpat, Geghard, Etchmiadzin, Zvartnots, the Maiden Tower of Baku, the palace of Sheki,
Khinalig and Naryn-Kala at Derbent. The models are in
[`world/caucasus/`](../../crates/timefly_landmarks_west_asia/src/world/caucasus/mod.rs). A fly can go
into Geghard's rooms in the rock and Haghpat's great hall. Chazhashi, Khinalig and Naryn-Kala stand on the ground as the
region draws it: their ground kind is `fixed`, and each model holds the drawn heights under it (a `Lie`), so a change
to the terrain there means taking those heights again. Mtskheta, Geghard, Haghpat, Ushguli, Khinalig and Derbent have
boxes in [`fine_relief.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/fine_relief.bin). The Maiden Tower lies in the window of the Heydar Aliyev
Centre.

**West Africa's earth builders (ranks 1606 to 1616)** is the thirty-sixth group: the Tomb of Askia, the mosques of
Agadez, Kong and Chinguetti, Teli under the cliff of Bandiagara, the court of Tiébélé, Loropéni, the furnaces of
Tiwêga, the shrine at Besease, the palaces of Abomey and Koutammakou. The models are in
[`world/savanna/`](../../crates/timefly_landmarks_africa/src/world/savanna/mod.rs). Teli stands on
the ground as the region draws it: its ground kind is `fixed`, and the model holds the drawn heights under it (a
`Lie`), so a change to the terrain there means taking those heights again. The cliff has a box in
[`fine_relief.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/fine_relief.bin).

**West Africa's coast and rivers (ranks 1617 to 1627)** is the thirty-seventh group: Gorée, Kunta Kinteh Island, the
fort over Cidade Velha, the governor's palace at Grand-Bassam, the hospital of Água Izé, the stone circles of Wassu,
Iwol, Dioron Boumak, the grove of Osun, the Hidi's palace at Sukur and Diy-Gid-Biy. The models are in
[`world/coast/`](../../crates/timefly_landmarks_africa/src/world/coast/mod.rs). Gorée and Kunta
Kinteh are too narrow for the region's mesh, so each model brings its own island and stands at the sea's height. Iwol
stands on the ground as the region draws it: its ground kind is `fixed`, and the model holds the drawn heights under it
(a `Lie`). Cidade Velha, Sukur and the ridges of Diy-Gid-Biy have boxes in
[`fine_relief.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/fine_relief.bin).

**Ethiopia and the Horn (ranks 1628 to 1637)** is the thirty-eighth group: the stelae of Aksum, Tiya and Tuto Fela, the
Konso town of Gamole, Melka Kunture, the hills of Hadar and Kibish, Asmara's Cinema Impero, the Jinbar Falls and the
shelter of Fincha Habera. The models are in
[`world/horn/`](../../crates/timefly_landmarks_africa/src/world/horn/mod.rs). Gamole stands on the
ground as the region draws it: its ground kind is `fixed`, and the model holds the drawn heights under it (a `Lie`).
The edge of the Simien Mountains has a box in [`fine_relief.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/fine_relief.bin), and the model carves the
upper 215 m of the falls. Hadar and Kibish bring their own hill, because the region draws both places flat.

**East Africa and the Indian Ocean (ranks 1638 to 1647)** is the thirty-ninth group: Gedi, Kaya Kinondo, Thimlich
Ohinga, the Kasubi Tombs, the Kigali Genocide Memorial, the Kolo painted shelter, Moroni's Old Friday Mosque, the Royal
City of Ambohimanga, Aapravasi Ghat, and Le Morne with its Slave Route Monument. The models are in
[`world/zanj/`](../../crates/timefly_landmarks_africa/src/world/zanj/mod.rs). Ambohimanga, Le Morne,
Port Louis and Moroni have boxes in [`fine_relief.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/fine_relief.bin), and the last three have shores in
[`islands.json`](../hydrology/islands.json). The memorial in Kigali is shown only as it stands today.

**Southern Africa (ranks 1648 to 1659)** is the fortieth group: Mapungubwe Hill, the Khami Hill Complex, Nswatugi Cave,
the Tsodilo Hills, the Chentcherere Rock Shelter, Kulumbimbi in Mbanza Kongo, Robben Island Prison, the Union
Buildings, the Sterkfontein Caves, Sibudu Cave, a Nama camp in the Richtersveld and a ǂKhomani camp in the Kalahari.
The models are in [`world/limpopo/`](../../crates/timefly_landmarks_africa/src/world/limpopo/mod.rs)
and [`world/rock_art/southern.rs`](../../crates/timefly_landmarks_art/src/world/rock_art/southern.rs). Robben Island has a
shore of its own in [`islands.json`](../hydrology/islands.json), and Meintjieskop, the Union Buildings' hill, a box in
[`fine_relief.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/fine_relief.bin). The site called Human Rights, Liberation and Reconciliation is shown by
the Union Buildings, and the Pleistocene sites of modern human behaviour by Sibudu.

**French cathedrals and abbeys (ranks 1660 to 1669)** is the forty-first group: the cathedrals of Chartres, Reims,
Amiens, Bourges, Strasbourg and Albi, the basilica of Vézelay, Fontenay Abbey, the abbey church of Saint-Savin, and
Sainte-Foy in Conques. The models are in [`world/france/`](../../crates/timefly_landmarks_frangistan/src/world/france/mod.rs),
where `church.rs` is a kit for a long church: a nave between aisles, a transept, a choir, a round end with chapels,
flying arches and vaults, all hollow. The fly can go into every one of them. Conques also stands for the roads to
Santiago in France, and Strasbourg's cathedral for the city's two old quarters.

**French towns and palaces (ranks 1670 to 1680)** is the forty-second group: Fontainebleau Palace, Place Stanislas in
Nancy, Caesar's Tower in Provins, Saint Joseph's in Le Havre, Place de la Bourse in Bordeaux, the Monolithic Church of
Saint-Émilion, the Hotel Negresco in Nice, the Clos de Vougeot, Pommery's chalk cellars in Reims, the Royal Saltworks
at Arc-et-Senans, and the Fonserannes Locks on the Canal du Midi. The models are in
[`world/france/palaces/`](../../crates/timefly_landmarks_frangistan/src/world/france/palaces/mod.rs), where `range.rs` is a kit
for long houses with rows of windows, and the cellars in
[`pommery.rs`](../../crates/timefly_landmarks_mines/src/world/pommery.rs). The fly can go into Saint Joseph's, the
Monolithic Church and the cellars. Le Havre has its mapped shore in [`harbours.json`](../hydrology/harbours.json), the
Meurthe at Nancy its real course in [`surveyed_reaches.json`](../hydrology/surveyed_reaches.json), and the hill at
Fonserannes a box in [`fine_relief.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/fine_relief.bin).

**French forts and memorials (ranks 1681 to 1688)** is the forty-third group: Neuf-Brisach, Quéribus Castle, the
Mulberry harbour at Arromanches, the Thiepval Memorial, Cordouan Lighthouse, the slag heaps of Loos-en-Gohelle, La
Couvertoirade, and the Chauvet Cave. The models are in
[`world/france/`](../../crates/timefly_landmarks_castles/src/world/france/mod.rs), and the cave is in
[`rock_art/chauvet.rs`](../../crates/timefly_landmarks_art/src/world/rock_art/chauvet.rs). The fly can go into the keep of
Quéribus, through the gates of La Couvertoirade, and into the cave. The ridge under Quéribus has a box in
[`fine_relief.bin`](https://github.com/adsouza/time-fly-data/blob/main/tables/terrain/fine_relief.bin).

**Belgium (ranks 1694 to 1705)** is the forty-fourth group: the Grand-Place of Brussels, the belfries of Bruges and
Ghent, Tournai Cathedral, the beguinage of Bruges, the Plantin-Moretus house in Antwerp, Victor Horta's house and the
Stoclet Palace in Brussels, the first boat lift of the Canal du Centre, the Grand-Hornu, the flint mines of Spiennes,
and the colony of Wortel. The models are in
[`world/lowlands/`](../../crates/timefly_landmarks_frangistan/src/world/lowlands/mod.rs), and the mines are in
[`spiennes.rs`](../../crates/timefly_landmarks_mines/src/world/spiennes.rs). The fly can go down into the mines, and
into the nave of Tournai and the press room in Antwerp.

**The Netherlands and Luxembourg (ranks 1706 to 1714)** are the forty-fifth group: the pumping stations at Kinderdijk,
the Van Nelle Factory, the Rietveld Schröder House, the Wouda Pumping Station, a farm of the Beemster, Schokland,
Fort Pampus, Eise Eisinga's planetarium and the Bock of Luxembourg. The models are in
[`world/lowlands/`](../../crates/timefly_landmarks_frangistan/src/world/lowlands/mod.rs) too. The nineteen windmills of
Kinderdijk aren't part of the model: they come from the table of windmills. The fly can go into Eisinga's living room
and look up at the planets.

**The Rhineland (ranks 1715 to 1726)** is the forty-sixth group: the cathedrals of Aachen and Speyer, the synagogue of
Worms, the King's Hall at Lorsch, the Marksburg, Augustusburg at Brühl, Maulbronn, St George's on the Reichenau, the
Mathildenhöhe, the Messel Pit, the Trinkhalle of Baden-Baden and the Hohle Fels. The models are in
[`world/rhine/`](../../crates/timefly_landmarks_frangistan/src/world/rhine/mod.rs); the cave is with the
[rock art](../../crates/timefly_landmarks_art/src/world/rock_art/mod.rs). The fly can go into St George's to see its
painted walls, and into the cave.

**Northern Germany (ranks 1727 to 1737)** is the forty-seventh group: the town hall and Roland of Bremen, the Holsten Gate,
the Old Market of Stralsund, St Michael's at Hildesheim, the Chilehaus, Schwerin Castle, Hedeby, Corvey, the castle hill
of Quedlinburg, the ore mill at the Rammelsberg and the Fagus Factory. The models are in
[`world/hansa/`](../../crates/timefly_landmarks_frangistan/src/world/hansa/mod.rs).

**Central and eastern Germany (ranks 1738 to 1749)** is the forty-eighth group: Sanssouci, the Horseshoe Estate,
Goethe's garden house, the Bauhaus at Dessau, the Castle Church of Wittenberg, the Wartburg, Naumburg Cathedral, the Old
Synagogue of Erfurt, the volcano at Wörlitz, the New Castle of Bad Muskau, the Frohnau hammer mill and the church hall of
Herrnhut. The models are in
[`world/elbe/`](../../crates/timefly_landmarks_frangistan/src/world/elbe/mod.rs).

**Colonial Mexico (ranks 1892 to 1901)** is the forty-ninth group: the cathedrals of Puebla, Morelia and Zacatecas, the
Basilica of Guanajuato, the Aqueduct of Querétaro, the Land Gate of Campeche, the two churches of Tlacotalpan, the Parroquia
of San Miguel de Allende, the mission of Jalpan and the friary of Huejotzingo. The models are in
[`world/virreinal/`](../../crates/timefly_landmarks_americas/src/world/virreinal/mod.rs). Ranks 1750 to 1891 are kept for
the thirteen European groups that come later.

**Cuba and the Spanish Caribbean (ranks 1902 to 1911)** is the fiftieth group: the tower of Manaca Iznaga, the Morro of
Santiago de Cuba, Parque José Martí in Cienfuegos, San Juan de Dios in Camagüey, the coffee farm La Isabelica, a mogote at
Viñales, the cathedral of Santo Domingo, El Morro of San Juan, the customs house of Portobelo and San Lorenzo on the Chagres.
The models are in [`world/antillas/`](../../crates/timefly_landmarks_americas/src/world/antillas/mod.rs). The three forts by
the sea stand on headlands that are part of the model, because the game's ground is under water there.

**The British and Dutch Caribbean (ranks 1912 to 1920)** is the fifty-first group: the parliament in Bridgetown, Nelson's
Dockyard, Brimstone Hill, Port Royal, St Peter's in Bermuda, the Handelskade in Willemstad, the wooden cathedral of
Paramaribo, the synagogue of Jodensavanne and San Clemente in Coro, which lies on the coast behind Curaçao. The models are in
[`world/carib/`](../../crates/timefly_landmarks_americas/src/world/carib/mod.rs).

**Andean colonial cities (ranks 1921 to 1930)** is the fifty-second group: La Compañía in Quito, the cathedrals of
Cuenca, Arequipa and Sucre, Santa Bárbara in Mompox, a coffee farm near Salento, the Ascensor Concepción in
Valparaíso, the wooden church of Castro, the stairs of Sewell and the theatre of Humberstone, a town that made
saltpetre. The models are in
[`world/andean/`](../../crates/timefly_landmarks_americas/src/world/andean/mod.rs).

**Brazil's towns (ranks 1931 to 1942)** is the fifty-third group: São Francisco in Ouro Preto, the Sé in Olinda, the
Lacerda Elevator in Salvador, Bom Jesus in Congonhas, a tiled street in São Luís, the Casa da Glória in Diamantina,
Cora Coralina's house in Goiás, São Francisco Square in São Cristóvão, São Francisco at Pampulha, Valongo Wharf in
Rio, the Teatro Amazonas in Manaus and Burle Marx's garden. The models are in
[`world/brasil/`](../../crates/timefly_landmarks_americas/src/world/brasil/mod.rs).

**The Jesuit missions and the River Plate (ranks 1943 to 1951)** is the fifty-fourth group: The Jesuit churches of São
Miguel, Trinidad and Concepción, La Compañía in Córdoba, the city gate of Colonia, the Anglo works in Fray Bentos,
Cristo Obrero in Atlántida, the ESMA museum in Buenos Aires and Santa Rita in Paraty. The models are in
[`world/plata/`](../../crates/timefly_landmarks_americas/src/world/plata/mod.rs).

**North America's built places (ranks 1952 to 1962)** is the fifty-fifth group: The Château Frontenac in Québec, St
John's in Lunenburg, the turf halls of L'Anse aux Meadows, the whaling station of Red Bay, Grand-Pré, the Haida
village of SGang Gwaay, Head-Smashed-In Buffalo Jump, the riverfront of Dawson City, Áísínai'pi or Writing-on-Stone,
Mission San José in San Antonio and Mound City in Ohio. The models are in
[`world/boreal/`](../../crates/timefly_landmarks_americas/src/world/boreal/mod.rs).

**Pacific and Australian places (ranks 1963 to 1972)** is the fifty-sixth group: The tomb of Nandauwas at Nan Madol,
the court of Taputapuātea on Ra'iātea, the Sacred Heart church in Levuka, Roi Mata's island of Eretoka, the gardens of
Kuk Swamp, the me'ae Iipona at Puamau, the penitentiary at Port Arthur, the eel traps of Budj Bim, the rock heaps of
Murujuga and the beach of Bikini. The models are in
[`world/moana/`](../../crates/timefly_landmarks_southeast_asia/src/world/moana/mod.rs).

**Waterfalls, canyons and ice (ranks 1973 to 1983)** is the fifty-seventh group: The Big Tree at Victoria Falls, the
walk to the Devil's Throat and the Hotel das Cataratas at Iguazú, Jimmie Angel's plane on Auyán-tepui, the chapel in
Yosemite Valley, the Three Sisters at Katoomba, Perito Moreno's ice bridge, Sermermiut by the Ilulissat Icefjord, the
two Pitons of Saint Lucia and the Janelão cave at Peruaçu. The falls themselves are drawn from their own surveys. The
models are in
[`world/spray/`](../../crates/timefly_landmarks_americas/src/world/spray/mod.rs).

**Rocks, cliffs and caves (ranks 1984 to 1995)** is the fifty-eighth group: Uluru, the Bungle Bungles, the Lena
Pillars, the river mouth at Puerto Princesa, Deer Cave at Mulu, Seongsan Ilchulbong, the Grand Tsingy, Talampaya
Canyon, the North Mound at Rabbitkettle, the lighthouse at Lobster Cove Head in Gros Morne, and the front doors of
Carlsbad Caverns and Mammoth Cave. The ones in the Americas are in `world/hollows/` of `timefly_landmarks_americas`.
The models are in
[`world/crags/`](../../crates/timefly_landmarks_southeast_asia/src/world/crags/mod.rs).

**China's mountains (ranks 2002 to 2010)** is the fifty-ninth group: The Bailong Elevator at Wulingyuan, the Welcoming
Pine on Huangshan, Mount Jianglang's three peaks, the Stone Forest at Shilin, the Python on Sanqingshan, the Jade
Maiden at Wuyi, Guanyin Bridge at the foot of Lushan, Nuorilang Waterfall at Jiuzhaigou and the Golden Summit of
Fanjingshan. They stand where the open map puts them. The models are in
[`world/misty/`](../../crates/timefly_landmarks_east_asia/src/world/china/misty/mod.rs).

**Mountains and glaciers (ranks 2011 to 2018)** is the sixtieth group: Tengboche Monastery below Everest, the Chateau
at Lake Louise, the Prince of Wales Hotel at Waterton, Hemkund Sahib by its lake, the throne of Norbugang at Yuksom,
the Donkey's Ears on Kinabalu, Margherita Peak in the Rwenzori and Bowen Falls at Milford Sound. The hotels are in
`world/rockies/` of `timefly_landmarks_americas`, the Ears and the falls in `world/summits/` of
`timefly_landmarks_southeast_asia`, and Margherita in `world/moons/` of `timefly_landmarks_africa`. The models are in
[`world/himal/`](../../crates/timefly_landmarks_south_asia/src/world/himal/mod.rs).

**Deserts and sand (ranks 2019 to 2029)** is the sixty-first group: The kaluts of the Lut, Deadvlei in the Namib,
lagoons of the Lençóis Maranhenses, Badain Jaran Temple, two dunes of 'Uruq Bani Ma'arid, the Tree of Ténéré, a piece
of the Lakes of Ounianga, the museum at Wadi Al-Hitan, the crater of Cerro Colorado in El Pinacate, the Singing Dune
at Altyn-Emel and the wreck of the Maheno on K'gari. All eleven are in one module, because sand is sand. The models
are in
[`world/sands/`](../../crates/timefly_landmarks_africa/src/world/sands/mod.rs).

**Fossil beds (ranks 2030 to 2039)** is the sixty-second group: The badlands of Dinosaur Provincial Park, the cliffs
of Miguasha and Joggins, the lighthouse of Cape Race beside Mistaken Point, Vauréal Falls on Anticosti, a limestone
bluff at Riversleigh, the woolshed at Mungo in the Willandra Lakes, the first dig on Maotianshan at Chengjiang,
Venterskroon in the Vredefort Dome and the cableway over the Makhonjwa mountains near Barberton. All ten are in one
module. The models are in
[`world/fossils/`](../../crates/timefly_landmarks_americas/src/world/fossils/mod.rs).

**Savannas and lakes of Africa (ranks 2261 to 2270)** is the sixty-third group: Gong Rock in the Serengeti, Selous's
grave at Beho Beho in Nyerere park, the great Nile migration in Badingilo, Central Island in Lake Turkana, the geysers
of Lake Bogoria, Koumbala in Manovo-Gounda St Floris, the pool of Bali in Pendjari, the research station in Comoé,
Simenti in Niokolo-Koba and the pelican island of Djoudj. All ten are in one module. The models are in
[`world/grassland/`](../../crates/timefly_landmarks_africa/src/world/grassland/mod.rs).

**Forests of the Congo and Guinea (ranks 2271 to 2282)** is the sixty-fourth group: The bonobos of Salonga, the okapis
of Epulu, the elephant school of Gangala-na-Bodio in Garamba, Casimir's bamboo in Kahuzi-Biega, a gorillas' clearing
in Odzala, Bouamir rock in Dja, Dzanga Bai in the Sangha forest, Mont Brazza in Lopé, the camp beside Kongou Falls in
Ivindo, the nut-cracking chimpanzees of Taï, Mount Nimba and Tiwai Island. All twelve are in one module. The models
are in [`world/congo/`](../../crates/timefly_landmarks_africa/src/world/congo/mod.rs).

**Southern and eastern African wilds (ranks 2283 to 2290)** is the sixty-fifth group: The delta of the Okavango,
Boswell's tree at Mana Pools, the fish traps of Kosi Bay, Otter Point at Cape Maclear, Chambe on Mount Mulanje, the
gorillas of Bwindi, the canopy walk of Nyungwe and the golden bamboo lemurs of Ranomafana. All eight are in one
module. The models are in
[`world/bushveld/`](../../crates/timefly_landmarks_africa/src/world/bushveld/mod.rs).

**Reefs and islands of the west (ranks 2291 to 2302)** is the sixty-sixth group: Half Moon Caye and its lighthouse,
the Maya canal at Sian Ka'an, Flamingo in the Everglades, the albatrosses of Midway, the terns of Isla Rasa, the
whales of San Ignacio, the volcano Bárcena on San Benedicto, Darwin's Arch, Wafer Bay on Cocos Island, Malpelo, the
prison of Coiba and the peak of Fernando de Noronha. All twelve are in one module. The models are in
[`world/corals/`](../../crates/timefly_landmarks_americas/src/world/corals/mod.rs).

**Reefs and islands of the east (ranks 2303 to 2314)** is the sixty-seventh group: The lighthouses of Low Isles,
Vlamingh Head, Amédée and Sanganeb, the stromatolites of Hamelin Pool, Jellyfish Lake in Palau, Lake Tegano on
Rennell, Kanton in the Phoenix Islands, the rangers of Tubbataha, the tortoises of Aldabra, the palms of the Vallée de
Mai and the dragon trees of Socotra. All twelve are in one module. The models are in
[`world/atolls/`](../../crates/timefly_landmarks_southeast_asia/src/world/atolls/mod.rs).

**Coasts and wetlands (ranks 2315 to 2322)** is the sixty-eighth group: The fishing village of Iouik on the Banc
d'Arguin, the turtles of Poilão in the Bijagós, the temple of Shekhertek and the ruin of Netidhopani in the
Sundarbans, the birds of Tiaozini on the Yellow Sea, the mud sleds of Boseong, Lake Ichkeul and the Fadhloun mosque on
Djerba. All eight are in one module. The models are in
[`world/tides/`](../../crates/timefly_landmarks_africa/src/world/tides/mod.rs).

**Cold and lonely islands (ranks 2323 to 2332)** is the sixty-ninth group: Atlas Cove on Heard Island, Lusitania Bay
on Macquarie Island, the lone spruce of Campbell Island, Port-Jeanne-d'Arc on Kerguelen, the weather station of Gough
Island, Ball's Pyramid by Lord Howe Island, the north beach of Henderson, Ushakovskoye on Wrangel Island, Puerto
Pirámides on Península Valdés and the Five Lakes of Shiretoko. All ten are in one module. The models are in
[`world/chill/`](../../crates/timefly_landmarks_southeast_asia/src/world/chill/mod.rs).

**Amazon and Atlantic forest (ranks 2333 to 2342)** is the seventieth group: The ruined town of Velho Airão on the Rio
Negro, the Voltzberg in Suriname, the painted rocks of Chiribiquete, the Arcoíris falls in Noel Kempff Mercado, a
jabiru's nest in the Pantanal, the termite hills of Emas, Barra Velha on the Discovery Coast, Superagüi and its gold
monkeys, the old alerce of Lake Menéndez and the swing above Baños. All ten are in one module. The models are in
[`world/selva/`](../../crates/timefly_landmarks_americas/src/world/selva/mod.rs).

**Central American and Caribbean forest (ranks 2343 to 2352)** is the seventy-first group: The Crestones of Chirripó,
La Casona of Santa Rosa, the carved rocks of the Río Plátano, the gold mine of Cana, the Tilupo falls of Los Katíos,
the painted snails of Taco Bay, the lighthouse of Cabo Cruz, the Boiling Lake of Dominica, Nanny Town in the Blue
Mountains and the butterfly firs of El Rosario. All ten are in one module. The models are in
[`world/liana/`](../../crates/timefly_landmarks_americas/src/world/liana/mod.rs).

**Forests of East Asia and Oceania (ranks 2363 to 2372)** is the seventy-second group: The Jōmon Sugi of Yakushima,
the Kinsakubaru forest of Amami, Minamijima in the Ogasawara Islands, the Anmon falls of Shirakami, the panda station
of Wuyipeng, the golden monkeys of Dalongtan, the Tree Top Walk of Lamington, the Barron Falls, Dove Lake under Cradle
Mountain and Ubirr in Kakadu. All ten are in one module. The models are in
[`world/mossy/`](../../crates/timefly_landmarks_southeast_asia/src/world/mossy/mod.rs).

**Asian steppe, mountains and Caspian forest (ranks 2373 to 2384)** is the seventy-third group: The Shaman Rock of
Baikal, the burial mound of Ukok, the dunes of Tsugeer Els, the Torey lakes, the flamingos of Korgalzhyn, the swans of
Bayanbulak, the Aksu canyon, the Usoi dam, Tigrovaya Balka, the antelope bridge of Hoh Xil, Golestan and Sakhalvasho.
All twelve are in one module. The models are in
[`world/windy/`](../../crates/timefly_landmarks_southeast_asia/src/world/windy/mod.rs).

**The cold north and North American forests (ranks 2385 to 2393)** is the seventy-fourth group: The reindeer of
Putorana, the tigers of Blagodatnoye, the Margerie Glacier, the biggest beaver dam, Artery Lake, the Tall Trees Grove,
the Hall of Mosses in the Hoh forest, Cades Cove and Chesser Island. All nine are in one module. The models are in
[`world/pines/`](../../crates/timefly_landmarks_southeast_asia/src/world/pines/mod.rs).

**Southern Germany (ranks 1750 to 1757)** is the seventy-fifth group: the Würzburg Residence, the Old Town Hall of
Bamberg, the Stone Bridge of Regensburg, the Margravial Opera House at Bayreuth, the Wieskirche, the water towers of
Augsburg, the Hercules at Kassel and the Völklingen Ironworks. The models are in
[`world/danube/`](../../crates/timefly_landmarks_frangistan/src/world/danube/mod.rs).

**Austria and Switzerland (ranks 1758 to 1769)** is the seventy-sixth group: Hohensalzburg, Schönbrunn, the clock
tower of Graz, Melk Abbey, the Kalte Rinne viaduct, Berne Minster, the Abbey of St Gall, Castelgrande at Bellinzona,
the convent at Müstair, the Great Fountain of La Chaux-de-Fonds, the Marsens tower in the Lavaux and the pile
dwellings of Unteruhldingen. The models are in
[`world/alps/`](../../crates/timefly_landmarks_frangistan/src/world/alps/mod.rs).

**Bohemia and Moravia (ranks 1770 to 1781)** is the seventy-seventh group: the castle tower of Český Krumlov, the
square of Telč, the church at Zelená hora, St Barbara's at Kutná Hora, the Holy Trinity Column of Olomouc, the Flower
Garden of Kroměříž, the village of Holašovice, Litomyšl Castle, the Villa Tugendhat, St Procopius's at Třebíč, the
minaret of Lednice and a hop warehouse in Žatec. The models are in
[`world/moravia/`](../../crates/timefly_landmarks_frangistan/src/world/moravia/mod.rs).

**Poland's World Heritage towns (ranks 1782 to 1792)** is the seventy-eighth group: St Mary's in Kraków, the Royal
Castle in Warsaw, the town halls of Toruń and Zamość, the Centennial Hall in Wrocław, the Church of Peace at Świdnica,
Kalwaria Zebrzydowska, the memorial at Birkenau, the silver mine of Tarnowskie Góry, the flint mines of Krzemionki and
the insurance building in Gdynia. The models are in
[`world/vistula/`](../../crates/timefly_landmarks_frangistan/src/world/vistula/mod.rs).

**The Carpathians (ranks 1793 to 1803)** is the seventy-ninth group: the wooden churches of Dębno, Drohobych, Hronsek
and Șurdești, the town hall of Bardejov, Spiš Castle, the New Castle of Banská Štiavnica, the village of Vlkolínec,
the Korniakt Tower in Lviv, the residence of the metropolitans in Chernivtsi and the stud farm of Kladruby. The models
are in
[`world/tatra/`](../../crates/timefly_landmarks_frangistan/src/world/tatra/mod.rs).

**Hungary, Romania and Slovenia (ranks 1804 to 1815)** is the eightieth group: the village of Hollókő, Pannonhalma
Archabbey, the cellar rows of Hercegkút, Eszterháza, the Nine-arched Bridge of Hortobágy, the fortified church of
Biertan, the clock tower of Sighișoara, the monasteries of Voroneț and Hurezi, the Endless Column, the gold mine of
Roșia Montană and the Triple Bridge of Ljubljana. The models are in
[`world/pannonia/`](../../crates/timefly_landmarks_frangistan/src/world/pannonia/mod.rs).

**Bulgaria, Greece and Cyprus (ranks 1816 to 1826)** is the eighty-first group: Rila Monastery, Boyana Church, a rock
church of Ivanovo, Christ Pantocrator in Nessebar, Simonopetra on Mount Athos, Holy Trinity in Meteora, the Rotunda of
Thessaloniki, the Pantanassa of Mystras, Hosios Loukas, the monastery of Patmos and the church of Asinou on Cyprus.
The models are in
[`world/athos/`](../../crates/timefly_landmarks_frangistan/src/world/athos/mod.rs).

**The Adriatic and Malta (ranks 1827 to 1836)** is the eighty-second group: the cathedrals of Trogir and Šibenik, the
Euphrasian Basilica of Poreč, the fields of Stari Grad on Hvar, the Grand Master's palace on Rhodes, the Old Fortress
of Corfu, the Plakida Bridge in Zagori, Ħal Saflieni and Ġgantija on Malta and Gozo, and the Guaita of San Marino. The
models are in
[`world/adria/`](../../crates/timefly_landmarks_frangistan/src/world/adria/mod.rs).

**Russia's old capitals (ranks 1837 to 1848)** is the eighty-third group: Saint Sophia in Novgorod, the church on the
Nerl, the Ascension at Kolomenskoye, the Trinity Lavra, the Novodevichy Convent, Elijah the Prophet in Yaroslavl, the
Söyembikä Tower in Kazan, the Trinity Church of Sviyazhsk, the Mirozhsky Monastery in Pskov, the Great Mosque of
Bolgar, the Engelhardt Observatory and Saint Sophia in Kyiv. The models are in
[`world/rus/`](../../crates/timefly_landmarks_frangistan/src/world/rus/mod.rs).

**From the White Sea to the Black Sea (ranks 1849 to 1857)** is the eighty-fourth group: the Solovetsky and Ferapontov
monasteries, Porzhensky Pogost in Kenozero, the rock carvings of Besov Nos, the Shulgan-Tash Cave, the castles of Mir
and Nesvizh, the Opera of Odesa, and the Old Observatory of Tartu, the first point of the Struve Arc. The models are
in
[`world/pomor/`](../../crates/timefly_landmarks_frangistan/src/world/pomor/mod.rs).

**Round the Baltic and in Greenland (ranks 1858 to 1869)** is the eighty-fifth group: the House of the Blackheads in
Riga, the brick bridge of Kuldīga, St Anne's in Vilnius, Christ's Resurrection in Kaunas, the hills of Kernavė,
Roskilde Cathedral, Kronborg, the mounds of Jelling, the ring fort of Trelleborg, the Eremitage in Dyrehaven, Hvalsey
Church and the hunters' camp of Aasivissuit. The models are in
[`world/sund/`](../../crates/timefly_landmarks_frangistan/src/world/sund/mod.rs).

**In Sweden (ranks 1870 to 1879)** is the eighty-sixth group: Drottningholm Palace, the wall of Visby,
Skogskyrkogården, the great square of Karlskrona, the ironworks of Engelsberg, the church town of Gammelstad, the
masts of Grimeton, the farm of Erik-Anders, Birka and the fort of Eketorp. The mine of Falun is among the six mines.
The models are in
[`world/svea/`](../../crates/timefly_landmarks_frangistan/src/world/svea/mod.rs).

**In Norway, Finland and Iceland (ranks 1880 to 1891)** is the eighty-seventh group: Bryggen in Bergen, the stave
church of Urnes, Røros, the power station of Vemork, the rock art of Alta, the eider houses of Vega, the Church of the
Holy Cross in Rauma, Petäjävesi's old church, Verla, Sammallahdenmäki, the sanatorium of Paimio and Þingvellir. The
models are in
[`world/norden/`](../../crates/timefly_landmarks_frangistan/src/world/norden/mod.rs).

**English cathedrals, houses and islands of Britain and Ireland (ranks 2353 to 2356 and 2398 to 2404)** is the
eighty-eighth group: Canterbury Cathedral; Durham Cathedral; Fountains Abbey; Blenheim Palace; The Great Pagoda, Kew;
The Royal Crescent, Bath; Edinburgh Castle; The Lovell Telescope, Jodrell Bank; The Ring of Brodgar; Skellig Michael;
and Village Bay, St Kilda. All eleven are in one module. The models are in
[`world/albion/`](../../crates/timefly_landmarks_frangistan/src/world/albion/mod.rs).

**Works and mills of Wales, England and Scotland (ranks 2405 to 2413)** is the eighty-ninth group: Conwy Castle;
Pontcysyllte Aqueduct; The Iron Bridge; Big Pit, Blaenavon; The Crowns, Botallack; Salts Mill, Saltaire; Cromford
Mill; New Lanark; and Hill Top, Near Sawrey. All nine are in one module. The models are in
[`world/mills/`](../../crates/timefly_landmarks_frangistan/src/world/mills/mod.rs).

**Towns, villas and factories of northern Italy (ranks 2414 to 2425)** is the ninetieth group: Modena Cathedral; The
Two Towers, Bologna; The Lanterna, Genoa; The Este Castle, Ferrara; The Castle of St George, Mantua; La Rotonda,
Vicenza; Stupinigi; The Scrovegni Chapel, Padua; The Botanical Garden, Padua; Santa Maria delle Grazie, Milan; Crespi
d'Adda; and Talponia, Ivrea. All twelve are in one module. The models are in
[`world/portico/`](../../crates/timefly_landmarks_frangistan/src/world/portico/mod.rs).

**Hill towns, villas and theatres of central Italy (ranks 2426 to 2437)** is the ninety-first group: San Gimignano;
Pienza; St Francis at Assisi; The Ducal Palace, Urbino; The Medici Villa at Poggio a Caiano; The Chapel of Vitaleta,
Val d'Orcia; The Teatro della Concordia, Umbria; The Sacred Mountain of Varallo; Grinzane Cavour; The Villa d'Este,
Tivoli; Vernazza; and The Mill of the Croda, Prosecco Hills. All twelve are in one module. The models are in
[`world/chianti/`](../../crates/timefly_landmarks_frangistan/src/world/chianti/mod.rs).

**Palaces, temples and caves of southern Italy (ranks 2438 to 2445)** is the ninety-second group: The Royal Palace of
Caserta; Noto Cathedral; Amalfi Cathedral; The Temple of Hera, Paestum; St John of the Hermits, Palermo; The Sassi of
Matera; Castel del Monte; and The Trulli of Alberobello. All eight are in one module. The models are in
[`world/mezzo/`](../../crates/timefly_landmarks_frangistan/src/world/mezzo/mod.rs).

**Castile, the Way of St James and the north of Spain (ranks 2446 to 2457)** is the ninety-third group: El Escorial;
Burgos Cathedral; The House of Shells, Salamanca; The Hanging Houses of Cuenca; The University of Alcalá; The Royal
Palace of Aranjuez; Santiago de Compostela Cathedral; Puente la Reina; Santa María del Naranco; The Tower of Hercules;
San Millán de Suso; and Sant Climent de Taüll. All twelve are in one module. The models are in
[`world/castile/`](../../crates/timefly_landmarks_frangistan/src/world/castile/mod.rs).

**Towers, palaces and tombs of southern and eastern Spain (ranks 2458 to 2469)** is the ninety-fourth group: La
Giralda, Seville; The Tower of San Martín, Teruel; The Tower of Bujaco, Cáceres; La Llotja de la Seda, Valencia;
Medina Azahara; Poblet Monastery; The Monastery of Guadalupe; The Chapel of El Salvador, Úbeda; The Dolmen of Menga;
The Naveta d'Es Tudons; The Imperial Palm, Elche; and The Bullring of Almadén. All twelve are in one module. The
models are in
[`world/olive/`](../../crates/timefly_landmarks_frangistan/src/world/olive/mod.rs).

**Caves, painted rocks and island towns of Spain (ranks 2470 to 2473 and 2475 to 2477)** is the ninety-fifth group: The
Cave of Altamira; The Railway Cutting, Atapuerca; The Dancers of El Cogul; Risco Caído; La Concepción, La Laguna; Dalt
Vila, Ibiza; and The Torre des Verger, Mallorca. All seven are in one module. The group also surveys the town round
Gorham's Cave, Gibraltar, whose model came with the archaic hominin caves (rank 2397). The models are in
[`world/cueva/`](../../crates/timefly_landmarks_frangistan/src/world/cueva/mod.rs).

**Monasteries, castles and vineyards of Portugal (ranks 2478 to 2488)** is the ninety-sixth group: The Monastery of
Batalha; The Convent of Christ, Tomar; The Monastery of Alcobaça; The Palace of Mafra; Bom Jesus do Monte, Braga; The
Roman Temple, Évora; Guimarães Castle; The Amoreira Aqueduct, Elvas; A Rabelo on the Douro; The Cathedral of Angra;
and The Vineyards of Pico. All eleven are in one module. The models are in
[`world/azulejo/`](../../crates/timefly_landmarks_frangistan/src/world/azulejo/mod.rs).

**Cliffs, rocks and bogs from Ireland to Corsica (ranks 2489 to 2498)** is the ninety-seventh group: The Giant's
Causeway; Durdle Door; Højerup Old Church, Stevns Klint; Møns Klint; The Dog's Head, Calanche de Piana; Monte San
Giorgio, Meride; Knudeklint, Fur; Skageflå, Geirangerfjord; Skuleberget, the High Coast; and The Flow Country,
Forsinard. All ten are in one module. The models are in
[`world/klint/`](../../crates/timefly_landmarks_frangistan/src/world/klint/mod.rs).

**Peaks, falls and caves from the Jungfrau to Lapland (ranks 2499 to 2509)** is the ninety-eighth group: The Sphinx,
Jungfraujoch; The Three Peaks of Lavaredo; The Great Falls of Gavarnie; Martin's Hole, Elm; Manpupuner; The Cerkvenik
Bridge, Škocjan Caves; The Baradla Cave, Aggtelek; Vjetrenica Cave; The Cave of King Tiberius; A Shepherd's Hut,
Madriu Valley; and A Reindeer Fence, Laponia. All eleven are in one module. The models are in
[`world/scree/`](../../crates/timefly_landmarks_frangistan/src/world/scree/mod.rs).

**Old woods, dunes and wetlands of Europe (ranks 2510 to 2520)** is the ninety-ninth group: Rothwald, the Wood Nobody
Cut; The Bison of Białowieża; Parnidis Dune, Nida; Baikushev's Pine, Pirin; A Levada, Madeira; The Whistlers of La
Gomera; Walking on the Wadden Sea; The Old Lighthouse, Sulina; The Pelicans of Srebarna; The Lynx of Doñana; and The
Bison of Mount Fisht. All eleven are in one module. The models are in
[`world/fern/`](../../crates/timefly_landmarks_frangistan/src/world/fern/mod.rs).

**Forests, rivers and caves of Kenya (ranks 2521 to 2531)** is the one hundredth group: The Herons' Wood, Tana Delta;
Noomotio Hill, Amboseli; Sheldrick Falls, Shimba Hills; Ngangao Forest, Taita Hills; Fischer's Tower, Hell's Gate;
Mama Mutere, Kakamega Forest; Panga ya Saidi; The Marakwet Furrows, Tot; The Crossing, Mara River; Elsa's Grave, Meru;
and Mawanga, Mfangano Island. All eleven are in one module. The models are in
[`world/rift/`](../../crates/timefly_landmarks_africa/src/world/rift/mod.rs).

**Lakes and temples of Kenya and Egypt (ranks 2532 to 2544)** is the one hundred and first group: Lake Paradise,
Marsabit; Mount Kulal; Treetops; Olorgesailie; The Dancing Stones, Kalokol; Kakapel; The Oracle, Siwa; Shali, Siwa;
Qasr Qarun; Serabit el-Khadim; The Bent Pyramid, Dahshur; Pelusium; and The Temple of Hathor, Dendera. All thirteen
are in one module. The models are in
[`world/stelae/`](../../crates/timefly_landmarks_africa/src/world/stelae/mod.rs).

**Castles, tombs and birds of the deserts of Egypt (ranks 2545 to 2556)** is the one hundred and second group: El-
Gindi Fortress; Pharaoh's Island; Nuweiba Castle; Raithu Monastery; Wadi Feiran; Sikait; Dahab; Beni Hasan; Al-Qasr,
Dakhla Oasis; Ras Mohammed; Widan el-Faras; and Zaranik, Lake Bardawil. All twelve are in one module. The models are
in
[`world/gulfs/`](../../crates/timefly_landmarks_africa/src/world/gulfs/mod.rs).

**Temples, monasteries and deserts of Egypt (ranks 2557 to 2568)** is the one hundred and third group: Cave of
Swimmers; Regenfeld, Great Sand Sea; An-Nakhl Fortress; Monastery of Saint Anthony; Monastery of Saint Bishoi; Temple
of Seti I, Abydos; Temple of Horus, Edfu; Temple of Kom Ombo; Tomb of Petosiris, Tuna el-Gebel; Roda Nilometer;
Waterwheels of Fayoum; and Amasyali House, Rosetta. All twelve are in one module. The models are in
[`world/pylons/`](../../crates/timefly_landmarks_africa/src/world/pylons/mod.rs).

**Cliffs, churches and creeks of Egypt, Ethiopia and Nigeria (ranks 2569 to 2580)** is the one hundred and fourth
group: Dababiya Quarry; Helwan Observatory; El Bagawat, Kharga; Dirre Sheikh Hussein; Sof Omar Caves; Abuna Yemata
Guh, Tigray; Temple of Yeha; Ura Kidane Mehret, Lake Tana; The Iya, Benin City; Kwiambana; Niger Delta Mangroves; and
Oke Idanre. All twelve are in one module. The models are in
[`world/lofty/`](../../crates/timefly_landmarks_africa/src/world/lofty/mod.rs).

**Caves, walls and apes of Nigeria, Tanzania and South Africa (ranks 2581 to 2592)** is the one hundred and fifth
group: The Long Juju, Arochukwu; Ogbunike Caves; The Alok Stones, Ikom; Oldonyo Murwak; Kano City Walls; Surame;
uMgungundlovu; Phoenix Settlement, Inanda; Lake Chad; Gombe Stream; Gorillas, Cross River; and Gashaka Gumti. All
twelve are in one module. The models are in
[`world/callers/`](../../crates/timefly_landmarks_africa/src/world/callers/mod.rs).

**Woods, mosques and ruins of Tanzania and Morocco (ranks 2593 to 2603)** is the one hundred and sixth group: Jozani
Forest; Amani; The Caravanserai, Bagamoyo; Tendaguru; Moulay Idriss Zerhoun; The Great Mosque of Taza; The Mosque of
Tinmal; Lixus; El Gour; The Cave of Pigeons, Taforalt; and God's Bridge, Akchour. All eleven are in one module. The
models are in
[`world/stopovers/`](../../crates/timefly_landmarks_africa/src/world/stopovers/mod.rs).

**Oases, towers and tombs of Morocco and Algeria (ranks 2604 to 2615)** is the one hundred and seventh group: Dragon
Trees, Jbel Imzi; Khnifiss Lagoon; Monk Seals, Cabo Blanco; The Stone Minaret, Figuig; The Clock Tower, Casablanca;
Tighmert Oasis; Our Lady of Victories, Tetouan; Aghem n'Draa; Augustine's Olive Tree, Souk Ahras; The Old Town of
Boussemghoun; The Medracen; and The Balconies of Ghoufi. All twelve are in one module. The models are in
[`world/oases/`](../../crates/timefly_landmarks_africa/src/world/oases/mod.rs).

**Mountains, gardens and a salt lake of Algeria and Tunisia (ranks 2616 to 2627)** is the one hundred and eighth
group: Garet el Djenoun; The Great Mosque of Nedroma; Lake Tonga; Tikjda, the Djurdjura; The Arch of Caracalla,
Tebessa; Taghit; The Sunk Gardens of the Souf; The Stags of El Feija; The Oryx of Bou Hedma; Chott el Djerid; The
Oasis of Gabes; and Kbor Klib. All twelve are in one module. The models are in
[`world/mirages/`](../../crates/timefly_landmarks_africa/src/world/mirages/mod.rs).

**Temples, walls and hills of Tunisia, and two in Madagascar (ranks 2628 to 2639)** is the one hundred and ninth
group: The Water Temple of Zaghouan; The Yellow Hill of Chemtou; Tisavar, Ksar Ghilane; The Walls of Sfax; Jebel
Tebaga; The Red Line of El Kef; Jugurtha's Table; Ksar Ouled Soltane; The Snail Heap of El Mekta; The Three Temples of
Sbeitla; The Works at Mantasoa; and The Church at Ambodifotatra. All twelve are in one module. The models are in
[`world/mesas/`](../../crates/timefly_landmarks_africa/src/world/mesas/mod.rs).

**Islands, caves, ditches and salt of Madagascar and Uganda (ranks 2640 to 2650)** is the one hundred and tenth group:
Nosy Lonjo; Nosy Iranja; The Black Indri of Anjanaharibe; A Mahafaly Tomb; The Queen's Palace, Antananarivo; The
Ditches of Bigo; The Two Heaps of Ntusi; The Salt Gardens of Kibiro; The Nyero Rocks; Kitum Cave, Mount Elgon; and
Garama Cave, Mgahinga. All eleven are in one module. The models are in
[`world/echoes/`](../../crates/timefly_landmarks_africa/src/world/echoes/mod.rs).

**Walls, cliffs and roofs of Uganda, Zimbabwe and Senegal (ranks 2651 to 2662)** is the one hundred and eleventh
group: Palabek Stone Fort; Naletale; The Pits and Steps of Ziwa; The Chilojo Cliffs; The Bat Rock of Mavhuradonha;
Mount Binga, Chimanimani; The Hydrobase, Saint-Louis; The Church at Carabane; Sarpan, the Madeleine Islands; Podor
Fort; The Rain House, Enampore; and The Mounds of Cekeen. All twelve are in one module. The models are in
[`world/ramparts/`](../../crates/timefly_landmarks_africa/src/world/ramparts/mod.rs).

**Mud mosques and a pink lake of Senegal, Ghana and Mali (ranks 2663 to 2674)** is the one hundred and twelfth group:
Lake Retba, the Pink Lake; Old Rufisque; Mole National Park; The Tenzug Hills, Tongo; Navrongo Cathedral; Larabanga
Mosque; The Kakum Walkway; The Bend of the Baoulé; Es-Souk, the town of Tadmekka; Hamdullahi; Médine Fort; and The
Great Mosque of Niono. All twelve are in one module. The models are in
[`world/mudworks/`](../../crates/timefly_landmarks_africa/src/world/mudworks/mod.rs).

**Mosques, churches, forts and lakes of Mali and Mauritania (ranks 2675 to 2685)** is the one hundred and thirteenth
group: The Komoguel Mosque, Mopti; The Tata of Sikasso; Bafing Makana; Lac Magui; The Elephants of Gourma, Lake
Banzena; Lake Débo; Bamako Cathedral; Mandiakuy Church; The Kamablon, Kangaba; Kankou Moussa's Mosque, Gao; and
Azougui. All eleven are in one module. The models are in
[`world/griots/`](../../crates/timefly_landmarks_africa/src/world/griots/mod.rs).

**Gold towns, palaces and salt pans of Mauritania and Niger (ranks 2686 to 2697)** is the one hundred and fourteenth
group: Kumbi Saleh; Tegdaoust; The Birni of Zinder; The Zarmakoye's Palace, Dosso; Yaama Mosque; The Salt Pans of
Kalala, Bilma; Djado; Bura; Lougou, the Sarraounia's Village; The Giraffes of Kouré; Termit; and Gadabedji. All twelve
are in one module. The models are in
[`world/saltroad/`](../../crates/timefly_landmarks_africa/src/world/saltroad/mod.rs).

**Ponds, tombs and a dinosaur of Niger and Burkina Faso (ranks 2698 to 2709)** is the one hundred and fifteenth group:
The Doum Palms of Tamazalak; Ounsolo Pond; Lake Chad at N'Guigmi; The Islands of Ayorou; The Banks of the Mékrou;
Tagalagal; The Dinosaur of Tiguidi; The Tombs of Madarounfa; The Burial Grounds of Bourzanga; The Pictures of Pobé-
Mengao; The Marked Cliffs of Dramandougou; and Hippopotamus Pond. All twelve are in one module. The models are in
[`world/mares/`](../../crates/timefly_landmarks_africa/src/world/mares/mod.rs).

**Mosques and villages of Burkina Faso, Benin and Cameroon (ranks 2710 to 2721)** is the one hundred and sixteenth
group: The House of the People, Ouagadougou; Ouahabou Old Mosque; Barani Mosque; Porto-Novo Great Mosque; The Door of
No Return, Ouidah; Koumi; Taneka-Beri; The Underground Village of Agongointo; The Aguégués; The Nki Clearing; Bouba
Njida; and The Turtle Beach at Ebodjé. All twelve are in one module. The models are in
[`world/parley/`](../../crates/timefly_landmarks_africa/src/world/parley/mod.rs).

**Palaces, stones and wild places of Cameroon (ranks 2722 to 2733)** is the one hundred and seventeenth group: The
Palace of Bafut; The Great House of Bandjoun; The Lizard Tower of Goulfey; The Palace of Rey Bouba; The Circles of
Bidzar; The Standing Stones of Djohong; The Stone Circles of Saa; The Njock Tunnels; Waza National Park; The Lobé
Falls; Shum Laka; and Darak, Lake Chad. All twelve are in one module. The models are in
[`world/tazunu/`](../../crates/timefly_landmarks_africa/src/world/tazunu/mod.rs).

**Ruins, mines and wild places of Cameroon, Chad and Sudan (ranks 2734 to 2745)** is the one hundred and eighteenth
group: Suakin; The Deffufa of Kerma; Old Dongola; The Ruins of Ouara; The Iron Ovens of Begon; The Iron Mines of Télé-
Nugar; Toumaï's Desert; Korup; Bimbia; Zakouma; The Islands of Lake Chad; and Wadi Howar. All twelve are in one
module. The models are in
[`world/deffufa/`](../../crates/timefly_landmarks_africa/src/world/deffufa/mod.rs).

**Temples, forts and wild places of Sudan, and Muxima (ranks 2746 to 2757)** is the one hundred and nineteenth group:
The Temple of Soleb; Dokki Gel; Sai; Banganarti; Al Khandaq; Gala Abou Ahmed; The Lake in Jebel Marra; Jebel al-Dair;
Jakdul Wells; Dinder; Al Radom; and Muxima. All twelve are in one module. The models are in
[`world/deriba/`](../../crates/timefly_landmarks_africa/src/world/deriba/mod.rs).

**Caves, old rocks and forests of Angola, DR Congo and Gabon (ranks 2758 to 2769)** is the one hundred and twentieth
group: Tchitundu-Hulu; Cuito Cuanavale Memorial; The First Big Fossils, Moulendé; Dimba Cave; Matupi Cave; The Bat
Cave at Lastoursville; The Bangombé Reactor; The Batéké Sand Cliffs; The Upemba Lakes; Lomami; Moukalaba-Doudou; and
The Birougou Hills. All twelve are in one module. The models are in
[`world/bangombe/`](../../crates/timefly_landmarks_africa/src/world/bangombe/mod.rs).

**Beaches, deserts and waterholes of Gabon, Namibia and Botswana (ranks 2770 to 2781)** is the one hundred and twenty-
first group: Loango Beach; Mercury Island; The White Lady of the Brandberg; The Fish River Canyon Lookout; The
Welwitschia Plains; The Succulent Karoo; The Okaukuejo Waterhole, Etosha; Deception Valley; The Linyanti Swamp; Nyae
Nyae; Toutswemogala Hill; and The Gcwihaba Caves. All twelve are in one module. The models are in
[`world/linyanti/`](../../crates/timefly_landmarks_africa/src/world/linyanti/mod.rs).

**Rivers, swamps and old places of Zambia (ranks 2782 to 2793)** is the one hundred and twenty-second group: The Old
Camp at Kalambo Falls; Lealui, the King's Mound; The Chirundu Fossil Forest; Ing'ombe Ilede, the Sleeping Cow; The
Mwela Rock Paintings; The Source of the Zambezi; The Bangweulu Swamp; The Kafue Flats; The Bat Forest, Kasanka; The
Lower Zambezi; The Mutinondo Rocks; and The Dag Hammarskjöld Memorial. All twelve are in one module. The models are in
[`world/barotse/`](../../crates/timefly_landmarks_africa/src/world/barotse/mod.rs).

**Bones, forts and hills from Zambia to the sea (ranks 2794 to 2805)** is the one hundred and twenty-third group: The
Luangwa Fossil Beds; The Sitwe Fossil Beds; Kubu Island; Moremi Gorge; Manyikeni; Chibuene; The Star Fort, Ibo;
Chinhamapere; The Nyika Plateau; The Fig Trees at Nkhotakota; The Malape Pillars; and Lake Chilwa. All twelve are in
one module. The models are in
[`world/lekhubu/`](../../crates/timefly_landmarks_africa/src/world/lekhubu/mod.rs).

**Craters, perfume and turtles in the Comoros (ranks 2806 to 2817)** is the one hundred and twenty-fourth group: Lac
Salé; The Karthala Crater; Lake Dzialandzé; Lake Dziani Boundouni; The Livingstone's Bat Roost, Mohéli; The Ylang-
Ylang Gardens, Anjouan; Nyumbadju; The Palace of Mbaé Trambwé; The Turtle Beach, Itsamia; The Islets of Mohéli; The
Coelacanth Coast; and The Simamboini Mangrove. All twelve are in one module. The models are in
[`world/ylang/`](../../crates/timefly_landmarks_africa/src/world/ylang/mod.rs).

**Salt, red earth and squares from Cabo Verde to Eritrea (ranks 2818 to 2830)** is the one hundred and twenty-fifth
group: The Salt Crater, Pedra de Lume; Ngwenya; The Cova Crater; Chã das Caldeiras; The Square, Nova Sintra; The
Plató, Praia; The Square, São Filipe; The Museum of Resistance, Tarrafal; The Loango Memorial; Conkouati Beach; Raso;
The Court of the Makoko, Mbé; and Qohaito. All thirteen are in one module. The models are in
[`world/lume/`](../../crates/timefly_landmarks_africa/src/world/lume/mod.rs).

**A salt lake, a stone lady and a vine bridge from Guinea to Djibouti (ranks 2844 to 2856)** is the one hundred and
twenty-seventh group: The Lady of Mali, Mount Loura; The Vine Bridge, Bossou; A Pool at Badiar; The Taking of the
Stone, Glidji; The Granaries in the Cliff, Nok; The Iron Furnaces of Bassar; The Sharpening Stone, Fazao; The Burial
Mounds of Randa; The Abourma Rock Drawings; Djibouti Station; Lake Assal; The Mangroves of Moucha Island; and Ras
Siyyan. All thirteen are in one module. The models are in
[`world/assal/`](../../crates/timefly_landmarks_africa/src/world/assal/mod.rs).

**Stone chimneys, a night mountain and the first of the Nile (ranks 2857 to 2868)** is the one hundred and twenty-
eighth group: The Day Forest; Assamo; Djalelo; The Chimneys of Lake Abbe; River Number Two; Old Fourah Bay College;
Bunce Island; The Gateway to the Old King's Yard; Thaba Bosiu; The Black River Gorges; The Rusizi Delta; and The
Southernmost Spring of the Nile, Gasumo. All twelve are in one module. The models are in
[`world/abbe/`](../../crates/timefly_landmarks_africa/src/world/abbe/mod.rs).

**The royal drums, a lake of floating islands and an old lighthouse (ranks 2869 to 2880)** is the one hundred and
twenty-ninth group: The Drums of Gishora; The Queen Mothers' Wood, Mpotsa; The Livingstone and Stanley Rock, Lake
Tanganyika; Deim Zubeir; The Nyakazu Fault; The Karera Falls; The Kibira Forest; The Ruvubu; The Lake of Birds,
Rwihinda; Bushbushle; The Hobyo Dunes; and The Old Lighthouse, Mogadishu. All twelve are in one module. The models are
in
[`world/gishora/`](../../crates/timefly_landmarks_africa/src/world/gishora/mod.rs).

**A train that stopped, a shoebill swamp and a tree made of guns (ranks 2881 to 2893)** is the one hundred and
thirtieth group: The Standing Stones of Bouar; The Lengo Engravings; The Iron Makers of Pendere-Sengue, Bangui; The
Tata of Ndele; The Zinga Railway; Notre-Dame Cathedral, Bangui; Providence Island, Monrovia; The Mbaere and the
Bodingue; An Aka Camp, Lobaye; The Gola Forest; The Sudd; The Mbi Falls; and The Blue Lake, Nimba. All thirteen are in
one module. The models are in
[`world/bouar/`](../../crates/timefly_landmarks_africa/src/world/bouar/mod.rs).

**Tombs, a round granary and a king's hut from Libya to Guinea (ranks 2831 to 2843)** is the one hundred and twenty-
sixth group: The Tombs of Ghirza; The Square of the Cisterns, Ptolemais; The Haua Fteah; Qasr al-Haj; The Old Mosque,
Awjila; Lady Mary's Square, Tripoli; Venn's Town; The Dauban Mausoleum, Silhouette; The Ruins at Farenya; The Pond at
Baro; Niani; The Crowning Hut, Fougoumba; and A Bassari Village. All thirteen are in one module. The models are in
[`world/granary/`](../../crates/timefly_landmarks_africa/src/world/granary/mod.rs).

**A white hill, a well full of camels and a star made of walls (ranks 2894 to 2907)** is the one hundred and thirty-
first group: Zee Ain; Rijal Almaa; The Beehives of Kherfi; Al-Azlam Fort; Al-Muazzam Fort and Pool; Al-Buwayr Station,
Hejaz Railway; The Pool of Al-Jumaymah, Darb Zubaydah; Bir Haddaj, Tayma; The Samallaqi Dam; Dammam Well Number Seven;
The Khaybar Kites; The Farasan Islands; Wadi al-Disah; and The Coral Coast of Haql. All fourteen are in one module.
The models are in
[`world/hejaz/`](../../crates/timefly_landmarks_west_asia/src/world/hejaz/mod.rs).

**A minaret that leans, a mountain made of mats and a hill made of towns (ranks 2908 to 2919)** is the one hundred and
thirty-second group: Al-Ukhaidir Fortress; The Gate of Wasit; The Qishla, Baghdad; The Ziggurat of Nippur; The
Ziggurat of Aqar Quf; Bestansur; The Shrine of Al-Kifl; The Hunchback of Mosul; Lalish; Wadi al-Salam; The Mosul Gate,
Amedi; and Kirkuk Citadel. All twelve are in one module. The models are in
[`world/rafidain/`](../../crates/timefly_landmarks_west_asia/src/world/rafidain/mod.rs).

**An egg made of columns, a fort for horses and a desert you can read (ranks 2920 to 2932)** is the one hundred and
thirty-third group: The Oval Plaza, Jerash; Gadara; Pella; Abila; Qasr al-Mushatta; Al Qastal; Qasr Bshir; Shobak
Castle; The Monastery at Lot's Cave; Dana; Mujib; Azraq; and The Black Desert. All thirteen are in one module. The
models are in
[`world/decapolis/`](../../crates/timefly_landmarks_west_asia/src/world/decapolis/mod.rs).

**A wheel that groans, a library made of mud and a castle in the sea (ranks 2933 to 2943)** is the one hundred and
thirty-fourth group: The Sea Wall of Batroun; Sidon Sea Castle; Anfeh; The Dog River Stones; The Norias of Hama; The
Temple of Eshmun; The Black Temple of Menjez; The Temple on Mount Hermon; Tripoli Citadel; The Palace of Ugarit; and
Ebla. All eleven are in one module. The models are in
[`world/phoenicia/`](../../crates/timefly_landmarks_west_asia/src/world/phoenicia/mod.rs).

**A street that never ends, the first arch and a picture of four loaves (ranks 2944 to 2954)** is the one hundred and
thirty-fifth group: Dura-Europos; Raqqa's Baghdad Gate; The Gate at Tel Dan; Qasr al-Hayr al-Sharqi; Apamea; Maaloula;
Arwad; Tartus Cathedral; Bar'am Synagogue; Capernaum; and Tabgha. All eleven are in one module. The models are in
[`world/outpost/`](../../crates/timefly_landmarks_west_asia/src/world/outpost/mod.rs).

**A harbour that sank, a village like a wheel and a hill made of pencils (ranks 2955 to 2966)** is the one hundred and
thirty-sixth group: Khirbat al-Minya; The White Tower of Ramla; Mount Zion; Belvoir Castle; Caesarea; Bet She'an;
Nahalal; The Hula; Mount Arbel; The Carpentry, Makhtesh Ramon; Har Karkom; and Timna. All twelve are in one module.
The models are in
[`world/sycamore/`](../../crates/timefly_landmarks_west_asia/src/world/sycamore/mod.rs).

**A town upstairs, a village on a rock and trees that drink the fog (ranks 2967 to 2978)** is the one hundred and
thirty-seventh group: Lifta; Ein Kerem; Thula; Al-Hajjarah; Jabal Bura; Hawf; Ma'in; The Amiriya, Rada; Zafar; Shibam
and Kawkaban; Jabal Iraf; and Haid al-Jazil. All twelve are in one module. The models are in
[`world/qamariya/`](../../crates/timefly_landmarks_west_asia/src/world/qamariya/mod.rs).

**A palace made of icing, a lake in a volcano and a house with three sides (ranks 2979 to 2990)** is the one hundred
and thirty-eighth group: Al-Qarrah; The Mihdar Mosque, Tarim; The Sultan's Palace, Mukalla; The Palace of Seiyun; Bayt
Baws; Shabwa; Timna of Qataban; The Salt Pans of Aden; The Tanks of Aden; Habban; Al-Hawtah; and Shuran. All twelve
are in one module. The models are in
[`world/wahidi/`](../../crates/timefly_landmarks_west_asia/src/world/wahidi/mod.rs).

**A house that's mostly rock, a bridge between two mountains and the home of coffee (ranks 2991 to 3002)** is the one
hundred and thirty-ninth group: Qana; Queen Arwa's Mosque, Jiblah; The Fort of Bayt al-Faqih; The Sea Houses of
Hudaydah; The Bridge of Shaharah; Sharma Beach; Wadi Hadramawt; The Ashrafiya, Taizz; Mokha; Saada; The House of the
Rock; and Baraqish. All twelve are in one module. The models are in
[`world/arwa/`](../../crates/timefly_landmarks_west_asia/src/world/arwa/mod.rs).

**A mountain cut into stairs, a cave with a lake in it and windmills lying on their side (ranks 3003 to 3014)** is the
one hundred and fortieth group: The Terraces of Yemen; Rustaq Fort; Al-Hazm Castle; The Hallaniyat Islands; Bar al
Hakman; Jabal Samhan; The Daymaniyat Islands; Ras al Jinz; The Castle of Salut; Babak's Castle; The Ali Sadr Cave; and
The Windmills of Nashtifan. All twelve are in one module. The models are in
[`world/magan/`](../../crates/timefly_landmarks_west_asia/src/world/magan/mod.rs).

**A gold dome, a blue mosque and a lake that went away (ranks 3015 to 3026)** is the one hundred and forty-first
group: The Shrine of Bayazid, Bastam; Ribat-i Sharaf; The Qaisariye Bazaar, Lar; The Blue Mosque, Tabriz; The Shrine
of Imam Reza, Mashhad; The Risbaf Mill, Isfahan; The Temple at Kangavar; Chahar Qapi, Qasr-e Shirin; Konar Sandal,
Jiroft; The Top of Mount Damavand; Lake Hamoun; and The Harra Forest, Qeshm. All twelve are in one module. The models
are in
[`world/simurgh/`](../../crates/timefly_landmarks_west_asia/src/world/simurgh/mod.rs).

**Kings in a cliff, a house for Hercules and a mountain made of salt (ranks 3027 to 3038)** is the one hundred and
forty-second group: Ganjali Khan Square, Kerman; Agha Bozorg Mosque, Kashan; The Tomb of Omar Khayyam, Nishapur; Tepe
Sialk, Kashan; Naqsh-e Rostam; The Karaftu Caves; Istakhr; Kuh-e Khwaja; The Mountains of Khabr; The Valley of Stars,
Qeshm; The Lake on Top of Sabalan; and The Jashak Salt Dome. All twelve are in one module. The models are in
[`world/zagros/`](../../crates/timefly_landmarks_west_asia/src/world/zagros/mod.rs).

**A red snake, a village with streets on its roofs and half a bridge (ranks 3039 to 3050)** is the one hundred and
forty-third group: The Great Wall of Gorgan; Izadkhast Castle; Narin Castle, Meybod; The Tarikhaneh Mosque, Damghan;
Masuleh; Abyaneh; The Borujerdi House, Kashan; The Marble Palace, Ramsar; Taq-e Bostan; The Girl's Bridge, Pol-e
Dokhtar; Kul-e Farah; and Siraf. All twelve are in one module. The models are in
[`world/alborz/`](../../crates/timefly_landmarks_west_asia/src/world/alborz/mod.rs).

**A tree that's four thousand, a tower in slices and three hundred and sixty-six wells (ranks 3051 to 3062)** is the
one hundred and forty-fourth group: The Arg of Karim Khan, Shiraz; The Tomb of Ferdowsi, Tous; The Mosque of Zuzan;
Vank Cathedral, Isfahan; The Azadi Tower, Tehran; The University of Tehran; Vali-e Asr Street, Tehran; Laft, Qeshm;
The Port of Kong; The Touran Desert; Chega Sofla; and The Cypress of Abarkuh. All twelve are in one module. The models
are in
[`world/kavir/`](../../crates/timefly_landmarks_west_asia/src/world/kavir/mod.rs).

**A hotel for camels, a town that went for a swim and houses like beehives (ranks 3063 to 3074)** is the one hundred
and forty-fifth group: The Shrine of Sheikh Ahmad-e Jam; Fin Garden, Kashan; Karain Cave; Alahan Monastery; The Red
Tower, Alanya; Termessos; Harran; Ishak Pasha Palace; Simena, Kekova; Mevlana's Tomb, Konya; Mardin; and Sultan Han,
Aksaray. All twelve are in one module. The models are in
[`world/taurus/`](../../crates/timefly_landmarks_west_asia/src/world/taurus/mod.rs).

**A monastery on a cliff, Father Christmas's house and a fountain up a mountain (ranks 3075 to 3086)** is the one
hundred and forty-sixth group: Sumela Monastery; The Church of St Nicholas, Myra; St Paul's Church, Tarsus; The Cave
Church of St Peter, Antioch; The Rock Tombs of Myra; Sagalassos; Perge; The Temple of Zeus, Aizanoi; Zeugma; The
Tombstones of Ahlat; The Haji Bektash Complex; and The Cakiraga Mansion, Birgi. All twelve are in one module. The
models are in
[`world/anadolu/`](../../crates/timefly_landmarks_west_asia/src/world/anadolu/mod.rs).

**Three hundred lions who aren't finished, a pink lake and a stork on a pillar (ranks 3087 to 3098)** is the one
hundred and forty-seventh group: The Alaeddin Mosque, Nigde; Mamure Castle; Becin Castle; Odunpazari; The Twin Minaret
Madrasa, Erzurum; Hecatomnus's Tomb, Milas; Laodicea; Anazarbus; Kultepe; Yesemek; The Rock Tombs of Kaunos; and Lake
Tuz. All twelve are in one module. The models are in
[`world/beylik/`](../../crates/timefly_landmarks_west_asia/src/world/beylik/mod.rs).

**A princess with a snake, a tomb with its own sunbeam and seven men having a nap (ranks 3099 to 3110)** is the one
hundred and forty-eighth group: Korykos Sea Castle; Akdamar Church; Canakkale Martyrs' Memorial; Eflatun Pinar; The
Titus Tunnel; The Green Mosque, Iznik; Mor Yakup Church, Nusaybin; Ahi Evran's Lodge, Kirsehir; Eshab-i Kehf;
Fakirullah's Tomb, Tillo; Mudurnu; and Stratonikeia. All twelve are in one module. The models are in
[`world/esnaf/`](../../crates/timefly_landmarks_west_asia/src/world/esnaf/mod.rs).

**Kings in holes, a very long bridge and a hospital with a band (ranks 3111 to 3122)** is the one hundred and forty-
ninth group: The Royal Tombs of Amasya; The Midas Monument; Van Fortress; Bodrum Castle; Uzunkopru; Malabadi Bridge;
Aspendos; Kibyra; Yildiz Palace; Bayezid's Hospital, Edirne; Nuruosmaniye Mosque; and The Kizilirmak Delta. All twelve
are in one module. The models are in
[`world/kilim/`](../../crates/timefly_landmarks_west_asia/src/world/kilim/mod.rs).

**A castle made with milk, a leaning minaret and a ceiling full of onions (ranks 3123 to 3134)** is the one hundred
and fiftieth group: The Yivli Minaret, Antalya; Haci Bayram and the Temple of Augustus; The Ivriz Relief; Assos;
Ayvalik; Harput; Niksar Castle; Pisirici Kastel, Gaziantep; Basilica Therma; Justinian's Bridge; Priene; and Ballica
Cave. All twelve are in one module. The models are in
[`world/zeytin/`](../../crates/timefly_landmarks_west_asia/src/world/zeytin/mod.rs).

**A castle with a club downstairs, a house with a hat on and a forest made of sticks (ranks 3135 to 3144)** is the one
hundred and fifty-first group: The Columbaria of Koramaz; Zerzevan Castle; Karatepe-Aslantas; Beypazari; The Izmir
Clock Tower; Mor Gabriel Monastery; Kemaliye; The Second Parliament, Ankara; The METU Campus, Ankara; and Guvercinada
Castle. All ten are in one module. The models are in
[`world/tandir/`](../../crates/timefly_landmarks_west_asia/src/world/tandir/mod.rs).

**Towers that catch the wind, and a lot of old stones in the sand (ranks 3145 to 3156)** is the one hundred and fifty-
second group: The Tombs of Umm an-Nar; The Tombs of Shimal; The Sun Temple of Ed-Dur; Wadi Al Helo; Sir Bu Nair
Island; The Abu Dhabi Sabkha; Al Fahidi, Khor Dubai; Jazirat al-Hamra; Sharjah Fort; Dibba Al-Hisn Fort; Al Bidya
Mosque; and The Friday Mosque of Julfar. All twelve are in one module. The models are in
[`world/barjeel/`](../../crates/timefly_landmarks_west_asia/src/world/barjeel/mod.rs).

**A door without a wall, a well with a god in, and a lot of people under lumps (ranks 3157 to 3168)** is the one
hundred and fifty-third group: The Khatm al-Melaha Rock Carvings; Mleiha; The Tombs of Jabal Al Yamh; The Hamad Town
Burial Mounds; The Barbar Temple; Saar; The Hawar Islands; Bab Al Bahrain; Awali; Anthedon; Herod's Winter Palace at
Jericho; and Saint John the Baptist's Monastery. All twelve are in one module. The models are in
[`world/dilmun/`](../../crates/timefly_landmarks_west_asia/src/world/dilmun/mod.rs).

**Gantry Plaza in New York (ranks 2094 to 2096)** is the giant neon soft drink sign on the East River, the bottling
plant whose roof it stood on until 2004, and the two pairs of railroad gantries beside it. The sign reads "Peppy Koala"
(owner's requests, 2026-12-28 and 2026-12-31). Its letters are brush strokes in a table of points and widths, traced in
the style of the real logo. The models are in
[`world/city/gantry_plaza/`](../../crates/timefly_landmarks_civic/src/world/city/gantry_plaza/mod.rs).

**Lumphini Park in Bangkok (rank 2110)** is there for its water monitors (owner's request, 2026-12-28). It is a `park`
like Central Park, whose lakes have banks of earth (`"banks": "earth"` on a water outline) and an island (`islands`).
The monitors walk on the same bank that is drawn (`timefly_core::landmarks::pools::bank_m`). Its trees are in
`lumphini_park_trees.bin`, baked by `tools/bakers/bake_park_trees.py` from OpenStreetMap's.

**The sunken cities of Abu Qir Bay (ranks 2060 and 2061)** are Thonis-Heracleion, the port at the Nile's Canopic
mouth, and Canopus, the town of the temple of Serapis beside it (owner's request, 2026-12-25). The models are in
[`world/abu_qir/`](../../crates/timefly_landmarks_africa/src/world/abu_qir/mod.rs). The terrain is too coarse for the islands
and canals of Thonis, so they are part of its model. The land they stood on is in
[`made_land.json`](../hydrology/made_land.json), and goes down with them. What the divers found is on the sea floor
from then on, in [Shipwrecks](#shipwrecks).

**Two parks round a boating lake (ranks 2098 and 2099)** are El Retiro's Estanque Grande in Madrid and the
Serpentine in Hyde Park (owner's request, 2026-12-28). Each is a `park` model, as Central Park is, of the ground
round its lake alone: the lake's outline and islands, the paths and the trees are © OpenStreetMap contributors
([ODbL](https://www.openstreetmap.org/copyright)), through Overture Maps release 2026-12-16.0, and
[`bake_park_trees.py`](../../tools/bakers/bake_park_trees.py) places the trees in `el_retiro_trees.bin` and
`hyde_park_trees.bin`. A lake with `depth_m` is dug as real water (`banks` of `quay` give it a stone edge in place of rocks), so
that the rowing boats of [`maritime.json`](../culture/maritime.json) float on it.

**The boat lake in Patterson Park, Baltimore (rank 2058)** is there for its ducks (owner's request, 2026-12-29). It is
made as those two are, with its trees in `patterson_park_boat_lake_trees.bin`. Ducks come by themselves to any park's
water that is dug (`timefly_core::fauna::ducks`). No boats float on it: plants had made that impossible by 1897.

**The Palace of Fine Arts, San Francisco (rank 376)** is a rotunda, two colonnades, an exhibition hall and a lagoon
(owner's request, 2026-12-29). The code is `timefly_landmarks_civic/src/world/city/palace_of_fine_arts`. `+x` looks east
over the water and `+z` south. The outlines are OpenStreetMap's (ODbL, Overture Maps 2026-12-16.0). The heights and the
places of the columns are from the USGS 3D Elevation Program's laser survey `CA_SanFrancisco_1_B23` (public domain), whose
returns between 4 and 13 m over the paving show each shaft as a ring. The tops of its trees went into
`sanfrancisco_palace_lagoon_trees.bin` through `bake_park_trees.py`. What is a guess is in CORRECTIONS.md.

### The missing wonders

**The Colossus, the Mausoleum and the Hanging Gardens (ranks 2103 to 2105)** complete the seven wonders of the
ancient world (owner's request, 2026-12-28). The other four are the Great Pyramid, the Temple of Artemis at Ephesus,
the statue of Zeus in his temple at Olympia, and the Pharos of Alexandria.

- The Mausoleum at Halicarnassus is in
  [`anatolia/halicarnassus.rs`](../../crates/timefly_landmarks_west_asia/src/world/anatolia/halicarnassus.rs). Its
  horses, lions and rulers are each carved once and set down where they are wanted.
- The Colossus of Rhodes is in
  [`greek/rhodes.rs`](../../crates/timefly_landmarks_frangistan/src/world/greek/rhodes.rs). The fallen pieces are cut
  from the same carving as the standing figure. The terrain is too coarse for the mole under it, so the mole is a
  strip of narrow land (`mandraki-mole` in [`narrow_land.json`](narrow_land.json)).
- The Hanging Gardens of Babylon are in
  [`mesopotamia/hanging_gardens.rs`](../../crates/timefly_landmarks_west_asia/src/world/mesopotamia/hanging_gardens.rs).
  They were two small terraces on the Southern Palace before.

### Military bases

**Famous bases of their day (ranks 2120 to 2133)** (owner's request, 2026-12-28) are in
[`world/garrisons/`](../../crates/timefly_landmarks_castles/src/world/garrisons/mod.rs):

- Buhen, Egypt's fort at the Second Cataract. The Nile beside it is the reach `buhen` in
  [`surveyed_reaches.json`](../hydrology/surveyed_reaches.json), an estimate, because Lake Nasser hides the old channel.
- The Saalburg, a Roman cohort's fort on the German frontier.
- Jiayuguan, where the Great Wall's lines are cut at the fort's footprint
  ([`bake_great_wall.py`](../../tools/bakers/bake_great_wall.py)).
- The Venetian Arsenal: its gate, its rope walk and its galley sheds. Its docks are painted reaches in
  [`canal_sources/venice.json`](canal_sources/venice.json).
- Fort Sumter in Charleston's harbour. Its granite island and the sand beside it are part of the model.
- The Selimiye Barracks over the Bosphorus, Florence Nightingale's hospital in the Crimean War.
- Fort Knox's gold depository. The plan inside is secret, so the vault is an estimate. Its door stands open.
- Pearl Harbor: the memorial over the USS Arizona, and the USS Missouri. Both stand on fixed ground at sea level. The
  Arizona's wreck is in [`wrecks.json`](wrecks.json). The ships of 1929 are left out, because the battle fleet was not based there yet.
- Area 51: four hangars of 1962, and Hangar 18. The A-12 stood here between the stops of 1950 and 1974, so 1974
  shows only its shape under a sheet. That and the round thing under a sheet in Hangar 18 are jokes.
- Bovington's Tank Museum, open since 1947. Its tanks are the models of the tanks that drive on the training ground
  beside it, and a few older ones made for the museum.

### Riverbank State Park

**The park on the North River sewage plant (rank 2258)** (owner's request, 2026-12-31) is in
[`world/riverbank/`](../../crates/timefly_landmarks_civic/src/world/riverbank/mod.rs): the platform going up in the
Hudson from 1972, the plant from 1986, the park on its roof from 1993 and the Totally Kid Carousel from 1997. The
carousel's 36 beasts are the table `ALL` in
[`critters.rs`](../../crates/timefly_landmarks_civic/src/world/riverbank/critters.rs).

The plant stands in the river, so the piece `north-river-plant` of
[`made_land.json`](../hydrology/made_land.json) keeps the terrain water there at every stop. The roof is 19 to 22 m over
it. [`roof_park.rs`](../../crates/timefly_core/src/landmarks/roof_park.rs) holds its outline and height for the model and
for the streets: ways mapped on the roof are left out, and the bridges from 138th and 145th Street end at its height.

### Central Park

**The hills and the bare rock** (owner's request, 2026-12-30) are baked into `central_park_ground.bin` by
[`bake_park_ground.py`](../../tools/bakers/bake_park_ground.py) from the USGS laser survey.
[`park_ground.rs`](../../crates/timefly_core/src/landmarks/park_ground.rs) reads it. The region lays the hills over the
park's level pad while there is a park, as a land patch, the kind San Francisco's hills use, so everything the game puts
on the ground stands on them. The park's model draws the rocks
([`park_rocks.rs`](../../crates/timefly_landmarks_art/src/park_rocks.rs)). A landmark inside the park with a `pad` stands
as high as the hills are, on average, under its `rect`. One with a `cut_m` stands that far under the park's level instead,
which is where its waters are.

**Belvedere Castle (rank 2220)** (owner's question, 2026-12-30) is in
[`world/belvedere/`](../../crates/timefly_landmarks_castles/src/world/belvedere/mod.rs), with Vista Rock under it. The
rock's surveyed ground is [`sites/vista-rock.json`](sites/vista-rock.json), and
[`vista_rock.rs`](../../crates/timefly_core/src/landmarks/vista_rock.rs) tells the park's trees how high to stand on it
and which of them to leave out.

**The park's other sights (ranks from 2221)** (owner's request, 2026-12-30) are the group `central-park-sights`, in
[`world/central_park/`](../../crates/timefly_landmarks_civic/src/world/central_park/mod.rs). The park's trees keep off the ground of each
([`park_trees.rs`](../../crates/timefly_core/src/landmarks/park_trees.rs)), and so do its mapped footpaths
([`sights.rs`](../../crates/timefly_settlement/src/roads/sights.rs)), because the models lay their own.

- Bethesda Terrace and Fountain
  ([`bethesda.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/bethesda.rs)): the arcade is open from
  the Mall's stair to the plaza. It stands `cut_m` under the park's level, so its plaza lies at the Lake.
- Bow Bridge and Gapstow Bridge
  ([`bridges.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/bridges.rs)): only a metre of the bed
  under the middle is their own pad (`clear_m`). Their models carry banks down to the hills at both ends.
- The Mall and the Naumburg Bandshell
  ([`mall.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/mall.rs)). The elms are trees of the park
  ([`park_mall.rs`](../../crates/timefly_core/src/landmarks/park_mall.rs)) with broader crowns than the rest. Today's
  artists and craft sellers are in
  [`stalls.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/stalls.rs).
- Cleopatra's Needle ([`obelisk.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/obelisk.rs)).
- Strawberry Fields ([`imagine.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/imagine.rs)).
- Alice in Wonderland and Balto
  ([`statues.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/statues.rs)).
- The Carousel ([`carousel.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/carousel.rs)).
- Wollman Rink ([`rink.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/rink.rs)).
- The Delacorte Theater ([`theater.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/theater.rs)).
- The Loeb Boathouse ([`boathouse.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/boathouse.rs)).
- Tavern on the Green ([`tavern.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/tavern.rs)).
- The Arsenal ([`arsenal.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/arsenal.rs)) and the zoo
  ([`zoo.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/zoo.rs)), with the Delacorte Clock.
- The Conservatory Garden and the Shakespeare Garden with the Swedish Cottage
  ([`gardens.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/gardens.rs)). The Shakespeare Garden is
  part of its model on Vista Rock's slope, at the heights of `vista_rock.rs`.
- Heckscher Playground ([`playground.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/playground.rs)).
  Umpire Rock is one of the park's own rocks.
- The horse carriages by Grand Army Plaza
  ([`carriages.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/carriages.rs)).
- The Blockhouse of 1814
  ([`blockhouse.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/blockhouse.rs)). It has the castle
  icon.
- Seneca Village ([`village.rs`](../../crates/timefly_landmarks_civic/src/world/central_park/village.rs)), which is
  gone from 1858, before the park is laid out.

### Ireland

**Castles and the Rock of Cashel (ranks 2170 to 2174)** (owner's request, 2026-12-29) are in
[`world/ireland/`](../../crates/timefly_landmarks_castles/src/world/ireland/mod.rs):

- Bunratty Castle, from its first owners to its medieval banquets, with Durty Nelly's inn beside it. The nearest
  houses of Bunratty Folk Park are a landmark of their own (rank 2171). The Ratty runs past as the painted reach
  `bunratty-ratty` in [`canal_sources/ireland.json`](canal_sources/ireland.json).
- Blarney Castle. The Gothick house that leaned on it stands at the 1776 stop.
- Trim Castle, first as a half-built keep inside a wooden fence. The Boyne beside it is the reach `boyne-trim` in
  [`surveyed_reaches.json`](../hydrology/surveyed_reaches.json), with its true width painted on (`trim-boyne`, in the
  same file as the Ratty).
- The Rock of Cashel: a round tower, Cormac's Chapel, and a cathedral that gains towers and loses its roof. The rock
  is part of the model, because the ground here is too smooth for it.

### Toronto's neighborhoods

**Crescent Town and Liberty Village (ranks 2180 to 2184)** (owner's request, 2026-12-30) are in
[`world/city/toronto/`](../../crates/timefly_landmarks_civic/src/world/city/toronto/mod.rs):

- Crescent Town: Massey Square, with Crescent Place and the walkway to Victoria Park station as its parts. Before the
  towers it is the Masseys' Dentonia Park farm, and then Crescent School.
- Liberty Village: the Toronto Carpet Factory, the paper works that became the Toy Factory lofts, the John Inglis works
  that became Liberty Market, and the chapel of the Central Prison.

**The Distillery District (rank 2185)** is in `distillery.rs` there: Gooderham and Worts' works of 1859 to 1927 round
Trinity Street, with the stone distillery and the windmill of 1832 as its parts. From 2003 there are trees and café
tables in its brick streets.

**Casa Loma (rank 501)** (owner's request, 2026-12-30) is in `casa_loma/` there. The fly can go in, from the drive under
the carriage porch or from the terrace: the great hall is open to its roof, and an oak corridor leads past the library,
the dining room and the study to the conservatory. The outline, the towers' places and most heights are OpenStreetMap's.
The order of the rooms is the city's heritage report's. Their sizes are estimates from photographs, and so is the glass
dome's outside.

**The MuchMusic building (rank 2186)** (owner's request, 2026-12-31) is in `muchmusic/` there: 299 Queen Street West, the
Methodists' terracotta offices of 1913, a television station from 1987. From 1993 Citytv's news truck sticks out of its
east wall. The truck's front wheels turn and its beacons flash by the clock: they are `Whirl`s
([`whirls.rs`](../../crates/timefly_landmarks_kit/src/whirls.rs)), which any model may hang on itself.

**City Hall (rank 503) and Nathan Phillips Square (rank 2187)** (owner's request, 2026-12-31) are in `city_hall/` there.
Both are drawn on one plan, and each entry takes its half of it, so the square's ramp meets the podium's roof. Their
pads and the Toronto Sign's share one height (`height_m`) for the same reason: change all three together. The roof
garden comes in 2010. The square begins with its pool, arches and raised walks. Moore's Archer comes in 1966, the Peace
Garden in 1984. In 2016 the garden moves to the west side and the stage and the new skate pavilion stand. The Spirit
Garden comes in 2024.

An entry clears mapped houses only from the spots where its models stand (`spots_m`), so the streets, trees and houses
between them stay.

### Lombard Street

**The crooked block (rank 2198)** (owner's request, 2026-12-30) is in
[`world/city/lombard.rs`](../../crates/timefly_landmarks_civic/src/world/city/lombard.rs). It lies on the drawn ground,
which there is San Francisco's survey ([surveyed city ground](../README.md#surveyed-city-ground)): `lombard_lie.rs`
holds that slope, and a test compares the two. `roads.rs` in `timefly_settlement` leaves out the mapped ways that the
model draws itself.
