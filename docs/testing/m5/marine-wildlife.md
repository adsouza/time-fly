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

The regional surface must be at sea level, free of river channels and ice,
and deep enough around a 48 m clearance ring. Hydrology must identify ocean
and no lake at the centre. The latitude and ice checks approximate climate.
The globe lattice targets one candidate per 1.5 km² before exclusions.
At most 12 encounters are active, fading out from 1.2 to 1.4 km. Animals
are scenery and have no flight collisions.

## Checks

- Run focused tests matching `wildlife_` in the core and app libraries.
- Check for empty water on lakes, river bends, shallow bays and ice.
- Check for a little foam at the surface and a splash at each re-entry.
  Pause during a leap and resume, then change era or leave the region.
- In overlapping regions the same lattice seeds drive positions and timing.
  Differences in interpolated shoreline or depth can exclude a candidate.
