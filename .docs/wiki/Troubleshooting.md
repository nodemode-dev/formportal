# Troubleshooting

Real failure modes from the CHANGELOG, the HASHOUT logs and the feature pages, each with its fix. For extension messages see [[Extensions-Troubleshooting]]; for broken installs see [[Repair-and-Handoff]].

## Android

| Symptom | Cause | Fix |
| --- | --- | --- |
| FormPortal for Android v0.85.0 shows no apps | The window asks for the updates held until an app closes (`later_list`) at start; the Android shell had no answer, and that failure stopped the catalogue from loading | Install v0.85.1: the shell answers `later_list`, `update_later` and `auto_update` with an empty list, and the window reads the held list with a fallback |
| Opening Extensions, Files, Fonts, Learn or Stock & templates on Android shows "not on Android" notices | They work on a computer's folders and fonts | v0.85.1 hides them from the side bar and skips their loaders; the Go menu still lists them (known gap), so use Home, Apps and Updates |
| FormCut stops with `INSTALL_FAILED_INVALID_APK`, or is installed and still listed as an app to install (up to v0.92.0) | FormPortal used the catalogue's desktop name for FormCut, and the Android app has another | Install FormPortal v0.93.0 or later from its release. FormCut itself can stay |
| FormPortal never offers its own update (up to v0.92.0) | The Android app had no answer when the window asked | Install v0.93.0 or later from the release once; after that FormPortal offers its updates |
| An install stops before it starts | Android's "Install unknown apps" is off for FormPortal | FormPortal opens the setting: turn on "Allow from this source" and come back; the install carries on |
| An app shows as not available for this system | Its release has no `android-arm64` APK yet | Wait for a release whose android extra built |
| An install over an older copy fails | The installed APK was signed with a different key (debug against release) | Remove the old app first |
| Ask your agent shows two steps instead of agents | Termux is missing, its Run commands permission is not granted, or `allow-external-apps=true` is not set | Do the steps; then ask again |

## Desktop

| Symptom | Cause | Fix |
| --- | --- | --- |
| macOS says FormPortal cannot be opened | The disk image is ad hoc signed until formcompiler's Apple identity is set | System Settings, Privacy and Security, Open Anyway, once |
| On a Mac an install or update stops at "Unpack into a staging folder" with "attach failed - Resource busy" | macOS still has that app's disk image attached from an earlier try | Since v0.91.2 FormPortal ejects it and tries again by itself. On an older version, restart the Mac, then install again |
| Windows SmartScreen warns | Windows builds are not code signed yet | More info, Run anyway |
| Linux: "invalid updater binary format" when FormPortal updates itself (up to v0.91.2, installed from the `.deb` or `.rpm`) | The release's update feed named only the AppImage for Linux | Press the button again once v0.92.0 or later is out: its feed has the `.deb` and the `.rpm`, and the old FormPortal takes them. No uninstall |
| Linux: FormPortal's own update says this computer has no way to ask for your password, or did not allow it | No polkit, no password window for it in this desktop session, or an account without administrator rights | Run the command in the message in a terminal: it installs the file that is already downloaded and checked. Then start FormPortal again |
| Linux: FormPortal's own update says the package installer stopped | The reason is in brackets, in the system's own words, for example another install that still runs or packages that are broken already | Finish or repair that (`sudo apt --fix-broken install`), then press the button again |
| Preferences says updates are not set up | formcompiler has no updater key for FormPortal | Expected until the keys are set in formcompiler (see [[Releasing]]) |
| On KDE and other Linux desktops the desktop's titlebar showed above FormPortal's own bar (before v0.85.0) | Both titlebars drawn | Fixed in v0.85.0; or turn on Preferences, Interface, Titlebar, Use the desktop's titlebar |
| An agent's entry started a second FormPortal ("Connected to another copy") | Before v0.85.0 the agent kept talking to the old copy | Since v0.85.0 FormPortal points the agent at the copy you run and says so in Preferences, Apps and Notifications |
| `formportal app-mcp` cannot start an app's server | The app is not installed, has no server, or its release names no program | Since v0.85.0 it finds the app in your chosen apps folder and says which of the three it is. Since v0.89.0 it takes the program's name from the signed catalogue when the release names none, and `formportal cli mcp-check [product]` (or Check the MCP server on the app's page) says what is wrong and what to do |
| An outside agent's install is refused | Preferences, Apps, Outside agents is Ask (the default) or Blocked | Do it in the window, or choose Allowed there; no flag replaces it |
| The catalogue does not load | No network, or a mirror is down | The last good catalogue is kept for offline use; View, Reload the catalogue (F5) tries again; Preferences, Catalogue shows the address |

## Development

| Symptom | Cause | Fix |
| --- | --- | --- |
| CI's `npm audit` fails on Vite | GHSA-p4f5-76q4-ffq7 in Vite 8.3.0 to 8.3.6 | Vite is pinned at 8.3.8 in `frontend/` and `demo/` since v0.85.1 |
| `./formportal agents sync --check` fails | The skill mirrors or `agents/manifest.json` drift from the MCP server | Run `./formportal agents sync` and commit the result |
| `./formportal` says to run the install first | `frontend/node_modules` is missing | `./formportal_oc_install` |
| The Linux build fails for missing libraries | WebKitGTK 4.1 or the D-Bus headers are missing | `./formportal_oc_install` prints the apt line |

## Related

[[Getting-Started]] · [[Android]] · [[Repair-and-Handoff]]
