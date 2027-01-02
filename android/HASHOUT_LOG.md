# HASHOUT_LOG · android · formportal

Living log for FormPortal's Android shell. Source files stay comment-free; what they would have said lives here.

Current build version: v0.93.0
Last updated: 2027-01-02 · v0.93.0 the package name comes from the APK, so FormCut installs and is found (#package-name), FormPortal updates itself (#self-update); 2027-01-01 · v0.92.0 no Android source changed (the version only); 2026-12-31 · v0.91.2 no Android source changed (the version only); 2026-12-31 · v0.91.1 no Android source changed (the version only); 2026-12-30 · v0.91.0 releases the entry headed "after v0.90.0": Benchmarks on Android (#benchmarks); 2026-12-25 · v0.90.0 preferences and the language are kept (#android-preferences); 2026-12-25 · v0.89.3 no Android shell source changed (the version only); 2026-12-24 · v0.89.2 no Android shell source changed (the version only); 2026-12-23 · v0.89.1 no Android shell source changed (the version only); 2026-12-21 · v0.89.0 no Android shell source changed (the version only); 2026-12-19 · v0.88.0 no Android shell source changed (the version only); 2026-12-19 · v0.87.0 no Android shell source changed (the version only); 2026-12-18 · v0.86.1 no Android shell source changed (the version only); 2026-12-18 · v0.86.0 no Android shell source changed (the version only); 2026-12-17 · v0.85.1 releases the entry headed "after v0.85.0" (heading left as written): the held list and update sweep have answers, so the app list shows (#android-start); 2026-12-15 · v0.85.0 the first Android build (#android-shell)

## v0.93.0 · the package name comes from the APK {#package-name}
- refers-to: app/src/main/java/ai/nodemode/formportal/Files.kt :: `packageOf` · MainActivity.kt :: `hand`, `installedPackage`, `install`, `installs`, `Bridge.invoke` (`open`, `remove`), `PACKAGE`, `FAMILY`
- kind: fix (issue #82)
- logged: v0.93.0 · 2027-01-02 EST

The catalogue has one `identifier` per app and it is the desktop one. FormCut's is `app.formcut.desktop`; its APK's application id is `ai.nodemode.formcut`. The shell used the identifier for everything, so the package manager answered that FormCut was not installed, and the install session named a package the APK does not hold: "INSTALL_FAILED_INVALID_APK: ... specified package app.formcut.desktop inconsistent with ai.nodemode.formcut". The manifests of all 47 APKs in the catalogue of 2027-01-02 were read: FormCut is the only one whose two names differ. Neither name can change, because an installed copy, on a desktop or on Android, would no longer be the same app.

- `hand` reads the name from the APK the engine has checked against the signed catalogue, and the session uses that one. An APK that holds FormPortal's own package is taken only as FormPortal's update, and nothing else is taken as one.
- After an install the name is kept in the app's `SharedPreferences` (`package.[id]`).
- `installedPackage` looks for the kept name, then the catalogue's, then `ai.nodemode.[id]`. The last is a guess for a copy that came from somewhere else, so it counts only when it is signed with FormPortal's own key (`EngineProvider.sameSigner`). All 47 APKs carry the same certificate.
- An app whose Android name follows none of the three is found only after FormPortal has installed it once.

Run on an Android 14 emulator (x86-64, the same sources with the engine built for it, stand-in APKs with the real names, a catalogue on loopback, commands sent to `Bridge.invoke` without the WebView). 0.92.0 gave both faults word for word. This build lists FormCut 2.39.0, updates it to 2.39.1, removes it, installs it new, says so when the confirm screen is cancelled, and does not take an app with FormCut's name and another key. FormVis, whose names agree, installs as before.

## v0.93.0 · FormPortal updates itself on Android {#self-update}
- refers-to: app/src/main/java/ai/nodemode/formportal/MainActivity.kt :: `selfUpdateCheck`, `selfUpdateInstall`, `catalog`, `fetched`, `FRESH` · Engine.kt :: `sweep` · FormportalApp.kt :: `onCreate` · ../frontend/HASHOUT_LOG.md#android-self-update
- kind: feature (issue #82)
- logged: v0.93.0 · 2027-01-02 EST

The window asks `self_update_check` after every catalogue load and hides the refusal, so on Android nobody was ever told of a newer FormPortal. The log and the README said Android does not let an app replace itself through its own session; it does, when the package and the key are the same.

- The offer is the catalogue's stable `formai` release, only when it has an Android APK. Without one the answer is that FormPortal is up to date, since the download page would have nothing for this device either.
- A catalogue fetched from the same source in the last 90 seconds is used again, as on the desktop (`FETCHED_FRESH`).
- Android asks the person, as for every other app. `USER_ACTION_NOT_REQUIRED` would let FormPortal replace itself without asking; the README promises a confirm screen for every install, so it is not used.
- Android stops FormPortal while it replaces it, so nothing after the commit runs: the APK stays in the download cache. `sweep` deletes finished APKs when the process starts, when no job can be using one. A `.part` file stays, so a cut-off download goes on.

Same emulator: 0.93.0 offers 0.94.0, a cancelled confirm screen leaves 0.93.0 running, a confirmed one gives 0.94.0, which says it is up to date and has emptied the cache.

## after v0.90.0 · Benchmarks on Android {#benchmarks}
- refers-to: app/src/main/java/ai/nodemode/formportal/MainActivity.kt :: `Bridge.invoke` (`benchmarks`) · ../cli/src/ops.rs :: `benchmarks_view` · ../core/HASHOUT_LOG.md#benchmarks
- kind: feature
- logged: after v0.90.0 · 2026-12-29 EST

The page only reads, so it works here and stays in the side bar. `benchmarks` runs the engine's `benchmarks --view`, with `--ask-site` and `--again` as the window asks for them. Test it in FormBench does not show, since FormBench has no Android build.

Read, not run: there is no Android SDK here. The engine command was run on Linux.

## v0.90.0 · preferences and the language are kept {#android-preferences}
- refers-to: app/src/main/java/ai/nodemode/formportal/MainActivity.kt :: `Bridge.invoke` (`set_preferences`, `update_later`, `closes_first`), `open` · ../cli/src/ops.rs :: `preferences_whole` · ../cli/src/main.rs :: `preferences --json` · ../frontend/src/main.ts :: `prefs.set`
- kind: fix
- logged: v0.90.0 · 2026-12-25 EST

`set_preferences` was answered with success beside the window title and menu commands, and nothing was written, so every switch and the language went back at the next start. It now runs the engine's `preferences --json` with the object the window sent. The command overlays it on the saved preferences and saves through the same `Portal::set_preferences` the desktop uses, so the rules about locked and window-only fields hold here too. The answer names the page for the language (`Preferences::page` stays the one definition); it is kept in the app's own `SharedPreferences`, so `open` can load the right page at once without starting the engine first. The engine shows `supporter_code` as true or false only, so a true or false that comes back is left out and the saved code stays.

`update_later` answered an empty list, which the window took for "it will update when you close the app", although nothing is held on Android. It is refused as not available now; the window calls it only from that menu item. `closes_first` answers an empty list, since Android's installer asks the person itself.

Read, not run: there is no Android SDK here. The engine command was run on Linux.

## after v0.85.0 · the window's held list and update sweep have answers {#android-start}
- refers-to: app/src/main/java/ai/nodemode/formportal/MainActivity.kt :: `Bridge.invoke` (`later_list`, `update_later`, `auto_update`) · ../frontend/HASHOUT_LOG.md#android-start
- kind: fix (tester report from Discord, 2026-12-17)
- logged: after v0.85.0 · 2026-12-17 EST

The window asks for the list of updates held until an app closes (`later_list`) every time it starts. The shell had no branch for it and answered "not on Android", which stopped the window's start before the catalogue was read, so a tester saw no apps. `later_list`, `update_later` and `auto_update` now answer an empty list, as `still_open` already did: on Android nothing is held for later and nothing updates on its own, because every install and update goes through the system installer, which asks the person each time. The window also no longer depends on these answers (../frontend/HASHOUT_LOG.md#android-start), so an older shell with a newer window, or the reverse, still lists the apps.

## after v0.84.1 · FormPortal on Android browses, installs, updates and removes the Form APKs {#android-shell}
- refers-to: app/build.gradle.kts · app/src/main/AndroidManifest.xml · app/src/main/java/ai/nodemode/formportal/{MainActivity,Engine,Files,FormportalApp}.kt · app/src/main/res · ../setup/build_android · ../cli/src/ops.rs :: `catalog_json`, `fetch`, `pick` · ../core/src/lib.rs :: `Platform::current` · ../frontend/src/bridge/tauri.ts, index.ts · ../frontend/src/engine/types.ts :: `Os`
- kind: feature (sprint contract C5, plan section 2.4)
- logged: after v0.84.1 · 2026-12-15 EST

FormPortal is group D: no Python, so no Chaquopy. The layout is FormPDF's otherwise (`android/` with the same Gradle, AGP, Kotlin and wrapper versions; `setup/build_android`), with `minSdk` 34, `targetSdk` and `compileSdk` 35, `arm64-v8a`, and `applicationId` `studio.formai.portal`, the catalogue identifier formcompiler gives FormPortal.

Engine: the Rust engine that runs on Android is the command line, `formportal-cli`, built for `aarch64-linux-android` with the NDK's API 34 clang, stripped and shipped as `libformportal_cli.so`. `useLegacyPackaging` keeps native libraries extracted, so the file lands in `nativeLibraryDir`, the one place Android lets an app start a program from. `Engine` starts it per job with `FORMPORTAL_ROOT` in the app's private files, so the catalogue copy, the release discovery cache and preferences live where the desktop keeps them, under FormPortal's root. Two commands were added for this: `catalog` prints the checked catalogue (or `--kept`, the copy from the last fetch) and `fetch` downloads the chosen file into a folder with the same SHA-256 check as an install, without unpacking. `Platform::current` now answers `android`, so the catalogue's view, `pick` and `fetch` choose the `android`/`arm64` `apk` artifact (releases.rs already classed `.apk` files as Android). The keychain crate is linked without a platform store on Android; nothing on Android uses keys.

Window: the built frontend is the APK's assets, served by `WebViewAssetLoader` at the `/` path of `https://appassets.androidplatform.net`, so the page's own `/assets/...`, `/apps/...` and `/es/` paths resolve as on the desktop. A document-start script, limited to that origin, sets `data-titlebar="android"`, `data-form` and `window.__FORM_PLATFORM__`, and defines `window.__FORMPORTAL_ANDROID__` with the same `core.invoke` and `event.listen` shape as Tauri's global. The frontend's Tauri bridge uses whichever of the two globals exists, so the window calls the same command names; `MainActivity.Bridge.invoke` answers them on a small pool and replies through `__formportalAndroidReply`, and progress goes out as the same `install-progress` and `install-step` events.

Installs: `installs` asks the package manager for each catalogue product's `identifier` (package visibility comes from a `<queries>` entry for launcher activities, which every Form app has) and reports its `versionName`; FormPortal itself is left out. `updates` compares those with the stable release that has an Android file. `install` checks `canRequestPackageInstalls`; the first time it is off, a dialog explains the one-time permission and opens `ACTION_MANAGE_UNKNOWN_APP_SOURCES` for FormPortal, and `onResume` carries on when the person comes back (later times go straight to the setting). Then `fetch` downloads and checks the APK, `Files.install` writes it into a `PackageInstaller` session for that package name and commits with a mutable PendingIntent addressed to FormPortal itself; `STATUS_PENDING_USER_ACTION` starts Android's confirm screen, success or failure settles the waiting command, and the downloaded APK is deleted either way. `remove` goes through `PackageInstaller.uninstall` and its confirm screen. `open` starts the package's launch intent.

Programs (C5, decision 1): the only program the app runs is the engine, shipped in `jniLibs` as `libformportal_cli.so`, with `android:extractNativeLibs="true"` and `useLegacyPackaging`, started from `nativeLibraryDir`. FormPortal uses no formai-binaries program, so `setup/build_android` fetches none.

Termux (C5, decision 2): `Termux.kt` is the shared file from the sprint, unchanged but for its package line. The manifest holds `com.termux.permission.RUN_COMMAND` and a `<queries>` entry for `com.termux`. `assistant_agents` runs `Termux.probe` and lists only the agents Termux reports; when Termux, the permission or `allow-external-apps` is missing it returns one Termux entry, not found, whose hint is the two setup steps. `assistant_ask` for a listed agent opens it in Termux with `Termux.start` and says so. The language model settings (`model_*`) are not answered on Android in this build.

Engine discovery (C9): `EngineProvider.kt` and the manifest lines are the shared reference, unchanged but for the package line. Round 2 of the sprint replaced the custom permission with a signature check inside the provider: the manifest declares no `ai.nodemode.form.permission.ENGINE` element any more (two apps declaring the same permission made the second install fail), and the provider at `studio.formai.portal.engine` is exported with no read permission and answers only callers signed with FormPortal's key. FormPortal has no engine server on Android (its engine is a program run per job), so it never calls `publish` and has nothing to `clear()`; its provider answers no row, as the contract says for an engine that is not running. Nothing in FormPortal queries the other apps' providers yet; formMCP does, with `installed()`, `query()` and `sameSigner()`.

The round 2 `Termux.kt` calls back on the main thread in every case and keeps only the application Context, so `termuxAgents` calls `Termux.probe` straight from its worker thread and waits for the answer.

A session that fails to open, to take the APK or to commit is abandoned (`abandonSession`, `session.abandon()`) before the error goes back to the window, so no half-written session stays with Android's installer.

Signing follows the contract: `FORMAI_ANDROID_KEYSTORE`, `FORMAI_ANDROID_KEYSTORE_PASSWORD`, `FORMAI_ANDROID_KEY_ALIAS`, `FORMAI_ANDROID_KEY_PASSWORD`, else the debug key. The launcher icon is FormPortal's own icon, resized.
