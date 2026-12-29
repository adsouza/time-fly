# Volcanoes and Landmarks: Scope for the Volcanoes Milestone and M6

> **Status:** scope and rulings, not yet a task-by-task plan. Each milestone gets its full plan
> (like the M5 plan) when it starts, built from this file. Owner request of 2026-12-03:
> "We should update M6 to include large human-created features like the Great Wall of China,
> major dams (e.g. Hoover, 3 Gorges, Aswan, etc.), Stonehenge, the Easter Island heads, Mount
> Rushmore, etc. ... We should also make sure we add well-known volcanoes before we do M6."
> Later the same day the owner added the giant Buddha statues, the pyramids and the Sphinx,
> then every candidate the builder listed (2.3).
>
> **Volcanoes now have a full plan:** [2026-12-07-volcanoes.md](2026-12-07-volcanoes.md), with
> the task order, design, checks and the owner rulings V1–V4 of 2026-12-07. Part 1 below stays the
> catalog and rulings it is built from.

**Order** (updated 2026-12-06) runs from M5 Tasks 1–21 through **Volcanoes**, then
M5 Task 22, underwater, the voxel tier, [**Airports and local air traffic**](2026-12-06-airports.md),
**M6** and M7. Volcanoes uses the stop catalog and
captions from M5 Phase A. The [first four sites](../../testing/volcanoes.md) exercise the
terrain and flight paths before expanding the catalog.

**Dates in this file** come from general references and are for scoping. Every date and height
that ships goes into a data file with a cited source, and corrections are logged as for the
chronology (spec §10). A date marked *(to cite)* is a known estimate or contested, and the
builder picks the usual scholarly value and records the range.

## Part 1. The Volcanoes milestone

### 1.1 Why terrain alone isn't enough

Present-day terrain is ETOPO 2022 at 60″ (about 1.85 km). At that spacing a stratovolcano such
as Fuji is a broad bump: its summit is shaved by hundreds of metres, its crater is gone, and
the region's detail noise gives it mountain ridges instead of a cone's radial gullies. Calderas
and crater lakes smaller than a few kilometres vanish. And the terrain is the same in every
recent era, so a volcano born in 1943 stands in 1026, and Mount St. Helens keeps its 1980
crater in 1929.

### 1.2 What the milestone adds

- **A volcano table** (`data/volcanoes/volcanoes.json`), hand-authored and cited. Each entry
  holds a site ID, a Smithsonian Global Volcanism Program (GVP) number where available, position and
  elevation, form (stratovolcano, shield, caldera, cinder cone, lava dome), base and crater or
  caldera dimensions, the age the edifice formed, dated **era states** (below), activity, and
  dated eruptions for captions. Source: GVP *Volcanoes of the World* (free use with citation;
  the builder confirms the terms), plus a cited paper for each era state.
- **An edifice stamp** in the region generator. A pure core function reshapes the terrain
  inside a volcano's base radius to its form's profile, so the summit reaches the table's
  height at the finest level and the crater or caldera has its real width and depth. It blends
  into ETOPO at the base, and it is deterministic, so overlapping regions agree (spec §15).
- **Era states.** A volcano's shape follows the age. Before its edifice formed there's no
  stamp, and the ground is flattened to its surroundings. Dated collapses and births switch
  shapes. A stamp may move the coastline only where its entry says so (an island born or
  destroyed); this is the one exception to the coastline rule (M2 design §5.3) and has its own
  test.
- **Volcanic ground.** Stratovolcanoes get radial gully noise instead of ridged mountain noise.
  Young lava flows and ash slopes read dark and bare, and plants thin on flanks younger than a
  set age *(call)*. Snow follows the existing climate and elevation rules.
- **Activity.** Volcanoes that are persistently active at a stop show a steam or ash plume, and
  documented lava lakes glow in their craters. Activity is a dated property, so a plume shows
  only at stops where the record has one.
- **Eruption captions.** Major eruptions become dated events, shown through M5's caption system
  (D5), for example "Vesuvius · erupted 79 CE, burying Pompeii". Eruptions live in the volcano
  table, not in the owner's chronology CSV.
- **Crater and caldera lakes** follow the era states. The present-day lake map holds today's
  lakes in every modern-terrain era, so a lake whose caldera is younger than a stop (Crater Lake,
  Pinatubo's lake) is suppressed at that stop.

### 1.3 Original 51 sites

Included unless the owner strikes them *(builder's list, 2026-12-03)*. Era states that change
the shape are in the third column.

| Volcano | Where | Era states and eruptions |
|---|---|---|
| Fuji | Japan | Current cone (Younger Fuji) from about 17 ka *(to cite)*; Hōei eruption 1707 |
| Sakurajima | Japan | An island until the 1914 eruption joined it to the Ōsumi Peninsula |
| Mayon | Philippines | Near-perfect cone; frequent eruptions |
| Pinatubo | Philippines | 1991 eruption lowered the summit about 260 m and left a caldera lake |
| Taal | Philippines | Volcano island in a caldera lake |
| Krakatoa | Indonesia | Most of the island destroyed in 1883; Anak Krakatau rises from 1927, collapses in part in 2018 |
| Tambora | Indonesia | 1815 eruption; summit from about 4,300 m *(to cite)* to about 2,850 m, 6 km caldera |
| Merapi | Indonesia | Frequent eruptions |
| Bromo and the Tengger caldera | Indonesia | Cone inside a sand-sea caldera |
| Toba | Indonesia | Caldera lake from the eruption about 74 ka |
| Mauna Loa, Mauna Kea | Hawaii | Shield volcanoes, the largest on Earth |
| Kīlauea | Hawaii | Lava lake at some stops; 2018 summit collapse |
| Taupō | New Zealand | Caldera lake; Hatepe eruption about 232 CE *(to cite)* |
| Ruapehu, Taranaki | New Zealand | Taranaki is a near-perfect cone |
| Tarawera | New Zealand | 1886 eruption destroyed the Pink and White Terraces |
| Hunga Tonga–Hunga Haʻapai | Tonga | Islands joined in 2015, mostly destroyed in 2022 |
| Mount St. Helens | USA | 1980 eruption; summit from 2,950 m to 2,549 m, horseshoe crater |
| Rainier, Shasta, Hood | USA | Glaciated stratovolcanoes |
| Crater Lake (Mount Mazama) | USA | Peak of about 3,700 m *(to cite)* until about 5700 BCE, then the caldera and lake |
| Yellowstone | USA | Caldera from about 631 ka |
| Popocatépetl, Pico de Orizaba | Mexico | Popocatépetl has a plume at recent stops |
| Parícutin | Mexico | Born in a cornfield in 1943; 424 m cone by 1952 |
| Cotopaxi, Chimborazo | Ecuador | Chimborazo's summit is the point farthest from Earth's centre |
| Ojos del Salado | Chile and Argentina | The highest volcano, about 6,890 m |
| Villarrica | Chile | Lava lake at recent stops |
| Mount Pelée | Martinique | 1902 eruption destroyed Saint-Pierre |
| Soufrière Hills | Montserrat | Eruptions from 1995 buried Plymouth |
| Vesuvius | Italy | 79 CE eruption buried Pompeii and Herculaneum |
| Etna | Italy | Persistently active; summit height varies by stop |
| Stromboli | Italy | Constant small eruptions |
| Santorini (Thera) | Greece | Minoan eruption about 1600 BCE *(to cite; contested)* reshaped the caldera; the Kameni islands grow from 197 BCE to 1950 |
| Hekla, Eyjafjallajökull | Iceland | Eyjafjallajökull's 2010 ash cloud |
| Surtsey | Iceland | Born from the sea, 1963–1967 |
| Teide | Canary Islands | Cone inside the Las Cañadas caldera |
| Kilimanjaro | Tanzania | Shrinking ice cap |
| Ol Doinyo Lengai | Tanzania | Carbonatite lava that dries white |
| Nyiragongo | DR Congo | Lava lake |
| Erta Ale | Ethiopia | Lava lake |
| Mount Cameroon | Cameroon | Frequent eruptions |
| Ararat, Damavand, Elbrus | Turkey, Iran, Russia | Large dormant stratovolcanoes |
| Klyuchevskaya Sopka | Kamchatka | Frequent eruptions |
| Erebus | Antarctica | Lava lake |

### 1.4 Rulings

- **Use the existing stops.** Parícutin and Surtsey are absent in 1929 and present by 1991.
  Use the post-1980 breach at Mount St. Helens in 1991. Show Pinatubo's new caldera
  and shallow lake in late 1991. The [USGS survey](https://pubs.usgs.gov/pinatubo/campita/)
  dates the first lake to September. Hunga Tonga’s 2022 change first appears at Present.
  Use late 1929 for Anak Krakatau. The [temporary island](https://doi.org/10.1007/s00445-026-01974-w)
  washed away in July and the permanent island emerged in August 1930.
- **Builder's call:** plumes and glow are drawn only near the volcano at region scale, not on
  the globe.

### 1.5 Checks

- Every volcano's summit is within a set tolerance of its table height at the finest level,
  and its crater is present *(tolerance a call)*.
- **Flying into craters** *(owner question, 2026-12-03)*: the fly can descend from above into
  a crater or caldera and down to its floor or lake, with no invisible lid. A low-flight bench
  path drops into Fuji's summit crater and skims Crater Lake. The ground stays a height field,
  so there is no way inside the mountain; that needs the voxel tier with carving.
- Era states switch at the right stops: Parícutin absent in 1929 and present today; St. Helens
  whole in 1929 and open in 1991. Check that Anak Krakatau is submerged in late 1929
  and above water in 1991. Pinatubo has no summit lake in 1929 and a shallow one in
  1991. Crater Lake is absent before 5700 BCE.
- Overlapping regions agree on a stamped volcano bit for bit.
- The region, low-flight and journey benches hold their gates. Fuji, Etna and Kīlauea join
  the capture set for the owner's playtest.

### 1.6 Expansion scope (2026-12-07)

Keep the [51 existing sites](../../data/volcanoes/volcanoes.json) and add 48 groups for
a target of **99 volcanic and related geological sites**. Count each group once even if
it needs several vents or source records. All three priorities are in scope. The notes
below are research targets. Verify each date, dimension and outline before modeling it.

#### P1 — Establish the five terrain capabilities (11)

| Site | Where | Reconstruction target |
|---|---|---|
| [Ngorongoro](https://whc.unesco.org/en/list/39/) | Tanzania | Continuous rim, vegetated floor and shallow lake |
| [Rinjani](https://volcano.si.edu/volcano.cfm?vn=264030) | Indonesia | Segara Anak lake, offset Barujari cone and successive lava margins |
| [Novarupta and Katmai](https://volcano.si.edu/volcano.cfm?vn=312180) | Alaska | Separate the 1912 vent and valley deposits from the collapse 10 km east and subsequent lake |
| Paektu (Changbaishan) | China and North Korea | Summit lake and caldera before and after the 946 eruption |
| [Laki](https://volcano.si.edu/volcano.cfm?vn=373010) | Iceland | 1783–84 fissures, crater rows and valley-following flows |
| Mount Aso | Japan | Inhabited basin around central cones |
| Deception Island | Antarctica | Flooded caldera open to the sea |
| Piton de la Fournaise | Réunion | Open enclosure and dated flows to the coast |
| Yasur | Vanuatu | Low cone, summit vents and dated activity |
| [Batur](https://volcano.si.edu/volcano.cfm?vn=264010) | Indonesia | Nested rims, inner cone and lake |
| Lake Atitlán | Guatemala | Basin framed by Atitlán, Tolimán and San Pedro |

#### P2 — Historical transformations and regional relief (18)

| Site | Where | Reconstruction target |
|---|---|---|
| [Eldfell](https://volcano.si.edu/volcano.cfm?vn=372010) | Iceland | Heimaey before 1973, then cone, lava field and changed harbour |
| [Capelinhos](https://volcano.si.edu/volcano.cfm?vn=382010) | Azores | 1957–58 emergence, connection to Faial and erosion |
| Nishinoshima | Japan | Original island, 1973–74 growth and post-2013 expansion |
| Anak Ranakah | Indonesia | Dome growth from 1987 |
| Unzen | Japan | 1792 flank failure and later dome growth through 1991 and beyond |
| [Bandai](https://volcano.si.edu/volcano.cfm?vn=283160) | Japan | 1888 northward collapse, avalanche deposit and impounded lakes |
| Bezymianny | Kamchatka | 1956 breach and progressive dome regrowth |
| [Tolbachik](https://volcano.si.edu/volcano.cfm?vn=300240) | Kamchatka | Separate 1975–76 and 2012–13 fissures and flows |
| Nevado del Ruiz | Colombia | Glaciated summit and 1985 lahar paths |
| Santa María and Santiaguito | Guatemala | 1902 scar and younger dome complex |
| Arenal | Costa Rica | Cone and successive lava fields from 1968 |
| Fuego and Acatenango | Guatemala | Adjacent summits with independent activity histories |
| Masaya | Nicaragua | Multiple craters and dated lava lakes |
| Ambrym | Vanuatu | Multiple vents on a broad caldera floor |
| Rabaul | Papua New Guinea | Flooded harbour, rim vents and 1994 deposits |
| Longonot | Kenya | Forested crater and steep rim |
| Mount Kenya | Kenya | Eroded spires and documented ice margins |
| Mount Baker | Washington, USA | Summit ice and offset Sherman Crater |

#### P3 — Distinctive landforms and geographic coverage (19)

| Site | Where | Reconstruction target |
|---|---|---|
| [Devils Tower](https://www.nps.gov/deto/faqs.htm) | Wyoming, USA | Steep-sided igneous intrusion without a crater or eruption timeline |
| [Shiprock](https://geoinfo.nmt.edu/tour/landmarks/shiprock/home.html) | New Mexico, USA | Volcanic neck and radiating dikes |
| Puy de Dôme and Chaîne des Puys | France | Dome among aligned cones and craters |
| Arthur’s Seat | Scotland | Eroded volcanic rock and adjacent crags |
| Sete Cidades | Azores | Twin lakes within the caldera |
| Pico | Azores | Summit cone on the island high point |
| Fogo | Cabo Verde | Collapse amphitheatre and younger cone |
| Nyamuragira | DR Congo | Shield and lava fields distinct from Nyiragongo |
| Suswa | Kenya | Nested depressions and intervening ridge |
| Ngauruhoe and Tongariro | New Zealand | Contrasting cones, craters and lakes |
| Rangitoto | New Zealand | Auckland Harbour before and after island formation |
| Whakaari / White Island | New Zealand | Coastal crater and hydrothermal basin |
| Maug Islands | Northern Mariana Islands | Remnant rim islands around a submerged basin |
| Cleveland | Alaska | Steep island cone |
| Redoubt | Alaska | Glaciated summit and breached crater |
| Sarychev Peak | Kuril Islands | Island cone and coastal deposits |
| Kelimutu | Indonesia | Three lake basins with independently documented colours |
| Ijen | Indonesia | Acidic crater lake and enclosing rim |
| Quilotoa | Ecuador | Steep-sided lake caldera |

The earlier Olympus line was a placeholder. Exclude Ol Doinyo Orok near Namanga, described
as a [gneiss and crystalline limestone hill](https://fileserver-az.core.ac.uk/download/pdf/17191369.pdf#page=133).

### 1.7 Composable terrain features

Extend the regional stamp with ordered, independently dated features in the site's
tangent plane. Preserve single-profile behavior for entries without features. Separate
site identity from optional GVP identifiers. Eldfell and Surtsey share the Vestmannaeyjar
number, while Novarupta and Katmai have separate numbers. Key captions by site and event.
Record dates, sources, uncertainty and whether each outline is surveyed or schematic.
Check reuse terms before importing geometry.

1. **Nested calderas.** Allow offset, oriented basins with independent rims, floors and
   water levels. Cut depressions before adding younger cones. Restrict lake water to
   connected low ground so emergent cones stay dry.
2. **Vent chains.** Place individually sized vents along mapped fissures. Preserve gaps
   and dates. Index the entire chain and sample dense rows into the terrain grid. Reserve
   fine detail for small summits. Test the three-crater limit per region and keep CPU
   and shader selection consistent without dropping vents.
3. **Dated lava-flow footprints.** Map lobes with emplacement dates, thickness estimates
   and surface age. Layer younger deposits over older relief without double counting
   modern terrain. Use age for bare rock and vegetation recovery. Distinguish ash,
   avalanche and lahar deposits from lava.
4. **Sector collapses.** Generalize the north-facing breach to an oriented scar with
   variable width, runout and floor. Include displaced material and blocked drainage
   where documented. Allow dome regrowth without restoring the missing flank.
5. **Volcanic coastline changes.** Restrict sea-mask edits to authorized dated outlines.
   Restore earlier shores and seabeds. Handle growth, joining, erosion and submergence.
   Preserve channels, sea-level corrections and the distinction between sea and lake.

Use the same dated surface for rendering, water, vegetation and flight collision. Blend
at boundaries and preserve terrain outside the affected area. Reconstruct pre-event
relief explicitly where disabling a feature would expose today's landform.

### 1.8 Expansion checks

Use existing stops. Compare each pair with terrain probes and flight captures.

| Stops | Expected change |
|---|---|
| 1776 → 1929 | Laki gains crater rows and flows. Bandai loses its north flank and gains lakes. Novarupta and Katmai change at separate locations. |
| 1929 → 1991 | Eldfell appears, Capelinhos joins Faial and Bezymianny gains a breach with a younger dome. |
| 1991 → Present | Nishinoshima expands. Tolbachik gains the later flow field while retaining earlier deposits. |

- Probe both Batur rims, the lake and dry cone. Fly through Deception Island’s entrance
  and check sea continuity. Compare opposite sides of a non-north-facing collapse.
- Sample either side of event dates. Check unchanged terrain outside footprints,
  identical results across region overlaps and collision along flow edges.
- Validate group coverage, sources, event ordering and unique site IDs. Exercise dense
  chains across tile boundaries. Check that shared GVP numbers retain both sites’ captions.
  Recheck the original 51 sites, coastal exceptions and §1.5 flight gates.

## Part 2. Landmarks in M6

M6 becomes **chosen sites and landmarks**. A landmark is a large human-made feature in a natural
world: it is part of the region's close-up detail, like a settlement (spec §12.1), not a street
world. A landmark inside a chosen site is placed by that site's layout instead.

### From airports to M6

Airports is a separate milestone immediately before M6. Carry its dated footprints, ground
grading, vegetation and building clearance, and modular building tools into M6. Keep aircraft
scheduling in Airports. Use one ground height for rendering and collision. Where two features
overlap, resolve their footprints before placing buildings, roads or vegetation.

Start M6 with one chosen site. Build its culture and era kit, graded streets, simplified distant
blocks and selected interiors visible through doors and windows. Check the flight from regional
detail down a street and through a doorway before expanding to more sites. The first site is
still open. Venice joined the candidates on 2026-12-08 (spec §12). A monument inside a street
site shares the regional landmark’s ID and dated stage.
Check that the transition never shows two copies or changes the monument’s position.

Use Hong Kong as a shared test for dated reclamation. In 1991, Kai Tak’s runway should meet
the harbour correctly. At Present, the active airport is at Chek Lap Kok. M6 must preserve
the airport milestone’s shoreline and approach clearances when placing nearby structures.

### 2.1 How landmarks work

- **A landmark table** (`data/landmarks/landmarks.json`), hand-authored and cited. Each entry
  holds a location (a point, a footprint or a line), a kind (monument, statue, carving, wall,
  dam, earthwork, canal), dated **stages** (begun, completed, altered, ruined, destroyed, moved,
  restored) and a caption.
- **The era rule** (spec §12.1) holds: a landmark shows at a stop only in the stage it was in at
  that date. Where the record dates sections (the Great Wall's dynasties), each section follows
  its own dates.
- **Ground:** footprints are graded and reserved, so plants skip them. Carvings (Mount Rushmore,
  the Leshan Buddha, the Bamiyan niches) are cut into the terrain rather than placed on it.
- **Dams make reservoirs**, every large one worldwide (2.4). A dam's reservoir becomes a lake at
  its normal pool level from its filling date. Today's lake map drops reservoirs on purpose (it
  checks that Lake Volta is absent), so the reservoirs come from a separate cited source, GRanD,
  the Global Reservoir and Dam database (the builder confirms its licence, believed CC BY 4.0).
  Flow through a reservoir is unchanged in M6, and the river reality checks keep natural flows
  *(call)*.
- **Meshes:** geometric landmarks (pyramids, walls, dams, stone circles, ahu platforms,
  earthworks) are generated in code with generated textures, like the settlement kits (O16).
  Sculpted figures (the Sphinx, the Buddhas, the moai, the Rushmore faces) come from scans (2.4).
- **Range:** large landmarks (the Great Wall, dams and reservoirs, the pyramids) have a far tier
  visible from region heights, within the settlement draw budgets.
- **Collision:** the fly bounces off landmarks as off buildings, sharing `MAX_OBSTACLES`.
- **Captions:** approaching a landmark fades in a caption in the M5 style, for example "Great
  Pyramid of Khufu · built around 2560 BCE".

### 2.2 How to read the M6 priorities

The 64 entries approved on 2026-12-03 and the 63 added on 2026-12-06 share one implementation
order (2026-12-07); the owner moved twelve of them on 2026-12-08 and reordered P2, and on 2026-12-09 added four:
Central Park (17), Agra Fort (38), St Paul's Cathedral (44) and the Red Fort (64), taking the
catalog to 131; on 2026-12-10 the owner added Castel dell'Ovo (132), Prague Castle (133) and the Brandenburg Gate (134). All three tiers are in scope. Read down the tables for global priority,
or follow a category across tiers for the order within that category. Rank favors recognition
from the air, visible changes between stops and landmarks that share a scene. For example,
build the Aswan dams and Abu Simbel together so the rising lake and the temple move agree.

A rank covers a site or related group. Date its parts independently. Where a chosen site
includes a landmark, its layout places the shared feature. Verify the dates and notes below
against sources before implementation. The wider canal and reservoir rules still apply (§§2.4–2.5).

### 2.3 M6 landmark catalog

The task-by-task build plan, with the owner's rulings L1–L3 of 2026-12-08, is
[2026-12-08-landmarks.md](2026-12-08-landmarks.md).

#### P1 — Signature landmarks and major historical changes (ranks 1–44)

| Rank | Landmark | Category | Dates and details to verify |
|---:|---|---|---|
| 1 | Great Pyramids of Giza | Ancient and medieval monuments | Khufu about 2560 BCE, Khafre about 2530 BCE, Menkaure about 2510 BCE *(to cite)*. Smooth white casing until it was stripped after the 1303 earthquake; stepped core after |
| 2 | Great Sphinx of Giza | Giant statues | About 2500 BCE, under Khafre. Buried to the shoulders in sand at many stops; dug out in 1817 and fully in 1925–1936 *(to cite)* |
| 3 | Great Wall of China | Ancient and medieval monuments | Early walls from the 7th century BCE; Qin walls 221–206 BCE; Han extensions; the Ming wall 1368–1644, in brick from the 16th century. Rammed earth before the Ming, masonry with watchtowers after |
| 4 | Grand Canal of China | Canals, dams and reclaimed land | Hangou dug by the state of Wu in 486 BCE. Sui dynasty canals join the system in 605–610 CE. Yuan route north to Beijing finished in 1293 *(to cite)*. |
| 5 | Stonehenge | Ancient and medieval monuments | Ditch and bank about 3000 BCE; sarsen circle about 2500 BCE; bluestone rearrangements to about 1600 BCE; ruined later; some stones re-erected 1901–1964 |
| 6 | Brooklyn Bridge, New York | Bridges and engineering | stone towers and cable fans across the East River. |
| 7 | Nazca lines | Earthworks and geoglyphs | about 500 BCE–500 CE |
| 8 | Golden Gate Bridge | Bridges and engineering | 1937 |
| 9 | Tower Bridge, London | Bridges and engineering | paired towers and high walkways. |
| 10 | Panama Canal and Gatun Lake | Canals, dams and reclaimed land | 1913–1914 |
| 11 | Abu Simbel | Ancient and medieval monuments | about 1264 BCE; moved uphill 1964–1968 for Lake Nasser |
| 12 | Easter Island moai | Giant statues | Carved about 1250–1500 CE *(to cite)*; standing on their ahu at the 1526 stop; all toppled by about 1868, so fallen in 1929; partly re-erected from 1960 (Ahu Tongariki 1992–1996) |
| 13 | Buddhas of Bamiyan | Giant statues | About 570 and 618 CE *(to cite)*; destroyed in March 2001, so only the empty niches show today |
| 14 | Sydney Harbour Bridge | Bridges and engineering | frame the harbour with the Opera House where both stand. |
| 15 | Sydney Opera House | Modern structures | 1973 |
| 16 | Eiffel Tower | Modern structures | 1889 |
| 17 | Central Park, New York | Parks and gardens | Laid out from 1858 by Olmsted and Vaux, 59th to 110th Street (about 4.0 by 0.8 km); all green with woods, the Reservoir, the Lake and Harlem Meer; caption "Central Park · laid out 1858"; joins the New York group *(owner, 2026-12-09)* |
| 18 | Aswan dams and Lake Nasser | Canals, dams and reclaimed land | Low Dam 1902, raised 1912 and 1933; High Dam 1960–1970; Lake Nasser filled about 1964–1976 |
| 19 | Mont-Saint-Michel, France | Ancient and medieval monuments | model the abbey, fortified village, tidal flats and changing mainland access together. |
| 20 | Statue of Liberty | Giant statues | 1886 |
| 21 | Taj Mahal | Religious and monumental architecture | 1632–1653 |
| 22 | Angkor Wat | Ancient and medieval monuments | 1113–1150 CE |
| 23 | World Trade Center, New York | Modern structures | compare the earlier street grid in 1929, Twin Towers in 1991 and One World Trade Center with the two memorial pools at Present. Include the Battery Park City landfill along the Hudson, made from the towers' excavation about 1968–1976 *(to cite)*: the 1929 shoreline and piers, a partly built district on the fill in 1991 and the finished district at Present *(owner, 2026-12-08)*. |
| 24 | Hoover Dam and Lake Mead | Canals, dams and reclaimed land | Built 1931–1936; the lake full by about 1941 |
| 25 | Suez Canal | Canals, dams and reclaimed land | 1869 |
| 26 | Machu Picchu | Ancient and medieval monuments | about 1450 CE |
| 27 | Empire State Building, New York | Modern structures | check the 1929 site before placing the later skyscraper. |
| 28 | Colosseum | Ancient and medieval monuments | 80 CE |
| 29 | Sagrada Família, Barcelona | Religious and monumental architecture | distinguish the construction stages in 1929, 1991 and Present. |
| 30 | Teotihuacán's Pyramid of the Sun | Ancient and medieval monuments | about 200 CE; already a city candidate |
| 31 | St. Peter’s Basilica and Square, Vatican City | Religious and monumental architecture | date the basilica and colonnades separately. |
| 32 | Three Gorges Dam | Canals, dams and reclaimed land | Built 1994–2006; reservoir at full level from 2010 |
| 33 | Bagan, Myanmar | Ancient and medieval monuments | preserve the distribution of temples across the plain. |
| 34 | Forbidden City | Ancient and medieval monuments | 1406–1420 |
| 35 | Sigiriya, Sri Lanka | Ancient and medieval monuments | align the summit ruins, gardens and approach with the rock. |
| 36 | Mount Rushmore | Giant statues | Carved 1927–1941 |
| 37 | Daisen Kofun, Japan | Earthworks and geoglyphs | preserve the keyhole outline and surrounding moats. |
| 38 | Agra Fort, Agra | Forts and palaces | Akbar's red sandstone walls from 1565; Shah Jahan's white marble palaces 1630s–1650s *(to cite)*. 2.5 km up the Yamuna from the Taj Mahal (rank 21); reuses its Mughal parts *(owner, 2026-12-09)* |
| 39 | Palace and gardens of Versailles, France | Religious and monumental architecture | — |
| 40 | Chichén Itzá's El Castillo | Ancient and medieval monuments | 9th–12th centuries CE |
| 41 | Christ the Redeemer | Giant statues | 1931 |
| 42 | Hagia Sophia | Ancient and medieval monuments | 537 CE |
| 43 | Leshan Giant Buddha | Giant statues | Carved 713–803 CE, 71 m |
| 44 | St Paul's Cathedral, London | Religious and monumental architecture | Old St Paul's, its spire lost 1561; burnt in the Great Fire, 1666; Wren's cathedral 1675–1710, the dome from 1697; stood through the Blitz, 1940–41 *(to cite)*. Shares a London scene with Tower Bridge *(owner, 2026-12-09)* |

#### P2 — Regional landmarks and landscape changes (ranks 45–95)

| Rank | Landmark | Category | Dates and details to verify |
|---:|---|---|---|
| 45 | Pyramids of Meroë, Sudan | Ancient and medieval monuments | retain the clusters and steep profiles. |
| 46 | Potala Palace, Lhasa | Religious and monumental architecture | fit the stepped complex to the ridge. |
| 47 | Göbekli Tepe's enclosures | Ancient and medieval monuments | about 9500 BCE; already a city candidate |
| 48 | Parthenon | Ancient and medieval monuments | 432 BCE; ruined by an explosion in 1687 |
| 49 | Cahokia's Monks Mound | Earthworks and geoglyphs | about 900–1200 CE; Cahokia is already a city candidate |
| 50 | Round City of Baghdad, Iraq | Landscapes and city plans | check which walls and streets survive at each supported stop. |
| 51 | Hadrian's Wall | Ancient and medieval monuments | 122–128 CE |
| 52 | Burj Khalifa | Modern structures | 2010 |
| 53 | Great Mosque of Mecca and the Kaaba, Saudi Arabia | Religious and monumental architecture | — |
| 54 | Rock-hewn churches of Lalibela, Ethiopia | Religious and monumental architecture | cut the courtyards into the terrain. |
| 55 | Kremlin and St. Basil’s Cathedral, Moscow | Religious and monumental architecture | — |
| 56 | Temple of Heaven, Beijing | Religious and monumental architecture | — |
| 57 | Alhambra, Granada, Spain | Ancient and medieval monuments | — |
| 58 | Himeji Castle, Japan | Ancient and medieval monuments | — |
| 59 | Tikal's temples | Ancient and medieval monuments | 8th century CE |
| 60 | Great Pyramid of Cholula, Mexico | Ancient and medieval monuments | include the later hilltop church where dated. |
| 61 | Step Pyramid of Djoser | Ancient and medieval monuments | about 2670 BCE |
| 62 | Great Zimbabwe | Ancient and medieval monuments | about 1100–1450 CE |
| 63 | Atacama Giant, Chile | Earthworks and geoglyphs | — |
| 64 | Red Fort (Lal Qila), Delhi | Forts and palaces | Built 1639–1648 for Shah Jahan; British barracks after 1857; the Independence Day flag raised here since 1947 *(to cite)*. Same Mughal parts as the Taj and Agra Fort *(owner, 2026-12-09)* |
| 65 | Shwedagon Pagoda, Yangon, Myanmar | Religious and monumental architecture | — |
| 66 | Petra's Treasury | Ancient and medieval monuments | 1st century CE |
| 67 | Serpent Mound | Earthworks and geoglyphs | date contested |
| 68 | Ziggurat of Ur | Ancient and medieval monuments | about 2100 BCE |
| 69 | Pont du Gard, France | Bridges and engineering | show the stacked arches crossing the Gardon. |
| 70 | Palm Jumeirah | Canals, dams and reclaimed land | 2001–2006 |
| 71 | Palmanova, Italy | Landscapes and city plans | trace the nine-pointed fortifications and radial streets. |
| 72 | Afsluitdijk and the IJsselmeer | Canals, dams and reclaimed land | 1932 |
| 73 | Flevoland polders | Canals, dams and reclaimed land | 1942–1968 |
| 74 | Karnak | Ancient and medieval monuments | from about 2000 BCE |
| 75 | Borobudur | Ancient and medieval monuments | about 825 CE |
| 76 | Banaue rice terraces, Philippines | Landscapes and city plans | coordinate with the M5 farmland layer. |
| 77 | Brasília, Brazil | Landscapes and city plans | Monumental Axis and surrounding planned street pattern. |
| 78 | Fort Bourtange, Netherlands | Landscapes and city plans | distinguish the historic fort from its reconstruction. |
| 79 | Arecibo Observatory, Puerto Rico | Bridges and engineering | intact dish and platform in 1991, post-collapse site at Present. |
| 80 | National Mall, Washington, D.C. | Religious and monumental architecture | include the Capitol, the Washington Monument and the Lincoln Memorial at the Mall's west end (built 1914–1922) *(to cite)*. *(owner, 2026-12-10)* |
| 81 | Kansai International Airport, Japan | Canals, dams and reclaimed land | reuse the Airports milestone’s island geometry and fill any missing reclamation stages. |
| 82 | Mir mine, Russia | Landscapes and city plans | — |
| 83 | Arc de Triomphe and radial avenues, Paris | Religious and monumental architecture | — |
| 84 | Delta Works | Canals, dams and reclaimed land | 1950–1997 |
| 85 | Bingham Canyon Mine | Landscapes and city plans | open pit from 1906 |
| 86 | Palace of Westminster and Elizabeth Tower (Big Ben), London | Religious and monumental architecture | — |
| 87 | Garzweiler mine, Germany | Landscapes and city plans | match the pit boundary and surrounding settlements to each stop. |
| 88 | Glen Canyon and Lake Powell | Canals, dams and reclaimed land | 1966 |
| 89 | Forth Bridge, Scotland | Bridges and engineering | — |
| 90 | Millau Viaduct, France | Bridges and engineering | — |
| 91 | Statue of Unity | Giant statues | 2018, the tallest statue |
| 92 | FAST radio telescope, China | Bridges and engineering | — |
| 93 | Akosombo and Lake Volta | Canals, dams and reclaimed land | 1965 |
| 94 | Itaipu | Canals, dams and reclaimed land | 1984 |
| 95 | The World Islands, Dubai | Canals, dams and reclaimed land | use the documented shoreline at Present. |

#### P3 — Local landmarks and skyline details (ranks 96–134)

| Rank | Landmark | Category | Dates and details to verify |
|---:|---|---|---|
| 96 | Blue Mosque, Istanbul | Religious and monumental architecture | — |
| 97 | Mound of Qin Shi Huang's tomb | Ancient and medieval monuments | about 208 BCE |
| 98 | Golden Temple, Amritsar, India | Religious and monumental architecture | — |
| 99 | Great Mosque of Djenné, Mali | Religious and monumental architecture | — |
| 100 | Sacsayhuamán, Peru | Ancient and medieval monuments | — |
| 101 | Prambanan, Indonesia | Ancient and medieval monuments | — |
| 102 | Pantheon | Ancient and medieval monuments | about 125 CE |
| 103 | Notre-Dame de Paris | Religious and monumental architecture | — |
| 104 | Dome of the Rock, Jerusalem | Religious and monumental architecture | — |
| 105 | Carnac stones | Ancient and medieval monuments | about 4500 BCE |
| 106 | Newgrange | Ancient and medieval monuments | about 3200 BCE |
| 107 | Uffington White Horse | Earthworks and geoglyphs | late Bronze Age |
| 108 | Aqueduct of Segovia, Spain | Bridges and engineering | — |
| 109 | Tarbela on the Indus | Canals, dams and reclaimed land | 1976, near M5's slice |
| 110 | Grand Ethiopian Renaissance Dam | Canals, dams and reclaimed land | 2025 |
| 111 | Chrysler Building, New York | Modern structures | verify the construction stage in 1929. |
| 112 | Great Buddha of Kamakura | Giant statues | 1252 |
| 113 | Petronas Towers, Kuala Lumpur | Modern structures | — |
| 114 | Great Buddha of Nara | Giant statues | 752 CE |
| 115 | CN Tower, Toronto | Modern structures | — |
| 116 | Grand Coulee | Canals, dams and reclaimed land | 1942 |
| 117 | Ponte Vecchio, Florence | Bridges and engineering | — |
| 118 | Kariba | Canals, dams and reclaimed land | 1959 |
| 119 | Neuschwanstein Castle, Germany | Religious and monumental architecture | — |
| 120 | Marina Bay Sands, Singapore | Modern structures | — |
| 121 | London Eye, London | Modern structures | — |
| 122 | Tokyo Tower and Tokyo Skytree, Japan | Modern structures | date each tower independently. |
| 123 | Taipei 101, Taiwan | Modern structures | — |
| 124 | Oriental Pearl Tower, Shanghai | Modern structures | — |
| 125 | Château de Chambord, France | Religious and monumental architecture | — |
| 126 | Gateway Arch, St. Louis | Modern structures | — |
| 127 | Spring Temple Buddha | Giant statues | 2008 |
| 128 | Space Needle, Seattle | Modern structures | — |
| 129 | Burj Al Arab, Dubai | Modern structures | — |
| 130 | Silbury Hill | Ancient and medieval monuments | about 2400 BCE |
| 131 | Channel Tunnel terminals | Bridges and engineering | include both Folkestone and Coquelles and their surface rail approaches. |
| 132 | Castel dell'Ovo, Naples | Forts and palaces | Sea castle on the islet of Megaride, joined to the shore by a causeway; Norman keep from the 1150s, rebuilt by the Angevins and again by the Aragonese *(to cite)*. Vesuvius stands across the bay. *(owner, 2026-12-10)* |
| 133 | Prague Castle | Forts and palaces | Castle on its ridge over the Vltava from the 870s; St. Vitus Cathedral begun 1344 and finished 1929, so its west towers are missing before the 1929 stop *(to cite)*. *(owner, 2026-12-10)* |
| 134 | Brandenburg Gate, Berlin | Religious and monumental architecture | Built 1788–1791 at the west end of Unter den Linden, the Quadriga added 1793; absent at 1776, when a plainer customs gate of the 1730s stood there. Stands at 1929; at 1991 the Berlin Wall (1961–1989) has just come down beside it *(to cite)*. *(owner, 2026-12-10)* |

**Left out, too short-lived to show** at the current stops: the Colossus of Rhodes (about 280–226 BCE).
It is not on the list, because the owner ruled out new stops (2.4). *(Added 2026-12-28 as rank 2104: the
230 BCE stop shows it standing, and later stops show it fallen.)*

### 2.4 Rulings

- **Use the existing catalog** (updated 2026-12-06). The recent sequence is 1526, 1776,
  1929, 1991 and Present. New stops require explicit owner approval. Retain dates for stages
  that fall between stops. Show a structure under construction only where the record supports
  that stage. Document the selected state for changes during a stop year.
  Use calendar years for construction and destruction dates. The slider pairs “A few
  decades ago” with 1991 CE and “About a century ago” with 1929 CE. For captures
  and tests the ages before 2026 are 500, 250, 97, 35 and 0 respectively.
- **Every large reservoir** *(owner, 2026-12-03)*: all GRanD reservoirs above a size threshold
  of about 100 km² *(call)* appear from their filling dates, not only those behind the listed
  dams. Check the filling date independently of the wall’s completion. Lake Volta and Kariba
  should hold water by 1991. Three Gorges first impounds water in the game at Present.
  Model the listed dam walls individually and generate simple walls for the others.
- **Sculpted figures from scans** *(owner, 2026-12-03)*: the Sphinx, the Buddhas, the moai and
  the Rushmore faces use openly licensed scans (CC0 or CC BY), simplified with offline LODs and
  credited, where one exists; otherwise a figure generated in code stands in. No-derivatives
  scans are not used, since simplifying one makes a derivative.
- **Builder check, the Great Wall's path:** OpenStreetMap is the likely source (ODbL: credited,
  and the derived path file shared under the same licence). The builder confirms this fits the
  release terms.

#### Recent stops to verify

Fly the same locations forward and backward through these stops. Check the structures,
surrounding terrain, water, captions and collisions together.

| Stop | What to look for |
| --- | --- |
| 1526 | The Parthenon before the 1687 explosion. No Taj Mahal yet. |
| 1776 | The Parthenon after the explosion and the completed Taj Mahal. Abu Simbel stands at its original elevation. Check the Sphinx’s sand cover against period evidence. |
| 1929 | The Eiffel Tower and Statue of Liberty stand. Hoover Dam and the Golden Gate Bridge are absent. Use [Rushmore’s construction chronology](https://www.nps.gov/moru/learn/historyculture/timeline.htm) to show work on Washington before the first dedication in 1930. No completed faces. Check the Sphinx excavation against its 1929 stage. |
| 1991 | Hoover Dam and Lake Mead, Rushmore, the Golden Gate Bridge and Sydney Opera House are visible. Show Abu Simbel at its relocated site above Lake Nasser. Check each completed Dutch polder and only the Delta Works stages built by then. The Bamiyan Buddhas still stand. Ahu Tongariki awaits its 1992–1996 restoration. Three Gorges has no dam or reservoir yet. |
| Present | Show the empty Bamiyan niches, restored Ahu Tongariki, Three Gorges reservoir, Palm Jumeirah and Burj Khalifa. |

### 2.5 Canals for the period

> Owner request of 2026-12-05: "The game should draw canals where appropriate for the period.
> Let's add that to M6."

The canals in 2.3 are landmarks in their own right. This rule goes wider: at every stop, the
canals in use at that date are drawn, whether or not they are on the landmark list. A canal is
drawn water with a fixed level, not a river, so it gets its own small table and generator rather
than a landmark entry each.

**Three kinds, three sources:**

- **Navigation canals** (barges and ships) come from a cited canal table,
  `data/landmarks/canals.json`. Each entry has a path, a width and depth, and dated stages: dug,
  enlarged, disused or silted, filled in. The path is traced from OpenStreetMap
  `waterway=canal`, under the ODbL terms already checked for the Great Wall (2.4). Candidates,
  for the builder to finish and cite:
  - Ancient and medieval: Xerxes' canal across Athos (480 BCE); the Nile–Red Sea canal (Necho
    and Darius, about 500 BCE, reopened and silted several times *(to cite)*); the Lingqu
    (214 BCE); the Grand Canal in its 2.3 stages; the Naviglio Grande (1177).
  - Early modern: the Canal du Midi (1681); the Bridgewater Canal (1761) and the British
    network to about 1830; the Erie Canal (1825); the Rideau and Göta canals (1832).
  - Industrial and modern: the Suez Canal (1869); the Corinth Canal (1893); the Manchester Ship
    Canal (1894); the Kiel Canal (1895); the Panama Canal (1914); the White Sea–Baltic Canal
    (1933); the Volga–Don Canal (1952); the St Lawrence Seaway (1959); the Rhine–Main–Danube
    Canal (1992).
- **Irrigation canals** are generated, not listed. They appear where the region's farmland was
  irrigated at that date. The likely signal is HYDE's irrigated-cropland layers (irrigated rice
  and other irrigated crops), from the same dataset that already places settlements; the builder
  confirms those layers cover the cultural stops. Where it says yes, the generator takes water
  off a river at a diversion point and runs a main canal along the contour, with distributaries
  down into the painted fields. The record behind it includes southern Mesopotamia, the Nile
  valley, the Hohokam of Arizona (about 300–1450 CE), coastal Peru, Sichuan's Dujiangyan
  (256 BCE), the oases of Central Asia, and the Punjab canal colonies (from the 1880s, near
  M5's Indus slice).
- **City canals** (Venice, Amsterdam, Suzhou, Bangkok's khlongs, Tenochtitlan) belong to
  chosen sites, so each site's layout places them, as with landmarks inside a site (Part 2).
  Venice is a chosen site *(owner, 2026-12-08)*, so its canals and lagoon come with it. Date the
  canal network, the 1846 rail causeway and the 1933 road bridge separately.

**How canals look and behave:**

- **Water:** canals use the river water shader, with still water and no rapids. Each stretch
  between locks holds one level. A navigation canal steps through simple generated lock gates
  where its level changes.
- **Banks:** a trapezoid cut, a towpath on navigation canals, and embankments where the canal
  crosses low ground. Footprints are graded and reserved, so plants and fields skip them.
- **Range:** navigation canals are drawn from region heights at true width, like rivers.
  Irrigation channels, 1–10 m wide, are drawn only in close-up detail, within the settlement
  draw budgets.
- **Hydrology:** canal water does not join the river network, so river flows and the reality
  checks are unchanged *(call, matching the reservoir rule in 2.1)*.
- **Boats:** the maritime table may put craft on a canal, as it does on a river: junks on the
  Grand Canal, narrowboats on the British canals, ships through Suez and Panama.
- **Era rule:** a canal shows only in the stage it was in at that stop. A disused canal shows
  as a silted, reed-filled cut until it is filled in. Date extensions and widening separately
  so a canal’s present dimensions do not appear at its first opening.

**Examples at the stops:**

- **1526:** the Grand Canal, Milan's navigli, and irrigation across Mesopotamia, Egypt and the
  Punjab.
- **1776:** the Canal du Midi is open. Show the [Bridgewater Canal](https://bridgewatercanal.co.uk/about-us/)
  through to Runcorn, including the extension completed in spring 1776. Check that the
  later British canal network has yet to appear.
- **1929:** the British industrial network, Erie, Rideau, Göta, Suez, Corinth, Kiel and Panama
  are open. Check Gatun Lake alongside the Panama Canal.
- **1991:** White Sea–Baltic, Volga–Don and the St Lawrence Seaway are open. Check that the
  full Rhine–Main–Danube link is still incomplete.
- **Present:** the Rhine–Main–Danube link is complete.

**Acceptance:**

- Each listed navigation canal appears at the first stop after it was dug, and not before.
- Irrigation canals appear around Ur and along the Nile at the cultural stops where HYDE shows
  irrigated land, and not in unirrigated farmland.
- Overlapping regions agree on a canal's course and level bit for bit.
- The region, low-flight and journey benches hold their gates with canals on.
