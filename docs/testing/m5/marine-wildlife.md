# Marine encounters

Fly low over open ocean in a region with a completed hydrology pass. A warm
continental shelf is a good place to look for fins and leaping dolphins.
In deeper waters off a temperate coast, watch for a whale's back and a brief
column of spray. Observe for at least 25 seconds of unpaused game time.

The animals are generic silhouettes. Habitat inspiration comes from NOAA
Fisheries on [oceanic whitetips](https://www.fisheries.noaa.gov/species/oceanic-whitetip-shark),
[common bottlenose dolphins](https://www.fisheries.noaa.gov/species/common-bottlenose-dolphin)
and [humpbacks](https://www.fisheries.noaa.gov/species/humpback-whale).
The thresholds below are game design choices. They approximate habitats,
without modelling migration, individual species ranges or evolutionary dates.

| Encounter | Maximum absolute latitude | Minimum depth | Oldest game age | Movement |
|---|---:|---:|---:|---|
| Shark | 40° | 18 m | 100 Ma | A dorsal fin and tail break the water, then submerge |
| Whale | 72° | 80 m | 10 Ma | A rolling back and one breath every 24 seconds |
| Dolphin | 53° | 10 m | 5 Ma | Two ballistic leaps followed by a dive |

For ocean encounters the regional surface must be at sea level, free of river channels and ice,
and deep enough around a 48 m clearance ring. Hydrology must identify ocean
and no lake at the centre. The latitude and ice checks approximate climate.
The globe lattice targets one candidate per 1.5 km² before exclusions.
At most 12 encounters are active, fading out from 1.2 to 1.4 km. Animals
are scenery and have no flight collisions.

A whale sings one phrase of a humpback's song each dive, at the bottom of it, and it is over before
the whale comes up to blow. Dive in deep water (more than 80 m) to hear it as a nymph from up to
1.4 km away, clear while the sounds of the air are muffled. Over the water it is heard within 400 m.

## River dolphins

In the last 12,000 game years look for pink-grey botos in parts of the Amazon
and Orinoco, and grey-brown dolphins in parts of the Ganges, Brahmaputra and
Indus. Watch for a long beak and a low roll every nine seconds. The body and
foam follow the local river elevation. Both forms share the ocean encounter cap.

The game uses approximate corridors around selected reaches, so nearby large
tributaries can qualify too. These are illustrative ranges, without historical
population or dam modelling. The river lattice averages one candidate per
0.35 km² before filtering. The centre and eight points on a 48 m ring must
be in an ice-free river channel at least 2 m deep and 5 m inside the banks.

Range references include WWF on the [boto](https://www.worldwildlife.org/species/dolphin-and-porpoise/amazon-river-dolphin/),
[Ganges dolphin](https://www.worldwildlife.org/species/ganges-river-dolphin)
and [Indus dolphin](https://www.worldwildlife.org/species/dolphin-and-porpoise/indus-river-dolphin/).

## Alligators

Look along low, ice-free freshwater margins in the southeastern US from
8 million years ago, and the middle and lower Yangtze from 129,000 years ago.
For the last century the Chinese range narrows to eastern Anhui and nearby
Zhejiang. These are approximate display windows for a shared silhouette.
The [Florida Museum](https://www.floridamuseum.ufl.edu/100-years/object/american-alligator/)
describes the American fossil record. The [Chinese fossil record](https://pmc.ncbi.nlm.nih.gov/articles/PMC5012266/)
is less certain. The game uses the [provisional Late Pleistocene boundary](https://stratigraphy.org/gssps/upper-pleistocene)
and the [Smithsonian's range description](https://nationalzoo.si.edu/animals/chinese-alligator).

Shallow water (0.25–1.8 m) within 24 m of a bank stands in for swamp habitat.
Check for a broad snout and ridged back bobbing gently above the waterline,
and still animals resting on nearby flat ground. Neither pose generates spray.
Up close the skin has scales: rows of squarish keeled plates down the back and
the tail, small rounded ones over the flanks, the head and the legs, and smooth
oblong plates across the belly.

## Crocodiles

The olive-brown crocodile shares the alligator's legs, scutes and poses.
Look for a narrower, tapering snout. The same shallow-water and bank checks
apply. In selected African and South Asian lowlands look inland. In the
[Indo-Pacific](https://animaldiversity.org/accounts/Crocodylus_porosus/)
look on freshwater and coastal margins. In the [Americas](https://myfwc.com/wildlifehabitats/profiles/reptiles/american-crocodile/)
look on tropical coasts including southern Florida, or inland along the Orinoco.
The ocean mask approximates coastal influence, without simulating salinity.

The generic model appears from 5 million years ago in the Old World and
3 million years ago in the Americas. These game limits interpret the
[Crocodylus fossil record](https://pubmed.ncbi.nlm.nih.gov/21459152/).
The lowland ranges are approximate and do not model past range shifts.

## Monitors by the water

In Bangkok, look round the lakes of Lumphini Park (13.7309, 100.5414, from the 1929 stop on) and
along low banks of the Chao Phraya. Water monitors are two metres long, dark brown with rows of
yellow spots over the back and pale rings down the tail, with a banded snout. One rests on the bank,
walks down into the water, swims out with sweeps of its tail and comes back. Its tail bends in three
places and a forked tongue flicks out every few seconds. In the park it walks on the drawn banks and
swims at the drawn water. There are none in the park before 1925.

Elsewhere in tropical Asia, from Sri Lanka to Sulawesi and the Philippines, they are half as thick
on low banks. By Africa's rivers and lakes and along the Nile look for Nile monitors: olive, with
rows of yellow rings, and dark bars across a yellow belly. Neither lives in India's west, New Guinea,
the Sahara or the Kalahari.

`animal_sheet` draws each alone (`ANIMAL_SHEET_ONLY=sea_WaterMonitor` or `sea_NileMonitor`).

## Checks

- Run focused tests matching `wildlife_` in the core and app libraries.
- Check that ocean animals stay off lakes, narrow streams, shallow bays and ice.
- Check for a little foam at the surface and a splash at each re-entry.
  Pause during a leap and resume, then change era or leave the region.
- In overlapping regions the same lattice seeds drive positions and timing.
  Differences in interpolated shoreline or depth can exclude a candidate.
