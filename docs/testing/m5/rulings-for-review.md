# M5 rulings for review

Questions the plan left open, settled overnight by the most reversible option (O17). Each names
what was chosen, why, and how to undo it. The owner reviews these at the end-of-M5 playtest.

| # | Question | Chosen | Why | To undo |
|---|---|---|---|---|
| R1 | Which stop the Indus slice's settlements and benches use | 2260 BCE (game age 4,285) | Taken as recommended in the plan; Harappa at 2610 BCE is only just founded, while 2260 BCE is its mature phase | Move the slice's stop in Task 15 and the bench poses |
| R2 | Whether Linux/Vulkan hardware packages gate the close | They don't | Taken as recommended (O5, O17) | Add them to Task 22's gate list |
| R3 | The Elamites of 1150 BCE (Mesopotamia): admixture or a new span | Admixture, as Appendix C proposes (the sack of Babylon) | D2's text uses them as its example of a name starting a new span after its end, but Appendix C, which the owner approved with Q3, makes the row an admixture. The admixture opens nothing, so after the 1800 BCE collapse Mesopotamia's open civilization stays the Assyrians. The rule itself is still tested, on a small sheet (`test_a_name_after_its_end_starts_a_new_span`) | Owner confirmed, 2026-12-03 |
| R4 | The Indus gauges: judged bars or targets | 2× targets, as the Nile's, not bars (asked on 2026-12-03, recommended option taken while waiting) | The 0 ka pass runs 0.18–0.26× at Besham Qila, Tarbela, Mangla and Marala because the 1° climate grid's precipitation over the upper Indus (about 300 mm/yr) is below the gauged runoff. No general physical fix fits the current runoff model, and failing bars would keep the hand-run check red (`docs/testing/rivers/reality-check.md`) | Set `bar: true` in `indus_target` in `crates/timefly/src/hydro_check.rs` |
| R5 | The Indus delta survey | One arm, no fork in `data/hydrology/delta_arms.json` | No source found gives a pre-barrage share for any creek, and the active channel has moved between creeks (Task 1a, Step 4 allows this) | Add a fork once a cited split is found |
| R6 | The lower Indus at Kotri | An informative row (1931–1954, 3,393 m³/s) with no band | No naturalised Kotri mean was found. The 1931–1954 mean already had the Punjab canals and Sukkur upstream, so it is a lower bound | Replace the row's mean and add a band when a naturalised figure is found |
