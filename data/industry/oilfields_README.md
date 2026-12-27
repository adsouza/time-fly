# Dated Onshore Oilfields

`oilfields.json` lists 57 major global historical and modern onshore oilfields as dated ellipses
with regional discovery/production dates (`built`), optional end dates (`gone`), estimated
transition from wooden cable-tool derricks to steel pumpjacks (`wooden_until`), pad density
(`density`, pads per km²), and flare prevalence (`flare_share`).

During settlement-tile generation, `timefly_settlement::oilfields` deterministically scatters
era-appropriate wooden derricks, nodding pumpjacks, tank batteries, and modern steel drilling rigs
across open, dry, gentle, unreserved ground inside active fields, batched into per-tile meshes.

## Sources & Licence

- Lujala, Rød & Thieme (2007), PRIO PETRODATA v1.2, *Conflict Management and Peace Science*
  24(3): 239–256.
- Global Energy Monitor, *Global Oil and Gas Extraction Tracker* (CC BY 4.0).
- Historical petroleum summaries (EIA, AAPG, USGS, Wikipedia).
