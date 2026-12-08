# Landmarks

The M6 landmark table ([plan](../../docs/superpowers/plans/2026-12-08-landmarks.md),
[catalog](../../docs/superpowers/plans/2026-12-03-volcanoes-and-landmarks.md#23-m6-landmark-catalog)),
compiled into the game by `timefly_core::landmarks`.

`landmarks.json` holds one entry per landmark. A catalog rank that covers a group (Giza's three
pyramids) has one entry per structure, all with that rank.

| Field | Meaning |
|---|---|
| `id` | Stable ID: lowercase letters, digits and hyphens |
| `rank`, `group` | Catalog rank (1–127) and the scene group it is built with |
| `anchor` | `[lat, lon]` of the footprint's centre, WGS84 degrees |
| `yaw_deg` | The footprint's length axis, degrees clockwise from north |
| `footprint.rect` | `[length, width]` in metres, centred on the anchor |
| `ground` | How the footprint's ground is shaped: `pad` (graded flat), with a feather `shoulder_m` and an optional surveyed `height_m` |
| `tier` | Close-up detail (ruling L1): 1 for ranks 1–41, 2 otherwise |
| `kind` | `surveyed` (traced from a survey or plan) or `schematic` (from published sizes) |
| `part_of` | Optional: the entry whose scene this structure belongs to (Giza's queens' pyramids to Khufu's and Menkaure's). Drawn and reserved as its own entry, but not captioned on its own |
| `precinct` | Optional: open ground round the scene, `anchor`, `rect` and `yaw_deg` as above, with its `sources`. No field or painted canopy lies on it; houses may |
| `stages` | In date order. `from` is the calendar year it starts (negative BCE, no year zero); `state` is what happened then; `model` and `params` pick the shell's generator; `caption` is the stage phrase after the name (ruling L3); `sources` cite every number |

A stage lasts until the next one starts. The game shows a landmark at a stop in the stage that
had started by that stop's year, and nothing before its first stage.

Changes to dates in the catalog, and undated stages given a stand-in year, are logged in
[`CORRECTIONS.md`](CORRECTIONS.md).

Sources are facts with citations; the table itself is the project's own compilation.
