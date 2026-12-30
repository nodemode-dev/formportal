# Architecture

```text
formcompiler (via formpipe)  ->  dl.formai.tools/catalog/apps.json + apps.json.sig, mirrored on dl.formai.studio   (contract: catalog/schema, owned by formai_dev)
                     |
              formportal-core (core/)      catalogue, signature, download, SHA-256, install, rollback, remove, launch
               /                \
   src-tauri (window)          cli (commands, MCP server)
        |                             |
   frontend (interface)        Claude Code, Codex, Cursor, Antigravity, Grok Build
```

- **core** has no window and no Tauri. Install unpacks into a staging folder and swaps only after success, keeping the previous version for rollback.
- **src-tauri** exposes the core as Tauri commands and handles `formai://` links and single instance.
- **cli** exposes the same operations as commands and as MCP tools over stdio.
- **frontend** renders panes written at build time from `catalog/products.json` and dispatches to the engine through a bridge (Tauri in the window, a fixture in a browser).

Install records live in `installed.json` in the install folder; the last good catalogue and its signature are kept there for offline use.

- **android** (v0.85.0) is a Kotlin shell around the same window in a WebView. Its engine is `formportal-cli` built for `aarch64-linux-android`, run per job; installs go through Android's `PackageInstaller`. See [[Android]].

## Top-level folders

| Path | What lives there |
| --- | --- |
| `core/` | `formportal-core`: catalogue (`portal.rs`, `signature.rs`, `releases.rs`), download and SHA-256 (`download.rs`), install, rollback and remove (`installers.rs`, `packages.rs`, `state.rs`), launch, held updates (`later.rs`), self-update, repair, files and versions, fonts, stock, templates, extensions, the benchmark scores (`benchmarks.rs`), sharing through GitHub, agents and the assistant (`agents.rs`, `assistant.rs`, `programs.rs`, `providers.rs`), policy, keys |
| `cli/` | `formportal-cli`: the commands (`cli/src/ops.rs`) and the MCP server (`cli/src/mcp.rs`) |
| `src-tauri/` | The desktop shell: Tauri commands over the core, `formai://` links, single instance, the titlebar and menus |
| `frontend/` | The window: `frontend/src/main.ts`, the command list `frontend/src/commands.ts`, one extension per feature in `frontend/src/extensions/`, the bridge in `frontend/src/bridge/` |
| `android/` | The Android shell; see [[Android]] |
| `catalog/` | The catalogue contract (`catalog/schema`), the product list (`catalog/products.json`) and the schedule, copied from formai_dev |
| `design/` | The design contract, copied from formai_dev |
| `agents/` | `agents/manifest.json`, written by `./formportal agents sync` |
| `demo/`, `demos/` | The three browser demos |
| `docs/` | Images for the README (`docs/images`) |
| `setup/` | Builds (`build_macos_app`, `build_linux_app`, `build_windows_app.bat`, `build_android`), `package_release.py`, notices, `agents.py`, `family.py` |

## How an install flows

1. The window (or `formportal cli install`, or the MCP tool) asks the core to install a product and channel.
2. The core reads the kept catalogue, checks its signature, picks the file for this system (`pick` in `cli/src/ops.rs` for the command line), downloads it and checks its SHA-256.
3. It unpacks into a staging folder and swaps it in only after success, keeping the version before for Go back; `installed.json` records it.
4. An outside agent's install first passes the Outside agents choice (Ask, Allowed or Blocked), which only the window can set.
5. On Android the same window calls the same command names through `window.__FORMPORTAL_ANDROID__`; `Engine.kt` runs the engine's `fetch`, and `Files.kt` hands the checked APK to `PackageInstaller`.
