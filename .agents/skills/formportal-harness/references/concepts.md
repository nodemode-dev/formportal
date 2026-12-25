# FormPortal concepts

Read once per session.

## Ids and names

Product ids are lowercase and come from the registry (`apps`): `formcut`, `formvis`, `formlit`, `formdesign`, `formpath`, `formvfx`, `formencoder`, `formwav`, `formmd` (form.md), `formdam`, `formdeck` (FormDeck; `formslide` before 0.86.0 still works), `formpdf`, `formtxt`, `formcel`, `formref`, `formsculpt`, `format` (FormAT), `formsurface`, `formweb`, `formmcp` (FormMCP), `formskills` (FormSkills), `formtray`, and `formai` (FormPortal itself, the id the family catalogue uses). Display names keep the owner's spelling: FormCut, form.md.

## Channels

`stable` (default), `beta`, `nightly`. Each channel of a product is a separate install with its own folder, so a beta never replaces the stable build. Whether a product has a beta is the catalogue's answer, not a guess.

## Where installs live

| System | Folder |
| --- | --- |
| macOS | `~/Library/Application Support/studio.formai.portal` |
| Windows | `%LOCALAPPDATA%\FormPortal` |
| Linux | `$XDG_DATA_HOME/formportal` (usually `~/.local/share/formportal`) |

Inside: `apps/[product]/[channel]/[version]/`, `downloads/`, `catalog/apps.json` (the last good catalogue, with its signature) and `installed.json` (the record `installs` reads). `FORMPORTAL_ROOT` moves all of it; use a scratch folder for experiments.

The apps themselves can live elsewhere: `preferences.json` `app_folders[product]` (one app's own folder) wins, then `apps_folder` (the person's chosen apps folder), then `apps/` inside the root. `installed.json` records where each install really is. `core/src/formportal_paths.rs` (`portal_root`, `apps_folder`, `install_path`) is the one definition the other Form apps follow; `app-mcp` looks in the recorded folder, then in the resolved one.

On Android, FormPortal installs each app's APK through Android's own installer, and what is installed is what Android reports; there is no apps folder, no beta beside stable and no going back a version.

## Trust

- The catalogue must carry a detached Ed25519 signature (`apps.json.sig`) made with a key FormPortal trusts. Without one it is refused with "it is not signed". A catalogue given as a file path is checked the same way, against `apps.json.sig` beside it. `FORMPORTAL_ALLOW_UNSIGNED=1`, set by the person, or `--allow-unsigned` on the command line accepts an unsigned catalogue; it exists for local development catalogues only, and the MCP tools ignore an `allow_unsigned` argument.
- Every artifact is hashed after download and refused unless its SHA-256 equals the catalogue's. Nothing is unpacked before that.
- Only https addresses are fetched, plus http on this computer (127.0.0.1, localhost).
- When the network fails, the last good catalogue is used and says so. When the download store's catalogue cannot be fetched, formcompiler's signed copy on GitHub is tried first.
- Newer releases come from each app's own GitHub release: for a product whose signed `repository` is on GitHub, FormPortal reads the newest published release's `form-app.json` and `SHA256SUMS.txt`, and offers it when it is newer than the catalogue's, names the same repository, is a plain `x.y.z`, is not in formcompiler's `yanked.json`, and the sums carry the manifest's own digest. The sums must also be signed: `SHA256SUMS.txt.sig` beside them, made with the catalogue key or a publisher key the signed catalogue lists for that app (`publisher_keys`). A release with only its own `SHA256SUMS.txt`, or a signature no such key matches, is not offered; `apps` and `app_info` name it as `held_back` with `why`, and the catalogue's release stays the one offered. Its files are hashed against those sums like any other. `info` shows `"origin": "github"` on such a release, and the catalogue's own release moves to its history. `FORMPORTAL_RELEASES=off` or an organisation's `github_releases: false` turns this off; a policy that names its own catalogue has it off unless it says `true`.

## Errors, in FormPortal's words

| Message starts with | Meaning | Do |
| --- | --- | --- |
| the catalogue was refused: it is not signed | no signature next to the catalogue | wrong source, or a development catalogue; only the person can accept it, with `FORMPORTAL_ALLOW_UNSIGNED=1` |
| the catalogue was refused: this build trusts no catalogue key yet | `core/catalog_keys.txt` was empty when this build was made and `FORMAI_CATALOG_PUBKEY` is not set (`status` shows `trusted_keys`); normal builds trust formcompiler's catalogue key from that file | tell the person; the fix is formcompiler's public key in that file and FormPortal rebuilt, or the key in `FORMAI_CATALOG_PUBKEY` |
| the catalogue was refused | the signature does not verify | stop; report it |
| the extension index was refused: this build trusts no registry key yet | `core/registry_keys.txt` holds no form.ext-registry key in this build and `FORMEXT_REGISTRY_PUBKEY` is not set; catalogue keys never verify extensions | tell the person; only the developer setting lists the registry without a key |
| the extension index was refused / the block list was refused | the registry's signature does not verify | stop; report it |
| the registry is private or unreachable | form.ext-registry answered 404 (private while tested) or the network is down | tell the person plainly; nothing to fix here |
| [file] does not match the catalogue: expected SHA-256 | the download differed from the release four times in a row; FormPortal tries again three times by itself, three seconds apart, before it says so | stop; report it; do not retry from elsewhere |
| the download did not complete | the server or the connection failed four times in a row, or the server refused the file | report it with the address in the message; try once more later |
| the catalogue offers this computer nothing for | unreleased, no release on that channel, or no file for this system | read `apps` for which one, and the registry status |
| refused address | not https and not this computer | use the https address |
| this build cannot install a [kind] file yet | the release is a phone package (apk, ipa) on a computer; zip, AppImage, dmg, deb, rpm, msi and NSIS all install. An APK installs through FormPortal's Android app | tell the person |
| unpacking a [kind] needs [tool], which this computer does not have | rpm needs bsdtar or rpm2cpio and cpio; deb needs dpkg-deb | name the tool to the person |
| [app] is open (process ...); close it first | remove, or reinstalling the version that is running; on Windows any install or update of an app that is open | ask the person to close the app; never end the process yourself |
| [app] has no window open, but a part of it still runs | Windows: the app's engine is running, often for an agent, and its setup program would end it | wait until it has ended; if it stays, ask the person to open the app and close it again |
| [app] was removed, or was changed to [version], while version [version] was being downloaded. It was not installed | someone removed the app or went back while an install or update of it was running, and that choice stands | tell the person; install again only if they ask |
| [folder] already holds files that FormPortal did not put there | the version's folder in the apps folder has the person's own files in it | tell the person; never move or delete them yourself |
| ... It was not installed (an extension) | a package's signature, manifest or native-code rule failed | report the sentence; see `sub-skills/extensions/SUB-SKILL.md` |
| ...'s policy does not allow, or is set by the organisation's policy | an organisation manages this computer | report it; see `sub-skills/organisations/SUB-SKILL.md`; never work around it |
| [install, update, rollback or remove] was refused: FormPortal asks before an outside agent ... and only its window can answer | the outside-agents choice is Ask (the default) | tell the person; ask them to make the change in the FormPortal window or choose Allowed in Preferences, Apps, Outside agents; do not retry |
| [...] was refused: outside agents are blocked from installing, updating, rolling back or removing apps | the choice is Blocked | tell the person they can change it in the window, Preferences, Apps, Outside agents; nothing else changes it |
| [extension_install, extension_enable or extension_remove] was refused: FormPortal asks before an outside agent installs, turns on or off or removes an extension, or outside agents are blocked from installing, turning on or off and removing extensions | the same choice, for extensions | tell the person; they make the change in the window's Extensions or allow outside agents; do not retry |
| [share, publish or folders] was refused: FormPortal asks before an outside agent shares or publishes files or adds a folder, or outside agents are blocked from sharing or publishing files and adding folders | the same choice, for sending files | the same as above: tell the person, do not retry |
| ... is not in one of your folders in Files; only files listed there can be published | `publish` was given a file outside the Files folders (or inside a dot folder) | ask the person which file they meant; only they can add a folder |
| ... The saved agent permission was changed outside FormPortal, so it is back to Ask. / ... The system keychain is not available | a refusal that carries this sentence: the saved choice was edited, has no valid seal, or Allowed cannot be checked without the keychain | the choice reads as Ask; the person sets it again in the window |
| the organisation's policy at ... is not valid | a broken policy file; every install is refused until it is fixed | tell the person to contact whoever manages the computer |
| no product was given, or there is no channel | a parameter is missing or wrong | fix the call from `apps` |
| [app] ([channel]) says it has an MCP server, but its form-app.json names no program to start | the app's release declares a server without a command or binary, and the kept catalogue has no launch line for it either | the message says whether a newer release is out; if so, update the app, then `./formportal cli mcp-check [product]` |
| [app] ([channel]) is not installed: FormPortal's record has no install of it, and [folder] holds none | `app-mcp` or `connect_agents` found the app neither where the record says nor in the apps folder | check `installs`; install it, or ask the person where they put it |
| a file could not be read or written | disk or permission problem in the install folder | report the path |

## Environment variables

| Variable | Effect |
| --- | --- |
| `FORMPORTAL_ROOT` | install folder |
| `FORMPORTAL_CATALOG` | default catalogue source (https address or local file) |
| `FORMPORTAL_ALLOW_UNSIGNED` | `1` accepts unsigned catalogues |
| `FORMAI_CATALOG_PUBKEY` | an extra trusted catalogue key (base64), for a fork that signs its own catalogue |
| `FORMPORTAL_POLICY` | a policy file to try, read only when no system policy exists |
| `FORMPORTAL_MIRROR_KEY` | the base64 Ed25519 seed `mirror` signs the mirrored catalogue with |
