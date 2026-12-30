# Benchmarks

How each Form app compares with the product it stands in for and with open rivals, as graded on [formai.tools/benchmarks](https://formai.tools/benchmarks/) with FormBench's rules.

## The page

**Benchmarks** in the side bar (Go > Benchmarks) lists every Form app that is out:

| Column | What it says |
| --- | --- |
| App | The app, or "Not graded yet" under its name |
| Version | The version that was graded. "{version} is out" means a newer one is offered, so a new check is due |
| Compared with | The product the app stands in for, or its open rivals when there is none |
| Parity, Rank | How much of that product the app covers, and its place among the open apps compared |
| Beyond, Rank | What the app does that the product does not, and its place |

Press a column's title to sort by it, and again to turn the order round; apps without a value stay last. Search takes the app's name or the product's. A row opens the app's page at its **Benchmark** tab.

## An app's Benchmark tab

- Parity and Beyond with their bars, their ranks, and how many checks are full, partial, missing or not tested.
- **Rivals**: the app beside the open apps it was compared with.
- **Earlier versions**: the current graded version and the last two before it, with the change in points between versions graded under the same rules and with the same number of checks. Where checks were added, a line says how many there were and are.
- **Every check on formai.tools** opens the app's page there. **Test it in FormBench** shows when FormBench is installed and opens it; choose the app on its Test page.

"Older rules" marks a version graded before the rules changed. Its numbers are not comparable with today's, so no change in points is shown for it. "Graded ahead of its release" means the graded version is newer than the one FormPortal offers.

## Where the scores come from

FormPortal reads one public file, `https://formai.tools/benchmarks/data/scores.json`, when you open Benchmarks or a Benchmark tab, at most once in six hours; **Check again** reads it at once. The request says nothing about you or your apps. The last answer is kept in `catalog/scores.json` in FormPortal's folder, and a copy is built into every FormPortal, so the page also works offline.

The line under the scores says what you are looking at:

| Line | Meaning |
| --- | --- |
| Scores of {date}, read from formai.tools on {when} | The site's newest |
| Scores of {date}, built into this FormPortal | The site has not been read on this computer yet |
| formai.tools could not be reached | No connection; the last scores FormPortal has are shown |
| formai.tools has no scores FormPortal can read right now | The site answered with something else; the last scores are shown |
| They are {n} days old | The scores are more than 45 days old |

## For agents and scripts

`./formportal cli benchmarks` prints every app's scores and `benchmarks <product>` one app with its rivals and earlier versions; the MCP tool is `benchmarks`. Neither asks formai.tools unless `--ask-site` (`ask_site`) is given.

## For developers

- Engine: `core/src/benchmarks.rs`; tests in `core/tests/benchmarks.rs`. A file with one entry out of shape is refused whole.
- Interface: `frontend/src/extensions/benchmarks`, the rows and the tab in `frontend/markup.ts`, `frontend/src/styles/benchmarks.css`.
- In the browser preview, `?scores=unreachable`, `unreadable`, `off` or `old` shows those lines, and `?scores=[address]` reads a file.
- Before a release: `./formportal scores` renews the copy that is built in (`--from FILE` takes the site's own build before it is published), then run `cargo test -p formportal-core --test benchmarks` and rebuild the interface and the demos.

## Related

[[Manual-Apps-and-Updates]] · [[User-Manual]] · [[Agents]]
