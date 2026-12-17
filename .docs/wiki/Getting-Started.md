# Getting Started

## Download the app

FormPortal's installers and its Android APK are built and released by formcompiler, never by this repository: macOS (Apple silicon and Intel disk images), Linux (AppImage, deb and rpm on x86_64 and arm64), Windows (setup on x64 and arm64), and `formportal-<version>-android-arm64.apk` for Android 14 or later on arm64 (in testing; see [[Android]] and [[Manual-Android]]). The README's download links and formai.tools point at them.

## Run from source

1. Install Node 20.19 or newer (CI uses 22) and Rust stable. On Linux, also WebKitGTK 4.1, the D-Bus headers and their build packages (`./formportal_oc_install` prints the apt line when they are missing).
2. `./formportal_oc_install` (Windows: `formportal_oc_install.bat`).
3. `./formportal` (Windows: `formportal.bat`). The first start compiles the shell.

| Task | macOS and Linux | Windows |
| --- | --- | --- |
| First install | `./formportal_oc_install` | `formportal_oc_install.bat` |
| Run in development (window and shell) | `./formportal` | `formportal.bat` |
| The command line | `./formportal cli [command]` | `formportal.bat cli [command]` |
| The MCP server on stdio | `./formportal mcp` | `formportal.bat mcp` |
| Agent configuration and skill mirrors | `./formportal agents install`, `./formportal agents sync` | `formportal.bat agents ...` |
| A desktop bundle | `./formportal desktop build` (runs `setup/build_macos_app` or `setup/build_linux_app`) | `setup\build_windows_app.bat` |
| The Android APK (Linux or macOS) | `setup/build_android` | not supported |
| Window checks | `npm run typecheck` and `npm run build` in `frontend` | the same |
| Engine checks | `cargo check --locked -p formportal-core -p formportal-cli` | the same |

To try FormPortal without the published catalogue (`https://dl.formai.tools/catalog/apps.json`, mirrored at `https://dl.formai.studio/catalog/apps.json`), point it at a local catalogue: run formai_dev's site (its `formai_dev` launcher, in that repository), then in Preferences, Catalogue set the catalogue address to `http://127.0.0.1:8240/catalog/v1/apps.json` and tick Developer.

Where installs go: macOS `~/Library/Application Support/studio.formai.portal`, Windows `%LOCALAPPDATA%\FormPortal`, Linux `~/.local/share/formportal`. `FORMPORTAL_ROOT` moves it.
