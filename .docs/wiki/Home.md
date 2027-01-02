# FormPortal

FormPortal is the Form family's app portal: one window that installs, opens, updates, rolls back and removes every Form app, with betas beside the stable builds and an open extension index. No account and no background process.

FormPortal reads the catalogue formcompiler (`nodemode-dev/formcompiler`) publishes beside every Form app's releases. The apps themselves live in their own repositories and stay downloadable on their own; FormPortal is never required to run one. On a computer it also keeps your Form files and their versions, installs fonts, fetches open-licensed stock and templates, installs extensions and teaches the apps; on Android it installs, updates, opens and removes the Form apps' Android builds.

**Current version:** v0.93.0 (`src-tauri/tauri.conf.json`) · **Stack:** Rust engine (`core/`, `cli/`), Tauri 2 desktop shell, vanilla TypeScript and Vite window, Kotlin Android shell · **Platforms:** macOS, Windows, Linux, Android (in testing), and three browser demos

## Status at a glance

| Area | State |
| --- | --- |
| Catalogue, install, update, go back, remove on macOS, Windows and Linux | Stable, in daily use |
| Files, Fonts, Stock & templates, Extensions, Learn (desktop) | Stable |
| Sharing through GitHub | Working; needs the person's own GitHub account |
| Own titlebar on Windows and Linux (v0.85.0) | **In testing** |
| Language model for the assistant (v0.85.0) | **In testing**: off by default, read only; live provider calls not run |
| Android app | **In testing**: v0.85.0 showed no apps; v0.85.1 fixes the start and hides the desktop pages from the side bar; v0.93.0 installs FormCut and updates FormPortal itself. Installing, updating and removing were run on an Android 14 emulator for v0.93.0; the Go menu still lists the hidden pages (known gap) · see [[Android]] |
| Code signing | macOS ad hoc until formcompiler's Apple identity is set; Windows not code signed yet |

## Where to go

- Using the app: [[User-Manual]], then [[Manual-Window-Menus-and-Shortcuts]] · [[Manual-Apps-and-Updates]] · [[Manual-Files-Fonts-Stock-and-Extensions]] · [[Manual-Preferences]] · [[Manual-Agents-and-Assistant]] · [[Manual-Android]]
- Feature pages: [[Files-and-Versions]] · [[Sharing]] · [[Accounts]] · [[Fonts]] · [[Stock-and-Templates]] · [[Store]] · [[Benchmarks]] · [[Learn-and-Assistant]] · [[Languages-and-Launch]] · [[Repair-and-Handoff]] · [[Extensions-Troubleshooting]] · [[Organisations]]
- New machine or new contributor: [[Getting-Started]]
- How the parts fit: [[Architecture]]
- Agents and MCP: [[Agents]]
- Android: [[Android]]
- Conventions and CI: [[Development-Workflow]]
- Cutting a release: [[Releasing]]
- Something broke: [[Troubleshooting]]

## Editing this wiki

The source of truth is `.docs/wiki/` in this repository; edit it on a `docs/*` branch and merge it through a pull request, never in the GitHub wiki interface. The `wiki` workflow (`.github/workflows/wiki.yml`) publishes `.docs/wiki/` to the GitHub wiki on every push to `main` that touches it, and can be run by hand; direct edits in the GitHub wiki UI are overwritten by the next publish. The GitHub wiki must have one page created by hand once before the first publish, because the workflow clones the wiki repository and it does not exist until then. Help > FormPortal help in the app opens `.docs/wiki` on GitHub.

Formatting rule for every page: no emoji, and no em dash (use the interpunct `·`, a comma, a colon or parentheses). Versions are written `v1.2.3`; times are US Eastern.
