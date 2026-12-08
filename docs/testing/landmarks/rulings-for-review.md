# Landmark rulings for the owner's review

Questions the plan did not settle, decided overnight with the most reversible option
(plan, "Already answered"). Each row says what was chosen and how to undo it.

| Date | Landmark or task | Question | Chosen | To undo |
|---|---|---|---|---|
| 2026-12-08 | Giza (Task 9) | The queens' pyramids' present heights are mostly unpublished | G1-a 10.1 m (two-thirds lost, cited); G1-b 12 m, G1-c 21 m and G3-a 20 m estimated; G3-b takes its twin G3-c's 21.2 m | Edit `height_m` in their stages in `data/landmarks/landmarks.json` |
| 2026-12-08 | Giza (Task 9) | Should the queens' pyramids caption on their own? | No: they are `part_of` Khufu's or Menkaure's scene, so the captions at Giza stay the three pyramids and the Sphinx | Drop `part_of` from their entries |
| 2026-12-08 | Giza (Task 9) | Fields and houses on the plateau today | A precinct round the necropolis carries no field, painted canopy or house; the village before the Sphinx stands just outside its east edge, as it does | Remove `precinct` from `giza-khufu` |
