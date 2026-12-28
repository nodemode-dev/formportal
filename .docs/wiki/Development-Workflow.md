# Development workflow

How changes are made and checked in FormPortal. The branch and release model is in `.docs/BRANCHING.md`; the rules for agents are in `CLAUDE.md`, `AGENTS.md` and the `formportal-skillset` skill (`.claude/skills/formportal-skillset/SKILL.md`), which maps the subsystems.

## Conventions

- **HASHOUT logs.** Source files stay comment-free; the reasons live in the living logs: `core/HASHOUT_LOG.md`, `cli/HASHOUT_LOG.md`, `frontend/HASHOUT_LOG.md`, `src-tauri/HASHOUT_LOG.md`, `android/HASHOUT_LOG.md`, `design/HASHOUT_LOG.md` and `demo/HASHOUT_LOG.md`. Read the log before editing, add an entry in the same commit, dated in US Eastern time.
- **Surgical edits.** One region at a time, by hand; no scripted rewrites, sed sweeps or applied patches.
- **Versions** are written with dots (`v0.85.1`), and every version site moves in the release commit (see [[Releasing]]).
- **Commits** follow Conventional Commits with the version in the summary, for example `fix(android): ... (0.85.1)`, with no attribution or co-author lines. nodemode-ai's own work is committed as `nodemode-ai <mackin@nodemode.ai>`; a contributor, and any chat or agent working for one, commits under the contributor's own name and GitHub email, and nobody else's commits are re-authored, re-signed, squashed or rebased.
- **The contract.** `catalog/` changes in formai_dev first, then is copied here in a commit naming the formai_dev version. `design/` is FormPortal's own.
- **MCP tools.** After changing one, run `./formportal agents sync`; `./formportal agents sync --check` must pass.
- **Licences.** Every new dependency, binary, font or data file gets a row in `LICENSES.md` first; GPL stays out of the bundle, AGPL nowhere.
- **Tests** live in `tests/` folders and are written only when the plan names them.
- **No emoji anywhere, no em dash in markdown**; CI checks both.

## What CI runs

`.github/workflows/ci.yml` runs on pull requests, on pushes to `main` and `compile_v*`, and by hand:

| Job | Steps |
| --- | --- |
| `frontend` | Node 22: `npm ci`, `npm audit`, `npm run typecheck`, `npm run build` in `frontend/` |
| `engine` | `cargo check --locked -p formportal-core -p formportal-cli` |
| `test` | `python3 setup/notices.py --check` and the setup tests, `cargo test --locked -p formportal-core -p formportal-cli`, and again with `--features seal-stand-in` for the sealed Outside agents choice |
| `scripts` | Shell syntax of the launchers and build scripts, and no em dash in tracked markdown and no emoji in tracked text |

CI builds no installer and no APK; formcompiler does, and only from a commit where this workflow passed.

## Android changes

The Android shell answers the window's commands by name. When the window adds a command it calls at start, either answer it in `android/app/src/main/java/ai/nodemode/formportal/MainActivity.kt` or make the window survive its absence; the v0.85.0 empty-list bug came from a missing `later_list` branch. The Android build and a device run are not part of CI. See [[Android]].

## Related

[[Releasing]] · [[Troubleshooting]] · `.docs/BRANCHING.md`
