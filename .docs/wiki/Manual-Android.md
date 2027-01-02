# Manual: FormPortal on Android

FormPortal for Android (new in v0.85.0, fixed in v0.85.1) runs on Android 14 or later with a 64-bit ARM processor (arm64): tablets, Samsung DeX, Chromebooks and phones. It lists the Form family from the same signed catalogue, installs each app's Android build, updates it when a newer version is out, opens it and removes it. It is in testing: the APK is built by the release pipeline, and v0.85.1 was made after a tester saw an empty app list; neither release had been run on a device by its developers when this page was written. For how it is built, see [[Android]].

## What changed in v0.85.1

v0.85.0 started with an empty list on Android: one of the things the window asks for at start (the updates held until an app closes) had no answer there, and that stopped the catalogue from loading. v0.85.1 answers it, and a missing answer no longer stops the start on any system. It also stops offering Extensions, Files, Fonts, Learn and Stock & templates on Android.

## Install FormPortal

Download `formportal-<version>-android-arm64.apk` from the release and open it on the device. If an older FormPortal was signed with a different key, remove it first.

## Install a Form app

1. **Apps**, pick an app, **Install**. FormPortal picks the app's `<app>-<version>-android-arm64.apk` from the catalogue; an app with no Android file shows as not available for this system.
2. The first time, FormPortal explains Android's "Install unknown apps" setting and opens it: turn on "Allow from this source" and come back; the install carries on.
3. FormPortal checks the file's SHA-256 against the catalogue, then hands it to Android's installer. Every install and update ends on Android's own confirm screen.

**Open** starts the app; **Remove** asks Android to uninstall it (Android's confirm screen). Android itself knows what is installed, so an app installed or removed outside FormPortal shows correctly.

## Updates

**Updates** lists the apps with a newer stable release that has an Android file. Each update is offered there and confirmed one by one; nothing updates on its own and nothing is held for later.

### FormPortal itself

Since v0.93.0 FormPortal offers its own updates: in the notification when it starts, in Updates, and under Preferences > General > Version (or **File > Check for a newer FormPortal**). Press **Install FormPortal**, then **Update** on Android's screen. FormPortal closes to finish; open it again from your apps. If you cancel, nothing changes and the button is still there. Versions before v0.93.0 cannot do this, so install v0.93.0 or later once from the release.

## What is offered on Android

| Offered | Not offered, and why |
| --- | --- |
| Home, Apps, Updates, Benchmarks | Files, Fonts, Stock & templates, Extensions and Learn: they work on a computer's folders and fonts, and Android keeps each app's files private. Their side bar places are hidden |
| Install, update, open, remove | Going back to the version before: Android keeps one version of an app |
| The menu row (File, Edit, View, Go, Window, Help) | Automatic updates and betas beside stable: Android keeps one copy of each package |
| Ask your agent through Termux | FormPortal's MCP server, `app-mcp` and connecting agents: the agent programs run on a computer |
| Updating FormPortal itself (since v0.93.0) | The Language model in Preferences, Keys: not in this Android build yet |

Known gap: the Go menu still lists Files, Fonts, Stock & templates, Extensions and Learn in v0.85.1. Do not use them on Android.

## Preferences

What you change in Preferences, the language included, is kept and is there the next time FormPortal starts. The switches for automatic updates, betas and keeping the version before are kept too, and change nothing on Android, for the reasons above.

## Saving files

FormPortal for Android saves no files of yours: app files go to Android's installer. Any save added later must go through Android's save screen (ACTION_CREATE_DOCUMENT), as in the other Form apps.

## Layout

The desktop layout with the menu bar on a wide window (1024 dp or more) with a mouse or touchpad; touch-sized menus on a tablet (600 dp or more); one column on a phone, with the side bar's places in the Go menu. The menu row scrolls sideways when narrow.

## Related

[[User-Manual]] · [[Android]] · [[Manual-Apps-and-Updates]]
