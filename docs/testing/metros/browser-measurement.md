# Measuring a regional PR in Chrome

Compare two served Pages builds from the base and PR commits. Serve both with the same HTTP compression settings, tile and climate datasets, and each build’s own staged tables. Use the same machine and a quiet GPU. The tool opens installed Chrome through Playwright and uses the selected component’s camera coordinates for the game’s 75-second Present-day benchmark.

Set `BASE_URL` and `HEAD_URL` to the two site roots. The component IDs are the metro ID and the one-based centre number in the [approach fixture](approaches.json). For example, `hong-kong-1` starts at Victoria Harbour, and `shenzhen-2` starts at Luohu.

```sh
uv run --script tools/dev/measure-metro-pr.py "$BASE_URL" "$HEAD_URL" hong-kong-1
```

The command prints a Markdown table for the PR. By default it runs two pairs, reversing the build order for the second pair and opening a fresh browser context for each flight. Include the build SHAs, machine, serving configuration and the table for each measured route.

| Column | What it measures |
|---|---|
| Download | Total encoded response-body bytes for completed same-origin navigation and resource requests through the benchmark summary, including terrain. It excludes survey packs streamed from `raw.githubusercontent.com`. A fresh context starts with an empty HTTP cache. Entries served entirely from cache contribute zero. Headers are excluded. |
| WASM | The downloaded WebAssembly body within that total. Compression is whatever the server actually negotiated with Chrome. |
| Interactive | Wall time from navigation start until the game reports that the globe is interactive. This includes downloading and initializing the client. |
| Flight median and p95 | Median and 95th-percentile frame times during the scripted flight, reported by the game. |
| Head − base | The paired difference in each column. A positive value means a larger download or a longer time. |

Record the [three survey revisions](../../../data/README.md#survey-storage) for each build. For a comparison across the storage migration, inspect the requests to `raw.githubusercontent.com` in Chrome’s Network panel separately. A drop in same-origin bytes can reflect a change of host.

The same city can fetch a different set of tiles on two runs. Inspect the paired results alongside the WASM column when attributing a change to the regional assets. Report regressions in the PR with their route and build. The measurements are informational.
