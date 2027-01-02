# Android

FormPortal for Android (v0.85.0, first working start in v0.85.1) packs the same window and the Rust engine into an APK for Android 14 or later on arm64, applicationId `studio.formai.portal`. FormPortal has no Python, so there is no Chaquopy: the engine is the command line, `formportal-cli`, built for `aarch64-linux-android` and started as a program per job. The APK is built by formcompiler's experimental `android` extra with `setup/build_android`. The user's view is [[Manual-Android]]; the shell's notes are `android/README.md` and `android/HASHOUT_LOG.md` (see its `android-start` entry for v0.85.1).

## Layout

| Path | What lives there |
| --- | --- |
| `setup/build_android` | Four steps: the window, the engine for `aarch64-linux-android`, the window and notices staged as the APK's assets, Gradle; writes `release-dist/formportal-<version>-android-arm64.apk` |
| `android/app/build.gradle.kts` | `minSdk 34`, `targetSdk` and `compileSdk` 35, `arm64-v8a`, `useLegacyPackaging` |
| `android/app/src/main/java/ai/nodemode/formportal/MainActivity.kt` | The WebView (assets at `https://appassets.androidplatform.net` through `WebViewAssetLoader`), the document-start script that sets `data-titlebar="android"`, `data-form`, `window.__FORM_PLATFORM__` and `window.__FORMPORTAL_ANDROID__`, and `Bridge.invoke`, which answers the desktop shell's command names |
| `android/app/src/main/java/ai/nodemode/formportal/Engine.kt` | Starts `libformportal_cli.so` per job (`catalog`, `fetch`, `preferences`) with `FORMPORTAL_ROOT` in the app's private files |
| `android/app/src/main/java/ai/nodemode/formportal/Files.kt` | `PackageInstaller` sessions to install and update, and uninstall requests, each ending on Android's confirm screen |
| `android/app/src/main/java/ai/nodemode/formportal/Termux.kt`, `EngineProvider.kt` | The family's shared Termux bridge and engine discovery, unchanged but for the package line |
| `cli/src/ops.rs` | `catalog_json`, `fetch`, `pick`: the engine jobs Android runs |
| `frontend/src/bridge/tauri.ts`, `frontend/src/bridge/index.ts` | Use `__TAURI__` or `__FORMPORTAL_ANDROID__`, whichever exists, with the same command names |
| `frontend/src/main.ts` | `catalog.load`: on Android skips the Extensions, Files, Learn and Fonts loaders and the update sweep; reads the held list with a fallback to an empty list |
| `frontend/src/styles/portal.css` | Hides the five desktop-only side bar places under `html[data-titlebar="android"]` |

## How it works

1. The window asks the bridge for the platform, preferences, the catalogue, installs, notices and the held list (`later_list`) at start.
2. `Bridge.invoke` answers `catalog`, `installs`, `install`, `updates`, `open`, `remove`, `assistant_agents`, `assistant_ask` and the rest; `still_open`, `closes_first`, `later_list` and `auto_update` answer an empty list. A command Android cannot do, `update_later` among them, answers "Not available on Android". `set_preferences` runs the engine's `preferences --json` with what the window sent, so the choices are in `preferences.json` at the next start, and keeps the name of the page for the chosen language, which `open` loads.
3. `installs` asks the package manager for each catalogue product's package and `versionName`. The package is the name FormPortal kept from the APK it installed, else the catalogue's `identifier`, else `ai.nodemode.<id>` when signed with FormPortal's own key (`installedPackage`); `open` and `remove` use the same answer. `updates` compares them with the stable release that has an Android file.
4. `install` checks `canRequestPackageInstalls`; the first time it is off it explains the one-time permission and opens `ACTION_MANAGE_UNKNOWN_APP_SOURCES`, then carries on in `onResume`. The engine's `fetch` checks the APK's SHA-256 against the catalogue before `Files` opens a session, and the session is named after the package inside that APK (`hand`). A session that fails is abandoned.
5. `self_update_check` compares the catalogue's `formai` release with the running version, and `self_update_install` fetches its APK and hands it over the same way. Android stops FormPortal to replace it, and the next start deletes the APK left in the cache.

## The contract

1. Every command the window may send at start must have an answer on Android, or the window must not depend on it. The v0.85.0 bug was a missing `later_list` branch; the window now reads it with `.catch(() => [])`. An answer means the thing was done: a command that would change nothing on Android is refused, not answered with success.
2. A page that cannot work on Android is not offered there. Known gap: the side bar hides Extensions, Files, Fonts, Learn and Stock & templates, but `frontend/src/commands.ts` does not mark the five Go menu entries desktop only, so the Go menu still lists them; mark them or guard `route.go`.
3. Every Android save in the family goes through ACTION_CREATE_DOCUMENT. FormPortal saves no user files on Android today; app files go to `PackageInstaller`.
4. Keep `Termux.kt` and `EngineProvider.kt` identical to the family's copies apart from the package line.
5. The only program the app runs is the engine, from `nativeLibraryDir`.
6. The catalogue's `identifier` is the desktop one. Never use it alone as an Android package name: FormCut's differ (#82).

## Gotchas

- The build needs Java 17 or newer, `ANDROID_SDK_ROOT`, Node 22 and Rust with `aarch64-linux-android`; it installs NDK 28.2 unless `NDK_HOME` names one.
- The Language model settings (`model_*`) are not answered on Android in this build.
- Without the four `FORMAI_ANDROID_*` variables the APK is signed with the debug key; debug and release builds cannot update each other.
- From 2027 Google's developer verification applies on certified devices; the APKs must be registered by a verified developer before then.
- The v0.85.1 fix was found by comparing the window's 111 commands with the 29 the Android shell answers; it was not run on a device or emulator.

## Related

[[Architecture]] · [[Releasing]] · [[Manual-Android]]
