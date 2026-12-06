# Ocean shipping

Fly along the route in regional flight. The visibility limit is 8 km, so a
single point can be empty between ships. These are offshore corridors, with
representative densities and class silhouettes. The game doesn't replay
individual sailings, wartime interruptions, seasons, or live traffic.

| Stop | Where to fly | What to look for |
| --- | --- | --- |
| 1890 (136 years ago) | South of Ireland or west of the English Channel | Twin-funnel mail liners for New York and Cape Town |
| 1912 (114 years ago) | Western Channel approaches | Four buff funnels on the Southampton express and two red funnels on the Hamburg service |
| 1926 (100 years ago) | North Atlantic | Four-funnel express and conventional steamers |
| 1935 (91 years ago) | West from Le Havre and Southampton | Three broad red funnels and the last four-funnel liners |
| Present | Western Channel approaches | A single-funnel Atlantic liner and Rotterdam container traffic |
| Present | Strait of Hormuz, Malacca, Red Sea | Aft bridges and exposed pipework on crude tankers |
| Present | Lombok Strait and south of the Cape of Good Hope | Seven hatch covers on ore carriers |
| Present | Caribbean, western Mediterranean, Gulf of Alaska, Norwegian coast | White cruise ships with terraced decks and a pool |

For recreational sailing, fly low at **Present**. Look for a blue dinghy
with orange sails near shore and a navy cruising yacht with white sails
and a white cabin farther out. Both carry a mainsail and jib. The following
coordinates sit between the two courses in each area.

| Sailing area | Latitude | Longitude |
| --- | ---: | ---: |
| Eastern Solent | 50.775 | -1.24 |
| Bay of Palma | 39.51 | 2.66 |
| Port Phillip, Melbourne | -37.92 | 144.93 |
| Chesapeake Bay off Annapolis | 38.94 | -76.415 |
| Hauraki Gulf | -36.68 | 174.865 |

The three new dates use the normal cultural stop mechanism. The baked
snapshots stay unchanged. The Gulf–Europe route uses separate Red Sea and
Mediterranean legs. Panama traffic approaches from either ocean. Ships do
not cross land or operate canal locks. The Norway route reaches the outer
fjord approaches. Local depth can cut a lane into shorter navigable stretches.

Check passing traffic from above. Each direction keeps up to 42 m to
starboard if the bow, middle and stern have sufficient water. Ships return
to the centre at turnarounds. Pause the virtual clock to freeze both wakes
and funnel motion. Check that moored ships have no exhaust, the aft dummy
stack on the three- and four-funnel liners stays clear, and the lit windows
remain visible on the shaded side.

Focused checks cover the stop catalog, vessel table, ship geometry,
exhaust outlets and passing direction. The ignored real-data test
`every_vessel_sails_its_water_in_its_era_and_not_outside_it` checks the
catalog against the ocean, river and lake data. Service references and
waypoints are in `data/culture/maritime.json`.
