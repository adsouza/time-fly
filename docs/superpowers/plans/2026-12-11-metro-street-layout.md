# Street layouts in the 104-metro survey

1. Bake the worldwide dated road and path data requested in [#186](https://github.com/adsouza/time-fly/issues/186). Preserve source dates, route membership, geometry, surface, crossing type, provenance and unresolved records. Check the pinned snapshot and publish the import counts.
2. Stream the active road geometry into the flight. Fit visible strips to the terrain, reserve their travelled width from generated houses and trees, and handle bridges, fords and tunnels. Check tile crossings and dated changes and compare flights in multiple regions. Close #186 with the renderer and acceptance evidence.
3. Supply modern street geometry for every audit approach and the six visual controls, using a dated modern snapshot only at Present. Align the displaced Midtown cross streets. Keep historically dated source roads at earlier stops and retain procedural streets outside mapped coverage.
4. Recheck all 109 approaches and their city cores at all 53 stops, the four measured district windows, the six present-day flights and the three 1929 camera pairs. Report coverage, alignment, visible gaps and the limits of the sources. Merge each PR after CI passes.

## Implementation and results

The [worldwide bake](https://github.com/adsouza/time-fly/pull/495) supplies the dated roads and route membership. The [historical renderer](https://github.com/adsouza/time-fly/pull/496) handles terrain, crossings and dated changes. The [modern road data and Midtown correction](https://github.com/adsouza/time-fly/pull/497) cover the original survey areas at Present.

The [verification report](../../testing/metros/streets/README.md) covers the 11,554 window-and-date combinations, four measured districts and nine original flight cameras. It records the remaining historical source gaps by city and date.
