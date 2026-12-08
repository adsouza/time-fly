# Landmark rulings for the owner's review

Questions the plan did not settle, decided overnight with the most reversible option
(plan, "Already answered"). Each row says what was chosen and how to undo it.

| Date | Landmark or task | Question | Chosen | To undo |
|---|---|---|---|---|
| 2026-12-08 | Giza (Task 9) | The queens' pyramids' present heights are mostly unpublished | G1-a 10.1 m (two-thirds lost, cited); G1-b 12 m, G1-c 21 m and G3-a 20 m estimated; G3-b takes its twin G3-c's 21.2 m | Edit `height_m` in their stages in `data/landmarks/landmarks.json` |
| 2026-12-08 | Giza (Task 9) | Should the queens' pyramids caption on their own? | No: they are `part_of` Khufu's or Menkaure's scene, so the captions at Giza stay the three pyramids and the Sphinx | Drop `part_of` from their entries |
| 2026-12-08 | Giza (Task 9) | Fields and houses on the plateau today | A precinct round the necropolis carries no field, painted canopy or house; the village before the Sphinx stands just outside its east edge, as it does | Remove `precinct` from `giza-khufu` |
| 2026-12-08 | Great Wall (Task 10) | How the wall ages | Ming masonry stands until 1700 (upkeep stopped with the Ming in 1644), worn (parapets broken) until 1900, a ruin after; rammed earth stands 150 years, worn to 600, then a low ruin; the Jin trenches are ruins from 1234 | Edit `decay_years` in `crates/timefly_core/src/landmarks/lines.rs` |
| 2026-12-08 | Great Wall (Task 10) | Which stretches are restored, and from when | Badaling 1957 (2 km), Mutianyu 1986 (2.25 km), Jinshanling 1985 (1.5 km), each cited; they stand whole from that year | Edit `RESTORATIONS` in `lines.rs` |
| 2026-12-08 | Great Wall (Task 10) | Fields painted under the wall (Tony asked whether to keep fields off it) | The field paint stops at a verge as wide as the crops already keep off (8 m each side), in straight runs where the paint would lay fields, within 4 km of the camera, at most 256 runs (the paint's clearings are shared with villages); fields are not re-laid round the wall | Edit `WALL_VERGE_RANGE_M`/`MAX_WALL_VERGES` in `crates/timefly/src/settlement/tiles.rs`, `VERGE_TOLERANCE_M` in `lines.rs` |
| 2026-12-08 | Great Wall (Task 10) | Era and build where OpenStreetMap names no dynasty | Ming; Ming masonry east of 111.5°E (Beijing, Hebei), rammed earth west of it; towers every 160 m on the Ming masonry, hollow from 1569 (Qi Jiguang) | Edit `TOKENS`/`MASONRY_EAST_LON` in `packaging/bake_great_wall.py`, or `TOWER_SPACING_M`/`HOLLOW_TOWERS_YEAR` |
| 2026-12-08 | Great Wall (Task 10) | How far the wall draws | Each 200 m piece close up (full detail within 900 m, mid to 4 km); beyond, merged per 2 km cell out to 40 km; captions within 1 km of the nearest stretch | Edit `FAR_RANGE_M`/`CELL_M` in `wall_scene.rs`, `CAPTION_RADIUS_M` in `lines.rs` |
