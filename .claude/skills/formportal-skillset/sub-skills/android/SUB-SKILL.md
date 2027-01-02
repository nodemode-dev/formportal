---
name: android
description: Changes to FormPortal's Android app. Use for android/ (Gradle, the manifest, MainActivity, Engine, Files, FormportalApp), setup/build_android, the command line's catalog and fetch commands the app runs, installing, updating and removing Form APKs with PackageInstaller, the install unknown apps permission, the window's Android bridge and its layouts.
---

# android

## Shape

- `android/app/src/main/java/ai/nodemode/formportal/`: `MainActivity` (the WebView, the document-start bridge, the command answers, the install and remove flows), `Engine` (starts `libformportal_cli.so` per job with `FORMPORTAL_ROOT` in the app's files), `Files` (`PackageInstaller` sessions, uninstall, the package's version, launch), `FormportalApp`.
- The window is `frontend/dist`, staged as the APK's assets and served at `https://appassets.androidplatform.net/` by `WebViewAssetLoader`. The bridge global `__FORMPORTAL_ANDROID__` has Tauri's `core.invoke` and `event.listen` shape, so the frontend's Tauri bridge serves both.
- The engine is `formportal-cli` built for `aarch64-linux-android`: `catalog` (checked catalogue) and `fetch` (download with the SHA-256 check, no unpacking). Installs are Android's: what is installed is what the package manager says for each app's package (`installedPackage`).
- `setup/build_android [VERSION]` builds the frontend, the engine with the NDK (API 34 clang), stages both and runs Gradle; the APK is `release-dist/formportal-[version]-android-arm64.apk`.

## Rules

- `minSdk` 34, `targetSdk` and `compileSdk` 35, `arm64-v8a`, `applicationId` `studio.formai.portal`. Versions as FormPDF: AGP 8.13.2, Kotlin 2.2.21, Gradle 8.14.3, Java 17, NDK 28.2.13676358.
- Never install a file the engine did not check: `install` and `self_update_install` always go through `fetch`, then `hand`.
- The catalogue's `identifier` is the desktop one and can differ from the APK's package (FormCut). Name an install session after the package inside the APK, and find an installed app with `installedPackage`. A guessed name counts only with FormPortal's own signature.
- A command Android cannot do answers "Not available on Android" in FormPortal's words; list it in `android/README.md` under What stays on the desktop.
- Signing reads `FORMAI_ANDROID_KEYSTORE`, `FORMAI_ANDROID_KEYSTORE_PASSWORD`, `FORMAI_ANDROID_KEY_ALIAS`, `FORMAI_ANDROID_KEY_PASSWORD`; the debug key otherwise.
- Only one APK builds at a time on a shared machine: `flock` around `setup/build_android`.
- Log in `android/HASHOUT_LOG.md`.
