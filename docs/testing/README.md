# Testing Time Fly

See the [test overview](../../ARCHITECTURE.md#testing) for the test suites and the
[survey setup](../../data/README.md#survey-tests) for the files needed in a fresh checkout.
Install the packs before benchmarks and background captures. These runs bypass the
desktop download cache.

## Reference screenshots

The [screenshot archive](https://github.com/adsouza/time-fly-data/tree/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots) in Time Fly Data mirrors the folders under
`docs/testing/`. For example, a historical reference to `docs/testing/globe-m1/ui/`
points to [screenshots/globe-m1/ui/](https://github.com/adsouza/time-fly-data/tree/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/globe-m1/ui).
Use the linked archive for visual review. The game and its tests do not fetch review images.

The notes, camera coordinates, test fixtures and performance results stay here.
Some older reports link to captures preserved only at a specific game commit.
Keep those links when the images are absent from the data archive.

For new captures, put the images under the corresponding `screenshots/` folder in
Time Fly Data. Update its index and [manifest](https://github.com/adsouza/time-fly-data/blob/35d3b2427ffc8d8f3b4d4ec4f5d3e88c8a3abf67/screenshots/manifest.json)
with each file's byte count and SHA-256. Merge the images first, then link the review
notes to the published commit so later comparisons keep the original frames.
