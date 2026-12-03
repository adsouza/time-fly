# M5 rulings for review

Questions the plan left open, settled overnight by the most reversible option (O17). Each names
what was chosen, why, and how to undo it. The owner reviews these at the end-of-M5 playtest.

| # | Question | Chosen | Why | To undo |
|---|---|---|---|---|
| R1 | Which stop the Indus slice's settlements and benches use | 2260 BCE (game age 4,285) | Taken as recommended in the plan; Harappa at 2610 BCE is only just founded, while 2260 BCE is its mature phase | Move the slice's stop in Task 15 and the bench poses |
| R2 | Whether Linux/Vulkan hardware packages gate the close | They don't | Taken as recommended (O5, O17) | Add them to Task 22's gate list |
| R3 | The Elamites of 1150 BCE (Mesopotamia): admixture or a new span | Admixture, as Appendix C proposes (the sack of Babylon) | D2's text uses them as its example of a name starting a new span after its end, but Appendix C, which the owner approved with Q3, makes the row an admixture. The admixture opens nothing, so after the 1800 BCE collapse Mesopotamia's open civilization stays the Assyrians. The rule itself is still tested, on a small sheet (`test_a_name_after_its_end_starts_a_new_span`) | Delete `mesopotamia-elamites-bce1150` from `kinds` in `data/culture/mapping.json` and re-bake: the row then starts a new Elamite span |
