# Branching and release model

- **main** is always releasable. No force-push to main.
- **Work branches** are short-lived and named by intent: `feat/[topic]`, `fix/[topic]`, `docs/[topic]`, `chore/[topic]`. Rebase on main before merging.
- **Commits** follow Conventional Commits with the version in the summary, for example `feat(core): stage an update until the app closes (0.28.0)`. The commit identity is `nodemode-ai <mackin@nodemode.ai>`. The version bump is its own last commit, `chore(release): x.y.z`.
- **Versions** are `v*.*.*` with dots, everywhere: `core/Cargo.toml`, `cli/Cargo.toml`, `src-tauri/Cargo.toml`, `Cargo.lock`, `src-tauri/tauri.conf.json`, `frontend/package.json` and both fields of its lockfile, the README's two badges (version, and the family's green "Status: Live - vX.Y.Z") and the installer file names. Bump all of them in one commit.
- **MCP tools.** A change to a tool is followed in the same commit by `./formportal agents sync`; `./formportal agents sync --check` must pass.
- **The contract.** `catalog/` and `design/` change in formai_dev first, then are copied here in a commit naming the formai_dev version.
- **Pull requests** merge into `main` with a merge commit (the owner's `fpush` signs, opens and merges them), never a squash, so each commit and its signature stays. `main` is the release branch; tags `vX.Y.Z`, with dots, live only on it.
- **Releases.** FormPortal builds nothing in this repository. After the version bump lands on main, the owner runs `formai-build`, which creates or moves `compile_vX.Y.Z` to main's head. CI runs on it, and formcompiler (`nodemode-dev/formcompiler`) builds the macOS, Linux and Windows bundles and the experimental Android APK once CI has passed on that commit, and drafts the release `vX.Y.Z` on this repository. Review the draft, then publish it; formcompiler's signed catalogue picks it up. Compile branches are kept as the record of what was built. The steps are on the wiki's Releasing page.
- **Wiki.** Edit pages in `.docs/wiki/`, never in the GitHub wiki interface.
