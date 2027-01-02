# FormPortal for Android

FormPortal on Android tablets, Samsung DeX, Chromebooks and other large-screen Android devices, and on phones. It does on Android what it does on a computer: it lists the Form family from the same signed catalogue, installs an app, updates it when a newer version is out, opens it and removes it.

## How it works

| Part | What it is |
| --- | --- |
| Window | FormPortal's own window (`frontend/dist`), shown in an Android WebView from the APK's assets through `WebViewAssetLoader` at `https://appassets.androidplatform.net`. |
| Engine | `formportal-cli`, FormPortal's Rust engine, built for `aarch64-linux-android` and shipped as `jniLibs/arm64-v8a/libformportal_cli.so`. `Engine` starts it as a program for each job: `catalog` fetches the catalogue and checks its signature, `fetch` downloads an app's APK and checks its SHA-256 against the catalogue before anything is installed, `preferences` reads and saves the person's choices. |
| Installer | `Files`: Android's `PackageInstaller` installs and updates (a session, then Android's own confirm screen) and removes (Android's own confirm screen). The app holds `REQUEST_INSTALL_PACKAGES` and `REQUEST_DELETE_PACKAGES`. |
| Bridge | `MainActivity` gives the window the same command names the desktop shell answers (`catalog`, `installs`, `install`, `updates`, `open`, `remove` and the rest), through a document-start script limited to the window's own origin. A command Android cannot do answers "Not available on Android". |

Which file is installed: the catalogue lists each release's files; FormPortal picks the one built for Android on 64-bit Arm, which formcompiler publishes as `<app>-<version>-android-arm64.apk`. An app that has no Android file yet shows as not available for this system, as on a computer.

What is installed: Android itself knows. FormPortal asks it for each app's package and its version, so an app installed or removed outside FormPortal shows correctly. The package is the one in the APK FormPortal last installed, or else the catalogue's `identifier`, or else `ai.nodemode.<id>` when that app is signed with FormPortal's own key. The catalogue's `identifier` is the desktop one and can differ: FormCut's is `app.formcut.desktop` and its APK is `ai.nodemode.formcut`.

Updating FormPortal itself: when the catalogue has a newer FormPortal with an Android file, FormPortal offers it at the start, in Updates and in Preferences. The APK is checked and installed like any other app's. Android closes FormPortal to finish; open it again.

## Install unknown apps, once

Android asks once before an app may install other apps. The first time you install or update an app, FormPortal explains this and opens Android's "Install unknown apps" setting for FormPortal; turn on "Allow from this source" and come back, and the install carries on. After that FormPortal goes to the setting directly if it was turned off again. Each install and update still ends on Android's own confirm screen.

## Layouts

The window gets `window.__FORM_PLATFORM__ = {os: "android", form}` before it loads. `desktop` (at least 1024 dp wide with a mouse or touchpad, as in DeX or on a Chromebook) shows the desktop layout with the menu bar; `tablet` (at least 600 dp) the same with touch-sized menus; `phone` a single column, with the side bar's places in the Go menu. Every form factor shows the full menu row (File, Edit, View, Go, Window, Help); on a narrow phone it scrolls sideways.

## What stays on the desktop

| Feature | Why |
| --- | --- |
| Files, Fonts, Stock and templates, Extensions, Learn, sharing and publishing | They work on a computer's folders and fonts, and Android keeps each app's files private |
| Rolling back to the version before | Android keeps one version of an app; going back means removing it and installing the older APK |
| Automatic updates in the background, the beta channel beside stable | Android keeps one copy of each package; updates are offered in Updates and confirmed one by one |
| FormPortal's MCP server, `app-mcp`, connecting agents, answers in Ask your agent | The agent programs run on a computer. With Termux, Ask your agent lists the agents Termux reports (Claude Code, Codex, OpenCode, Grok Build) and opens the chosen one in Termux; FormPortal's own tools are not reachable from there. Without Termux, its permission or `allow-external-apps`, it shows the two setup steps |
| Your own language model in Preferences, Keys | Its settings and keys go through the desktop shell; not in this Android build yet |

## Build

```bash
setup/build_android 0.85.0
```

It needs Java 17 or newer, the Android SDK (`ANDROID_SDK_ROOT`), Node 22 and Rust with the `aarch64-linux-android` target; it installs NDK 28.2 unless `NDK_HOME` names one. The result is `release-dist/formportal-<version>-android-arm64.apk`, signed with the release key when `FORMAI_ANDROID_KEYSTORE`, `FORMAI_ANDROID_KEYSTORE_PASSWORD`, `FORMAI_ANDROID_KEY_ALIAS` and `FORMAI_ANDROID_KEY_PASSWORD` are set, and with Android's debug key otherwise.

## Requirements

- Android 14 or newer (API 34), 64-bit Arm (`arm64-v8a`).
- Android System WebView recent enough to run start-of-document scripts.
- From 2027 Google's developer verification applies to every app on certified devices; the APKs must be registered by a verified developer before then.
