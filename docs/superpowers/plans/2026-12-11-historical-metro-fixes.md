# Historical metro corrections

The [historical flight audit](../../testing/metros/atlas/historical/README.md) records the baseline at fcb63a4a. Use its camera coordinates, years, predecessor sites and neighbouring controls to check the changes. Keep that baseline available for comparison.

1. **Correct occupation dates and settlement identities.** Constrain the Pleiades entries for Yeşilova Höyük and Londinium to local evidence. Separate the emirate seat at Suleja from the modern Abuja point. Review the 1410 Futian point against the evidence for Dongmen and Nantou. Check the occupied and unoccupied sides of each correction, including the later locations.
2. **Correct the arrival captions.** Use dated local geography for Victoria Harbour, Johannesburg and Golkonda. Test the actual caption queue, including the other side of the border, nearby towns, and dates outside the local phase.
3. **Restore historical settlements and ports.** Prioritise Sunda Kelapa, Tondo, Mylapore and Ghaznavid Lahore. Review the independently located settlements and remaining regional gaps from the audit, including Old Dhaka, Krapyak, the Miami River mouth and Curral del Rei. Use dated, sourced nuclei, document estimated extents and check transitions to existing later records. Keep neighbouring cities, pre-foundation landscapes and uncertain locations explicit.
4. **Correct urban scale and form.** Place the 1526 settlements of Munich, Osaka and Surabaya in their historical districts and make them visible at a scale supported by local evidence. Address the interwar outline examples at Jaipur and Surat with local geography. Preserve the rendering budgets and the independent city at Sakai or Gresik. Compare the same flight before and after.
5. **Verify the integrated result.** Repeat the historical catalogue across all 109 approaches and all 53 stops. Replay the changed historical views with hydrology, publish the comparisons and record any evidence limits by place. Merge each PR after its checks pass.

## Implementation and verification

| Plan item | Delivery |
| --- | --- |
| Chronology and settlement identities | Londinium, Yeşilova, the two Abuja locations and the Futian import were corrected in [#487](https://github.com/adsouza/time-fly/pull/487). The integrated check also identified Ulucak's independent Neolithic chronology in [#492](https://github.com/adsouza/time-fly/pull/492). |
| Arrival captions | Victoria Harbour, central Johannesburg and Golkonda have local histories in [#488](https://github.com/adsouza/time-fly/pull/488). The regional follow-up covers Warrane, Sunda Kelapa and Dhaka in [#492](https://github.com/adsouza/time-fly/pull/492). |
| Settlements and ports | [#489](https://github.com/adsouza/time-fly/pull/489) restores the port and river settlements. [#492](https://github.com/adsouza/time-fly/pull/492) adds Punnaka and Sutanuti and joins Lahore's population series to its old-city site. |
| Urban scale and form | The 1526 towns and the Jaipur and Surat growth boundaries are in [#490](https://github.com/adsouza/time-fly/pull/490). |
| Integrated verification | The [corrected catalogue, flight pairs and evidence limits](../../testing/metros/atlas/historical/corrections/README.md) cover the original approaches and the additional historical sites. |
