# HASHOUT_LOG · core · formportal

Living log for `formportal-core`, FormPortal's engine in Rust (named `formai-core` and kept in formai_dev's `hub/core` up to formai_dev 0.26.0; entries below that date use the old names and paths). Source files stay comment-free; what they would have said lives here.

Current build version: v0.93.0
Last updated: 2027-01-02 · v0.93.0 no engine source changed (the version only); 2027-01-01 · v0.92.0 FormPortal installs its own .deb or .rpm (#own-package); 2026-12-31 · v0.91.2 an image macOS still has attached no longer stops an install (#dmg-busy); 2026-12-31 · v0.91.1 no engine source changed (the version only); 2026-12-30 · v0.91.0 releases the entry headed "after v0.90.0": the FormBench scores from formai.tools (#benchmarks); 2026-12-25 · v0.90.0 Repair, an update and Remove delete only what FormPortal put there (#own-folders-only), a version is moved aside before its replacement goes in (#swap-aside), a Remove or Go back during a download stays (#overtaken), an install never ends an app that is open on Windows (#windows-open-apps), whole versions of projects (#whole-versions) from inside the projects folders only (#tracked-paths), disk images let go for certain (#dmg-detach), the size of a GitHub release (#release-sizes), whole entries out of Codex and Grok (#toml-subtables), a terminal in an app's folder is not the app (#sitting-in-folder), a mirror's address is https (#mirror-https); 2026-12-25 · v0.89.3 the list of links FormPortal may open has the new Discord invite in place of the expired one (../frontend/HASHOUT_LOG.md#discord-invite); 2026-12-24 · v0.89.2 one update of an app at a time, and faults that pass are tried again silently (#take-turns), what FormPortal starts after updating itself does not load the old AppImage's libraries (#appimage-nested); 2026-12-23 · v0.89.1 no core source changed (the version only); 2026-12-21 · v0.89.0 the launch line from the catalogue, the program inside an AppImage, a check of an app's MCP server (#mcp-launch), sealed keys (#keys-sealed); 2026-12-19 · v0.88.0 no core source changed (the version only; the catalogue's shorter history comes from formcompiler 0.36.0, and the merge still keeps up to ten per channel); 2026-12-19 · v0.87.0 releases the entry headed "after v0.86.1" (heading left as written): the built-in schedule puts FormBench on 21 December and FormField.io on 23 December, data only, no engine source changed (#schedule-21-23-december); 2026-12-18 · v0.86.1 releases the entry headed "after v0.86.0" (heading left as written): a release whose form-app.json still says formslide installs as formdeck (#legacy-manifest-id); 2026-12-18 · v0.86.0 releases the entries headed "after v0.85.1" (headings left as written): an app whose program sits in its own folder beside form-app.json opens again (#launch-beside-manifest), FormDeck's product id is formdeck and installs under formslide move over (#formdeck-id); 2026-12-17 · v0.85.1 no engine source changed (the version only); 2026-12-15 · v0.85.0 releases the entries headed "after v0.84.1" (headings left as written): one public definition of the data root and the apps folder (#formportal-paths), app-mcp finds apps in a custom or per-app folder (#app-mcp-folders), FormPortal points its own agent entry at the running copy (#own-repoint), model providers and the agent list (#providers), a failed rewrite of Claude Code's entry puts the old one back and no entry points at a temporary copy (#own-repoint-safe), a bad provider setting never resets the apps folder (#prefs-lenient); 2026-12-14 · v0.84.1 no engine source changed (the version only); 2026-12-14 · v0.84.0 no engine source changed (the version only); 2026-12-14 · v0.83.0 no engine source changed (the version only); 2026-12-14 · v0.82.0 no engine source changed (the version only); 2026-12-13 · v0.81.0 no engine source changed (the version only); 2026-12-13 · v0.80.2 no engine source changed (the version only); 2026-12-11 · v0.80.1 no engine source changed (the version only); 2026-12-11 · v0.80.0 releases the entries headed "after v0.79.1" (headings left as written): the finder knows Grok and every agent's install line and starts a .cmd agent without unchecked words (#finder-1-2), Grok is the fifth agent (#grok), Ask your agent keeps the question off the command line (#ask-off-argv), and an app installed as an AppImage gets its menu entry and icons (#menu-entries); 2026-12-10 · v0.79.1 no engine source changed (the version only; the schedule's new times and FormLingo's name are catalogue data, in the format site.rs already reads); 2026-12-09 · v0.79.0 no engine source changed (the version only; the new apps are catalogue data); 2026-12-09 · v0.78.1 releases the entry headed "after v0.78.0" (heading left as written): the unpacking tools and fc-cache no longer load the AppImage's libraries, and a deb unpacks through bsdtar when dpkg-deb cannot (#deb-unpack); 2026-12-08 · v0.78.0 releases the entry headed "after v0.77.0" (heading left as written): every place on any drive, one app's own folder, downloads beside the app, older graphics cards and Flatpak installs (#places-graphics-flatpak); 2026-12-08 · v0.77.0 releases the entry headed "after v0.76.2" (heading left as written): apps go in a folder the person chooses and move with it, an NSIS install makes no shortcuts of its own, and FormPortal keeps a Start menu entry for each app on Windows (#apps-folder); 2026-12-05 · v0.76.2 no engine source changed (the version only); 2026-12-05 · v0.76.1 no engine source changed (the version only); 2026-12-05 · v0.76.0 no engine source changed (the version only); 2026-12-01 · v0.75.0 no engine source changed (the version only; it publishes v0.74.0 and v0.74.1 together); 2026-12-01 · v0.74.1 releases the entry headed "after v0.74.0" (heading left as written): formai.tools is the website and dl.formai.tools the first download host, formai.studio the mirror (#formai-tools); 2026-12-01 · v0.74.0 releases the entries headed "after v0.73.2" (headings left as written): the review page may be opened and the schedule of 1 December (#review-link), a GitHub release is offered only when its checksums are signed, extension changes follow the outside-agents choice (#signed-releases), sending files follows the outside-agents choice, publishing stays inside Files, installs take turns (#send-gate); 2026-11-26 · v0.73.2 releases the entry headed "after v0.73.1" (heading left as written): nothing the AppImage sets reaches what FormPortal starts, the theme and the data folders included (#appimage-theme); 2026-11-26 · v0.73.1 releases the entry headed "after v0.73.0" (heading left as written): what FormPortal starts on Linux does not inherit its AppImage's settings (#appimage-environment); 2026-11-26 · v0.73.0 releases the entry headed "after v0.72.0" (heading left as written): on Linux the kind of file is a preference and, with none, the AppImage comes first; repair finds the installed file by its SHA-256 (#linux-package); 2026-11-25 · v0.72.0 releases the entry headed "after v0.71.8" (heading left as written): a command line program installs from its disk image and Open starts its guided installer in a terminal (#command-line); 2026-11-25 · v0.71.8 no engine source changed (the version only); 2026-11-25 · v0.71.7 releases the entry headed "after v0.71.6" (heading left as written): the built-in schedule's Group 6 and Group 7 change places, data only, no engine source changed (#schedule-25-november); 2026-11-23 · v0.71.6 releases the entry headed "after v0.71.5" (heading left as written): the unsealed-allowed test holds the environment lock, test file only, no engine source changed (#stand-in-lock); 2026-11-23 · v0.71.5 no engine source changed (the version only; the catalogue's `apps/formpublisher.json` no longer lists the Home capture: ../frontend/HASHOUT_LOG.md#formpublisher-hero); 2026-11-23 · v0.71.4 no engine source changed (the version only; the catalogue gained `apps/formpublisher.json` and the fixture FormPublisher 0.10.1: ../frontend/HASHOUT_LOG.md#local-dates); 2026-11-22 · v0.71.3 releases the entry headed "after v0.71.2" (heading left as written): keys and the GitHub sign-in kept the way FormVis keeps them, the seal read once per run (#keys-store); 2026-11-22 · v0.71.2 no engine source changed (the version only); 2026-11-22 · v0.71.1 releases the entries headed "after v0.71.0" (headings left as written): formai.studio asked only when the switch is on, the launch seen in the catalogue (#site-ask), the GitHub app's client id (#github-client); 2026-11-21 · v0.71.0 a file the server does not serve (#not-served), install steps (#install-steps), the keychain for API keys (#provider-keys), web fonts (#web-fonts), stock (#stock, #stock-links), templates (#templates), the registry fork (#registry-fork, #fork-links), the v1 supporter code (#code-v1), the sealed day (#sealed-launch), the Files inspector's text, hash and Download (#inspector); 2026-11-20 · v0.70.2 no engine source changed (the version only); 2026-11-20 · v0.70.1 no engine source changed (the version only); 2026-11-20 · v0.70.0 no engine source changed (the version only); 2026-11-20 · v0.69.0 no engine source changed (the version only); 2026-11-19 · v0.68.0 releases the entry headed "after v0.67.0" (heading left as written): Antigravity is the fourth agent program, the env line is never an agent program's error (#antigravity); 2026-11-19 · v0.67.0 releases the entry headed "after v0.66.0" (heading left as written): FormPortal's own MCP server can be connected to Claude Code, Codex and Cursor, from one table of clients (#own-mcp); 2026-11-19 · v0.66.0 releases the entries headed "after v0.65.0" (headings left as written): one function decides whether a newer FormPortal exists (#self-newer); 2026-11-19 · after v0.65.0 agent programs are found through the shell's PATH and the known install folders, Cursor's agent can be asked (#agent-programs); 2026-11-19 · v0.65.0 Open on Windows starts the app's own program, clears a leftover helper and reports an app that does not stay open (#win-open); 2026-11-11 · v0.64.1 no change (the version only); 2026-11-09 · v0.64.0 no engine change (the version only); 2026-11-10 · v0.63.7 which() skips npm's extensionless shim on Windows (#win-which); 2026-11-10 · v0.63.7 NSIS and MSI target folders with spaces passed unquoted on Windows (#win-install-dir); 2026-11-10 · v0.63.7 publishing a changed file again removes the earlier public copy (#republish); 2026-11-10 · v0.63.7 a second shared folder with the same name gets its own repository (#share-same-name); 2026-11-10 · v0.63.7 going back to the oldest kept version copies it before the safety copy (#revert-oldest); 2026-11-10 · v0.63.7 Repair and the update sweep keep installs recorded under the old macOS data root (#root-move-keep); 2026-11-09 · v0.63.5 the machine's own architecture (Platform::detect under Rosetta, no cross-architecture fallback); 2026-11-07 · v0.63.1 extensions from form.ext-registry: registry keys (registry_keys.txt, FORMEXT_REGISTRY_PUBKEY), the signed block list, publisher signatures required, the starter extension index removed; 2026-11-07 · v0.63.0 the extension hub: thirteen hosts, API 1 manifests and refusals, contributes, enabled.json written atomically, live pickup notes; 2026-11-06 · v0.61.0 FormBench's product id is formbench as in the signed catalogue, the release waves from the owner's plan, formcompiler removed as a product (no engine code change); 2026-11-06 · v0.60.0 the kept catalogue first (catalog_kept, releases::apply_kept), one pooled agent with timeouts, release files sized at once, the starter library and the store (store.rs, bundled: downloads); 2026-11-06 · v0.59.0 disk images with a licence install (installers.rs, deploy.rs), the catalogue is formai.studio's again (35 products, every cap), open_links reads markup.ts; 2026-11-06 · v0.58.0 the identifier studio.formai.portal and the data-root move, the site client (upcoming, supporter check), the unannounced caps removed, releases.rs refactor; 2026-11-06 · v0.56.0 formai.dev removed from the links, the schemas and the fixtures, the support page allowed, formai_dev's schedule and app caps copied into catalog/; 2026-11-06 · releases read from each app's GitHub release (releases.rs), formcompiler's catalogue copy when the store cannot be reached, prelaunch apps with a release, the policy's github_releases; 2026-11-02 · the links FormPortal opens; 2026-10-26 · the test suite (core/tests); 2026-10-25 · the release's form-app.json in each install, the MCP program by name, every file's digest (merged from the v0.46.0-mcp branch); the managed package (deploy.rs, policy::check); the portfolio page and extension support links; sharing through the person's GitHub account (share.rs); the optional GitHub sign-in (github.rs, keyring, CoreError::Account); the login item (login.rs, open_at_login); Claude Code counted at user scope only, formMCP and formskills in the registry; form-app.json format_version 2, catalogue agents fields

## v0.92.0 · FormPortal installs its own .deb or .rpm {#own-package}
- refers-to: src/selfpackage.rs (new) :: `Package`, `Installed::takes`, `install`, `as_administrator`, `line`, `reason`, `by_hand` · ../src-tauri/HASHOUT_LOG.md#own-package
- kind: fix (issue #80)
- logged: v0.92.0 · 2027-01-01 EST

The updater plugin can install a `.deb` or `.rpm`, and a 0.91 copy does it that way. Its steps are poor for the person: when the password window is closed it opens a second one of its own, which takes the password into FormPortal, and then tries `sudo` without a terminal; whatever goes wrong ends as "Failed to install package". The plugin still downloads the file and checks its signature. `install` does the rest, once, with `pkexec`, so the password goes to the system's own window and never to FormPortal.

- **apt-get before dpkg.** `dpkg -i` leaves a package half installed when a new version needs something the computer lacks; `apt-get install` fetches it. `--no-remove` stops it from taking something else off, `DPkg::Lock::Timeout` waits for an update manager that is busy, and a held package stays held. dpkg is used where there is no apt-get. `rpm --upgrade` is what the plugin runs; dnf and zypper were left out, because each has its own rules for a local file without a repository's signature, and none could be run here.
- **Programs come from four fixed folders**, not from PATH, since the line runs as administrator.
- **The endings.** pkexec answers 126 when the window was closed: nothing changed, the file goes. 127 (no permission, no password window in this session) and every other number keep the file in `downloads` and say the reason in the system's words and the one command that installs it. Check and repair clears old downloads, as before. `--disable-internal-agent` stops pkexec from asking in a terminal nobody looks at.
- **`takes`** compares the end of the offered address with the kind this copy was installed as. A copy with no known kind takes nothing.

Run as an account without administrator rights: allowed by a polkit rule (installed, file gone, restarted), no password window (127), closed (126, with a stand-in for pkexec), a held package (apt-get's own sentence), an rpm that lacks a dependency (rpm's own sentence). Not run: dpkg without apt-get.

## v0.91.2 · an image macOS still has attached no longer stops an install {#dmg-busy}
- refers-to: src/installers.rs :: `dmg`, `open_image`, `attach`, `release`, `held_as`, `attached_disks`, `same_file`, `whole_disk`, `eject`, `ATTACH_ATTEMPTS`, `DETACH_ATTEMPTS` · src/deploy.rs :: `MAC_STEP` · supersedes #dmg-detach on what a stuck volume blocks
- kind: fix
- logged: v0.91.2 · 2026-12-31 EST

The owner's Mac refused FormMorpheus 1.15.1: "hdiutil: attach failed - Resource busy". The download was whole (size and SHA-256 as in the catalogue); `hdiutil info` listed the same file as attached already, on /dev/disk6, and ejecting that disk by hand went at once. #dmg-detach gave each install its own mount folder on the belief that a stuck volume then blocks nothing. That is wrong: macOS refuses the image, not the folder. A finished install deletes its download, but one that stopped in between keeps it, so every later try met the same attached file and failed until a restart.

Three ways an image stays behind: FormPortal ends between attach and detach; attach fails after the device is made, and only the mount folder was taken away; the detach fails four times. Which one it was on that Mac is not known.

**Before.** `release` asks `hdiutil info` which disks belong to this file (by device and inode, or by path when a file is gone) or to this mount folder, and ejects them. It runs under FormPortal's own install lock on FormPortal's own download, so what it finds is a leftover. Images of other files are never touched. It asks again on every try, so a disk number that changed hands is not ejected by mistake.

**Opening.** Four tries, waiting 1, 2 and 3 seconds, and `release` after each refusal, so a device made by half an attach goes too. The last try opens a copy of the file in the staging folder: a copy is another file to macOS, so a leftover that nothing can eject does not stop the install. Any refusal is tried again, not only "busy", since the words may be in the person's language. If all four fail on a busy image, the sentence says to restart the Mac.

**After.** The same `release`, by disk, where the old `detach` named the mount folder: once a volume is unmounted and its device is not ejected, that folder names nothing and every further try failed.

`eject` uses `diskutil eject` first, because macOS now calls `hdiutil detach` deprecated, then `hdiutil detach`. Force is for the fourth try alone; the volume is read-only, so nothing is lost. When `hdiutil info` does not answer, the mount folder is used as before. The text of `hdiutil info` is read, not `-plist`, as the property list would need a parser the engine does not have; the lines read are `image-path` and the ones that start with `/dev/disk`.

The managed package's macOS script does the same in shell: release, open, release and open once more, and it takes its mount folder away.

Run on Linux through `dmg`, 0.91.1 beside this version, with stand-ins for `hdiutil`, `diskutil` and `ditto` that refuse an attached image: a clean install, a leftover with and without a volume, one that goes only by force, one that never goes, busy twice, busy always, half an attach, a detach that needs force, no answer from `hdiutil info`, a copy that fails, another app's image attached. The script in `dash` the same way. Type-checked for macOS and Windows. Not run on a Mac.

## after v0.90.0 · the FormBench scores from formai.tools, kept and built in {#benchmarks}
- refers-to: src/benchmarks.rs · src/site.rs :: `Asked`, `ask_site`, `now` (now visible in the crate) · src/links.rs :: `PREFIXES` · data/scores.json · tests/benchmarks.rs · ../setup/scores.py · ../frontend/HASHOUT_LOG.md#benchmarks
- kind: feature
- logged: after v0.90.0 · 2026-12-29 EST

formai.tools publishes one file, `/benchmarks/data/scores.json` (`formai-scores`, version 1): each app's graded version, Parity and Beyond with counts and ranks, up to two earlier graded versions and the rivals. `benchmarks(root, ask, again)` gives the window, the command line and the MCP server the same view. It goes through `ask_site` like the rest of what formai.tools answers, so it has the same time limits, the same 256 KB limit, no redirect to a plain http address, the mirror formai.studio when formai.tools does not answer, and `FORMPORTAL_SITE` (`off` asks nothing). The file is about 51 KB today and its contract says under 200 KB.

**When it asks.** Never on its own at start. `ask` is given when the person opens Benchmarks or an app's Benchmark tab, and then the site is asked at most once in six hours; `again` (Check again) always asks. After a failure the next `ask` waits a minute. The request carries nothing but the address.

**What is kept.** The last good answer goes to `catalog/scores.json` in FormPortal's folder, written beside and renamed over. `data/scores.json` is built in, so the page is never empty. Whichever of the two has the newer release is shown, and for the same release the later built: an answer older than the built-in file never takes its place.

**All or nothing.** `parse` refuses the whole file when one entry is out of shape: an id that is no id, a control character in a name, a page that is not under formai.tools/benchmarks, a percent outside 0 to 100, a rank past the number ranked, counts above the total, a date that is no date, the same app twice. Dropping one entry would have shown "Not graded yet" for an app that is graded, which is worse than yesterday's scores with a line that says so. Unknown extra fields are left alone, so the site can add some. A kept file is read through the same `parse`.

`state` says how the last question went: `kept` (not asked), `current`, `unreachable`, `unreadable` (an answer that is not the file, also a 404) or `off`. The site's `formportal` is this catalogue's `formai` and is renamed on the way in.

The scores are not signed. They decide nothing: no install, no address other than the page under formai.tools/benchmarks, which `links.rs` now lets the window open.

Tests: the built-in file is whole and its pages may open; the contract's shape is read; seventeen spoiled files are refused; asked only when told, kept, and used when the site gives a web page, nothing, or is turned off; an older answer never wins.

## v0.90.0 · Windows: an install or update never ends an app that is open {#windows-open-apps}
- refers-to: src/portal.rs :: `setup_would_end`, `setup_may_run`, `install_with_stepped`, `apply_updates` · src/launch.rs :: `ended_by_setup`, `held_open`, `SETUP_ENDS` · src/process.rs :: `everything`, `tasklist` · ../src-tauri/HASHOUT_LOG.md#closes-first · ../frontend/HASHOUT_LOG.md#update-waits · supersedes #open-apps for Windows
- kind: fix (decided: say so and wait for the person to close it)
- logged: v0.90.0 · 2026-12-25 EST

#open-apps says an update never touches the copy that is open, because each version has its own folder. That holds where FormPortal unpacks the file itself. On Windows most apps come as their own setup program, which FormPortal runs silently, and a silent Tauri setup ends the app's window program by name, and the app's own hook ends its engine by name, before it copies a file. The folder it installs into does not matter to it, so an app was closed with its unsaved work by an update, by a beta installed beside it, or by the first install through FormPortal when a copy set up by hand was open.

`setup_would_end` lists what such a setup would end: every process that runs from the app's folder, whatever the channel, and every one whose name is the app's own, with nothing or one of `SETUP_ENDS` behind it (`formcut.exe`, `formcut-engine.exe`, `form-md-desktop.exe`), wherever it runs. The names are the ones in the family's Tauri configurations and installer hooks. The path list comes from PowerShell as before; `tasklist` is asked too, since a process can have a name and no readable path there. When both say nothing at all, the install is refused: not being able to look is not the same as nothing open. `install_with_stepped` checks before the download, so nobody waits for one in vain, and again just before the setup starts, since an app can be opened meanwhile; the download is kept for the next try. MSI files are held to the same rule, though the way FormPortal unpacks them should end nothing: no build here has shown that.

An engine with no window counts too, because an agent may be working through it. The sentence then says what still runs and what to do, as nobody can close a window that is not there. FormPortal ends nothing itself on this path.

The automatic pass puts such an app on the "Update when I close it" list instead of failing, whatever "Only apps that are not open" says, and `install_with_stepped` takes an app off that list once it is installed; before, an app put off and then updated by hand stayed on it, and its next version installed itself even with automatic updates off. The window, an install and the automatic pass can now change that list at the same moment, so `set_later` takes the `later` turn; an app that cannot be put on it, one removed meanwhile for instance, is reported and the pass goes on with the next.

macOS, Linux and zip files on Windows are as before: the open copy keeps running from its own folder. Left open: the moment between the second look and the setup's own look.

Run on Linux: the name rule over eight apps' real program names and some that only look alike, the sentences, the `tasklist` reader; the engine's tests. `process.rs` type-checks for Windows. Not run on Windows.

## v0.90.0 · a terminal in an app's folder is not the app {#sitting-in-folder}
- refers-to: src/process.rs :: `all` (Linux), `opened_by_portal` · supersedes the working-folder rule of #open-apps
- kind: fix
- logged: v0.90.0 · 2026-12-25 EST

On Linux every process whose working folder lies in an app's folder counted as the app, so a terminal left there, or anything started from it, stopped Remove and moving the apps with "close it first" and the number of the wrong process. The working folder is there for a reason, though: an app that starts through a script and hands over to another program, a Flatpak for one, shows its folder nowhere else, and leaving it out would let Remove delete an app that is open. So it still counts when the process was opened by FormPortal, which gives every app it opens `FORMAI_GRAPHICS`; a terminal has none. A folder as the second word of a command line no longer counts either, since that is a file manager showing it; a file there still does, for a program that runs through an interpreter.

Run on Linux with real processes: a terminal in the folder, a program FormPortal opened there, the app's own program, its script, and a program given the folder.

## v0.90.0 · Disconnect takes the whole entry out of Codex and Grok, Connect keeps what the person set for it {#toml-subtables}
- refers-to: src/agents.rs :: `toml_table`, `toml_section`, `toml_subtables`, `toml_without`, `take`, `put`, `settings_text`, `json_file_put`
- kind: fix
- logged: v0.90.0 · 2026-12-25 EST

An entry ended at the next line that starts with `[`, so `[mcp_servers.formportal.tools.install]` stayed after a Disconnect. In TOML that line alone makes a server named formportal with no command, which Codex then cannot start. `take` now removes the entry and every table under it, wherever they stand in the file, `[[...]]` ones too. `toml_table` reads a header the way TOML allows it, so `[mcp_servers."formportal"]` or one with a comment behind it is found and is not written a second time.

`put` still replaces only the entry's own table. The tables under it hold the person's own choices, such as which tool may run without asking, and `repoint_own` writes the entry by itself when FormPortal has moved. The one exception is a table `env` when FormPortal writes an `env` line, because both together are not valid TOML.

A settings file that is there and cannot be read was taken for an empty one and written anew. It is now left as it is, with a sentence that says why; this goes for the JSON files of Cursor and Antigravity as well.

Run on Linux: seven files through these functions with each result read back by a TOML parser, and connect, disconnect and an unreadable file through the command line.

## v0.90.0 · a GitHub release is offered once the size of every file in it is known {#release-sizes}
- refers-to: src/releases.rs :: `size_of`, `assemble`, `sound`
- kind: fix
- logged: v0.90.0 · 2026-12-25 EST

`size_of` gave 0 for "could not find out", and nothing after it told that from a real size: the app's page said 0 MB, the bar stood at 0 per cent and a download that was cut off began again from nothing. It now gives no size at all, and also takes the length of a host that ignores the range and sends the whole file. When one file's size is not known, `assemble` counts the release as not reached: the release found before, or the catalogue's own, stays on offer and FormPortal asks again after a minute. Leaving out only the file, as formcompiler does, was decided against here: a release is kept until its tag changes, so one missed answer would leave this computer without its file for good. `sound` no longer takes a kept release with a size of 0, so one written by an earlier FormPortal is read again.

Run on Linux against a local server that hides the size of one file, gives it only to a plain GET, and with a kept list holding zeros.

## v0.90.0 · a disk image is let go for certain, and each install mounts its own {#dmg-detach}
- refers-to: src/installers.rs :: `dmg`, `detach`, `mount_point`, `DETACH_ATTEMPTS` · src/deploy.rs :: `unix_script`
- kind: fix
- logged: v0.90.0 · 2026-12-25 EST

`hdiutil detach` answers "Resource busy" when Spotlight or a Finder window is on the volume right after the copy. The answer was thrown away and the volume stayed, on a mount point named after the version, so the next install of that version could not mount there and failed every time until the Mac was restarted. `detach` now tries three times, a second apart, then once with `-force`, which loses nothing on a read-only volume that has been copied. Each install mounts on a new folder of its own in the person's temporary folder, so a volume that still will not go blocks no install, and no Remove or Move either, since it no longer sits inside the app's folder. A volume an earlier FormPortal left on the old mount point is let go before the install. Folders are taken away with `remove_dir`, which leaves anything that is not empty. The install itself counts as soon as the files are copied, as before. The managed package's macOS script gets the same second try.

Run on Linux through `dmg` with stand-ins for `hdiutil` and `ditto`: a detach that fails never, twice and always, the next install of the same version, and a volume left by the old name. `installers.rs` type-checks for macOS and Windows. Not run on a Mac.

## v0.90.0 · versions are kept and put back only inside the projects folders {#tracked-paths}
- refers-to: src/files.rs :: `check_tracked`, used by `save_version` and `revert_file`
- kind: security
- logged: v0.90.0 · 2026-12-25 EST

What is kept or put back is always a file inside a listed folder. `check_tracked` looks at every part after the folder: each must be a plain name and none may be a link, which is what the scan lists, since `walk` follows no link either. The walk over the parts was taken over `canonicalize` on both sides, because it also answers for a project that was deleted (Go back to this brings it back) and on Windows drives where `canonicalize` fails. The history key stays the path as given, so every version kept before is still found. A listed folder that is itself a link still works, since only what comes after it is looked at.

## v0.90.0 · no version of a project is kept while the project is being written {#whole-versions}
- refers-to: src/files.rs :: `settled`, `SETTLE_SECS`, `scan_files`, `keep_saved`, `keep_version`, `revert_file` · completes #saves
- kind: fix
- logged: v0.90.0 · 2026-12-25 EST

The two-second rule of #saves lived in `keep_saved` only. `scan_files` (opening Files, a search in it, the `files` tool and command) kept whatever was on the disk, so a project caught in the middle of a save became a version cut short, with a hash that matched its own cut-short bytes. `settled` is now the one test, and both use it. It reads the file's time again just before the copy, because a scan of many projects can reach a file long after it listed it.

`keep_version` also copies into a `.tmp` and keeps it only when the project has the same size and time as before and the copy has the hash that was taken, so a save that starts during the copy leaves no version behind, whoever asked for one. The next pass keeps the finished file. `revert_file` writes the list with the "before going back" version before it replaces the project, since keeping the last version can now be refused.

A file dated in the future gets no version until its date has passed or it is saved again; `keep_saved` always worked that way.

## v0.90.0 · a mirror's address is https, and is checked before the mirror is written {#mirror-https}
- refers-to: src/mirror.rs :: `mirror` · src/deploy.rs :: `package` · src/download.rs :: `check_url` · ../.docs/wiki/Organisations.md
- kind: fix
- logged: v0.90.0 · 2026-12-25 EST

`mirror --base-url` took an http address "on an internal network", wrote and signed the whole mirror, and every computer then refused it, because `check_url` fetches http only from the computer itself. `mirror` now asks `check_url` about the address first, and `org-package` refuses a policy whose `catalog` is such an address. http on localhost still works for a trial. `check_url` is unchanged: it is what keeps a redirect from dropping a download to http. An `allow_http_catalog` field in the policy was the other way; nothing asks for it yet.

The downloader trusts the certificate authorities compiled in with ureq (`webpki-roots`), not the ones added to a computer, so an internal server needs a certificate from a public authority. The wiki says so now. Reading the system's own list would take ureq's `native-certs` feature, a new dependency.

## v0.90.0 · Remove and Go back are not undone by a download that was running {#overtaken}
- refers-to: src/portal.rs :: `overtaken`, `install_with_stepped` · src/repair.rs :: `repair` (forgetting a record, "previous") · completes #take-turns
- kind: fix
- logged: v0.90.0 · 2026-12-25 EST

An install holds its app's turn from before the download, but `installed.lock` only from after it, so Remove and Go back ran while the bytes were arriving, said they were done, and the install then put the app or the newer version back.

The install now reads the record again once it holds `installed.lock`. When the version it started from is no longer the current one, someone changed it meanwhile: the download is deleted, nothing is unpacked, and the answer is "<app> was removed while version X was being downloaded" (or "was changed to Y"). The same is asked after waiting for a turn: when the app was removed, or went back to an older version, since the install was asked for, it does not start. `apply_updates` reports it as that app's outcome, so the window takes its progress bar away.

Repair forgets a record only after taking the app's turn and finding it still broken, so it cannot look like a Remove to a reinstall that is under way, and forgets an earlier version only when its folder is still gone.

Decided against: Remove and Go back waiting for the turn. They would stand still for as long as the download takes, and Go back would then go back from the version that had just landed, to the one the person wanted to leave. Moving needs nothing: an install works out its folder after the download, from the record, so an update that lands after a move goes to the new folder (run).

Run on Linux with a throwaway program and a server that stops for three seconds in the middle, before and after: Remove (before: installed again; now it stays removed, and installing it again afterwards works), Go back (before: the newer version came back; now the older one stays), both kinds of move. Not run: Windows, macOS, the window itself.

## v0.90.0 · a version is moved aside, not deleted, before its replacement goes in {#swap-aside}
- refers-to: src/portal.rs :: `set_aside`, `settle_swap`, `swap_in`, `install_with_stepped`, `move_tree`, `sweep` · src/repair.rs :: `repair` ("missing")
- kind: fix
- logged: v0.90.0 · 2026-12-25 EST

Installing the version that is already there (Versions, or Repair on a broken app) deleted its folder and then renamed the new one into place. Deleting a folder is not one step: one file that another program holds open on Windows, or that may not be changed, stopped it half way, and the app was left without part of its files while the record still called it installed.

`swap_in` renames the folder to `<version>.replaced.tmp` and the staging folder into its place; when the second rename fails, the first is undone. On Windows a rename of a folder with an open file in it fails at once, so nothing is lost there either. The error says which folder, and the files record is put back as it was. The sweep deletes the old folder after `installed.json` is saved. `settle_swap` runs before the next install of that version, and in Repair for a missing folder: a computer that stopped between the two renames gets the old folder back, and an old one that could not be deleted is cleared or renamed out of the way. The old folder goes back only while a record names that version. Without one it is a leftover, perhaps half deleted, and putting it back made the next install of that version stop with "already holds files that FormPortal did not put there".

An extension installed again took the same road (`src/extensions.rs` :: `place_package`) and now goes in through `swap_in` as well.

Two more places had the same order. An update deleted the version before the previous one before it saved the record, so one that could not be deleted stopped every later update with the new version on disk and no record of it; the sweep does that now, after the record. `move_tree`, when a rename is not possible (another drive, or an open file on Windows), copied and then deleted the original, and a delete that failed half way left the record on the damaged original; the original is now renamed first, and when that fails the copy is removed and the app stays where it was. What cannot be deleted after a finished move stays behind as `<channel>.moved.tmp`.

Run on Linux with a throwaway program as an ordinary user, before and after, with a folder in the version that may not be changed: reinstalling (before: refused with part of the app gone; now installed), a version folder that cannot be renamed (now refused, the app still opens), an update with an undeletable earlier version, a move to another file system, and a swap cut in half and repaired. Not run: Windows, macOS.

## v0.90.0 · Repair, an update and Remove delete only what FormPortal put there {#own-folders-only}
- refers-to: src/agents.rs :: `placed_by_portal`, `recorded_by_portal` · src/portal.rs :: `real`, `recorded_paths`, `placed`, `drop_records`, `drop_if_empty`, `install_with_stepped`, `sweep`, `uninstall` · src/repair.rs :: `repair` (the walk, `known`, "leftover" and "staging") · completes #apps-folder and #root-move-keep
- kind: fix
- logged: v0.90.0 · 2026-12-25 EST

The apps folder may be any folder the person chooses (#apps-folder), so it can hold their own work. Repair still judged by place alone: every folder three levels down that no record named was a leftover, and `--fix` deleted it. The sweep after an install, and Remove, took every folder in `<product>/<channel>` the same way.

A folder is FormPortal's when a record in `installed.json` names it, when its `<version>.files.json` beside it names the same product, channel and version, or when it is a `<version>.tmp` whose name starts with a digit. `placed` lists those, and the sweep and Remove delete only them; Remove then takes the channel folder away when it is empty (a lone `.DS_Store` counts as empty). Repair looks only in `stable`, `beta` and `nightly`, asks the same question, and takes a `.tmp` only under a product a record or the catalogue names. An empty `<version>.mount`, which an earlier FormPortal could leave on a Mac, goes with the sweep and Remove, so it does not stop a later move into that folder. A version from before v0.53.0 that no record names has no `files.json` and now stays on disk. An install whose version folder already holds something else is refused before anything is unpacked. Moving to a folder that holds other things stays allowed: a drive with other programs on it is a normal choice, and nothing there is touched any more.

**The same version under two names.** #root-move-keep counted both the recorded path and `<root>/apps/<product>/<channel>/<version>` as known. #apps-folder then changed the second one to the parent of the recorded path, so on a Mac that had installed apps before v0.58.0 (records under `dev.formai.portal`, the folder reached as `studio.formai.portal`) Repair offered every working install for deletion again. Both sides are now compared as canonical paths, in Repair and in the sweep.

Repair deletes while it holds `installed.lock`, and reads the records and the running programs again first, since reinstalling a broken app earlier in the same run can take minutes.

Run on Linux with a throwaway program, before and after: an apps folder with the person's own `Clients/Acme contract/drafts`, `demo/stable/My project` and `demo/beta/clip-old` in it (before: all three gone after two installs and a Repair; now all three stay through installs, Repair and Remove), a data root reached through a link (before: both installed versions deleted; now only the real leftover and the unfinished install). Not run: Windows, macOS.

## v0.89.2 · one update of an app at a time, and a fault that passes is tried again before anyone sees it {#take-turns}
- refers-to: src/state.rs :: `turn`, `TURNS_DIR` · src/download.rs :: `patiently`, `RETRIES`, `RETRY_PAUSE`, `failed`, `cut_off`, `fetcher`, `download_stepped`, `fetch_checked` · src/error.rs :: `CoreError::Unreached`, `CoreError::may_pass` · src/portal.rs :: `fetch_catalog`, `catalog_patient`, `read_catalog`, `recheck_kept`, `catalog_kept`, `install_with_stepped`, `apply_updates` · src/fonts.rs :: `install_font` · src/media.rs :: `save_media` · src/extensions.rs :: `install_extension` · ../src-tauri/HASHOUT_LOG.md#catalog-patient · ../frontend/HASHOUT_LOG.md#update-all-live
- kind: fix (tester report 2026-12-24 3:18 PM EST, Linux, FormPortal 0.89.1: some updates fail with "does not match the catalogue: expected SHA-256 ..., found ..." or "a file could not be read or written: No such file or directory (os error 2)", the rest go through, and the same app updates when tried again)
- logged: v0.89.2 · 2026-12-24 EST

The catalogue and the server were right: the expected SHA-256 in all three reports (FormDesign 0.99.1, FormWav 2.49.1, FormLedger 0.20.1) is the published one. FormPortal spoiled the file itself. At start `auto_update` goes through every app with an update, and the window can be used meanwhile, so Update all, Update on one app, the five-minute check for updates put off, a second Reload and the command line could each start the same app's update beside it. All of them wrote to one `downloads/<file>.part`. The second one found a part file, asked the server for the rest and appended it while the first went on writing, so the file held both: the first to finish found a wrong hash and deleted the part, and the other then opened a file that was gone. That is the pair of messages, and trying again works because by then only one is running.

**Taking turns.** `state::turn(root, what)` is a lock file per name under `turns/`, held the way `hold` holds `installed.lock`, so it works between threads and between processes. An install takes `app-<product>` before it downloads and keeps it to the end. One that had to wait looks at the record again: when the other install has just placed the same version and SHA-256, it returns that install and downloads nothing. Only a record that changed while it waited counts, so Repair and installing the same version again on purpose still do the work. `apply_updates` reads the record again before each app and leaves out one that is up to date by now or was removed, since its list is made once at the start. Fonts, stock and extension packages share the downloader and the folder, so they take a turn by file name.

**The kept catalogue.** `apps.json` and `apps.json.sig` were two plain writes, and the check at the start of every install reads both. A read between the two writes said the signature does not match. Writers and readers of the pair now take the `catalog` turn.

**Trying again.** `patiently` runs its work, and after a fault that may pass waits 3 seconds and runs it again, up to three times, saying nothing. The error of the fourth try is the one that is shown, in the words it always had. `may_pass`: no answer, a connection that dropped or went quiet, 408, 425, 429 and 5xx (`Unreached`, new, shown with the same sentence as `Http`), a wrong hash, a web page or a wrong size instead of the file, a catalogue signature that does not match, and a file that is not there. Not these: 404 and 410, other 4xx answers, a full disk or a folder that cannot be written, a policy, an archive that does not unpack. After a dropped connection the next try resumes the part file; after a wrong hash it starts the file from nothing, which also clears a spoiled part an older FormPortal left behind.

**The catalogue.** A signature file that could not be fetched counted as "it is not signed"; now that is a fault that may pass, and only a definite answer such as 404 means unsigned. A body and signature from two different publishes, seconds apart, are read again. When the store cannot be reached and a kept copy is there, the kept copy is used at once, as before, except when the window loads the catalogue at start or on Reload (`catalog_patient`): the kept copy is on the screen by then, so that one tries again behind it.

**Downloads that stand still.** The file downloader had no time limit, so a connection that went quiet waited for ever, and now a second install would wait with it. It gives up connecting after 10 seconds and reading after 30 seconds of silence. A read limit has a side effect on Linux: a signal, such as a helper program ending, can interrupt the read (`Interrupted`), which is read again at once and is not a fault.

Run on Linux with throwaway programs against this crate and local servers. Seven apps, auto-update and Update all together: 0.89.1 gave both messages word for word and left three apps on the old version; now all seven are updated with seven downloads. Two processes installing one app: both failed before, both succeed now with one download. A server that sends a wrong byte once or three times, answers 503 twice, drops the connection twice, or goes silent in the middle: installed, no message. One that keeps doing it: the usual sentence after 9 seconds. The signature five seconds behind the catalogue: read. A catalogue whose signature stays wrong: refused, as before. Not run: Windows, macOS, and the window itself.

Decided against: a unique part file per download (two full downloads of the same file, and no resume); one lock for all downloads (a long one would hold up every other app); trying again after a 404 (it is an answer); a line in the window while it tries again (the owner asked for silence).

## v0.89.2 · after FormPortal updates itself, what it starts does not load the old AppImage's libraries {#appimage-nested}
- refers-to: src/launch.rs :: `outside`, `outside_changes`, `APPIMAGE_MOUNTS`, `APPIMAGE_LIBRARIES` · completes #deb-unpack, #appimage-environment and #appimage-theme
- kind: fix (tester report 2026-12-24, Linux: updating FormCut says "the archive could not be unpacked: dpkg-deb could not unpack the deb package: dpkg-deb: /tmp/.mount_formpogmKoff/usr/lib/liblzma.so.5: version `XZ_5.4' not found (required by dpkg-deb)", and removing the folder does not help)
- logged: v0.89.2 · 2026-12-24 EST

This is the message #deb-unpack fixed in 0.78.1, and that fix holds for a FormPortal opened by hand. It does not hold after Install and restart. The running AppImage starts the new one as its child, so the new one's start script puts its own folders in front of the old ones: `LD_LIBRARY_PATH` then names `/tmp/.mount_formpo(new)` and `/tmp/.mount_formpo(old)`. `outside` took out only what points into `APPDIR`, the new one. The old one is still mounted, because its runtime keeps it for as long as a child holds the pipe it passed on, so `dpkg-deb` found the old copy's `liblzma.so.5`, which ends at `XZ_5.2`. It stayed that way until FormPortal was closed and opened by hand. FormCut is the one app that shows it, since it is the one whose Linux file FormPortal unpacks with a system tool; the others are plain AppImages. An app installed from a deb or rpm and opened from such a FormPortal got the old libraries too.

`outside_changes` now takes out every entry inside any AppImage: the running one's folder, as before, and any path with `/.mount_` (where the AppImage runtime mounts) or `/appimage_extracted_` (where it unpacks without FUSE) in it. That also covers a `TMPDIR` that is a link, where `APPDIR` and the start script write the same folder two ways, and a FormPortal from the deb or rpm that was itself opened by some other AppImage and has no `APPDIR`: then `LD_LIBRARY_PATH` naming such a folder is the sign. With no AppImage in the environment it still changes nothing.

Run on Linux with a real AppImage, made of the released 0.89.1 one's runtime, start scripts and libraries with a script in place of the program, and the released formcut-2.38.1-linux-x64.deb. Opened by hand, 0.89.1's code unpacks the package. Started again by itself the way the updater does it (start the AppImage file, then exit), two mounts are there, and 0.89.1's code gives the tester's message word for word, naming the older one; this code unpacks the package in both. FormCut 2.38.1 also installed through `install_from` in the second environment, its program was found, and a program started from there inherits no variable that points into an AppImage. FormCut's package and formcompiler are unchanged; neither was at fault. Not run: an Arch machine, the update from inside FormPortal's window, FormCut's window.

## v0.89.0 · the launch line from the catalogue, AppImages opened to reach the program inside, and a check of an app's MCP server {#mcp-launch}
- refers-to: src/lib.rs :: `McpLaunch`, `launch_line`, `ProductAgents::mcp_launch` · src/agents.rs :: `plain_binary`, `start_line`, `Surface::inside`, `kept_product`, `newer_release`, `mcp_command`, `run_app_mcp`, `agent_surface` · src/appimage.rs (new) :: `Mount::open`, `is_one`, `KEEPER` · src/mcp_check.rs (new) :: `McpCheck`, `Portal::check_app_mcp`, `Trouble` · ../catalog/schema/apps.schema.json
- kind: feature
- logged: v0.89.0 · 2026-12-21 EST

Many published releases say in form-app.json that they have an MCP server and name no program, so no agent could start them. formcompiler's registry knows the line, and the catalogue may now carry it as `products[].agents.mcp_launch` (`binary` or `command`, and `args`). `agent_surface` takes it only when the installed form-app.json names nothing, only from the catalogue kept on disk after its signature was checked, with no network, and through the same `start_line` checks as form-app.json's own line (a plain program name, inside the install). `launch_line` reads the field leniently: a shape FormPortal does not know is no line, never a catalogue that fails to load. The arguments are the installed release's older spelling (`mcp`, `--mcp`) where the registry says so.

AppImages. The file found for the app is the AppImage, and its name is not the program's, so starting it opened the window. On Linux `mcp_command` runs the image with `--appimage-mount`, reads the folder from the first line, finds the program inside with the same ranking, and runs it there with `APPIMAGE` and `APPDIR` set. `KEEPER` is a small `sh` program in its own process group: it holds the mount until FormPortal's end of a pipe closes, which happens however FormPortal ends, and until nothing runs from the mount. Where the image cannot be mounted (no FUSE), it is started as before: `KEEPER` lets go of its own output once the image runs, so an image that ends at once is noticed at once, and one that says nothing gets 15 seconds.

`check_app_mcp` starts the same command agents get, asks `initialize` and `tools/list` with one 20 second limit, and answers in plain words. The sentence for a release that names no program says which release does when the catalogue has a newer one.

## v0.89.0 · keys in FormPortal's own file are sealed {#keys-sealed}
- refers-to: src/sealed.rs (new) · src/keys.rs :: `seal_plain`, `file_read`, `file_write`, `list` · Cargo.toml :: `aes-gcm` (Apache-2.0 or MIT)
- kind: security
- logged: v0.89.0 · 2026-12-21 EST

Where the system has no keychain, keys were kept as plain text in a file only the user can read. They are now sealed with AES-256-GCM (`fps1:`), with the key in `.store-key` (mode 0600) in the same folder, the family's scheme from FormVis. A plain value from an earlier version is sealed the first time keys are read or listed. The key sits beside the file, so this protects a copied or synced file, not an account someone else is already using.

## after v0.86.1 · the built-in schedule: FormBench on 21 December, FormField.io on 23 December {#schedule-21-23-december}
- refers-to: ../catalog/schedule.json :: `releases` (Group 11, Group 12) · src/site.rs :: `SCHEDULE`, `launch_done` · ../cli/src/ops.rs :: `SCHEDULE` · ../frontend/HASHOUT_LOG.md#buffering-star
- kind: change, data only
- logged: after v0.86.1 · 2026-12-19 EST

The owner's dates: FormBench opens at 11:59 PM Eastern on 21 December and FormField.io at 11:59 PM Eastern on 23 December. Group 11 held both at 11:59 PM Eastern on 17 December; it now holds `formbench` at 2026-12-22T04:59:00Z, and a new Group 12 holds the name FormField.io with an empty `apps` at 2026-12-24T04:59:00Z, since the registry has no row for it. The file is compiled into the engine and the command line with `include_str!`, so no source line changed. `launch_done` walks each group's `apps` only, so Group 12 asks nothing of the catalogue and the launch is still done only once FormBench is live, as before. formai_dev's schedule is the source of this file; the owner is bringing it to the same two times, and this copy is to be checked against it when that repository is shared.

## after v0.86.0 · a release whose form-app.json still says formslide installs as formdeck {#legacy-manifest-id}
- refers-to: src/agents.rs :: `fetch_app_file` · src/renamed.rs :: `current` · #formdeck-id
- kind: fix (owner report 2026-12-18 21:24 EST, macOS: Update FormDeck 0.50.0 to 0.51.0 failed at "Unpack into a staging folder" with "form-app.json describes formslide 0.51.0, not formdeck 0.51.0")
- logged: after v0.86.0 · 2026-12-18 EST

0.86.0 renamed the product, and formcompiler v0.35.3 now lists FormDeck as `formdeck`, but FormDeck releases up to 0.51.0 were published with `"id": "formslide"` in their form-app.json. `fetch_app_file` checks that the downloaded form-app.json is for the product and version being installed, compared the id as written, and refused every published FormDeck release. Both ids now go through `renamed::current` before the comparison, so a legacy id and its new name count as the same app; any other id, and any other version, is still refused.

Reproduced with the real 0.51.0 files: the live catalogue (product `formdeck`), the real form-app.json (`formslide`) and the Linux x64 AppImage served from a loopback mirror, through `install_from_stepped`. Before: "form-app.json describes formslide 0.51.0, not formdeck 0.51.0" after the SHA-256 step, as in the report. After: unpacked, placed, installed at `apps/formdeck/stable/0.51.0`.

## after v0.85.1 · FormDeck's product id is formdeck; installs, settings and shortcuts under formslide move over {#formdeck-id}
- refers-to: src/renamed.rs (new) :: `RENAMED`, `current`, `catalogue`, `Portal::migrate_renamed` · src/lib.rs :: `Catalog::from_json` · src/portal.rs :: `Portal::new` · src/extensions.rs :: `catalogue_id` · src/site.rs :: `ALIAS` · ../catalog/products.json, ../catalog/fixtures/apps.json · tests/windows_launch.rs :: `APPS` · supersedes the note in #catalog that kept `formslide` because installs are recorded under it
- kind: fix (owner, 2026-12-18: "the name should be formdeck not the legacy formslide")
- logged: after v0.85.1 · 2026-12-18 EST

FormDeck's id in FormPortal is now `formdeck`, the name its repository, its releases, its extension contract id and its icon already use. `formslide` stays only as a legacy name in `RENAMED`. The signed catalogue may still say `formslide`: `Catalog::from_json` runs `renamed::catalogue` after `packages::fold`, which renames such a product, or drops it when the catalogue lists `formdeck` too. The signature is checked on the bytes before parsing, so this changes nothing about trust.

`Portal::new` runs `migrate_renamed`, which returns at once unless something still says `formslide`: an install (or a `formdeck` install whose folder is still `apps/formslide`), a `per_app`, `app_folders` or `quiet` entry in preferences, or a `later.json` key. It takes the install lock with `try_lock` and skips this start if another process holds it, so it never waits. Each install is relabelled `formdeck`. Its product folder `apps/formslide` is renamed to `apps/formdeck` when nothing runs from it and no `formdeck` folder exists, and the current and previous paths and files records follow (each `*.files.json` gets the new `product`). If a program is running from the folder, the install keeps its paths and the move is tried again at the next start. Preference keys and later keys are renamed, and the old shortcut is replaced with one for `formdeck` after the lock is released. The CLI's `product` maps an old id typed by hand (`renamed::current`).

`catalogue_id` and the site `ALIAS` no longer map formdeck, since the catalogue id and the contract id are the same now. Checked in scratch data roots with the real 0.51.0 Windows zip: the old build said "anything to open in ...formslide... is not installed", this build moved the install to `apps/formdeck`, relabelled `later.json`, preferences and the files record, and `open formdeck` and `open formslide` both opened `FormDeck/FormDeck.exe`. With a program running from the old folder, the install was relabelled, the folder stayed, and the next start moved it.

## after v0.85.1 · an app whose program sits in its own folder beside form-app.json opens again {#launch-beside-manifest}
- refers-to: src/portal.rs :: `find_target`, `deep_find`
- kind: fix (owner report 2026-12-18: FormDeck 0.51.0 installed on Windows, Open said "anything to open in ...\apps\formslide\stable\0.51.0 is not installed")
- logged: after v0.85.1 · 2026-12-18 EST

On Windows FormPortal takes the first Windows file in a release's SHA256SUMS.txt, which for FormDeck 0.51.0 is `formdeck-0.51.0-windows-x64-portable.zip`. It unpacks to one folder, `FormDeck/` (`FormDeck.exe`, `formdeck-engine.exe`, the licence files), and the install then writes the release's `form-app.json` beside that folder. `find_target` only went into a lone folder when it was the only entry, so with `form-app.json` beside it, it read the top level, found no program, and left the search to `deep_find`. `deep_find` matched programs by the product id alone, and `formslide` is in neither program's name, so it found nothing and the window showed the NotInstalled sentence. Reproduced with the real 0.51.0 zip and form-app.json in a scratch data root: `open formslide` gave the same sentence word for word.

`find_target` now leaves out a `form-app.json` file when it counts the entries, so the lone app folder is entered as before and `windows_target` picks the window program in it (the engine is a helper). `deep_find` also matches the names the release's own `form-app.json` gives (`app` and `name`, through `launch::aliases`), so a program named for the app is found even when the product id differs. The order is unchanged: an exact name first, then a name that contains one.

## after v0.84.1 · a language model provider of your choice, and the agent list of the Form family {#providers}
- refers-to: src/providers.rs (new) :: `PRESETS`, `Provider`, `Providers` (`normalised`, `check`, `get`, `current`), `Assistant`, `key_set`, `key_clear`, `key_views`, `models`, `wire`, `Conversation` (`new`, `step`, `answer`), `ollama_answers` · src/prefs.rs :: `Preferences::providers`, `Preferences::assistant` · src/portal.rs :: `set_preferences` · src/keys.rs :: `clean` (now `pub(crate)`) · src/assistant.rs :: `AgentCli::hint`, `AGENTS`, `NONE_FOUND`, `opencode_plan`, `ask_agent` · src/programs.rs :: `INSTALL_LINES` · data/agent-clients.json and src/agents.rs :: Grok's label · ../cli/src/ops.rs :: `ask_provider` · ../cli/src/mcp.rs :: `provider_tools`, `call_read`
- kind: feature (sprint contracts C2 and C3)
- logged: after v0.84.1 · 2026-12-15 EST

Contract C2 stores the provider setting in the app's own settings store under `providers`, with `assistant.enabled` false by default; here that is `preferences.json`. `Providers::default()` holds the nine presets in the contract's order with OpenCode active and no model. `normalised` keeps the presets' names and addresses fixed (Ollama's and LM Studio's address stays editable), drops unknown or repeated ids, adds any preset missing from an older file, and rewrites every `key_ref` as `provider:<id>`. `check` refuses an address that is not https, except http for Ollama, LM Studio and a custom provider (another computer on the network). `set_preferences` keeps both fields as stored, so the window's general preferences never overwrite them; only `model_providers_set` writes them.

Keys go through the same store as the stock keys (`keys::put`, `fetch`, `forget`, `summary`): the system keychain under the service "FormPortal model providers", account `provider:<id>`, or, without a keychain, FormPortal's private keys file. A key is sent only to the chosen provider's own address, and `request` refuses to send one over plain http to anything but this computer.

`models` asks `GET <base>/models` and reads `data[].id` (Google's `models/` prefix removed). A model entry counts as Anthropic-compatible when it says so: OpenCode Zen's list gives `recommended_api: "messages"` and an `api.messages` object for those models, and other lists may name anthropic in `owned_by`. `wire` follows the contract: Anthropic uses the Messages API; OpenCode Zen sends `gpt-` models to `/responses`, Anthropic-compatible ones to `/messages` and the rest to `/chat/completions`; every other provider uses chat completions. Round 2 of the sprint moved the OpenCode preset to OpenCode's current addresses: it is labelled "OpenCode", its base is `https://opencode.ai/inference/openai/v1` (chat completions and `/responses`), its model list `https://opencode.ai/inference/v1/models` and its Anthropic-native models go to `https://opencode.ai/inference/anthropic/v1/messages` (`address` maps those two paths for that base only). Every address is on opencode.ai, so the key goes nowhere else. A stored `https://opencode.ai/zen/v1` is kept by `normalised` and still used with the old paths, since it still answers. OpenCode Go stays at `https://opencode.ai/zen/go/v1`.

`Conversation` speaks the three wire formats with tool calls: chat completions (`tools[].function`, `tool_calls`, `role: tool` replies), Responses (`function_call` items and `function_call_output`) and Messages (`tool_use` and `tool_result` blocks, `max_tokens` 2048, `anthropic-version` 2023-06-01). The CLI's `ask_provider` gives the model FormPortal's reading MCP tools as its command list (`provider_tools`, the tools marked `readOnlyHint`) and runs each call through `call_read`, which refuses anything else, for at most eight rounds. It refuses while the assistant is off. Checked here against a local OpenAI-compatible stub: the model called `installs`, got the result and answered. A live provider was not reached from this workspace (its proxy's certificate is not in the bundled roots).

Contract C3's entries for FormPortal's Ask your agent: Claude Code, Codex, OpenCode, Grok Build, Cursor and Antigravity as programs; Ollama when `ollama` is on the PATH or its address answers; and the chosen provider. Grok's label is "Grok Build" everywhere (the client table, `Client::label`, the assistant list); Grok Bot never appears. OpenCode is asked with `opencode run` in FormPortal's assistant folder, with an `opencode.json` there that adds FormPortal's reading server as a local MCP server and turns off writing, editing, shell and web tools; the file is removed after the answer. Each agent not found carries its install line (`hint`) from `INSTALL_LINES`, which gains OpenCode's and Ollama's.

## after v0.84.1 · a bad provider setting never resets the apps folder; an unreadable preferences file is reported {#prefs-lenient}
- refers-to: src/prefs.rs :: `lenient` (new), `lenient_list` (new), `Preferences::providers`, `Preferences::assistant` · src/providers.rs :: `Provider`, `Providers` (every field defaulted) · src/formportal_paths.rs :: `preferences_error_in` (new), `apps_folder_checked_in` (new), `apps_folder` (now a `Result`) · src/agents.rs :: `no_server` · follows #providers, #formportal-paths
- kind: fix (review of the sprint)
- logged: after v0.84.1 · 2026-12-15 EST

`Preferences::load` parses the whole file, so a `providers` or `assistant` value of the wrong shape would have failed it, and every caller that falls back to the defaults would then have used `[root]/apps` instead of the person's apps folder. Every field of `Provider` and `Providers` now has a default, and `providers` and `assistant` go through `lenient`: a value that does not fit becomes the default, and in `list` only the entries that do not fit are dropped (`lenient_list`). Checked by hand: `"providers": "oops"` with an `apps_folder` set keeps the folder and gives the default providers.

A `preferences.json` that exists but is not valid JSON is a different case: the apps folder chosen there cannot be known. `apps_folder(product)` (the contract's public function) now returns that as an error instead of answering `[root]/apps`, through `apps_folder_checked_in`; `preferences_error_in` names the file and the parse error. `app-mcp` puts that sentence in its answer when it finds nothing where the record says. FormPortal's own `Portal::apps_dir` keeps its behaviour, because its window already reports an unreadable preferences file when it loads Preferences.

## after v0.84.1 · Claude Code's entry is never lost on a failed rewrite; no entry points at a temporary copy on macOS {#own-repoint-safe}
- refers-to: src/agents.rs :: `put` (the Claude branch), `claude_entry` (new), `claude_add` (new), `temporary_place` (new), `repoint_own` · follows #own-repoint
- kind: fix (review of the sprint)
- logged: after v0.84.1 · 2026-12-15 EST

Claude Code changes an entry only by `mcp remove` and then `mcp add`, so an add that failed left no entry at all. `put` now reads the user-scope entry first (`claude_entry`: command, args and a `FORMPORTAL_ROOT` line), and when the new add fails it adds the earlier entry back. The error says which state the entry is in: put back as it was (naming its program), there was none before and there is none now, or it could not be put back either and Connect adds it. This covers Connect and the automatic rewrite alike. Checked by hand with a stand-in `claude` whose add fails for the new program: the earlier entry was added back and the message said so.

On macOS a FormPortal opened from a disk image, from Downloads under App Translocation, or from a temporary folder runs from a path that goes away (`/Volumes/...`, `.../AppTranslocation/...`, `/private/var/folders/...`, `/tmp`). `repoint_own` leaves the entry alone then, and the row says FormPortal runs from a temporary place and should be moved to Applications. A failed rewrite now reads the entry's state again, so the row shows what Claude Code actually holds.

## after v0.84.1 · FormPortal points its own agent entry back at the copy that is running, and says so {#own-repoint}
- refers-to: src/agents.rs :: `repoint_own` (new), `starts_another_copy` (new), `OwnState::fixed` (new), `own_state`, `put` · ../src-tauri/src/main.rs :: `own_agents` · ../frontend/src/extensions/own-agents/index.ts :: `FIXED`, `show`
- kind: feature (plan Q19, formVFX #57 screenshot `741226260`)
- logged: after v0.84.1 · 2026-12-15 EST

The reporter ran FormPortal from the custom apps folder while Claude Code's `formportal` entry started an older copy in `~/.local/bin`. The window showed "Connected to another copy" and the agent kept talking to the old copy, which did not know the custom folder. The owner chose that FormPortal fixes such an entry itself and tells the person.

`repoint_own(launcher)` reads every client as `own_clients` does. A client whose entry is FormPortal's own (named `formportal`, args `mcp`, a program whose name starts with formportal), whose program is on this computer, and whose command is a different file from the running FormPortal is written again through `put`, the same path Connect takes (the config file is backed up first; Claude Code goes through `claude mcp remove` and `mcp add`). The state returned carries `fixed` (the program the entry used to start) and the note "FormPortal changed this entry: it started X, another copy of FormPortal, and now starts this one (Y)". A write that fails leaves the entry and says why. An entry of the same name that FormPortal did not write (`taken`) and one in the old format that already names this program are not touched.

The window calls it when Preferences, Apps reads the list (`own_agents`), so the change happens where the person sees it: the row reads "Changed to this FormPortal" with the note, and the same sentence goes to Notifications under Agents. A debug build only reads, so running FormPortal from a checkout never points a person's agents at a build folder. The command line's `app-agents` and the MCP server only read, as before; `connect` there still rewrites on request.

## after v0.84.1 · app-mcp finds an app in a custom apps folder or its own folder, and says which of three things is wrong {#app-mcp-folders}
- refers-to: src/agents.rs :: `Portal::install_folders` (new), `app_file`, `no_server` (new), `run_app_mcp`, `connect_agents`, `recorded_by_portal`, `kept_versions` · src/formportal_paths.rs :: `install_path_in`, `channel_folder_in`
- kind: fix (formVFX #57, `03-terminal-evidence.txt`)
- logged: after v0.84.1 · 2026-12-15 EST

`formportal app-mcp formvfx` answered "has no MCP server, or is not installed" for FormVFX in `~/Desktop/Formapps`. `app_file` looked only in the folder `installed.json` records, so an install whose record went stale (a folder moved by hand, or a record written by an older copy before the apps folder changed) was "not installed", and the one message covered three different causes.

`install_folders` now lists, in order and without repeats, the folders that exist: the recorded one; the same version under the folder the contract resolves (`apps_folder(product)/<product>/<channel>/<version>`, so `app_folders` and `apps_folder` both count); and, only when there is no record at all, each version folder there that has FormPortal's own `<version>.files.json` beside it naming this product, channel and version, newest first. A folder FormPortal did not install is never started. `app_file` takes the first that holds a `form-app.json`.

`no_server` says which case it is: the app's `form-app.json` declares a server but names no command or binary (FormVFX 0.80.0's case: formcompiler wrote `agents.mcp: {available: true}` alone, so there is nothing to start until the app's release names it); the file declares no server; the app is not installed, naming the folder it looked in. `connect_agents` refuses with the same words. Checked by hand with the CLI against a temporary root: a stale record and an unrecorded install with its files record both started a stub server and answered `initialize`; the two other cases gave their messages.

## after v0.84.1 · one definition of FormPortal's data root and apps folder, for every Form app {#formportal-paths}
- refers-to: src/formportal_paths.rs (new) :: `portal_root`, `apps_folder`, `install_path`, `default_apps_folder_in`, `apps_folder_in`, `install_path_in`, `channel_folder_in`, `is_portal_install_in` · src/portal.rs :: `Portal::default_root`, `apps_dir`, `app_dir`, `app_base`, `moved_root` (now `pub(crate)`) · src/lib.rs :: `pub mod formportal_paths`
- kind: contract (sprint contract C1, formVFX #57), no change in behaviour
- logged: after v0.84.1 · 2026-12-15 EST

The resolution every Form app must follow lived inside `Portal` methods, so other apps copied it by reading the source, and formMCP's copy checked installs against `<root>/apps` alone (formVFX #57). It is now a small public module with the names the sprint contract fixes for every language: `portal_root()`, `apps_folder(product)` and `install_path(product, channel)`. `Portal::default_root`, `apps_dir`, `app_dir` and the fallback in `app_base` call it, so FormPortal itself resolves exactly as before.

- `portal_root()`: `FORMPORTAL_ROOT` when set; macOS `~/Library/Application Support/studio.formai.portal` (an older `dev.formai.portal` is moved there, as before, by `moved_root`); Windows `%LOCALAPPDATA%\FormPortal`, falling back to `~/AppData/Local/FormPortal`; everything else, Linux and Android included, `$XDG_DATA_HOME/formportal`, falling back to `~/.local/share/formportal`.
- `apps_folder(product)`: `preferences.json` `app_folders[product]` when set and not blank, else `apps_folder` when set and not blank, else `<root>/apps`. A missing or unreadable `preferences.json` means the defaults. `default_apps_folder_in(root)` is the same without the per-app step, which is what `Portal::apps_dir` always meant.
- `install_path(product, channel)`: the folder `installed.json` records (`installs[].current.path`), or none. The record is the truth for where an install is, because a move or an older FormPortal may have put it elsewhere.
- `channel_folder_in(root, product, channel)`: `apps_folder(product)/<product>/<channel>`, where a new install goes.
- `is_portal_install_in(root, product, path)`: whether a path is inside `apps_folder(product)/<product>`, compared after resolving links, so a check of "is this FormPortal's install" never compares against `<root>/apps` alone.

The `_in` forms take the root, so `Portal` (which may run with another root, as the tests and the CLI's `FORMPORTAL_ROOT` do) and other programs share one body. Python (`formportal_paths.py`), TypeScript and Go copies in the other repositories keep these names and this order.

## after v0.79.1 · an app FormPortal installs as an AppImage gets its applications-menu entry and icons {#menu-entries}
- refers-to: src/menu.rs (new) :: `Entry`, `Inside`, `entry_from`, `quoted`, `contents`, `read_inside`, `extract`, `found_desktop`, `copy_icons`, `refresh`, `place`, `remove` · src/shortcuts.rs :: `place`, `remove` (the Linux branch) · src/site.rs :: `REGISTRY` (now `pub(crate)`) · src/lib.rs :: `pub mod menu`
- kind: feature, the Linux side of 0.77.0's Start menu entries (#apps-folder)
- logged: after v0.79.1 · 2026-12-11 EST

An AppImage is one file, so an app installed from FormPortal as an AppImage had no menu entry until its own first start (each Form app's AppImage now adds itself, the family's desktop_entry.rs). `shortcuts::place` already runs after every install, update, rollback and folder move, and `shortcuts::remove` after every uninstall; on Linux they now hand over to `menu`. `place` writes `~/.local/share/applications/<identifier>.desktop` (XDG_DATA_HOME when set) in the same form as desktop_entry.rs: Exec with the AppImage's path quoted for the desktop file spec, TryExec, Icon, Categories, StartupWMClass, and `X-FormAI-AppImage`. The id is the app's bundle identifier from the bundled registry (catalog/products.json `identifier`), the same id the app's own entry uses, so the app's first start updates this file rather than adding a second one; a beta is `<identifier>.beta` and named "<App> Beta". Comment is the registry summary.

What only the AppImage knows comes out of it: `extract` runs the AppImage's own runtime with `--appimage-extract <pattern>` (no FUSE needed, the environment cleaned by `launch::outside`, stopped after 20 seconds) into a scratch folder beside it, once for `*.desktop` and once for `usr/share/icons/hicolor/*`. `read_inside` takes StartupWMClass (or the program name of Exec) and Categories from the [Desktop Entry] section of the top-level desktop file, with `Utility;` and the id as fallbacks; `copy_icons` copies each size's PNG to `~/.local/share/icons/hicolor/<size>/apps/<id>.png`. The scratch folder is removed, and an unchanged entry is not written again. `update-desktop-database` refreshes the menu when it exists.

`remove` deletes the entry and its icons only when the entry's `X-FormAI-AppImage` names a file that no longer exists, which is the case after an uninstall (the app's folder is gone first): an entry for an AppImage the person runs from elsewhere, or the entry a test run would meet in a real home folder, is left alone. Checked by hand with a stand-in AppImage script that answers `--appimage-extract` (entry, both icons, beta entry, removal only after the file is gone); no test file was added.

## after v0.79.1 · Ask your agent keeps the question off the command line and starts no unchecked .cmd on Windows {#ask-off-argv}
- refers-to: src/assistant.rs :: `Plan`, `entry_text`, `claude_plan`, `codex_plan`, `cursor_plan`, `antigravity_plan`, `grok_plan`, `toml_word`, `plan_words`, `ask_agent`, `ask_with` · src/agents.rs :: `put` (Claude's `mcp add`) · follows #finder-1-2
- kind: fix (security on Windows)
- logged: after v0.79.1 · 2026-12-11 EST

Before, every agent got the question as a command-line word (`claude -p QUESTION`, Codex's last word, Cursor's and Antigravity's `-p QUESTION`), Claude Code's server entry as inline JSON and its note as a word, and Codex's server as `-c` values in double quotes. On Windows `find_in` returns an npm `.cmd` shim when there is no `.exe`, and Windows runs a .cmd through cmd.exe, which acts on `& | < > ^ ( ) ! % "`: a question with one of those could change what ran, and Rust's own Command refuses some of them outright.

Now each agent gets a `Plan`. Claude Code reads the question from standard input (`claude -p` with no prompt word), the server entry from a file (`--mcp-config FILE`) and FormPortal's note from a file (`--append-system-prompt-file FILE`); both files are `private` (0600). Codex reads the question from standard input (`codex exec ... -`), and its `-c` values are TOML literal strings in single quotes (`toml_word`; a value holding a single quote or a line break falls back to the old basic string), so no double quote is on the line. Grok already reads its question from a file (#grok). Cursor's agent and Antigravity keep the question as a word where that is safe, because their documented headless form is `-p QUESTION`; when `plan_words` finds the words refused, the plan's `otherwise` sends the question on standard input with `-p` alone, and only when that is refused too is the refusal shown. Every start goes through `programs::start_words`, so a shim starts as node or bun with its script. Claude's `mcp add` in `put`, the one Claude call that carries FormPortal's own path, goes through `programs::start` too. The question file Grok reads is removed after the answer; the other files hold only the server entry and the note.

## after v0.79.1 · Grok is the fifth agent: connected like Codex, asked through a prompt file {#grok}
- refers-to: src/agents.rs :: `Client::Grok`, `CLIENTS`, `label`, `parse`, `grok_config`, `toml_config`, `held`, `own_state`, `client_state`, `put`, `take` · data/agent-clients.json :: the `grok` row · src/assistant.rs :: `AGENTS`, `NONE_FOUND`, `server_entry`, `private`, `grok_args`, `ask_agent`
- kind: feature
- logged: after v0.79.1 · 2026-12-11 EST

Grok Build (xAI's `grok` program) keeps its user-scope MCP servers in `~/.grok/config.toml` as `[mcp_servers.<name>]` tables with `command`, `args`, `env`, `startup_timeout_sec` and `tool_timeout_sec`, the same shape as Codex's config.toml (docs.grok.com, Build, MCP servers). So Grok goes through the Codex code path with its own file (`toml_config`): the same section finder, block, backup and "taken" rule; no program is started for it. The client table gains its row, so Preferences, Apps, FormPortal in your agent and every app's AI tools tab list it, and `CLIENTS` holds five.

Ask your agent: Grok's headless mode is `grok -p`, but it does not read the question from standard input, so the question (with the guide) goes in `grok-question.txt` and is passed with `--prompt-file`; Grok also reads a project's `.mcp.json` (Claude Code's format), so FormPortal's reading server goes in `.mcp.json` in the question's folder. Both files are written by `private` (mode 0600 on macOS and Linux). `--permission-mode dontAsk` with one `--allow MCPTool(formportal__<tool>)` per reading tool lets those run and refuses every other tool without a question nobody could answer; `--trust` trusts only that folder (FormPortal's own), and `--no-auto-update` keeps a background update check out of the answer. Every word is a flag, a tool rule or a path, so nothing the person typed is on Grok's command line.

## after v0.79.1 · the finder knows Grok, every agent's install line, and starts a .cmd agent without unchecked words {#finder-1-2}
- refers-to: src/programs.rs :: `HOME_DIRS`, `WINDOWS_HOME_DIRS`, `WINDOWS_VAR_DIRS`, `INSTALL_LINES`, `install_line`, `install_argv`, `REFUSAL`, `shim_words`, `plain_name`, `batch_file`, `shim_target`, `cmd_safe`, `short_name`, `start_words`, `start` · ../Cargo.toml (core) :: `regex`
- kind: feature, follows the family's shared finder 1.2.0 (agent_lookup.py), which FormPortal does not carry as a file
- logged: after v0.79.1 · 2026-12-11 EST

FormPortal finds agent programs in Rust, so the family finder's 1.2.0 changes are made here by hand rather than copied. Grok Build (`grok`) installs into `~/.grok/bin`, and on Windows `%USERPROFILE%\.grok\bin` or `%LOCALAPPDATA%\Programs\grok`; those join the known folders. `install_line` holds each agent's official install line per system (Cursor's Windows line is `irm 'https://cursor.com/install?win32=true' | iex`; Codex uses npm on both), and `install_argv` gives the words that run it: PowerShell on Windows (an .exe, so no command interpreter reads the line), the login shell with `-l -c` elsewhere.

On Windows `find_in` also returns `.cmd` files, and Windows runs a .cmd through cmd.exe, which acts on `& | < > ^ ( ) ! % "` and drops quotes in some cases; Rust's own Command refuses some such words and quotes the rest its own way. `start_words` follows the finder's `start_argv`: a program that is not a .cmd or .bat starts as it is; an npm, pnpm or bun shim (`shim_target`, the same patterns as the finder's, read with `regex`, already in the shipped lockfile through Tauri) starts as node or bun with the script, or as the .exe it names, with the words as an argv list; any other .cmd goes through only when `cmd_safe` passes every word, after a spaced word is tried by its short (8.3) name (`short_name`, GetShortPathNameW, a no-op off Windows). A refusal says so and names the way out (`REFUSAL`). `start` builds the Command the same way `command` does (the program's own folder first on PATH).

## after v0.78.0 · the unpacking tools do not load the AppImage's libraries; a deb unpacks without dpkg-deb {#deb-unpack}
- refers-to: src/installers.rs :: `run`, `deb` · src/fonts.rs :: the two `fc-cache` calls · src/launch.rs :: `outside` (unchanged)
- kind: fix
- logged: after v0.78.0 · 2026-12-09 EST

An Arch Linux tester installing FormCut 2.34.1 from FormPortal's AppImage got: `Unpack into a staging folder did not pass: the archive could not be unpacked: dpkg-deb could not unpack the deb package: dpkg-deb: /tmp/.mount_formpo.../usr/lib/liblzma.so.5: version 'XZ_5.4' not found (required by dpkg-deb)`. FormCut ships only a deb on Linux (formcompiler's `apps/formcut.json`), so with no AppImage to prefer FormPortal unpacks the deb with the system's `dpkg-deb`.

The cause is the one #appimage-environment fixed for what FormPortal starts, on a path that entry left out on purpose ("the unpacking tools ... load no GTK"). They load no GTK, but they do load shared libraries: FormPortal's AppImage puts its own `usr/lib` on `LD_LIBRARY_PATH`, and it carries an older `liblzma.so.5`. `dpkg-deb` on a newer system (Arch, and any system whose dpkg was built against xz 5.4 or later) asks for symbol versions that old copy lacks, and stops before it reads the package. `bsdtar` (rpm packages), `rpm2cpio`, `flatpak` and `fc-cache` can meet the same thing with liblzma, libarchive, fontconfig or freetype. So the fault is FormPortal's, not FormCut 2.34.1's package: the error comes from the system's `dpkg-deb` failing to start, before it opens the package. It shows wherever the system's liblzma is newer than the AppImage's copy, which Arch is first to meet.

`run`, which every unpacking and Flatpak command goes through, now applies `launch::outside` before starting the tool, so it gets the system's libraries and nothing else the AppImage set. The two `fc-cache` calls do the same. With no AppImage in the environment `outside` changes nothing, as before.

A deb also unpacks where `dpkg-deb` is missing or fails: `deb` then pipes the package's `data.tar*` member through `bsdtar` (`bsdtar -xOf <deb> 'data.tar*' | bsdtar -xf - -C <into>`). Arch always has `bsdtar` (libarchive, which pacman needs). When both fail, the dpkg-deb error is the one reported, since it is the more telling.

Run on Linux with a throwaway program calling `installers::deb`, inside an environment made like the AppImage's (`APPDIR`, `APPIMAGE`, `LD_LIBRARY_PATH` pointing at a folder whose `liblzma.so.5` lacks the XZ symbol versions): v0.78.0 reports the tester's error word for word ("version `XZ_5.0' not found (required by dpkg-deb)"); with this change the package unpacks; with no AppImage environment it unpacks as before. With `dpkg-deb` off the PATH, xz, gzip and zstd packages all unpack through `bsdtar`, inside the same environment; with neither tool, the error says dpkg-deb is needed. Not run: an Arch machine, FormPortal's real AppImage, an rpm or Flatpak install.

## after v0.77.0 · every place on any drive, one app's own folder, older graphics cards and Flatpak (formportal#48) {#places-graphics-flatpak}
- refers-to: src/places.rs (new) :: `Places`, `Place`, `parse`, `check`, `ready`, `chosen`, `Portal::places`, `set_place`, `place_dir`, `place_default` · src/graphics.rs (new) · src/host.rs (new) · src/packages.rs (new) :: `fold`, `unfold`, `flatpak_app_id` · src/prefs.rs :: `app_folders`, `places`, `location_asked`, `graphics` · src/portal.rs :: `Portal::new`, `app_base`, `app_dir`, `downloads_dir`, `move_app`, `move_apps`, `install_with_stepped`, `preferences`, `set_preferences`, `rollback_stepped`, `uninstall`, `start_with` · src/installers.rs :: `deb`, `flatpak`, `flatpak_install`, `flatpak_remove`, `flatpak_id`, `flatpak_bundle`, `FLATPAK_ID` · src/lib.rs :: `ArtifactKind::Flatpak`, `ArtifactKind::Unknown`, `LinuxPackage::Flatpak`, `Release::artifact_as`, `Catalog::from_json` · src/files.rs :: `suggested_folder`, `default_folder` · src/fonts.rs :: `font_dir`, `default_font_dir`, `follow_place`, `mac_link`, `remove_font` · src/media.rs :: `library_dir` · src/extensions.rs :: `place_package`, `remove_extension` · src/mirror.rs :: `mirror` · src/releases.rs :: `classify`
- kind: feature
- logged: after v0.77.0 · 2026-12-08 EST

Issue #48 asks for two things: installing to any drive (apps, files, plugins and fonts), and older graphics cards (Radeon HD 7670, GeForce GT 730) on Windows and Linux, whose drivers have no Vulkan and an older OpenGL, so the apps' renderers crash or glitch. v0.77.0 (#apps-folder) already moves the apps folder; this entry builds on it.

**Places.**
- `Place` is apps, files, extensions, stock, fonts. Apps keep v0.77.0's `apps_folder` and `move_apps`; the other four live in `Preferences::places` as optional strings, the default when absent. Like `apps_folder`, `places` and `app_folders` are kept from the stored file by `set_preferences`, so the window's whole-object save cannot undo a move; only `set_place` and `move_app` change them.
- The free functions that already decided these folders (`files::suggested_folder`, `media::library_dir`, `fonts::font_dir`) read `places::chosen`, a process-wide copy refreshed by `Portal::new`, `Portal::preferences` and `set_place`. The test overrides (`FORMPORTAL_LIBRARY`, `FORMPORTAL_FONTS_DIR`) still win. The old bodies are now `default_folder` and `default_font_dir`. The stock default still follows the files place (`<files>/Library`), as before.
- Changing files, extensions, stock or fonts moves nothing: what is saved stays where it is, and new things go to the new folder. Installed extensions keep working because `enabled.json` (which the apps read, under FormPortal's root, unchanged) records each package's full path; `remove_extension` now deletes the folder the record names as well as the default one, only when it ends in `<product>/<id>`. Fonts are registered by full path on Windows already. On Linux `follow_place` writes `$XDG_CONFIG_HOME/fontconfig/conf.d/60-formportal.conf` with the chosen folder and runs `fc-cache`, and removes the file when the default is chosen again. macOS only activates fonts in `~/Library/Fonts`, so with another folder each FormPortal font gets a link there (`mac_link`), removed with the font. `remove_font` also deletes a file in an earlier fonts folder when its name starts `FormPortal-`. Not run on Windows or macOS here.
- `parse` turns what a person pastes into a folder: quotes and `file://` (percent-decoded, `/C:/...` on Windows) are taken off, `~`, `$HOME`, `${HOME}` and `%NAME%` are expanded, a Windows path on macOS or Linux, or a `/...` path on Windows, is refused with a sentence that shows the right shape, `D:` becomes `D:\`, `D:folder` is refused, and the root of a drive becomes `<root>/FormPortal`, so choosing a drive never spreads apps over its top level. `check` also makes the folder and writes and removes a probe file.
- One app's own folder: `app_folders` maps a product to its folder. `app_dir` gives it, else the apps folder; `app_base` still prefers where the app really is. `move_app` is `move_apps` for one product's channels, with the same refusals, and saves or clears its entry (clearing when the target is the apps folder). `move_apps` now skips an app with a folder of its own.
- Downloads no longer pass through the data root when the app goes elsewhere: `downloads_dir` is `<that app's folder>/.downloads` unless the folder is the default one. The plan item of #apps-folder. Fonts, stock and extension downloads still use the data root's `downloads`; they are small and moved at once.

**Graphics.**
- `Graphics` is auto, standard, compatibility, software (`#[serde(other)]` on auto, the last variant as serde requires). `detect` runs once per process: on Linux it reads the kernel driver of each `/sys/class/drm/card*` (no PCI table, no extra tool): radeon or nouveau, the drivers older AMD and NVIDIA cards are left on, means compatibility; a virtual adapter (virtio, qxl, vmwgfx, ...) also; only simpledrm or efifb means software; anything else (amdgpu, i915, xe, nvidia) standard; no card at all leaves standard. On Windows it reads `DriverDesc` under the display adapter class key with `reg query` (no PowerShell, no window, tens of milliseconds) and `older_card` names: Radeon HD 2000 to 7699 and 8000 to 8599, R5 2xx, GeForce GT and GTS 100 to 799, GTX 200 to 599, the 6000 to 9999 and 100 to 499 series, Intel HD Graphics without a number or 2000/2500/3000/4000, GMA and G4x; only Microsoft Basic Display means software. Any card not on the list keeps standard, so a mixed laptop keeps its good card.
- `env_for` is the whole table of what each mode sets. Every mode sets `FORMAI_GRAPHICS` (standard, compatibility, software), the hook the Form apps can read to pick their own renderer. Linux compatibility: `WEBKIT_DISABLE_DMABUF_RENDERER`, `WEBKIT_DISABLE_COMPOSITING_MODE` (WebKitGTK, which every Tauri app on Linux uses), `GSK_RENDERER=gl` (GTK 4 would choose Vulkan), `WGPU_BACKEND=gl`. Linux software adds `WEBKIT_SKIA_ENABLE_CPU_RENDERING`, `LIBGL_ALWAYS_SOFTWARE`, `GALLIUM_DRIVER=llvmpipe`, `GSK_RENDERER=cairo`, `QT_QUICK_BACKEND=software`. Windows compatibility: `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` with ANGLE on Direct3D 11, Vulkan off, no GPU rasterization and no zero-copy, `WGPU_BACKEND=gl`, `QT_OPENGL=angle`, `GSK_RENDERER=gl`; software: WebView2 without the GPU, `QT_OPENGL=software`. macOS: only `FORMAI_GRAPHICS`. A variable the person already set is left alone (`env`).
- `start_with` adds them to every app it opens. `for_self` sets them in FormPortal's own process before the window exists (src-tauri), since WebKitGTK and WebView2 read them when the web view is made; that is why the window's change needs a restart.

**Flatpak.**
- `ArtifactKind::Flatpak`, `LinuxPackage::Flatpak` (last in auto's order: AppImage, deb, rpm, Flatpak). `ArtifactKind::Unknown` (`#[serde(other)]`) so a kind added later never stops a catalogue from parsing again; `artifact_as` skips it.
- An older FormPortal would refuse the whole catalogue at an artifact of kind `flatpak` (its enum has no catch-all). So formcompiler 0.31.0 lists Flatpak bundles under a release's `packages`, which older FormPortals ignore, and `Catalog::from_json` folds `packages` into `artifacts` (`packages::fold`, every channel and its `history`), keeping only kinds this build knows. `mirror` unfolds them again (`packages::unfold`) when it writes a catalogue for an internal server, so that copy stays readable by older FormPortals too. The newer-on-GitHub path (`releases::classify`) knows `.flatpak` as well.
- `installers::flatpak` copies the bundle into the version folder, reads its app id from the bundle's own metadata (`[Application]` `name=`, else the `app/<id>/<arch>/` ref; `flatpak_app_id`), runs `flatpak install --user --noninteractive -y --or-update --bundle`, and writes `flatpak.id` and a `<product>` launcher (`exec flatpak run <id> "$@"`), so finding the launch target, the files record, Go back's folders and Remove work as for every other kind. The bundle carries `--runtime-repo` for Flathub, so flatpak fetches the runtime itself. Go back reinstalls the kept version's bundle with `--reinstall` before the swap; Remove runs `flatpak uninstall --user` first and treats "not installed" (and a computer without flatpak) as done.
- **Run:** a real bundle, FormPortal 0.76.2's own deb repackaged by formcompiler's new `scripts/flatpak.py` on org.gnome.Platform//50: `installers::flatpak` read the id `studio.formai.portal`, installed it (`flatpak list --user` showed it), wrote the launcher and the id; `flatpak_remove` removed it, and a second remove first failed on flatpak's "No installed refs found" wording, now also treated as done. The app was not started here: bubblewrap cannot run in this sandbox. `ld.so --list` of the bundled binary against the GNOME 50 runtime's libraries found every library, `libwebkit2gtk-4.1.so.0` among them.

**FormPortal inside a Flatpak.** `host::sandboxed` is true when `/.flatpak-info` exists. Then `host::command` runs a program on the host with `flatpak-spawn --host` (environment passed as `--env=`), which `deb` (dpkg-deb is not in the runtime), the flatpak commands and `start_with` use, so the apps FormPortal opens run outside its sandbox as they do from any other install. That needs `--talk-name=org.freedesktop.Flatpak`, which formcompiler's FormPortal entry grants. `process::under` cannot see host processes from inside, so the "close it first" checks do not fire there; not fixed in this entry.

- **Run:** `cargo build` (workspace), `cargo test --locked -p formportal-core -p formportal-cli` (every suite passes), a scratch program against the core: `parse` on `~/Form apps`, `"D:\Apps"`, `file:///media/x/My%20Drive`, `relative/x`, `/`, `$HOME/x`, `/media/drive/Form/`; `Catalog::from_json` on the fixture catalogue with a Flatpak and an unknown kind under `packages` and an unknown kind in `artifacts` (the Flatpak folded in, the others dropped, no error), and `unfold` putting it back; `formportal-cli preferences` showing the five places and the graphics view. Not run: Windows and macOS, a real older card.

## after v0.76.2 · apps go where the person says, and Windows keeps a Start menu entry for each (formmorpheus#45) {#apps-folder}
- refers-to: src/prefs.rs :: `Preferences::apps_folder` · src/portal.rs :: `Portal::apps_dir`, `app_base`, `settle_apps_folder`, `move_apps`, `beside_program`, `move_tree`, `copy_tree`, `set_preferences`, `install_with_stepped`, `running`, `rollback_stepped`, `uninstall` · src/shortcuts.rs · src/installers.rs :: `nsis` · src/repair.rs :: `repair` · src/files.rs :: `storage`
- Why: a person who put FormPortal on D: found its apps on C:, because every install went under the data root (`%LOCALAPPDATA%\FormPortal\apps`) whatever they chose for FormPortal itself. They also lost the app's launcher.
- `apps_folder` is the one place new installs go. It is not part of what the window sends with `set_preferences`; that call keeps the stored value, so only `move_apps` changes it and the folder and the installs never disagree.
- `app_base` reads an installed app's folder from its record (the parent of `current.path`), not from `apps_folder`. Updates, Go back, the running check and Remove therefore act where the app really is, even for installs made before the preference existed.
- `settle_apps_folder` runs once from the window at start: on Windows, with no choice saved and nothing installed yet, and FormPortal's program outside `%LOCALAPPDATA%`, `%APPDATA%`, Program Files and Windows, it picks `<program folder>\Apps` if it can write there and saves that as the choice. Someone who installs FormPortal on another drive gets their apps on that drive without asking; anyone else keeps the old place. It never moves anything.
- `move_apps` refuses while any app runs, refuses a relative path, a folder inside an app's own folder, and a product folder that already has files, then moves each install (a rename on one drive, a copy then delete across drives, links copied as links) and rewrites its paths and its files record path. The state is saved after each app, so a failure part way leaves every record pointing at real files. `None` moves back to the data root and clears the choice.
- Downloads still pass through the data root's `downloads` folder and are deleted after each install; only installed apps move.
- NSIS installers get `/NS` before `/D=` (which must stay last). Tauri's installer otherwise makes its own Start menu and desktop shortcuts during a silent install, and they point into `<version>.tmp`, the folder FormPortal renames when the install finishes, so the launcher broke at once. That was the "launcher looked deleted" in #45.
- `shortcuts` makes FormPortal's own Start menu entry instead, in `Start Menu\Programs\Form apps`, after an install, after Go back and after a move, and removes it on Remove. The entry is found again by its Description (`FormPortal <product> <channel>`), not its file name, so a renamed app does not leave a stale one. PowerShell's WScript.Shell writes it, with every path passed in environment variables, never in the script text. It does nothing off Windows or when the target is not an `.exe`. Not run on Windows here.

## after v0.74.0 · formai.tools is the website and dl.formai.tools the first download host; formai.studio stays as the mirror {#formai-tools}
- refers-to: src/site.rs :: `SITE`, `SITE_MIRROR`, `Asked::Unreached`, `exchange`, `ask_site` · src/releases.rs :: `STORE_CATALOG`, `STORE_MIRROR_CATALOG` · src/download.rs :: `direct`, `fetch_bytes_mirrored` · src/portal.rs :: `Portal::catalog` · src/store.rs :: `STORE`, `STORE_MIRROR`, `DOWNLOADS`, `DOWNLOADS_MIRROR`, `reach` · src/links.rs :: `PREFIXES`, `EXACT` · src/selfupdate.rs :: `DOWNLOAD_PAGE` · tests/open_links.rs
- kind: change
- logged: after v0.74.0 · 2026-12-01 18:10 EST

On 1 December formai.tools became the main website and formai.studio a full mirror served by the same service; both answer 200 directly for the site, `/api/*` and the app subdomains. dl.formai.tools and dl.formai.studio serve the same bucket with the same etag. The signed catalogue still names every file under `https://dl.formai.studio`, and every published app's updater reads dl.formai.studio; those addresses are followed as given and never rewritten.

**Site.** `SITE` was `"https://formai.studio"` and is `"https://formai.tools"`; `SITE_MIRROR` keeps `"https://formai.studio"`. `exchange` returns the new `Asked::Unreached` only for a transport error (DNS, connect, TLS) or a 5xx on the first hop; a 3xx is handled exactly as before (GET may follow within four hops, POST only 307/308 to the same origin) and any later failure stays `Asked::Failed`. `ask_site` asks `SITE` and asks `SITE_MIRROR` once more only on `Unreached`, and only when the base is the built-in `SITE`: a `FORMPORTAL_SITE` address is asked alone, and `off` still asks nothing. The helper is not named `ask` because `upcoming(root, ask: bool)` already binds that name. Removed: `base().and_then(|site| match exchange(&format!("{site}/api/upcoming"), None) {` and `base().map(|site| exchange(&format!("{site}/api/supporter/check"), Some(&json!({ "code": code }).to_string())))`.

**Catalogue.** `STORE_CATALOG` was `"https://dl.formai.studio/catalog/apps.json"` and is `"https://dl.formai.tools/catalog/apps.json"`; `STORE_MIRROR_CATALOG` keeps the old address. When the address asked for is either one (the default, or a person's stored setting from an older build), `Portal::catalog` calls `fetch_bytes_mirrored(STORE_CATALOG, STORE_MIRROR_CATALOG)`: dl.formai.tools first, dl.formai.studio only on a transport error or 5xx. It uses `direct()`, an agent with `redirects(0)`, and anything but 200 is an error, so a redirect is refused and never leads to the mirror. The signature is read from `<host that answered>.sig`. If both fail, formcompiler's signed copy is tried as before. Any other address is fetched as before. Removed: `let fetched = fetch_bytes(&url).map(|b| (b, url.clone())).or_else(|e| match url.as_str() {` / `STORE_CATALOG => fetch_bytes(COMPILER_CATALOG)...` / `_ => Err(e),`.

**Downloads.** `check_url` already accepts any https address, so files listed under dl.formai.studio or dl.formai.tools both install; nothing else was widened.

**Store.** `STORE` was `"https://formai.studio/catalog/v1"` and is `"https://formai.tools/catalog/v1"`. `reach` tries `STORE`, then `STORE_MIRROR`, then the catalogue's sibling, then the sibling on dl.formai.studio when the sibling is on dl.formai.tools. It already moved on after any failure; that is unchanged. Removed: `let mut tried = vec![store_url(name)];` / `if !tried.iter().any(|u| u == sibling) {` / `tried.push(sibling.to_string());`.

**Links.** `PREFIXES` gains `https://formai.tools/download/` and `https://formai.tools/support/`; `EXACT` gains `https://formai.tools/`, `https://formai.tools/reviews/?utm_source=formportal` and `https://formai.tools/apps/formext/` (the Extensions page's Make one link, which was refused before because no formai.studio entry covered `/apps/formext/`). Every formai.studio entry stays, so a link an older window or catalogue shows still opens. `DOWNLOAD_PAGE` was `"https://formai.studio/download/"` and is `"https://formai.tools/download/"`. `open_links` now expects the formai.tools download page in markup.ts and refuses `http://formai.tools/download/`, `https://formai.tools/anything`, `formai.tools.example.com` look-alikes and a formai.tools link with a space.

## after v0.73.2 · the review page may be opened; the schedule of 1 December {#review-link}
- refers-to: src/links.rs :: `EXACT` · ../catalog/schedule.json :: Group 8, Group 9, Group 10 · src/site.rs :: `SCHEDULE` · ../cli/src/ops.rs :: `SCHEDULE`
- kind: change
- logged: after v0.73.2 · 2026-12-01 16:20 EST

`EXACT` gains `https://formai.studio/reviews/?utm_source=formportal`, the one address Home's Leave a Review tile opens (../frontend/HASHOUT_LOG.md#buffering). It is exact, so no other formai.studio page or query opens; `anything_else_is_refused` still refuses `https://formai.studio/anything`. The built-in schedule (compiled with `include_str!`) has Group 8 as FormREC, FormLedger and FormCite on 1 December, Group 9 as FormBench with the names FormBlocks and FormShot on 5 December, and a new Group 10 of three names on 9 December. `launch_done` already reads a group of names alone, and the command line's `on_the_way` already counts it and keeps the sealed day at one app. No engine code changed.

## after v0.73.2 · a GitHub release is offered only when its checksums are signed; extension changes follow the outside-agents choice {#signed-releases}

Kind: fix · logged 2026-11-29.

**Signed checksums.** `releases::assemble` reads `SHA256SUMS.txt.sig` beside a release's `SHA256SUMS.txt` (base64 Ed25519 over the sums file's exact bytes, the same form as `apps.json.sig`) and checks it with `signature::verify`. The keys are the catalogue keys `Portal::source` already uses (compiled in, `FORMAI_CATALOG_PUBKEY`, a policy's `catalog_keys`) plus the product's `publisher_keys`, and those only when the catalogue that lists them was itself signed (`keys_for`). No signature, or one no such key matches, gives `Outcome::Held`: the release is not merged, and the product carries `held_back` (`version`, `signature` "missing" or "untrusted", `why`) while that version is newer than the catalogue's stable. The signature is checked after the sums carry the manifest's digest and at least one app file, and before the files are sized, so an unsigned release costs no HEAD requests.

**What is kept.** `releases.json` now keeps the sums text and its signature with each release, and `sound` checks the signature again with the keys of the run and that every artifact and agent asset is in those sums. A release kept by an earlier build has neither, so it is not applied and is read again. A held release is kept as `held_back` only.

**The catalogue cannot hold a release back itself.** `Catalog::from_json` clears `held_back` on every product; only discovery sets it. `publisher_keys` is optional and empty in today's catalogue: formai_dev's schema copy in `catalog/` does not list it yet, so until it does, the catalogue key is the only one in use.

**Strict checks.** `signature::verify` skips a key of small order (`VerifyingKey::is_weak`) and checks with `verify_strict`. Such a key matches signatures its holder never made, and `publisher_keys` brings keys from many publishers into the list, so a listed key of that kind must not vouch for a release. Signatures made by a real key pass both checks, so every existing catalogue, font, media, learning and extension signature still verifies.

**Extension changes.** `access::gate_extensions` reads the same sealed choice as `gate` with its own wording (installs, turns on or off or removes an extension). The command line and the MCP server call it for every extension change (../cli/HASHOUT_LOG.md#signed-releases); the window does not.

## after v0.73.2 · sending files follows the outside-agents choice, publishing stays inside Files, installs take turns {#send-gate}

Kind: fix · logged 2026-11-29.

**Sending files.** `access::gate_sending` refuses, under Ask and Blocked, the actions that send the person's files off the computer or widen what can be sent: sharing a folder, publishing a file and adding a Files folder. It reads the same sealed choice as `gate` (one `refuse_unless_allowed` behind both); only the wording differs, so the refusal names what was asked. The command line and the MCP server call it (../cli/HASHOUT_LOG.md#send-gate). The window is not an outside agent and does not call it.

**Publishing stays inside Files.** `publish` takes only a file inside one of the Files folders, with no dot-named folder or file on the way down, the same files the Files view lists and a shared folder sends. Both paths are resolved first, so a `..` or a link out of the folder does not count as inside. The bytes sent are read from the resolved path that passed the check. The check runs before the GitHub sign-in is read. Unpublishing is unchanged.

**Installs take turns.** `state::hold` locks `installed.lock` in FormPortal's folder with the standard library's file lock, released when the guard is dropped. An install holds it from making its staging folder to its sweep, and rollback, uninstall and Repair's two record changes hold it around their read and save of `installed.json`. Another process (the window, the command line, the MCP server) waits instead of reading a record that is about to change, so one install's sweep no longer removes the folder another has just placed. Downloads happen before the lock is taken.

## after v0.73.1 · nothing the AppImage sets reaches what FormPortal starts {#appimage-theme}

Kind: fix · logged 2026-11-26 · asked after the published 0.73.1 was run against the rpm case: the app stayed open, and two of the AppImage's settings were still in its environment.

**What was left.** The start script in FormPortal's AppImage always writes `GTK_THEME` (`Adwaita:light` or `Adwaita:dark`, whatever the person had there before), and it puts two entries in front of `XDG_DATA_DIRS`: its own `usr/share` and a `/usr/share`. 0.73.1 dropped `GTK_THEME` only when it was empty, and took out only the entry that named the AppImage. So a started app drew its system parts in the AppImage's Adwaita and not the person's theme, and saw `/usr/share` ahead of `/usr/local/share`.

**The change, in `outside_changes`.** `GTK_THEME` (`APPIMAGE_THEME`) is dropped whenever FormPortal runs from an AppImage, because there it is always the script's value. When `XDG_DATA_DIRS` begins with the script's own pair, the `/usr/share` the script added goes out with the AppImage's entry. The rule that unset a list left as `/usr/share` alone is gone; it stood in for this and was wrong when the person's own list was exactly `/usr/share`.

**What cannot be given back.** A `GTK_THEME` the person had set before starting FormPortal: the script overwrote it before FormPortal ran. The started app gets no `GTK_THEME` and reads the theme from the desktop's settings.

**Seen.** Behind the start script taken from the published 0.73.1 AppImage, a program started through `outside` was compared with the same shell without the script, over five starting values of `XDG_DATA_DIRS` (unset, the usual pair, `/usr/share` alone, three entries, `/usr/share` twice), each with and without a `GTK_THEME` of the person's: no difference in any of the ten, where FormPortal itself held 14 AppImage settings. Without `APPDIR` nothing is changed. Not built here: the AppImage with this in it.

## after v0.73.0 · what FormPortal starts does not inherit its AppImage {#appimage-environment}
- refers-to: src/launch.rs :: `outside`, `outside_changes`, `in_terminal`, `APPIMAGE_FOLDER`, `APPIMAGE_MARKERS`, `APPIMAGE_LISTS`, `SYSTEM_DATA` · src/portal.rs :: `start_with` · src/programs.rs :: `command`, the shell that is asked for PATH · src/agents.rs :: the app's MCP server · src/stock.rs, src/templates.rs, src/files.rs :: `xdg-open`
- kind: fix
- logged: after v0.73.0 · 2026-11-26

A Linux tester's FormVis, installed by FormPortal from its rpm, "closed right after starting (no exit code, it was stopped from outside)". The rpm is sound: unpacked the way FormPortal unpacks it and started on its own, the program stays open with its engine.

The cause is FormPortal's own package. Its AppImage starts through `apprun-hooks/linuxdeploy-plugin-gtk.sh`, which exports `GDK_PIXBUF_MODULE_FILE`, `GTK_PATH`, `GIO_MODULE_DIR`, `GTK_IM_MODULE_FILE`, `GSETTINGS_SCHEMA_DIR`, `GI_TYPELIB_PATH`, `GTK_EXE_PREFIX`, `GTK_DATA_PREFIX`, `XDG_DATA_DIRS` and `GTK_THEME`, each pointing into the AppImage's own folder, so that FormPortal's window finds the GTK packed with it. Every program FormPortal starts inherited them. A program on the system's GTK is then sent to image loaders it cannot open and aborts the first time GTK needs a themed icon: `Gtk:ERROR ... ensure_surface_for_gicon ... image-missing.svg: Unable to load image-loading module: libpixbufloader-svg.so`, signal 6. FormVis's main window has a system title bar, which GTK draws with such icons, so it went at once. An app that opens without a title bar lasts until the system's file window or anything else with an icon appears; a plain GTK program showing the file window aborts the same way. An app installed as an AppImage is not touched, because its own start script sets the same variables to its own folder. FormPortal installed from its deb or rpm has none of these variables.

`outside` is applied to a command before it is started. On Linux, when `APPDIR` is set, `outside_changes` goes through FormPortal's own environment and returns what to take out for the child: the AppImage's markers (`APPDIR`, `APPIMAGE`, `OWD`, `ARGV0`); every variable whose value points into the AppImage's folder; in the three list variables (`XDG_DATA_DIRS`, `PATH`, `LD_LIBRARY_PATH`) only the entries that point there, the rest kept in order; `XDG_DATA_DIRS` altogether when all that is left is `/usr/share`, which the start script itself added and which is in the default anyway; and an empty `GTK_THEME`, which the start script writes when the person set none. With no `APPDIR`, and on macOS and Windows, it changes nothing. FormPortal's own environment is not touched, only what a child is given.

Where it is applied: an app or a guided installer (`start_with`, `in_terminal`), an agent program and the login shell asked for PATH (`programs.rs`), an app's MCP server (`agents.rs`), and `xdg-open` for a folder (`stock.rs`, `templates.rs`, `files.rs`), which starts the file manager, itself a GTK program on most desktops. The command line's `xdg-open` and the window's browser call do the same. The unpacking tools, `ps`, `kill` and `fc-cache` are left as they were: they show nothing and load no GTK.

Run on Linux through this function, inside the environment FormPortal 0.72.0's real start script produces: the rpm's FormVis started without it closes with signal 6 in seconds, with it stays open; a GTK program showing the system's file window, the same; thirteen variables are changed, twelve removed and `XDG_DATA_DIRS` shortened; with no AppImage in the environment the list of changes is empty.

## after v0.72.0 · on Linux the kind of file is chosen, not met {#linux-package}
- refers-to: src/lib.rs :: `LinuxPackage`, `LINUX_PACKAGE`, `Release::artifact_for`, `Release::artifact_as`, `Release::artifact_installed` · src/prefs.rs :: `Preferences::linux_package` · src/portal.rs :: `preferences`, `set_preferences` · src/repair.rs :: the two places that look up the installed file
- kind: feature, with a fix
- logged: after v0.72.0 · 2026-11-26

A Linux tester asked whether FormPortal could always install the AppImage. Their FormVis 2.8.1 had been installed from `FormVis-2.8.1-1.x86_64.rpm` and did not stay open. The owner: let Linux users choose which kind of file an install and an update take, in Preferences.

What chose the rpm. `Release::artifact_for` took the first file in the catalogue for the system and chip. The catalogue lists a release's files by name, so the kind a Linux user got was whatever name sorted first. For 28 apps that is the AppImage. FormVis keeps its own file names, and `FormVis-2.8.1-1.x86_64.rpm` sorts before `FormVis_2.8.1_amd64.AppImage` (a hyphen comes before an underscore), so every Linux user got FormVis as an rpm. Nobody had decided that.

The order now. On Linux `artifact_as` takes the file with the lowest `LinuxPackage::rank`: the chosen kind first, then `ORDER` (AppImage, deb, rpm), then anything else in the catalogue's order (a zip, as FormCut and FormSlot have). `Auto`, the default, has no chosen kind, so it is that order alone: the AppImage is one file that carries what it needs and runs where it sits, which is what FormPortal's own folder per version wants; a deb or an rpm is unpacked there without the system's package manager. A chosen kind an app does not have falls to the same order, so nothing becomes impossible to install. macOS and Windows take the first file as before.

Where the choice is kept. `Preferences::linux_package`, written `auto`, `appimage`, `deb` or `rpm`. A word this version does not know reads as `auto` (`serde(other)`), so a file written by a later version cannot make this one refuse all preferences. The chosen kind also sits in one process-wide value (`LINUX_PACKAGE`, set by `LinuxPackage::prefer`, read by `preferred`), because `artifact_for` is asked through `Catalog::view`, `versions` and the install paths with a `Platform` and nothing else, and `Platform::current` is already a fact of the process. `Portal::preferences` and `set_preferences` both set it, so reading or saving preferences is what makes the choice take hold; the command line reads preferences once when it starts.

The fix that had to come with it. Repair asked "is the installed file still the catalogue's file" by taking `artifact_for` and comparing its SHA-256. With a choice, the file `artifact_for` names can be another kind than the one installed, and repair would have said the catalogue no longer offers it. `artifact_installed` finds the release's file by the installed SHA-256 instead.

Not changed: an app already installed keeps its file. The choice applies at the next install or update of that app. Why the unpacked FormVis rpm did not stay open is not looked into here.

Run on Linux with the built command line and the live catalogue: with no preference, FormVis takes `FormVis_2.8.1_amd64.AppImage` (it was the rpm), FormMCP its AppImage, FormCut and FormSlot their zip; `deb` and `rpm` take that kind for FormVis and FormMCP and leave the two zips; `auto` returns to the first row; `flatpak` is refused by name; a kept file saying `snap` reads as `auto` with its other settings intact.

## after v0.71.8 · a command line program installs and opens {#command-line}
- refers-to: src/installers.rs :: `visible`, `dmg` · src/launch.rs :: `guide_name`, `guide`, `in_terminal`, `GUIDE_DEPTH`, `TERMINALS`, `NEW_CONSOLE_WINDOW` · src/portal.rs :: `launch_target`, `start_with`
- kind: feature
- logged: after v0.71.8 · 2026-11-25

The owner: FormSlot could not be installed from FormPortal. On a Mac the install failed with "the disk image holds no .app". FormSlot is a command line program with a plugin for coding agents, so its disk image holds `formslot`, `formslot_oc_install`, `Install formslot.command`, the licence files and the `plugin` and `data` folders, and no app bundle.

Unpacking. `dmg` reads the image's top level through `visible`, which leaves out names that start with a dot (`.DS_Store`, `.fseventsd`, `.Trashes`, a background folder) and links (the `Applications` shortcut). When the image holds app bundles, only those are copied, as before. When it holds none, every visible item is copied, so a command line package lands in its version folder whole. An image with nothing visible is refused with "the disk image holds nothing to install".

Opening. A package may carry a guided installer named for the product: `Install <product>.command` on macOS and Linux, `Install <product>.bat` on Windows (`guide_name`, compared in lower case). `guide` looks for it in the version folder and, when that folder holds exactly one folder that is not an app bundle, one level down, up to `GUIDE_DEPTH` levels, because a zip or an archive unpacks into one named folder and FormPortal may have written `form-app.json` beside it. `launch_target` returns the guide before anything else: on Windows the old order stopped at "is a console program, not the app's window", and on Linux it would have picked the first runnable file and started it with no window. No Form app with a window ships a file of that name, so their order is unchanged.

Starting it. `start_with` knows the target is the guide (`guided`). macOS: `open` hands a `.command` file to Terminal, which runs it, so the call is the one already there. Windows: the `.bat` starts with `NEW_CONSOLE_WINDOW` (0x10, a new console of its own) where an app's program gets `NO_CONSOLE_WINDOW`; the stray-helper sweep is skipped and a zero exit inside the settle time is not reported as "did not stay open", since closing the installer's window is not a failure. Linux: `in_terminal` starts the first of `TERMINALS` found on PATH with its run flag and the script; with none it starts nothing and says to run the file in a terminal. A file handed to Open is not passed to a guide.

Not covered here: the catalogue offers no Linux file for FormSlot (its Linux build is a `.tar.gz`, which `releases.rs :: skipped` and formcompiler's catalogue both leave out), so Linux has nothing to install yet. Not compiled for Windows in the sandbox this was written in (no C compiler for that target); formcompiler's build is the first compile of the one changed Windows line.

Rehearsed on Linux with stand-ins for `hdiutil` and `ditto`: FormSlot's layout unpacks to its eight items and `guide` finds `Install formslot.command`; an image with `FormNET.app`, a dot file and an `Applications` link unpacks to `FormNET.app` only and has no guide; an image with only dot entries is refused.

## after v0.71.6 · the built-in schedule: two groups change places {#schedule-25-november}
- refers-to: catalog/schedule.json :: `releases` (Group 6, Group 7) · src/site.rs :: `SCHEDULE` · ../cli/src/ops.rs :: `SCHEDULE`
- kind: change, data only
- logged: after v0.71.6 · 2026-11-25

The owner's schedule of 25 November: FormNET, FormSlot and FormSubstrate are Group 6 and go out on 25 November; FormPromo, FormRig and FormCraft are Group 7 and go out on 28 November. Before, the two lists were the other way round. Only the two `apps` lists changed places: the labels, the two times (12:00 in New York on each day) and every other group are as they were, so the dates On the way shows are the same and only which three apps belong to which date differs. The file is compiled into the engine and the command line with `include_str!`, so no source line changed. No test names an app of either group. FormPortal still shows an app only once the signed catalogue lists it; the schedule decides which date an app is counted under, not whether it is shown.

## after v0.71.5 · the unsealed-allowed test holds the environment lock {#stand-in-lock}
- refers-to: core/tests/agent_access.rs :: allowed_without_a_valid_seal_never_lets_an_agent_through, a_choice_sealed_by_the_window_holds_and_one_changed_outside_it_goes_back_to_ask · core/tests/support/mod.rs :: env_lock
- kind: fix, test file only
- logged: after v0.71.5 · 2026-11-23

The owner's CI failed on 0.71.4 in `cargo test --locked -p formportal-core -p formportal-cli --features seal-stand-in`: `allowed_without_a_valid_seal_never_lets_an_agent_through` expected "The system keychain is not available" (line 60 of the file) and got a refusal ending "The saved agent permission was changed outside FormPortal, so it is back to Ask." No engine source was at fault. `a_choice_sealed_by_the_window_holds_...` sets `FORMPORTAL_SEAL_STAND_IN` for the whole test program under `env_lock()` and removes it at its end, while the unsealed-allowed test took no lock: it read the view once, with the setting unset (seal "unavailable"), then asked the gate four times, and when the other test set the setting between two of those calls the gate saw a key file and answered "broken". It passed on 0.71.3 by timing. The test now takes `env_lock()` as its first statement, so it runs entirely before or entirely after the sealing test. The other three tests of the file are not held: with no saved file `read` answers "none" without asking for a key, with a file that cannot be parsed it answers "broken" without asking for a key, and the blocked-without-a-seal test only asserts that a refusal comes, which it does whether the key setting is there or not.

## after v0.71.2 · keys and the GitHub token are kept the way FormVis keeps them {#keys-store}
- refers-to: src/keys.rs :: `Slot`, `fetch`, `put`, `forget`, `summary`, `held`, `meta`, `set_meta`, `list`, `present`, `store_reads` · src/github.rs :: `SLOT`, `store`, `token`, `connected`, `token_at_hand`, `status`, `sign_out`, `start`, `signed_in` · src/share.rs :: `shares` · src/access.rs :: `seal_key` · src/stock.rs :: the missing-key message
- kind: fix
- logged: after v0.71.2 · 2026-11-22

The owner: the keys "need to use keyring properly like formvis does". FormVis 1.52.5 and 1.98.9 (`backend/app/services/secrets.py`): the password store is reached only when the person saves or removes a key or a feature uses one; status checks answer from `keys.json` (which keys, their last four characters, never a key); a key read or saved this session is held in memory; a name the index does not list is asked of the store at most once a session; where there is no store, or it fails, the key goes to a user-only file and is moved to the store the first time a feature uses it. FormPortal's `keys.rs` did none of that: `present()` read the keychain on every status check (every Stock and Fonts visit, and `stock::sources`), and with no keychain a key was refused.

- `keys.json` in FormPortal's folder (written 0600 through a temporary file and a rename): per name `last4`, `kept` (`system` or `file`) and, for GitHub, `meta` (login, name, scopes). `keys-private.json` beside it is the user-only file (0600 on macOS and Linux; on Windows it is in the user's own profile folder, as the whole data folder is), removed when its last key goes.
- `summary` (all status: `list`, `present`, `github::connected`, `github::status`) reads only those two files. `fetch` (a search with a keyed source, Browse Google Fonts, sharing, the fork) answers from the session first, then the keychain when the index says `system` (a store that does not answer falls back to the file; one that answers "no such key" drops the index entry), then a file copy, which it moves into the keychain (set, read back, index, then the file copy goes), then, once a session, the keychain for a key an earlier FormPortal saved with no index entry. `put` tries the keychain with a read-back and falls to the file; `forget` clears the keychain, the index, the session and the file.
- GitHub: Profile shows the account from the index, with no keychain read and no request; `poll` stores the token with the account; `signed_in` (sharing, the fork) reads the token through `fetch` and refreshes the stored account. `start` no longer checks the keychain before showing a code, since a computer without one now keeps the token in the file. Files' invitation check runs only when the token is already at hand this session (held or in the file), so opening Files never asks the keychain.
- A key or token saved by 0.71.0 to 0.71.2 has no index entry, so status shows it as not kept until it is saved again or a feature asks for it once; saving it again is the plain way back. Nothing else is migrated: reading the keychain at start to find old entries is exactly what this change stops.
- Seal (`access.rs`): FormVis's `seal.py` reads the store once per process (`_CACHE`) and, with no store, lets the saved values stand. FormPortal's read the keychain on every `access::read` and `gate`, so a long-running MCP server asked on every gated tool call; `seal_key` now holds the first answer for the process (re-asked only to create the key), as FormVis does, except under `seal-stand-in`, whose tests change the stand-in file within one process. Where there is no keychain, FormPortal still treats a saved Allowed as Ask: a person notices (outside agents cannot be allowed on such a computer), and it is left so on purpose, because a seal kept beside the file it seals would protect nothing. The owner decides.
- No test covered keys; none was changed. `store_reads` counts keychain reads in the session, for a later test.

## after v0.71.0 · github_client.txt carries the GitHub app's client id {#github-client}
- refers-to: github_client.txt · src/github.rs :: `CLIENT_FILE`, `client_id`, `status`
- kind: change
- logged: after v0.71.0 · 2026-11-21

The owner registered the OAuth app under the nodemode-dev organisation (device flow on, user tokens that do not expire); its client id, a public value, is the file's first non-comment line, so `client_id()` is `Some` and `status()` reports `configured: true`. The comment named the nodemode-ai organisation and now names nodemode-dev. Nothing else changes at start: `status` runs only when Profile is opened, and with no token kept it reads the keychain entry and sends nothing; the device flow (`start`, `poll`) runs only after Connect to GitHub. A person who has connected gets one `GET api.github.com/user` each time Profile is opened, to show who is connected, and the invitations check when Files is opened (`shares`), as before; both need a kept token, which only Connect puts there. `FORMPORTAL_GITHUB_CLIENT_ID` still overrides the file.

## after v0.71.0 · formai.studio is asked only when the person turned that on, and the launch is seen in the catalogue {#site-ask}
- refers-to: src/site.rs :: `upcoming`, `kept_supporter`, `launch_done`, `seen_launch`, `Portal::upcoming`, `Portal::supporter` · src/prefs.rs :: `Preferences::ask_site` · src/portal.rs :: `catalog`, `catalog_kept`
- kind: change
- logged: after v0.71.0 · 2026-11-21

The owner, told that 0.71.0 asked once at start and again on Home after 15 minutes: "it should only ask ONCE and only if turned on - it should be off by default.... if the user turns it on it should only ask at the start".

- `Preferences::ask_site`, `#[serde(default)]` false, so a preferences file from 0.70.2 or 0.71.0 reads as off.
- `upcoming(root, ask)`: `ask` false never touches the network and returns what `site.json` keeps (or an unknown view carrying `launched`). `ask` true asks, guarded only by the 60-second `RETRY` against a double press; the 15-minute freshness (`UPCOMING_FRESH`) is gone because the caller now decides when to ask (once per start, in the interface).
- `Portal::supporter(code, ask)`: a given code is always checked (the person pressed Check); no code with `ask` checks the stored code once, forced; no code without `ask` is `kept_supporter`, no network: the kept answer while `usable` (7 days after the check, or `until` if sooner; a "no" for 24 hours), otherwise the new state `unchecked`, which the interface turns into "press Check again". So names never vanish without that sentence.
- `launch_done(catalog, at)`: true when every id of the built-in schedule's dated, unsealed groups (aliases as the CLI maps them, `formai` skipped) is live (stable or beta, available or another platform) in the catalogue, every scheduled `names` entry matches a live product by folded name (or its folded id is a prefix of the name), the sealed group's date has passed, and a live product exists that the built-in registry does not know and that is not one of those names. The schedule and registry are included at build time, so a newer FormPortal brings a newer schedule. Nothing names or guesses the sealed release. `seen_launch` records `launched` the first time it holds (never on a fixture catalogue), called after every successful `catalog` and `catalog_kept`; the site's `launch.complete` still records it too, whichever comes first.

Decided against: a process-wide "asked already" flag in the engine (the window's switch, turned on mid-run, must ask once then, and the CLI's explicit flag must always ask); keeping the 15-minute freshness as a second guard (with asking once per start it could only ever stop a request the person wanted).

## v0.71.0 · the Files inspector's text facts, current hash and Download come from the engine {#inspector}
- refers-to: src/files.rs :: `file_text`, `file_hash`, `file_download`, `show_download`, `scanned_project`, `downloads_folder`
- kind: feature
- logged: v0.71.0 · 2026-11-21

The inspector the promo shows lists a text project's lines and words with its first lines, the SHA-256 of the file as it is now beside the last kept one, and a Download button. All three are engine calls so the window and any later surface share one behaviour.

- One gate for all three, `scanned_project`: the path must exist as a regular file (or a folder), its canonical form must sit inside a canonical projects folder no deeper than the scan walks, with no dot-named part, and its extension must be one of the registry's project extensions. That is exactly what `scan_files` can list, so nothing outside the user's Files folders is read, hashed or copied, and a symlink cannot lead out (canonicalize before the prefix test).
- Text: at most 64 KB are read (`TEXT_LIMIT`). The file counts as text when its extension is a known project kind (the gate) and those bytes hold no NUL and are valid UTF-8; a character cut by the 64 KB cap is allowed only when the file is longer than the cap. Lines are `str::lines`, words are whitespace-separated runs; `whole` says whether the counts cover the whole file. The preview is the first 12 lines, each capped at 160 characters. The interface sets it with `textContent`.
- Hash: streamed through the existing `sha256_file` for files up to 2 GiB (`HASH_LIMIT`); past that the answer carries `sha256: null` and the limit, and the interface says it is too large to hash here.
- Download: copies into `~/Downloads` (created if missing) under the project's own name, opened with `create_new` so nothing is ever overwritten; a taken name becomes `name (2).ext` and so on. A folder project is zipped by the engine (the `zip` crate already in use, deflate) into `name.zip`. A failed copy removes its partial file. `show_download` reveals only a file directly inside the Downloads folder, the same open -R / explorer /select / xdg-open shape as the stock and templates reveals.

Decided against: hashing in the scan (a scan of 5,000 files would read every byte each time); a single combined command (the text answer is quick and the hash can take seconds, so they arrive separately); reading the text by MIME sniffing (known kinds plus UTF-8 instead).

## v0.71.0 · a file the download server does not serve is reported as that, not as a wrong hash {#not-served}
- refers-to: src/download.rs :: download, answer, hop, fetcher · src/error.rs :: CoreError::NotServed, Unserved
- kind: fix
- logged: v0.71.0 · 2026-11-21

On 21 November FormFabric 0.30.0 was in the catalogue with correct hashes and its files were in the store, but dl.formai.studio was not yet set to serve FormFabric's folder and answered every path under it with a 302 to the website's download page. `download` followed the redirect (ureq's own, five hops, no check of where it went), wrote the page to the `.part` file, hashed it and said "formfabric-0.30.0-macos-arm64.dmg does not match the catalogue: expected SHA-256 7d03...3269, found a337...f053. It was not installed". True, and it read as a tampered file where the truth was that the server did not have the file yet.

`download` now asks through `answer`, which runs before anything is written. It uses its own agent with `redirects(0)` and follows the redirects by hand, up to six hops, each hop through `check_url` (https, or http on this computer), the way `releases.rs` already does; `hop` turns an absolute or a root-relative `Location` into the next address. Redirects are not refused because they leave the host: GitHub's release downloads, which the catalogue's discovered releases use, legitimately hand the file from github.com to its own download host, so a rule by host would break them. The answer that finally arrives is judged instead, and each of these is a new `CoreError::NotServed { file, answer }` before a byte is written or hashed:

- `Unserved::Page`: the final answer's `Content-Type` is `text/html` or `application/xhtml+xml` (the case of 21 November: a redirect that lands on a page).
- `Unserved::Missing`: the status is 404 or 410.
- `Unserved::Other`: a redirect with no usable `Location`, more than six hops (a loop), a success status other than 200 and 206, or a `Content-Length` far from the catalogue's `bytes` (more than half off the expected size; for a 206 the expected size is `bytes` minus what is already held). A real file cannot differ from `bytes` at all, but "far" leaves a corrupted or swapped real file with a slightly different size to the hash check, which keeps today's sentence for it.

Other statuses are untouched and still read "the download did not complete: [address]: status code 503": a 503, a 429 or a 5xx is not the server saying it does not have the file, and `extensions.rs` (`unreachable`) still keys on the text of a 401 or 403. A real wrong hash on a real file keeps today's `CoreError::Hash` and today's sentence. Nothing unverified is kept or run: the `.part` is renamed only after the hash matches, as before. A partial file left by an earlier interrupted download of the same file is left where it is when the server answers with a page, so the download resumes when the server has the file again; the answer that was not the file is never written to it.

The sentence is one fact per sentence, the file name once, and no full stop at the end, as the other engine sentences, because the interface adds one (`Could not update {list}.`) and shows the sentence as the engine wrote it (it does not pass engine sentences through `t()`, so there is nothing to translate):

    The download server does not have [file] yet. It answered with a web page instead of the file. Nothing was installed. This usually clears within the hour. Try again later

The second sentence is, for the other two answers, "It answered that the file is not there" and "It answered with something other than the file".

The family rule says to try the next address when one gives a wrong hash and to stop only when none verifies. This engine has one address per artifact (`Artifact.url`; the catalogue schema has no second one, and the mirror and the fonts, media and extension downloads all go through the same `download`), so there is no next address to try: the rule's other half, nothing unverified kept or run, holds, and the first and only address is named by the sentence only through the file. When the catalogue grows a second address, `answer` is the one function to call per address, and `NotServed` and `Hash` are the two errors to move on from.

Seen with the install example against a local server (loopback, ephemeral port), the engine built from this tree: a plain file installs and its hash verifies; a two-hop redirect to the real file installs; a 302 to an absolute address that serves a page, a 302 to a root-relative page, and a 200 with `Content-Type: Text/HTML` each give the new sentence with nothing left in `downloads`; a 404 gives it with "It answered that the file is not there"; a 200 of 5 bytes where 3124 are listed, a redirect loop and a 302 with no `Location` give it with "something other than the file"; a same-size file with one byte changed gives today's wrong-hash sentence and leaves nothing; a 503 and a 403 give today's "the download did not complete" sentence; a redirect to an `http://` address elsewhere is refused by `check_url`; a held 1000-byte `.part` resumes through a `206` and installs.

Decided against: refusing every cross-host redirect (breaks the GitHub release downloads); sniffing the first bytes of the body for `<html` after a failed hash (the content type and the size cover the cases seen, and a sniff would turn some real wrong files into "not served"); mapping 401, 403, 429 and 5xx to the new sentence (the server did answer, and not with "not here"); deleting an older `.part` on a page answer (it is a valid start of the real file); adding a second address (the catalogue has none, and inventing one is not this change's to make); changing `fetch_bytes`, which reads the signed catalogue and small manifests and has its own hash or signature check.

Not changed and worth a look by whoever owns it: `agents.rs` `fetch_app_file` fetches an app's agent manifest with `fetch_bytes`, so a download host that answers that file with a page would still give a `CoreError::Hash` for the manifest. `extensions.rs` `unreachable` has a "404" arm that a package download can no longer reach (a 404 now gives `NotServed`); the old sentence "the registry is private or unreachable: [address] answered 404" is gone for packages, and one arm for `CoreError::NotServed` there would bring it back if wanted.

## v0.71.0 · an install and a rollback report each step as it happens {#install-steps}
- refers-to: src/download.rs :: download, download_stepped · src/portal.rs :: recheck_kept, install_from_stepped, install_with, install_with_stepped, rollback, rollback_stepped
- kind: feature
- logged: v0.71.0 · 2026-11-21

The interface's steps card ticks a step only when the engine says it happened, so the engine now says so. Before, an install reported bytes and nothing else. Each stepped function takes `step: &mut dyn FnMut(&'static str, String)`, called with a step id and one raw value; the interface writes the sentence, so no English leaves the engine and the value can be shown as data.

- `download_stepped`: `address` with the URL right after `check_url` passes (or before reading a bundled starter-library file), `download` with the byte count on disk once the file is complete (also when a complete file was already in `downloads`), `sha256` with the computed digest once it equals the catalogue's. A mismatch still fails with `CoreError::Hash` and reports nothing, so the card's failing step is the comparison. The not-served check (#not-served) runs after `address` and before any byte is written.
- `install_with_stepped`: `unpack` with the staging folder once the archive is unpacked and the agent manifest (when there is one) is beside it; `place` with the version kept to go back to (empty when none) once the state that records the swap is saved.
- `rollback_stepped`: `find` with the kept version's folder once it is known to exist; `swap` with the version now kept once the state is saved; `hold` only when automatic updates were really held (going back to an older version). Going back to a newer one does not hold, and the interface says "Not needed" for that line instead of ticking it.
- `recheck_kept(url, allow_unsigned) -> Result<bool>`: verifies the kept catalogue file against its signature again (the same keys and policy `catalog_kept` uses) and answers whether it was signed. The shell calls it at the start of an install, because the catalogue the install uses may be the one held in memory for a few minutes, so "Check the kept catalogue's signature again" is a real check, not a label.

`download`, `install_with` and `rollback` keep their signatures and call the stepped versions with a closure that does nothing, so the CLI, repair, fonts, media, mirror and extensions are unchanged. `install_from_stepped` mirrors `install_from`.

Decided against: a step enum in the engine's public types (the ids are a closed set of seven plus three, used only by the event; a `&'static str` keeps `lib.rs` untouched); ticking "Pick the file" inside the engine (the choice is made by the shell command from the catalogue view, so the shell reports it); a step for the signature check of the downloaded file itself (artifacts are checked by SHA-256 against the signed catalogue, which is what the card's fifth step says).

## v0.71.0 · the user's own API keys for outside services are kept in the system keychain {#provider-keys}
- refers-to: src/keys.rs :: PROVIDERS, KeyState, set, get, clear, present, list, entry, clean, keychain · src/lib.rs :: keys
- kind: feature
- logged: v0.71.0 · 2026-11-21

Stock media, fonts and any later feature that talks to an outside service with a key the person owns (Pexels, Pixabay, Freesound, Google Fonts) read it from one place. The keychain service is `FormPortal keys` and the account is the provider id, so each key is its own keychain item beside, and never mixed with, the GitHub sign-in (`FormPortal GitHub`). It uses the `keyring` crate `github.rs` already uses, with the same platform features; no dependency was added.

`PROVIDERS` is the closed list, in the order the interface shows it: `pexels`, `pixabay`, `freesound`, `google-fonts`. Every function refuses or ignores any other id, and the refusal sentence does not repeat what it was given, so a key passed where a provider id belongs (the arguments swapped) can never come back in a message.

`set` checks the provider first, then trims the key and refuses an empty one, one longer than 256 characters, or one holding anything but printable ASCII without spaces (`is_ascii_graphic`, 0x21 to 0x7E). Real keys of the four services are hex or base64 style tokens well inside that, and a space or a line break inside a pasted key is nearly always a paste of two things; refusing it is kinder than sending a request the service answers with a bare 401. `get` is for the engine only: it gives `None` for an unknown provider, an empty item or a keychain that cannot be reached, and no command passes its answer to the interface. `present` is `get(..).is_some()`; the keychain has no "exists" question that does not read the item. `list` gives one `KeyState { provider, present }` per provider in the `PROVIDERS` order; it is the only shape the interface ever sees. `clear` succeeds when nothing was kept, as `github::sign_out` does.

A keychain that cannot be used says "the system keychain is not available (reason); FormPortal does not keep an API key anywhere else", the sentence `github.rs` has with the thing kept swapped. The key is never logged, never in an error, never written to a file or an environment variable. The variant is `CoreError::Invalid`: `Account` prefixes every sentence with "GitHub sign-in:", `Policy` and `Unavailable` mean other things, and `Invalid` is already the plain-sentence variant (the assistant uses it for its refusals and its runtime failures alike). No variant was added, so no `Display` arm changed.

Decided against: an environment variable that overrides the keychain (it would be a second place a key lives, and a process list shows it); keeping an encrypted file when the keychain is missing (the privacy rule says a key the person gives is kept in the keychain or not at all, and the sentence says so); a `verify` call that sends the key to the service (nothing phones home from this module; each feature checks its own key when it first uses it).

The keychain itself cannot be exercised on the build machine (no secret service runs there), so nothing here was run against a real keychain: the module compiles and `cargo test` passes, and the keychain calls are the same three (`set_password`, `get_password`, `delete_credential`) `github.rs` already makes. What should be tested, on a machine with a keychain: set then list shows `present`; set with a space, an empty string, 257 characters and a non-ASCII character each refuse and change nothing; clear twice succeeds twice; an unknown provider is refused by `set`, `clear` and ignored by `get`, `present`.

## v0.71.0 · Fontsource and Google Fonts as font sources in the engine {#web-fonts}
- refers-to: src/fonts.rs :: `web_catalogue`, `web_family`, `web_preview`, `Portal::install_web_font`, `FontSource::{Fontsource, Google}`, `InstalledFont.licence_file` · src/links.rs :: `EXACT`
- kind: feature
- logged: v0.71.0 · 2026-11-21

The owner asked for Fontsource and the Google Fonts Developer API beside the bundled font library. Every request is made by the engine with the shared `ureq` agent (4 s connect, 20 s whole request) to five documented prefixes only: `https://api.fontsource.org/v1/fonts`, `https://cdn.jsdelivr.net/fontsource/fonts/`, `https://cdn.jsdelivr.net/npm/@fontsource/`, `https://www.googleapis.com/webfonts/v1/webfonts?`, `https://fonts.gstatic.com/s/`. Size caps: catalogue 24 MB, metadata and licence 256 KB, preview face 4 MB, installed face 16 MB. A transport or status error is rewritten to the service name and code, so the Google key in the query string never reaches a message or a log. The key is read from the keychain (`keys::get("google-fonts")`, #provider-keys) inside the engine and never returned. Catalogues and family details are cached in memory for 30 minutes; the Google cache is keyed by a SHA-256 of the key, so a new key reloads it.

- Licence: neither API documents a licence or designer field (Fontsource `/v1/fonts/{id}` lists id, family, subsets, weights, styles, unicodeRange, defSubset, variable, lastModified, category, version, type, variants; Google lists family, variants, subsets, files, category, version, lastModified, menu, axes). Fontsource's migration guide documents the package `metadata.json` `license` object (`type`, `url`, `attribution`), so the engine reads `cdn.jsdelivr.net/npm/@fontsource/{id}@latest/metadata.json` for both sources (Google families by their slug) and the package `LICENSE` for the text saved beside the files as `FormPortal-{Family}-LICENCE.txt`. A family without a stated licence is shown and not installed; a stated licence outside OFL-1.1, Apache-2.0 and MIT is shown and not installed, the rule the bundled library already follows. The attribution line stands in for the designer.
- Install: Fontsource serves TTF per subset, so a Fontsource family installs its default subset (`defSubset`) and the page says which. Google files are whole-family TTFs; `http://` file links are moved to `https://`. Each file is checked with `font_kind` (TTF or OTF only) before it is copied into `font_dir()`, recorded with `family_id` `fontsource:{id}` or `google:{id}`, and removed by the existing `remove_font`, which now also deletes the licence file once no style of that family is left.
- Preview: the engine returns the face (WOFF2 for Fontsource, TTF for Google) as base64; the page builds a `FontFace` from the bytes, so the content security policy is unchanged.
- Links: Google Cloud's credentials page, where the key is made, joins `EXACT`.

Decided against: a new module and `lib.rs` line (kept in `fonts.rs`); Google's `X-Goog-Api-Key` header (the documentation names the `key` parameter); treating every Google family as OFL because Google's FAQ says its fonts are open (not per family, so not stated).

## v0.71.0 · stock.rs: searching Pexels, Pixabay, Openverse, Freesound and ccMixter from the engine {#stock}
- refers-to: src/stock.rs :: SOURCES, SourceInfo, StockItem, StockPage, sources, search, preview, preview_data_url, save, show_in_folder, take_turn, cache, held · src/lib.rs :: stock · src/media.rs :: remember_saved
- kind: feature
- logged: v0.71.0 · 2026-11-21

All stock requests are made here, never by the webview. Five sources, each offering only what its documented public API serves: Pexels (photos, video; the user's key), Pixabay (images, video; the user's key; its API documents no music or sound endpoint), Openverse (images, audio; no key, anonymous), Freesound (sounds; the user's API key as `Authorization: Token`), ccMixter (music; no key, the ccHost query API). Keys come from `keys::get` (#provider-keys) and nothing else; they go only in the request to their own service (Pexels `Authorization` header, Pixabay `key` query parameter as its documentation asks, Freesound `Authorization: Token`), never into an answer, an error, a cache key or a file.

Endpoints: `https://api.pexels.com/v1/search`, `https://api.pexels.com/v1/videos/search`, `https://pixabay.com/api/`, `https://pixabay.com/api/videos/`, `https://api.openverse.org/v1/images/`, `https://api.openverse.org/v1/audio/`, `https://freesound.org/apiv2/search/`, `https://ccmixter.org/api/query?f=json`. The hosts are literals; no URL from the interface is ever fetched. HTTP uses the engine's `ureq` with two agents of its own (answers: 25 s total, 2 redirects; files: 30 s read timeout, 5 redirects); answers are capped at 4 MB, thumbnails at 3 MB, previews at 64 MB, saved files at 2 GB.

Rate limits and paging follow each documentation: a sliding window per source (Pexels 200 an hour, Pixabay 100 a minute, Freesound 60 a minute; Openverse 60 an hour and ccMixter 60 a minute as a polite local ceiling because neither documents a number), a 429 or a 401/403 turns into a plain sentence. Every answer is kept in memory for 24 hours keyed by source, kind, query and page (Pixabay requires 24 hours of caching; the others simply gain from it), at most 240 pages. Paging: Pexels `next_page`, Pixabay `page * per_page < totalHits`, Openverse `page < page_count` with the anonymous page size of 20, Freesound `next`, ccMixter `limit`/`offset` with "more" while a full page comes back. Pages stop at 40.

Results are held in memory by id (`source:kind:id`) with their thumbnail, preview and best file addresses; the interface asks for a preview or a save by id only, so the engine fetches only addresses a documented API answer gave it. Previews come back as a data URL (as `media_thumb` already does) which the interface turns into a blob URL; the content security policy is unchanged. Proxying was chosen over listing media hosts because Openverse's files live on any host its providers use (Flickr, Wikimedia, Jamendo and others) and Pexels video links redirect to a CDN, so the hosts are not predictable.

Best file per source: Pexels photo `src.original`, Pexels video the widest `video/mp4` in `video_files`; Pixabay `largeImageURL` (the larger `imageURL`/`fullHDURL` need full API access) and the first of `videos.large/medium/small/tiny` with a URL; Openverse `url`; Freesound `previews.preview-hq-mp3` (the original download needs OAuth2, which a token key cannot do; the file note says so); ccMixter the first `files[]` with `file_format_info.mime_type` `audio/mpeg`, else any audio file. Saved files go into the Library folder the stock page already saves to (`media::library_dir()`, under `image`, `video` or `audio`), streamed to a hidden `.part` file then renamed, with `NAME.credit.txt` beside it (title, author, author page, source, page, original page for Openverse, licence, licence text address, NC/ND limits in words, what the file is, the credit line). The save is recorded in `credits.json` through `media::remember_saved`, so the existing "Saved in your Library" list and Remove work for it unchanged.

Licences are shown as each API states them: Openverse `license` + `license_version` (cc0, pdm, sampling+ named in words), Freesound and ccMixter from the Creative Commons address they give, Pexels "Pexels License", Pixabay "Pixabay Content License". `nc` and `nd` flags travel with every result. Credit lines follow the services: "Photo by NAME on Pexels" (Pexels guideline), "Image by NAME from Pixabay", Openverse's own `attribution` text, and title, author, licence, source and page for Freesound and ccMixter.

`show_in_folder` opens the system file manager at a file only if it lies inside the Library folder.

Decided against: fetching in the webview with hosts added to `img-src`/`media-src` (unpredictable hosts, and the key would have to reach the webview for Pexels and Freesound); refusing NC and ND items (they are shown with their licence in plain words, as asked); Openverse registration (anonymous is what openverse.org itself uses); scraping any page.

Not exercised here: no request to any of the five services was made from this machine; the field names are from each service's documentation (ccMixter's per-upload fields beyond `upload_name`, `user_real_name`, `file_name` and `files[].download_url` are not listed on its query-api page and follow its known JSON answer).

## v0.71.0 · the five stock sites and Creative Commons licence pages open in the browser {#stock-links}
- refers-to: src/links.rs :: PREFIXES
- kind: feature
- logged: v0.71.0 · 2026-11-21

Seven prefixes, each on its own line: `https://www.pexels.com/`, `https://pixabay.com/`, `https://openverse.org/`, `https://freesound.org/`, `https://ccmixter.org/`, `https://creativecommons.org/licenses/`, `https://creativecommons.org/publicdomain/`. They cover the key pages, each result's page, author pages and licence texts. Openverse results link to their Openverse page rather than the provider's page (that can be any host); the provider page is written into the credit file instead. An author address that is not on the list is shown as plain text.

## v0.71.0 · every Form app's templates and demos from formai-templates, on request {#templates}
- refers-to: src/templates.rs :: TemplateIndex, TemplateApp, TemplateItem, TemplatesView, TemplateDownload, allowed, safe_path, file_url, parse_index, templates_folder, templates_kept, templates_fetch, templates_download, templates_preview, templates_reveal
- kind: decision
- logged: v0.71.0 · 2026-11-21

The owner wants every public Form app's templates and demos, organised per app and an optional download from the new public repository `nodemode-dev/formai-templates`. The index (`index.json`, format `formai-templates`, version 1) and every file are read only from `https://raw.githubusercontent.com/nodemode-dev/formai-templates/main/`; `allowed` refuses any raw.githubusercontent.com address outside `/nodemode-dev/formai-templates/`, and nothing else in the module builds a URL. The engine has no general host allow-list (`check_url` accepts any https), so the limit lives here, on the only code that fetches for templates. Nothing is fetched on its own: `templates_kept` reads the copy kept in `templates.json` under FormPortal's root, and only `templates_fetch` (the "Get the list" and "Check again" buttons) goes to GitHub. The index is not signed (the repository publishes none); trust is the SHA-256 per file in the index, and the index travels over https from GitHub.

`parse_index` keeps only apps with a plain id (`a-z0-9-`) and items whose kind is `template` or `demo`, whose `path` and `preview` pass `safe_path` (under `apps/`, plain components, no `..`, no absolute path, no backslash, no colon, no percent escape) and sit under the item's own `apps/[app id]/`, and whose sha256 is 64 hex characters; anything else is dropped rather than shown. FormSculpt is held back (`HELD_BACK`), per the owner: "excluding the formsculpt templates/demos for now".

`templates_download` takes the item from the kept index, never from the interface. It reads at most `bytes + 1` and stops with "is larger than the ... bytes the templates list states, so nothing was kept"; it hashes while writing a `.part` under `downloads/templates/`, and on a mismatch deletes it and says "does not match the templates list (expected SHA-256 ..., found ...), so nothing was kept" (the shared `Hash` error says "catalogue" and "installed", wrong here). Only then is the file moved into `[folder]/Templates/[app id]/`, where `[folder]` is the first of the person's Files folders, else `~/Documents/Form` (`files::suggested_folder`), the same choice `web_plan` and `use_template` make, so a downloaded template also shows in Files. An existing name gets " 2", " 3". A `.zip` is unpacked only into a new folder named for it (`create_dir`, never an existing one), every entry through `enclosed_name` and `create_new`, so nothing is ever written over or outside; a failed unpack removes that new folder. Downloads are remembered by id so "Show in folder" survives a restart.

`templates_preview` fetches a preview through the existing `thumbnail_data_url` (512 KB cap, PNG, JPEG or WebP sniffed) after the same path check. `templates_reveal` opens the system file manager on a path only when it is inside the Templates folder: `open -R` on macOS, `explorer /select,` on Windows, `xdg-open` on the parent folder elsewhere.

Decided against: unpacking zips over an existing folder to "update" a template (the owner's rule says never); a general allow-list change in `download.rs` (it would touch every other fetch); downloading a whole app as one archive (the repository has no such file; "Download all" is the items one after the other, each checked).

## v0.71.0 · github: the registry fork, one agent with time limits, token requests only to GitHub {#registry-fork}
- refers-to: src/github.rs :: `FORK_SCOPE`, `REGISTRY`, `Fork`, `fork_registry`, `agent`, `guard`, `signed_in`
- kind: feature + hardening
- logged: v0.71.0 · 2026-11-21

Before this change the sign-in was the device flow (`POST github.com/login/device/code`, `POST github.com/login/oauth/access_token`), `GET api.github.com/user` for the login and the `X-OAuth-Scopes`, the token kept in the keychain under `FormPortal GitHub`/`token`, scopes `read:user` and `repo` (sharing: private repos, invitations, contents, the formportal-public repo). Requests went through bare `ureq` calls without a time limit, and any https host was accepted. Now every request in this module goes through one agent (connect 10 s, read 30 s, write 30 s; per-read, so a 100 MB shared file still downloads) and `guard` allows only `https://github.com/`, `https://api.github.com/` or the loopback stand-in. `fork_registry` needs `public_repo` (or `repo`), looks at `GET /repos/{login}/form.ext-registry` and returns it as existing when its parent is `nodemode-dev/form.ext-registry`; otherwise `POST /repos/nodemode-dev/form.ext-registry/forks` with `default_branch_only`. Messages say Profile and connect instead of Account and sign in.

Decided against: a CLI command for the fork (not asked); restricting `web()` itself, which releases.rs also uses for download addresses.

## v0.71.0 · links: GitHub's application settings and the person's registry fork may open {#fork-links}
- refers-to: src/links.rs :: `EXACT`, `shared_repository`
- kind: change
- logged: v0.71.0 · 2026-11-21

`open_links` checks every link the interface opens. `https://github.com/settings/applications` (how to revoke after Disconnect) joins `EXACT`, and `https://github.com/<owner>/form.ext-registry` joins the shared-repository rule so the fork's address opens. A fork GitHub had to rename (for example `form.ext-registry-1`) is still refused by the shell; the address is shown either way.

## v0.71.0 · site: the v1 supporter code shape {#code-v1}
- refers-to: src/site.rs :: `code_ok`
- kind: change
- logged: v0.71.0 · 2026-11-21

A supporter code of the newer shape is `v1.` + ten digits + `.` + 32 hex + `.` + 43 base64url; `code_ok` accepted only `d1.`. It now accepts `v1` with exactly ten digits as well; the `d1` rule and the other two parts are unchanged.

## v0.71.0 · the site's sealed day and the moment the launch is complete {#sealed-launch}
- refers-to: src/site.rs :: `Day.sealed`, `Upcoming.complete`, `Kept.launched`, `UpcomingView.launched`, `read_upcoming`, `read_tiles`, `upcoming`; src/links.rs :: `PREFIXES`
- kind: feature
- logged: v0.71.0 · 2026-11-21

`/api/upcoming` may now carry `"sealed": true` on a dated entry and `"launch": {"complete": bool}` on the document (the contract agreed with the site). A sealed day is kept whatever count it sends and counts as one. `launch.complete` true is recorded once, as seconds since the epoch, in `catalog/site.json` (`launched`), the first time a fresh answer says so; it is never cleared, so a later answer with new dated entries keeps the request tile. A missing `launch` is not complete. A supporter tile marked sealed is dropped before its name is read, so no name for the sealed day is ever kept or shown. The allow-list gains one prefix, the replicate-app-request discussion form with its query already begun (`...category=replicate-app-request&`), so only that form can be opened; any other GitHub discussion address stays refused.

Decided against: guessing the sealed release from the clock (the site decides), and a separate state file (site.json already holds the site's answers).

## after v0.67.0 · Antigravity is the fourth agent program {#antigravity}

### agents.rs, assistant.rs, programs.rs · Client::Antigravity, antigravity_args, find_under, last_line, under · data/agent-clients.json
- refers-to: core/src/agents.rs :: Client, CLIENTS, antigravity_config, antigravity_older, json_config, only_older, with_older, write_whole, held, own_state, connect_own, connect_agents, client_state, put, take, json_file_put, json_file_take · core/src/assistant.rs :: AGENTS, NONE_FOUND, antigravity_args, ask_agent · core/src/programs.rs :: NO_SYSTEM, find, find_under, searched, last_line, under, search_dirs · core/data/agent-clients.json · core/data/learn-portal.json · core/tests/agent_programs.rs · cli/tests/own_mcp.rs
- kind: feature
- logged: after v0.67.0 · 2026-11-19

Google's Antigravity (the program `agy`) joins Claude Code, Codex and Cursor everywhere the core has a list: `Client::Antigravity` (written `antigravity`; `Client::parse` also takes `agy`), a fourth row in `data/agent-clients.json`, and a fourth entry in `assistant::AGENTS`. It is found the way the other three are, through `programs::find`. FormPortal has no path setting and no override variable for any agent program, so Antigravity has none either.

Its servers live in `~/.gemini/config/mcp_config.json`, the same `mcpServers` object Cursor's file has, so it shares Cursor's arms (`json_config` picks the file) and Cursor's entry shape: `command`, `args`, and `env` only when `FORMPORTAL_ROOT` is set. Everything else in the file stays as written (`json_put`, `json_take`), a file that would not change is not written, and an entry of the name that something else wrote is `taken` and left alone. Guides for earlier versions of the program name `~/.gemini/antigravity-cli/mcp_config.json`. FormPortal never reads or writes that file; when it exists and the documented one does not (`only_older`), the state's `note` says it was seen and left alone, and the result of the connect that creates the documented file says so too (`with_older`).

`write_whole` replaces the two plain writes in `json_file_put` and `json_file_take`: the text goes to a `.part` file beside the real one (a link is followed first, and the file's permissions are kept), then one rename. This also covers Cursor's file.

On Windows nobody has said where the installer puts `agy.exe` beyond "under `%LOCALAPPDATA%`", so `find` falls back to `searched`: `find_under` looks one and two folders below `%LOCALAPPDATA%`, only inside folders whose name contains `antigravity` or `agy`. `find_under` is plain folder reading and was run here on a scratch folder; the Windows call around it was not run.

Ask your agent starts it as `agy -p [guide and question] --output-format text` in the question's folder, with FormPortal's reading server in `.agents/mcp_config.json` there (the workspace file the program reads). No flag that skips its permission question is ever passed. Antigravity asks before a tool it has no rule for, and a run without a terminal cannot ask, so an answer may come back without having read FormPortal; the wiki says so. An exit of 0 with nothing on standard output is reported as no answer, because earlier versions of the program wrote the answer to the terminal instead.

`last_line` is the one place an agent program's error text is reduced to a line (`ask_agent`, and `claude mcp add` in `put`). It skips a line containing `use -[v]S to pass options`: that line is `env` talking about a script's first line, printed after the program's own message, and was being shown as the reason.

`NO_SYSTEM` (`FORMPORTAL_NO_SYSTEM_DIRS`) narrows the known folders to those under the home folder (`under`). It exists for `cli/tests/own_mcp.rs`, which runs the command line with a scratch home and must not find an agent program installed for the whole computer in `/usr/local/bin` or Homebrew's folder. `under` was run in a test; the variable itself was not seen making a difference, because that needs a program in a system folder.

Seen through `formportal-cli` with a stand-in `agy` in scratch homes (`env -i`, `PATH=/usr/bin:/bin`, `FORMPORTAL_NO_SHELL_PATH=1`): `app-agents` reported it with its path; `connect` added one member to a file holding two other servers and two other keys, the rest byte for byte; a second connect left bytes and time unchanged; `disconnect` gave the file back byte for byte; an entry by `npx` was `taken` and untouched; with only the older file present the note appeared and the older file was untouched; with no `agy` nothing was written. For an app's server, the state (`connected`, `taken`, `not-connected`) and `disconnect` were seen against a hand-written file; `connect` for an app needs an installed app and was not run. `ask --client antigravity` returned the stand-in's answer and wrote the workspace file; a stand-in failing with a message followed by the `env` line reported the message. The stand-in was never started by `app-agents`, `connect` or `disconnect`. A real `agy` was never run, and nobody here has seen a real install.

## after v0.66.0 · FormPortal's own MCP server in Claude Code, Codex and Cursor {#own-mcp}

### agents.rs · own_state, own_clients, connect_own, own_command, Launcher::installed, client_rows · data/agent-clients.json
- refers-to: core/src/agents.rs :: OWN_SERVER, OWN_ARG, OwnState, own_command, held, own_state, own_clients, connect_own, Launcher::installed, CLIENT_TABLE, ClientRow, client_rows, client_program, looked_for, codex_block, cursor_entry, put, take, json_file_put, json_file_take, json_put, json_take, json_members · core/data/agent-clients.json · core/tests/own_mcp.rs · cli/tests/own_mcp.rs
- kind: feature
- logged: after v0.66.0 · 2026-11-19

Until now the only code that added FormPortal itself to an agent program was `setup/agents.py`, reached through the repository launcher. `connect_agents` is for an installed app's server: it needs a `form-app.json`, it can only write `app-mcp <product>`, and `ours` knows an entry by the text `app-mcp`.

`connect_own(clients, launcher, connect)` writes or removes the entry named `formportal` (`OWN_SERVER`): the launcher's program with the one argument `mcp` (`OWN_ARG`), in the shape `setup/agents.py` writes for each client (Codex gets `startup_timeout_sec = 600` and `tool_timeout_sec = 3600`; an app's entry keeps 60). `FORMPORTAL_ROOT`, when set, goes into the entry as it does for an app. `Launcher::installed` is the running program, or the AppImage file when `APPIMAGE` and `APPDIR` are set and the running program is inside `APPDIR` (the mount folder goes away when the app closes; another AppImage's variables leaking into a terminal are not taken).

`own_state` gives one of four states per client, with the existing `Link` names: `no-client` (no entry and the program was not found; `note` is the sentence saying where FormPortal looked), `not-connected`, `connected`, `taken` (an entry named `formportal` that something else wrote; left alone). `own_command` is the recognition rule: the arguments are exactly `mcp`, and the command is this launcher's program or a file whose name begins with `formportal` in any case. That covers the app's program on the three systems, the AppImage, `formportal-cli` and the repository's `formportal` and `formportal.bat`, so the entry `./formportal agents install` wrote is updated or removed like FormPortal's own. `current` is true when the entry is exactly what this FormPortal would write; connecting then writes nothing. A connected entry that is not current (another copy's path, other limits) is rewritten by connecting. For Codex and Cursor an entry in the settings file is reported even when the program was not found, so it can still be taken out. Claude Code is read with `claude mcp get formportal` and the lines `Command:` and `Args:` of its answer; when those lines are missing the entry counts as someone else's.

The clients come from one table, `core/data/agent-clients.json` (`client_rows`): id, label, the program names to look for and, per system, app locations to try after the programs. `own_clients` and the command line's default list walk the table, and the interface builds its rows from the same file at build time, so another client is one row there plus its `Client` variant and its settings format here. Programs are found with `programs::find` (never a bare lookup). Cursor is looked for as `cursor`, then `cursor-agent`, then the app at `/Applications/Cursor.app` and `~/Applications/Cursor.app` on macOS and `%LOCALAPPDATA%/Programs/cursor/Cursor.exe` on Windows; those three locations are from memory of Cursor's installers and were not seen on a real machine.

Writing: `write` and `remove` are now thin wrappers over `put` and `take`, which do the work without reading the state again (one `claude mcp get` less per change). Cursor's `mcp.json` is no longer parsed and printed whole, which sorted the person's keys and re-laid the file: `json_put` and `json_take` find the member in the text (`json_members`, a scanner over strings and nesting) and change only that span, with the neighbouring member's indentation. The result is parsed and must equal the intended data, otherwise the old whole-file print is used. A file whose text would not change is not written and gets no backup; removing a name that is not there no longer rewrites the file. Removing the last section of Codex's `config.toml` leaves one newline at the end, so connect then disconnect gives back the same bytes. Backups (`.bak-<seconds>`) are made as before, only when a file is written. An app's Connect goes through the same `put` and `take`, so it gains the same care for Cursor's file.

Seen with stand-in programs in a scratch home (`env -i`, `HOME` under /tmp, `PATH=/usr/bin:/bin`, `FORMPORTAL_NO_SHELL_PATH=1`), through `formportal-cli`: connect appended one section to a `config.toml` that had another server and a profile, added one member to an `mcp.json` that had two servers and two other keys (the rest of both files byte for byte), and ran `claude mcp add --scope user formportal -- <program> mcp`; a second connect left every file's bytes and time unchanged and only asked `claude mcp get`; disconnect gave back both files byte for byte; an entry by `npx`, `node` and `uvx` was reported as taken and nothing was written; with the programs removed each client said where FormPortal looked; the launcher script's entry was shown as connected, replaced by connect and removed by disconnect; one-line, tab-indented, empty and missing `mcp.json` files; `FORMPORTAL_ROOT`; the AppImage variables. Then the tests. The real Claude Code, Codex and Cursor were never started and the real home folder was not written; the exact text of the real `claude mcp get` was not confirmed.

## after v0.65.0 · one function says whether a newer FormPortal exists {#self-newer}

### selfupdate.rs · newer, action
- refers-to: core/src/selfupdate.rs :: PRODUCT, DOWNLOAD_PAGE, Newer, Action, newer, action · cli/src/ops.rs :: updates · src-tauri/src/main.rs :: self_update_check · core/tests/self_update.rs
- kind: fix
- logged: after v0.65.0 · 2026-11-19

The owner's 0.64.1 said "FormPortal 0.65.0 is available" in Notifications and "FormPortal is up to date." in Preferences, About. Three places decided separately: the command line's `updates` and the window's notice each compared the catalogue's `formai` product with the running version, and the About button asked the in-place updater's own feed (`latest.json`), a different file that is published separately. When the feed lags or has no entry, About said up to date while the catalogue said otherwise.

`newer(catalog, platform, current)` is now the only decision: the catalogue's stable `formai` version when it is newer than the running one, with the page that has it. `action(newer, in_place)` says what the window can do about it: `Install` only when the in-place feed offers that version or a later one, else `Download` (open the page), `None` when there is nothing newer. The command line's `formportal_update` and the shell's `self_update_check` both call it; the window no longer compares versions itself. A version listed with no build for this system is still reported, as before.

Seen by running a scratch program on made-up catalogues: listed 0.65.0 against running 0.64.1 gave 0.65.0 with Download for no feed and for a feed at 0.64.1, Install for a feed at 0.65.0 or 0.66.0; the same, a later or no listed version gave nothing. Then core/tests/self_update.rs (3 tests). The real feed and the real catalogue were not fetched.

## after v0.65.0 · where agent programs are looked for {#agent-programs}

### programs.rs · find, search_dirs, known_dirs, shell_dirs, child_path, command
- refers-to: core/src/programs.rs · core/src/agents.rs :: which, client_state, write, remove · core/src/assistant.rs :: AGENTS, NONE_FOUND, assistant_agents, cursor_args, ask_agent · core/tests/agent_programs.rs
- kind: fix
- logged: after v0.65.0 · 2026-11-19

The owner's "Ask your agent" dialog said neither Claude Code nor Codex was installed although they were. `agents::which` read only the process's own `PATH`. A macOS app started from the Dock or Finder gets `/usr/bin:/bin:/usr/sbin:/sbin`, not the shell's, so a program under the home folder or Homebrew was never seen. Confirmed before the change with a scratch program outside the repository: with that `PATH` and stand-in programs in `~/.claude/local` and `~/.npm-global/bin` the released `assistant_agents` gave none for both; with the two folders on `PATH` it found both. Cursor's command-line agent was not in the list at all.

`which` now calls `programs::find`. The folders are searched in this order, each once (`order`): the process's `PATH`; the `PATH` the person's login shell reports; the known install folders. The shell is asked once per run (`session_shell`, a `OnceLock`): `$SHELL -l -i -c` with a `printf` of `$PATH` between two markers, standard input closed, standard error dropped, stopped at `SHELL_LIMIT` (3 seconds). Login and interactive, because Homebrew writes its line to the login file and nvm to the interactive one; the markers are there because profile files print. Only zsh, bash, fish, ksh, sh and dash are started, since other shells do not take these three flags together. When `SHELL` is unset it is `/bin/zsh` on macOS and `/bin/bash` elsewhere. Windows is not asked: a Windows app gets the person's full `PATH`. `FORMPORTAL_NO_SHELL_PATH` set to anything skips the question. A shell that fails or runs out of time gives an empty list, and the known folders still apply. The known folders are read fresh on every lookup, so a program installed while FormPortal is open is found the next time.

Known folders (`known_dirs`), with where each comes from. Under the home folder on macOS and Linux: `.local/bin` (Claude Code's own installer, Cursor's installer, pipx-style user programs), `.claude/local` (Claude Code's earlier local install), `.npm-global/bin` and `.npm-packages/bin` (the two prefixes npm's own guide and common guides give for global installs without sudo), `$NPM_CONFIG_PREFIX/bin`, `.volta/bin` (Volta), `.asdf/shims` (asdf), `.local/share/mise/shims` (mise), `.nodenv/shims` (nodenv), `.nvm/versions/node/*/bin` newest first (nvm has no shims; a global npm program sits beside that node), `.bun/bin` (Bun), `.yarn/bin` (Yarn), `.cargo/bin` (Cargo, one way Codex is installed), `.nix-profile/bin`, `bin`; pnpm and fnm in `Library/pnpm` and `Library/Application Support/fnm/aliases/default/bin` on macOS, `.local/share/pnpm` and `.local/share/fnm/aliases/default/bin` on Linux. Shared on macOS: `/opt/homebrew/bin` (Homebrew on Apple silicon), `/usr/local/bin` (Homebrew on Intel, the node.js installer's npm), `/opt/local/bin` (MacPorts). Shared on Linux: `/usr/local/bin`, `/home/linuxbrew/.linuxbrew/bin` and `~/.linuxbrew/bin` (Homebrew), `/snap/bin`. On Windows: `%APPDATA%\npm` (npm), `%LOCALAPPDATA%\pnpm`, `%LOCALAPPDATA%\Volta\bin`, `%LOCALAPPDATA%\Microsoft\WinGet\Links` (winget), `%ProgramFiles%\nodejs`, `%NVM_SYMLINK%` (nvm for Windows), and under the profile `.local\bin`, `.claude\local`, `.bun\bin`, `.volta\bin`, `.cargo\bin`, `scoop\shims`. The list is from the tools' published install layouts as known when this was written, not read from the programs: check it against a real install on each system.

A file is taken only when it can be run (an execute bit on macOS and Linux; `.exe` or `.cmd` on Windows as before). `command` starts a program with `PATH` set to its own folder, the folder its link points into, then the search folders (`child_path`), so a node-based program finds the node beside it or the one the shell would. Only `PATH` is set: other variables the person exports in a shell file (an API key, a proxy) are not carried over. The three `claude mcp` calls in agents.rs go through `command` too.

`AGENTS` is the one list: `claude` (Claude Code), `codex` (Codex), `cursor` (Cursor, program `cursor-agent`). Claude Code is asked with `-p QUESTION --mcp-config JSON --strict-mcp-config --append-system-prompt GUIDE --output-format text --allowedTools` and the read-only tool names; Codex with `exec --sandbox read-only --skip-git-repo-check`, three `-c mcp_servers.formportal...` values and the guide plus the question; both as before. Cursor is new: `cursor_args` writes FormPortal's read-only server to `.cursor/mcp.json` inside FormPortal's own `assistant` folder (the working folder of the run; the person's `~/.cursor/mcp.json` is not touched) and runs `cursor-agent -p --output-format text --approve-mcps` with the guide plus the question. `--force` is left out, so the agent cannot write or run commands unasked. A program that cannot be started now says which one and why.

Seen by running, before any test: a scratch home with a stand-in `claude` in `.claude/local`, a stand-in `codex` (a `#!/usr/bin/env node` script) in `.nvm/versions/node/v20.11.0/bin` and a stand-in `cursor-agent` in a folder only the scratch `.bash_profile` adds; a process with `PATH=/usr/bin:/bin:/usr/sbin:/sbin` found all three (the cursor one only through the shell), `formportal-cli ask` started each, the arguments above arrived, the answer came back as the command's `answer`, the profile's own output was ignored, a shell that sleeps was stopped at 3000 ms, and an empty home gave the `NONE_FOUND` sentence. Not confirmed: that the real programs accept these arguments (none was started), in particular `--approve-mcps` and the project `mcp.json` for Cursor; zsh and fish (not on the build machine); macOS and Windows.

## v0.65.0 · which program Open starts on Windows {#win-open}

### launch.rs · windows_program, windows_target, subsystem
- refers-to: core/src/launch.rs :: windows_program, windows_target, window_only, subsystem, head, aliases, helper, uninstaller, plain_program · core/src/portal.rs :: find_target, Portal::launch_target · core/tests/windows_launch.rs
- kind: fix
- logged: v0.65.0 · 2026-11-19

Up to 0.64.1 `find_target` on Windows sorted the install folder and started the first `.exe` whose name contained the product id, else the first `.exe`. `formvis-engine.exe` sorts before `formvis.exe` (`-` is 0x2d, `.` is 0x2e), so for 14 of the 23 released apps Open started the app's helper in a console and the app's window never came. The Windows branch now calls `launch::windows_target`, which reads the folder's top-level file names, `form-app.json` and the first bytes of the chosen program, and hands them to the pure function `windows_program`, so the rule runs in tests on every system.

The rule, in this order. (1) `launch.windows` in `form-app.json` (formcompiler does not write it yet) is used when it is a plain file name ending in `.exe` (no separator, no drive colon, no leading dot, no control character, at most 128 bytes) that exists at the top of the folder, is not an uninstaller and has a window-program header; any other value is ignored and the name rule decides. (2) Never a candidate: a program whose name starts with `unins`, ends in `-engine`, `-core`, `-server`, `-backend` or `-host`, or starts with `fw` (FormWav's fwhost, fwlv2, fwnyq, fwvamp); the lists are `HELPER_ENDINGS`, `HELPER_PREFIX` and `UNINSTALLER_PREFIX` and nowhere else. (3) Among the rest: the name equal to the product id; then to an alias (the `app` and `name` of `form-app.json`, lower-cased, once with other characters dropped and once with them as `-`, so `form.md` gives `formmd` and `form-md`); then id or alias plus `-desktop`; then the only candidate left. More than one candidate with none named, or none at all, is an error. (4) The PE header is a veto on the program the names chose, not a way to choose: `subsystem` reads `e_lfanew` at 0x3c and the Subsystem field 68 bytes into the optional header; only 2 (window) is started, 3 (console) or an unreadable header is an error. The helpers are expected to become window programs later, so the header never selects. The error is `CoreError::Invalid` and reads "FormPortal could not tell which program opens [App]. ... Nothing was started. The app's folder is ...". A folder with no `.exe` at its top still falls to `deep_find`, and on Windows its result must pass `window_only` (not a helper name, window header). Linux and macOS branches are the same expressions as before inside `Ok(...)`.

Seen by running, before any test was written: a scratch program outside the repository built each of the 23 apps' folders from the listings read out of the published installers, with synthetic PE headers, and called `windows_target`; all 23 gave the app's own program with helpers as console programs, with every program a window program, and with no names in `form-app.json`; with every program a console program all 23 refused. Not run on Windows. Not read from the real binaries: that each app's own program has a window header; an app built as a console program would now be refused with the sentence instead of started.

### launch.rs · Started, strays · portal.rs · Portal::start · process.rs · within, stop
- refers-to: core/src/launch.rs :: Started, Started::left_early, Started::exit_within, closed_early, worth_telling, strays, app_open, SETTLE, NO_CONSOLE_WINDOW · core/src/portal.rs :: Portal::start, Portal::launch · core/src/process.rs :: within, stop, all
- kind: fix
- logged: v0.65.0 · 2026-11-19

`launch` spawned the program and dropped the child, so an app that quit at once left the person with nothing. `Portal::start` returns `Started`, which keeps the child; `left_early(SETTLE)` polls `try_wait` every 100 ms and gives the sentence "[App] did not stay open: it closed right after starting (exit code N). ..." when the program is gone inside the time. `SETTLE` is 8 seconds: the recording shows an app's loading window lasting about 5 seconds before it gives up, and 3 seconds are added for a slow start. An exit with code 0 is told only on Windows when no program of that app was open before the start, because a second copy of an open app hands over to the first and leaves with 0; on Linux and macOS (where the child is `open`, which always leaves at once) a 0 is never told. The launcher has no record of where an app writes its log, and the sentence says so. `Portal::launch` keeps its signature and returns the pid, so the command line and MCP `open` do not wait. `Portal::open_file` (files.rs) starts the app through the same `start_with`, with the file as the one argument (`open -a` on macOS, as before), so opening a file with an app gets the same choice, the same clearing and no console; it does not wait either.

Stray helpers: Open in 0.64.1 left a helper running, and an engine left running holds the app's lock so every later start quits. On Windows `start` lists the processes whose executable is inside the app's install folder (`process::under`), and when every one of them is a helper by the name rule above (so no app program of that folder is running) it stops each with `taskkill /PID n /T /F`. `/T` takes the helper's whole process tree, so a child the one-file engine started from a temporary `_MEI` folder goes with its parent; a child whose parent is already gone is outside the install folder and is not touched. Never by name alone: `strays` keeps only paths that `process::within` places inside the folder. On other systems `start` lists and stops nothing.

`CREATE_NO_WINDOW` (0x08000000) is set on the app, on `taskkill` and on the `powershell` process listing. The flag only withholds a console: a window program ignores it and shows its own window as before, and it means FormPortal's own process listing no longer flashes a console at each Open. Seen by running on Linux: the early-exit sentences for exit 3, exit 7 after one second, exit 0 in both cases, a program that stays; `stop` on a `sleep` the scratch program started; `strays` on made-up process lists. `process.rs` and the spawn lines type-check for `x86_64-pc-windows-gnu` in a scratch crate; the whole crate does not cross-compile here (no MinGW C compiler). Not run on Windows.

## v0.65.0 · the files record is written before an install counts {#files-record}
- refers-to: core/src/portal.rs :: Portal::install
- kind: fix
- logged: v0.65.0 · 2026-11-19

`install` wrote `<version>.files.json` after the new version was moved into place and dropped any failure with `.ok()`, so the install was reported as done with `files` empty and a later check or removal had no record to work from. The record is now written from the staging folder (its paths are relative, so they are the same after the move) before the old folder is replaced; if it cannot be written the staging folder is removed and the install fails with "the record of [product] [version]'s files could not be written (...), so it was not installed", which reaches the command line, the MCP tool and the window. Checked by running a scratch program against the crate: a normal install records the file; with a folder standing where `1.0.0.files.json.part` goes, the install fails with that message and installed.json stays empty.

## v0.65.0 · tests for the stored choice {#agent-access-tests}
- refers-to: core/tests/agent_access.rs
- kind: test
- logged: v0.65.0 · 2026-11-19

Written after the gate was run by hand (#agent-access). Four tests hold on any machine, keychain or not: no file is ask and reading writes nothing; a file that cannot be read is ask with the broken-seal sentence and is left as it is; allowed without a valid seal never passes (broken where a keychain answers, unavailable where none does); blocked without a seal refuses. The sealed paths (allowed passes, blocked and ask refuse, a hand edit from blocked to allowed is broken, a removed key is broken, no keychain keeps blocked and treats allowed as ask) run only with `--features seal-stand-in`, so the tests never read or write the real keychain; the default `cargo test` in CI does not run that one.

## v0.65.0 · the stored choice for outside agents, sealed {#agent-access}
- refers-to: core/src/access.rs :: read, set, gate · core/Cargo.toml (hmac, getrandom, feature seal-stand-in)
- kind: decision
- logged: v0.65.0 · 2026-11-19

The person's choice for outside agents (ask, allowed, blocked; ask by default) lives in `<root>/agent-access.json` (format `formportal-agent-access` v1), apart from preferences.json because the window's `set_preferences` writes the whole Preferences struct and the `preferences` tool edits it. `set` writes it with `seal`, HMAC-SHA256 over the canonical JSON `{"format":"formportal-agent-access","outside_agents":"<choice>"}` with a 32-byte random key kept in the system keychain (service `FormPortal`, account `settings-seal`), made on first write. `read` honours the stored choice only when the seal checks. A missing or wrong seal while the choice is not ask reads as ask with `seal: "broken"` and `seal_broken: true`, and `BROKEN` is the sentence shown. No keychain (no backend, locked, no session bus): nothing fails, `seal` is `"unavailable"`, blocked stands and allowed is treated as ask, since without the key a hand edit cannot be told apart. `gate` refuses under ask and blocked with one line saying where the person changes it. Only the window calls `set`; the command line and the MCP server only read. The feature `seal-stand-in` swaps the keychain for a key file named by FORMPORTAL_SEAL_STAND_IN so the sealed paths can be run on a machine with no keychain; release builds never enable it. Ask has no per-call answer from the window yet: an outside agent under ask is refused and told to have the person do it in the window or allow outside agents there.

## v0.63.7 · which() on Windows {#win-which}

### agents.rs · which
- refers-to: core/src/agents.rs :: which · core/src/assistant.rs :: assistant_agents, ask_agent · core/src/agents.rs :: client_state, write, remove
- kind: fix
- logged: v0.63.7 · 2026-11-10

npm installs Claude Code and Codex on Windows as three files side by side in `%APPDATA%\npm`: `claude` (a sh script), `claude.cmd` and `claude.ps1`. `which` tried the bare name first and returned the sh script, which Windows cannot start (OS error 193), so Ask your agent reported an I/O error, connecting the FormPortal server failed and its state read Not connected. On Windows `which` now tries only `<name>.exe` and `<name>.cmd`; elsewhere only the bare name, which is what was found there before. Checked: `cargo check --target x86_64-pc-windows-gnu -p formportal-core` compiles and the Linux tests pass; not run on Windows.

## v0.63.7 · NSIS and MSI install folders with spaces {#win-install-dir}

### installers.rs · nsis, msi
- refers-to: core/src/installers.rs :: nsis, msi
- kind: fix
- logged: v0.63.7 · 2026-11-10

On Windows `Command::arg` quotes any argument with a space as a whole, so a staging folder under a profile like `C:\Users\Ana Maria\...` reached the installer as `"/D=C:\Users\Ana Maria\...\1.2.3.tmp"`. NSIS reads `/D=` only unquoted and last on the line (its own documented rule), so it ignored the switch and installed into its default folder, leaving the staging folder empty and the install with nothing to open; msiexec expects `TARGETDIR="C:\..."` and refuses the whole-quoted property. On Windows both now append that argument with `CommandExt::raw_arg`: `/D=<path>` unquoted and last for NSIS, `TARGETDIR="<path>"` for msiexec; the package path keeps `arg`. Other systems keep `arg` (these two kinds are not installed there). Checked: `cargo check --target x86_64-pc-windows-gnu -p formportal-core` compiles; not run on Windows.

## v0.63.7 · publishing a changed file again {#republish}

### share.rs · Portal::publish
- refers-to: core/src/share.rs :: Portal::publish, Portal::unpublish
- kind: fix
- logged: v0.63.7 · 2026-11-10

A published file is stored at `<first 12 of its blob sha>/<name>` in `formportal-public`. Publishing it again after an edit stored the new bytes at a new path and dropped the record of the first upload without deleting it, so the earlier version stayed at a public URL that the portfolio no longer listed and Unpublish (which deletes only the recorded path) could never remove. `publish` now sends the same DELETE as `unpublish` for the earlier path (404 is fine) before it replaces the record, unless another published file's record names that same path (same name and content). If GitHub refuses the delete, publish stops with the error before changing the record, so a retry tries again. Built; not run against GitHub (needs a signed-in account).

## v0.63.7 · two shared folders with the same name {#share-same-name}

### share.rs · Portal::share_folder
- refers-to: core/src/share.rs :: Portal::share_folder, ensure_repo
- kind: fix
- logged: v0.63.7 · 2026-11-10

The shared repository's name came only from the folder's last name (`formportal-library-<slug>`) and `ensure_repo` reused any repository of that name. Sharing `D:\Clients\Acme\Projects` with one person and then `C:\Users\me\Projects` uploaded the second folder's files into the first folder's repository, so the person invited only to the first could read them. `share_folder` now reuses the repository already recorded for the same folder; for a folder not yet shared it takes the first of `<slug>`, `<slug>-2`, `<slug>-3`, ... that no other shared folder records and that GitHub does not report as existing (a GET on `/repos/<login>/<name>` that is not 200). A folder whose record was lost therefore gets a fresh repository rather than one it cannot be sure is its own. Built; not run against GitHub (needs a signed-in account).

## v0.63.7 · going back to the oldest kept version {#revert-oldest}

### files.rs · Portal::revert_file
- refers-to: core/src/files.rs :: Portal::revert_file, Portal::keep_version
- kind: fix
- logged: v0.63.7 · 2026-11-10

With 20 kept versions (`KEEP_VERSIONS`) and a file that changed since the last one, going back to the oldest version first kept the current file "before going back"; that made the list 21 long and evicted index 0, the very version being restored, deleting its stored copy before it was read. The revert failed with a file-not-found error and the version was lost for good. `revert_file` now checks the stored copy's SHA-256 and copies it to the staging file first, then keeps the safety version (removing the staging file if that fails), then renames the staging file over the file. Checked with `formportal-cli`: 20 saves of different content, one more unsaved edit, revert to the oldest id: the file holds the oldest content.

## v0.63.7 · installs recorded under the old data root are kept {#root-move-keep}

### repair.rs · Portal::repair; portal.rs · Portal::sweep
- refers-to: core/src/repair.rs :: Portal::repair (the `known` set) · core/src/portal.rs :: Portal::sweep (the `keep` list)
- kind: fix
- logged: v0.63.7 · 2026-11-10

On a Mac that installed apps before v0.58.0, `moved_root` renames `dev.formai.portal` to `studio.formai.portal` and leaves a link, but `installed.json` still records every `current.path` and `previous.path` under the old name. Repair compared the folders it found under the new root with those recorded paths as text, so every installed version older than ten minutes was listed as a `leftover` and `repair --fix` deleted it; and the sweep after an update deleted the kept earlier version for the same reason, so Go back failed right after. Both now also count the folder an install's version must live in, `<root>/apps/<product>/<channel>/<version>` (the only place `install_with` puts it), as known, next to the recorded path, so a version a record names is never a leftover whichever name its path was written with. The recorded paths are not rewritten; they still resolve through the link. Checked with a scratch root reached through a link, a record written with the link's paths, versions 1.0.0 (current), 0.9.0 (previous) and 0.8.0 (no record) back-dated two hours: `formportal-cli repair` lists only 0.8.0.

## v0.63.5 · the machine's own architecture {#mac-arch}

### lib.rs · Platform::current, detect, fallback, translated; Release::artifact_for
- refers-to: core/src/lib.rs :: sysctl, Platform::current, Platform::detect, Platform::fallback, Platform::translated, Release::artifact_for · core/tests/machine_arch.rs
- kind: fix
- logged: v0.63.5 · 2026-11-09

The owner: downloading for Mac sometimes gives the Apple silicon build and sometimes the Intel one on the same machine. Cause: `Platform::current` took the architecture from FormPortal's own compile target (`cfg!(target_arch)`), so an x86_64 FormPortal under Rosetta called an Apple silicon Mac `x86_64`, and `artifact_for` then fell back to any artifact of the operating system when the architecture was missing. Apps shipping both builds got the Intel one, apps shipping only arm64 (formpdf, formvfx, formwav) got arm64, hence the mix; on a real Intel Mac the same fallback installed arm64-only builds that cannot run.

`Platform::current` now asks the machine on macOS: an x86_64 build reads `sysctl -n hw.optional.arm64` and `sysctl.proc_translated` (`/usr/sbin/sysctl`, no new dependency), and either being `1` means Apple silicon; both read `1` under Rosetta (checked on an M-series Mac with `arch -x86_64`). An arm64 build needs no probe. The answer is kept in a `OnceLock`, so the probe runs once per process. `detect(os, built, sysctl)` takes the probe as a function so the tests drive it.

`artifact_for` takes only the machine's architecture, then `fallback`: an arm64 Mac or Windows computer may take an x86_64 build when no arm64 build exists (Rosetta, Windows' x64 emulation); an x86_64 computer never takes arm64, and Linux never crosses. A release with no usable build is `OtherPlatform` ("Not built for this computer yet"). Install, update, repair, versions and the CLI and MCP all go through `artifact_for` and `Platform::current`, so they all follow. A universal macOS file is classified by `releases::arches` into one arm64 and one x86_64 artifact naming the same file, so either machine takes it directly; the signed catalogue's schema has only `arm64` and `x86_64`. `translated` says when the chosen build runs under translation.

Windows on ARM running the x64 FormPortal is not detected (it would need `IsWow64Process2`); such a computer is treated as x64 and takes x64 builds, which Windows emulates. No Form app ships an arm64-only Windows build today. The x86_64 test target was run under Rosetta on Apple silicon: `this_process_reports_the_machine_not_its_own_build` passed and the `catalog` example built for x86_64 printed `arch: Arm64`.


## v0.63.1 · extensions from form.ext-registry {#registry}

### extensions.rs, signature.rs · the registry index and its keys
- refers-to: core/src/extensions.rs :: REGISTRY_INDEX, REGISTRY_DOWNLOADS, INDEX_ENV, default_index, registry_check, unreachable, Portal::extension_index, Portal::registry_file · core/src/signature.rs :: REGISTRY_KEYS, REGISTRY_KEY_ENV, registry_keys · core/registry_keys.txt · /home/claude/ext/REGISTRY_SPEC.md
- kind: decision
- logged: v0.63.1 · 2026-11-07

The binding spec (form.ext-registry, round 2): the default extension index is `https://github.com/nodemode-dev/form.ext-registry/releases/download/index/extensions.json` (`default_index()`: `FORMPORTAL_EXTENSIONS` when set, else that), and its `.sig` is verified with registry keys only: `core/registry_keys.txt` compiled in (comment lines only until the owner adds the key from form.ext-registry's KEYS.md) plus `FORMEXT_REGISTRY_PUBKEY`, comma-separated. `extension_index` no longer goes through `Portal::source`, so neither `catalog_keys.txt`, `FORMAI_CATALOG_PUBKEY` nor a policy's `catalog_keys` verify extensions; catalogue keys keep verifying the app catalogue only. A policy still locks the address (`<catalogue folder>/extensions.json`) and still decides `allow_unsigned`. `registry_check`: with no registry key the index is refused with "this build trusts no registry key yet" unless the developer setting is on (then it is read without a check); a signature present is checked against every registry key; no signature is refused unless the developer setting is on. Refusals read "the extension index was refused: ..." or "the block list was refused: ..." (an `Invalid`, not `Signature`, whose text says "catalogue").

`registry_file` reads a local path (its `.sig` beside it) or fetches, keeping the last good copy in `catalog/extensions.json` and `blocklist.json` with their `.sig` (a stale `.sig` is removed when a fresh body comes without one) and falling back to it when the fetch fails; the fallback is checked again. When the index cannot be fetched and nothing is kept, `unreachable` says "the registry is private or unreachable: <url> answered 404" (or 401, 403; other failures follow the colon), because a private GitHub repository answers 404 without a token. A package download refused with an HTTP error gets the same sentence. A missing block list (unreachable, nothing kept, or no file beside a local index) is an empty list; a block list that fails its check refuses the whole index.

An index address ending in `index/extensions.json` other than the registry's own is a mirror of the release downloads: entry URLs under `REGISTRY_DOWNLOADS` are read from the same base, so a test index served by a static server (or an organisation's mirror) installs without GitHub. SHA-256 and the publisher signature are still checked, so a mirror cannot change a package.

### extensions.rs · Blocked, enforce_blocklist, publisher signatures required
- refers-to: core/src/extensions.rs :: Blocked, Blocklist, TurnedOff, blocked_reason, parse_blocklist, Entry (verified, source, registry_commit, blocked), ExtensionIndex (blocked, turned_off), InstalledExtension (blocked), Portal::enforce_blocklist, install_extension, install_extension_file, enable_extension, place_package · catalog/schema/extensions.schema.json
- kind: decision
- logged: v0.63.1 · 2026-11-07

`blocklist.json` (`formext-blocklist`, version 1, `blocked: [{id, versions, reason, date}]`, `"*"` or an empty list for every version) is read beside the index with the same key. Every read of the index sets each entry's `blocked` reason and runs `enforce_blocklist`: an installed extension whose id and version are blocked is turned off (`ext_save` rewrites its app's `enabled.json`, so the app drops it while it runs) and returned in `turned_off` with the reason, which the CLI and the window show as a notice; its record keeps `blocked`, and `enable_extension` refuses to turn it on ("stays off: it is on form.ext-registry's block list"). A lifted block clears `blocked` but leaves it off; installing a newer unblocked version turns it on again (`place_package` treats a blocked record as enabled). `install_extension` and `install_extension_file` (when an index is given) refuse a blocked id or version. Enforcement happens when FormPortal reads the index (the window at start and on the Extensions page, any CLI or MCP extension call), not on a timer.

`install_extension` now refuses any index entry without a publisher signature ("carries no publisher signature; only the developer setting installs it"), not only native ones; the registry signs every package with the `nodemode` publisher key, so `check_signature` runs for each. Sideloaded files are unchanged. `Entry` reads the index fields the kit's schema gained (`verified`, `registry_commit`, `source`; `source` kept only when https), for the Verified mark and the source link.

### store.rs · no starter extensions
- refers-to: core/src/store.rs :: Portal::extension_library · core/data/store-extensions.json (removed)
- kind: decision
- logged: v0.63.1 · 2026-11-07

Extensions come only from the registry, so `extension_library` reads the one index address and no longer tries the formai.studio store or merges a compiled-in starter index (which was always empty). `bundled_extensions` and `core/data/store-extensions.json` are gone; `missed` carries the refusal for `index_error`. Fonts and media keep their starter libraries and the store.

### tests/extension_trust.rs · updated
- refers-to: core/tests/extension_trust.rs :: a_local_extension_index_must_be_signed
- kind: fix
- logged: v0.63.1 · 2026-11-07

The existing test set the catalogue key to verify a local extension index, which this change makes wrong; it now sets `FORMEXT_REGISTRY_PUBKEY` and also asserts that a catalogue key alone no longer verifies the index. No new test was added. Verified against the registry agent's test index (served with `python3 -m http.server` in release layout): signed index accepted with the env key, refused with no key and with only the catalogue key, a tampered index refused, a 404 reported as private or unreachable, all twelve packages installed with `signed_by: nodemode`, a signed test block list refused shot-list 0.1.0 (by id and by file), turned it off in `formcut/enabled.json`, kept it off, and the lifted block left it off until turned on.

## v0.63.0 · the hub for the Form Extension Contract, API 1 {#ext-api1}

### extensions.rs · HOSTS, refuse_for_api, contributions, write_enabled, extension_note
- refers-to: core/src/extensions.rs :: HOSTS, app_name, catalogue_id, host_release, Panel, Command, Contributes, contributions, Manifest (api, description, entry, contributes), Entry (homepage, api), InstalledExtension (description, api, contributes), read_manifest, refuse_for_api, write_enabled, Portal::extension_note, install_extension · catalog/schema/{package,extensions,enabled,dev}.schema.json
- kind: decision
- logged: v0.63.0 · 2026-11-07

The contract (`/home/claude/ext/contract/CONTRACT.md`, kit copy in catalog/schema) has thirteen product ids, its own: `formportal` and `formdeck`, where the catalogue keeps `formai` and `formslide`. `HOSTS` lists the thirteen with each app's name and its extension host release (the first version that watches `enabled.json`); `catalogue_id` maps the two that differ so an install record can be found. The engine did not limit products before (any plain name installs, which the trust tests use with `formdemo`), so nothing was widened in Rust; the schemas and the window's filters were what named three apps.

`read_manifest` now also reads the API 1 fields. `refuse_for_api` refuses, with the contract's words and the app named, a manifest whose `api` is present and not the text "1" (a number 1 is refused too, as the schema's `const` says) ("{name}: it needs extension API {value}; this FormCut offers API 1", the resolver's sentence of section 2; a non-text value shows as itself with "(not text)", so a number 1 reads "API 1 (not text)") and any native package ("{name}: native extensions are not supported by FormCut"), for files and, before the download, for index entries. A manifest without `api` (packages before API 1) still installs. The signed-native branches below stay; nothing reaches them now.

`contributions` reads `contributes.panels` and `.commands` leniently (non-objects and items without id or title are skipped, a panel without location is `dock`) into `InstalledExtension.contributes`, so the window and agents show which panels and commands go to which app. Old `installed.json` files parse (every new field has a default).

`write_enabled` writes `enabled.json` to a `.tmp` beside it and renames it, because apps now read the file while they run (they watch its modification time) and must never see a half-written file.

`extension_note` is the one sentence the CLI and MCP give after install, enable and remove: "ready in {app}: {app} picks the change up while it runs", or, when the newest installed copy of the app is older than its host release, "{app} {v} uses it the next time it starts; {app} {host} and newer pick changes up while they run". The window builds the same sentence from the same table (`frontend/src/engine/hosts.ts`).

## v0.60.0 · instant catalogue, the starter library and the store {#store}

### portal.rs · catalog_kept, releases.rs · apply_kept
- refers-to: core/src/portal.rs :: Portal::catalog_kept · core/src/releases.rs :: apply_kept, discover
- kind: fix
- logged: v0.60.0 · 2026-11-06

The owner: the app takes far too long to connect to the catalogue; it must be instant. Measured cause: `catalog()` was network-first (the kept `apps.json` was read only when the fetch failed) and ran `releases::discover` inside the same call, which on most launches (cache older than 15 min) crawled every product's GitHub release: the manifest through two redirects, SHA256SUMS, then a HEAD per artifact one after another, 15 to 20 requests per app across 26 threads, joined on the slowest. `catalog_kept` returns the kept, signature-checked `apps.json` with every kept release that is still sound merged in by `apply_kept`, with no network at all, so the window paints from it at once; `catalog()` is unchanged in what it returns and runs after. A missing kept file is an error, and the interface then waits for the network as before. `discover` no longer returns early when `yanked.json` cannot be fetched but a kept yank list exists; it uses the kept one, so a flaky raw.githubusercontent.com no longer drops every release.

### download.rs · agent, releases.rs · sizes at once
- refers-to: core/src/download.rs :: agent, fetch_text, fetch_bytes · core/src/releases.rs :: agent, assemble
- kind: fix
- logged: v0.60.0 · 2026-11-06

`fetch_bytes` and `fetch_text` called `ureq::get`, which builds a new agent per call (new DNS, TCP and TLS each time) with a 30 s connect timeout and no read or overall timeout, so one stalled read hung the whole start. They now share one agent: 4 s connect, 10 s read, 20 s overall, 8 idle connections per host. The release agent keeps 16 idle connections per host. `assemble` sizes every classified artifact in parallel (one scoped thread each) instead of one after another. Large downloads (`download()`) keep their own path with no overall timeout, on purpose.

### store.rs · the starter library and the store
- refers-to: core/src/store.rs :: Portal::font_library, media_library, extension_library, read, set_reader, Shelf · core/src/download.rs :: download (bundled:) · core/data/store-*.json · cli/src/ops.rs :: fonts, font_install, media, media_save, ext_index
- kind: decision
- logged: v0.60.0 · 2026-11-06

The owner: Fonts, Stock & templates and Extensions are blank, and need the right assets bundled in the build plus a connection to the site's store (a marketplace in the spirit of a stock and add-on store). Cause of blank: each page read only a signed index beside the catalogue (`dl.formai.studio/catalog/fonts.json`, `media.json`, `extensions.json`) and all three return 404; nothing was bundled, unlike Learn. Now each page is a `Shelf`: the starter index compiled in (`include_str!` of `core/data/store-*.json`) with the remote index merged over it by `id`, the remote tried at the store first (`https://formai.studio/catalog/v1/<name>`) and then beside the catalogue, each still signature-checked by the existing `font_index`, `media_index` and `extension_index` (so policy locks and allow_unsigned behave as before). `reached` names the source that answered; `missed` carries why none did. Starter files use `bundled:<path>`: `download()` reads them through `store::read` (the shell's asset resolver, then `FORMPORTAL_STORE`, then the repository's `frontend/public/store` found from the executable, for the command line) and checks the same sha256 before handing the file on, so installs, saves and template copies take one path. A `bundled:` path with anything but plain components is refused. Extensions ship an empty starter index: none of formcut, formvis or formwav publishes a package in the `formai-package` format (formcut's seven registry zips are its own format, with warm-dust's manifest not at the zip root), and nothing was invented. Measured: the command line lists 12 families and 9 items with the store unreachable, installs Space Grotesk and saves a photograph from the bundled files with matching checksums. The store contract for the site is `.docs/wiki/Store.md`.

## v0.61.0 · formcompiler is not an app {#compiler}

### catalog/ · products.json, schedule.json, apps/formcompiler.json
- refers-to: catalog/products.json · catalog/schedule.json · catalog/apps/formcompiler.json
- kind: fix
- logged: v0.61.0 · 2026-11-06

formcompiler is a repository that builds and signs the catalogue; it is never downloaded or installed, so it is no longer a product. Removed from `products.json` (the only entry with `"delivery": "repository"`, now 34 products), from the Launch wave in `schedule.json`, and its cap file is deleted. No engine code treated it as a product; `COMPILER_CATALOG` in releases.rs still names the pipeline that publishes the signed catalogue.

## v0.59.0 · installs that work, the site's catalogue {#installs}

### installers.rs · attach, deploy.rs · the managed macOS script
- refers-to: core/src/installers.rs :: attach, dmg · core/src/deploy.rs :: the macOS install step
- kind: fix
- logged: v0.59.0 · 2026-11-06

The owner's desktop app showed every install failing with "hdiutil could not unpack the disk image: hdiutil: attach canceled". Cause: the Form apps are Tauri apps with `bundle.licenseFile` set (formvis `src-tauri/tauri.conf.json`), so their DMGs carry a licence agreement; `hdiutil attach` shows it and waits for an answer, and with stdin closed (the old `run` gave it `Stdio::null()`) it cancels. `attach` now runs hdiutil with `PAGER=cat` (no pager) and writes `Y` lines to its stdin, then closes it, and adds `-noverify` (the download's SHA-256 is already checked before anything is unpacked). A refusal still reports hdiutil's last line. The managed-deployment macOS script uses `yes | PAGER=cat hdiutil attach ... -noverify`. Not run on macOS here (no macOS in this session): to confirm, install FormVis 1.99.7 from FormPortal on a Mac.

### catalog/ · formai.studio's catalogue again
- refers-to: catalog/products.json · catalog/apps/*.json · catalog/schedule.json · catalog/fixtures/apps.json · core/tests/open_links.rs
- kind: fix
- logged: v0.59.0 · 2026-11-06

The owner: there are 34 apps and the names were wrong (FormDeck, not FormSlide). `products.json` is now formai_dev's 35 products (FormPortal and 34 apps) with their names, alt_of, notes, summaries, groups and identifiers, and FormPortal's stable ids where they differ (`formai` for formportal, `formslide` for formdeck, `formskills` for formskill, `formranker` for formbench) because installs are recorded under those ids. All 35 caps are back in `catalog/apps/` (v0.58.0 had removed 11; that was wrong for a family of 34). FormRanker's identifier is now formai_dev's `ai.nodemode.formbench`. The browser fixture now holds the ten releases that are out, at their versions (FormVis 1.99.7, FormLit 0.48.0, FormVFX 0.52.8, FormPDF 0.57.3, FormWav 2.22.3, Form.md 0.48.0, FormDeck 0.30.7, FormMCP 0.7.8, FormSkills 0.7.7, FormTray 0.10.2). `open_links` reads its page links from `frontend/markup.ts` as well as `vite.config.ts`, since the markup moved; every link it checks is still on the allow list (the sidebar's Help opens FormPortal's guide on GitHub, not formai.studio/docs, which is not allowed).

## v0.58.0 · the identifier studio.formai.portal {#identifier}

### portal.rs · Portal::default_root, moved_root
- refers-to: core/src/portal.rs :: Portal::default_root, moved_root, leave_link · cli/src/ops.rs :: Ctx · src-tauri/src/main.rs :: hub
- kind: decision
- logged: v0.58.0 · 2026-11-06

The owner, 2026-11-06: the bundle identifier moves from `dev.formai.portal` to `studio.formai.portal`, because formai.dev is another company's domain and the family's is formai.studio. On macOS the data root is `~/Library/Application Support/<identifier>`, so the root moves with it, and v0.57.0 builds may already have written installs there. `default_root` runs the move itself, so the window, the command line and the MCP server (all of which call it) agree without a separate start-up step; `FORMPORTAL_ROOT` returns first and never migrates. `moved_root(old, new)`: if the old path is a real folder (`symlink_metadata`, so a link does not count) and nothing exists at the new path (a dangling link counts as existing), rename old to new and leave a symlink at the old path pointing at the new one, because FormTray and formMCP read `installed.json` from the old path. Both present: neither is touched and the new one is used. Rename fails: the old path is returned, so nothing is lost; if the failure was a second process winning the race and the new path exists by then, the new path is returned. The symlink is best effort; if it cannot be made the move still stands. Nothing is deleted. After the first run each call costs two `lstat`. Linux (`$XDG_DATA_HOME/formportal`) and Windows (`%LOCALAPPDATA%\FormPortal`) do not change, and `leave_link` is a stub off Unix so the file compiles everywhere.

Verified: `cargo check` on Linux and for `aarch64-apple-darwin`; a copy of `moved_root` in a scratch program under /tmp on Linux: nothing there returns the new path and creates nothing; old only moves its contents and leaves a link that resolves; a second call changes nothing; both present leaves the real old folder and returns the new. Not run: macOS itself, the real Application Support folder, FormTray or formMCP reading through the link, a rename failing on a permissions or cross-volume error (both folders sit in one parent, so a cross-volume rename should not occur).

### login.rs · LABEL, forget_old
- refers-to: core/src/login.rs :: LABEL, OLD_LABEL, forget_old, sync · .docs/wiki/Languages-and-Launch.md
- kind: decision
- logged: v0.58.0 · 2026-11-06

The macOS LaunchAgent label follows the identifier: `studio.formai.portal.login`, file `~/Library/LaunchAgents/studio.formai.portal.login.plist`. `sync` (on or off) first removes the old `dev.formai.portal.login.plist` if present, so the old login item cannot linger and start a second copy; a missing file is not an error and a failed removal is ignored. Only the file is removed: an agent launchd already loaded this session stays loaded until the next login, which no longer finds the plist. Linux has an empty `forget_old`; Windows is unchanged. Not run on macOS.

### catalog/products.json · identifier
- refers-to: catalog/products.json :: products[].identifier · src-tauri/tauri.conf.json :: identifier · frontend/src/extensions/settings/index.ts
- kind: fix
- logged: v0.58.0 · 2026-11-06

The `formai` entry (FormPortal) now names `studio.formai.portal`. The other stale `dev.formai.*` identifiers took formai_dev v0.56.1's values by id (`/home/claude/in/formai_studio/formai.studio/catalog/products.json`; FormPortal's `formai` is formai_dev's `formportal`): formlit, formdesign, formpath, formvfx, formmd, formsurface and formweb to `ai.nodemode.<id>`, formdam to `ai.nodemode.dam`. `formencoder` stays `dev.formai.formencoder` because formai_dev v0.56.1 still has that value; it is the one `dev.formai.*` left and is formai_dev's to correct. `catalog/fixtures/apps.json` (`dev.formai.hub`) followed later in this version (see the caps entry below). Only `identifier` fields changed. The Preferences page text and the docs that give the macOS folder now say `studio.formai.portal`.

### portal.rs · moved_root after review
- refers-to: core/src/portal.rs :: moved_root
- kind: fix
- logged: v0.58.0 · 2026-11-06

The independent review found two cases the first version got wrong, both now handled. An empty folder already at the new path (a v0.58.0 web view or a crash can make one before the move) used to win over the old folder full of installs; now, when the old path is a real folder and the new one is a folder, `fs::remove_dir(new)` is tried first, which only succeeds when it is empty, so a non-empty new folder still wins and nothing is deleted. An old path that is already a symlink to a folder (a person's own link, or a link left by an earlier move whose target is not the new path) is used as it is rather than followed into a second move. Scratch copy under /tmp: nothing, old only, both present, empty new, old as a link, a second call; all as described.

### releases.rs · read_release and assemble
- refers-to: core/src/releases.rs :: Outcome, read_release, assemble
- kind: refactor
- logged: v0.58.0 · 2026-11-06

`read_release` held a 60-line closure that set a `failed` flag through a capture. It is now a named `assemble(…, &mut failed)` returning `Option<(Release, Vec<String>)>`, and `read_release` maps the result to `Outcome::Found`, `Failed` or `Refused` as before. `Outcome::Found` boxes the release (clippy `large_enum_variant`: 352 bytes against two empty variants). `extensions.rs` passes `std::slice::from_ref` instead of a one-key cloned array and `examples/install.rs` uses `checked_div` (clippy). No behaviour change; the 50 tests pass and the loopback relay run lists the same releases.

### catalog/apps · the eleven unannounced caps removed
- refers-to: catalog/apps/ · catalog/fixtures/apps.json :: identifier · CLAUDE.md · .claude/skills/formportal-skillset
- kind: decision
- logged: v0.58.0 · 2026-11-06

The owner asked whether the bundle should drop hidden apps as the site does. Decision: the caps of the 11 apps that are in formai_dev's catalog but not in FormPortal's registry (formcad, formcompiler, formcraft, formfabric, formmorpheus, formnet, formpromo, formrig, formslot, formtools, subform) are removed, because nothing reads them and the repository is public; the 24 registry apps keep theirs, because the registry already names them and a release must show without a FormPortal update (the release, not the bundle, is what makes an app visible). The fixture's `dev.formai.hub` is now `studio.formai.portal`. The skillset's rule now says catalog/ is formai_dev's copy and design/ is FormPortal's own, following formvis since v0.56.0; formai_dev's site keeps its own tokens.

### site.rs · after the independent review
- refers-to: core/src/site.rs :: update, upcoming, check_supporter, forget, Portal::supporter
- kind: fix
- logged: v0.58.0 · 2026-11-06

Review findings, all applied. `site.json` was read, changed and written by the window and the MCP server at once, so one could undo the other: every change now goes through `update`, which holds a process-wide lock around load, change and save (two processes can still interleave; the cache is only a cache and the worst case is one extra request). A check that failed was retried on every call; it now waits `RETRY` (60 s) unless forced and answers `stale`. A check with no answer and no earlier one stores only the attempt time under the code's digest. `upcoming` records the attempt even with no data, so the 60 s back-off applies offline too. `Portal::supporter` reloads Preferences before writing the code, so a change made in the window meanwhile is kept, and calls `forget` if the code was cleared while the check ran. Not run against the real site (403 from its allowlist); run against /home/claude/wk/fakesite.py and in the frontend probe.

## v0.58.0 · what formai.studio tells a desktop app {#site}

### site.rs, prefs.rs :: supporter_code · upcoming and the supporter check
- refers-to: core/src/site.rs :: upcoming, check_supporter, Portal::{upcoming, supporter, forget_supporter} · core/src/prefs.rs :: supporter_code · src-tauri/src/main.rs :: site_upcoming, supporter_check
- kind: decision
- logged: v0.58.0 · 2026-11-06

formai.studio (behind an IP allowlist until it goes live) adds `GET /api/upcoming` (`dated [{at,count}]`, `undated`, `supporters`; no names; cacheable 300 s) and `POST /api/supporter/check` (body `{"code"}` as JSON, no Origin header; 200 `{supporter, until, upcoming [{name, at|null}]}`, 429 busy, 503 closed, 403 for a foreign Origin). `site.rs` reads both. `SITE` is https://formai.studio; `FORMPORTAL_SITE` replaces it for testing (loopback http passes `check_url`) and `off` disables the calls. One agent (connect 5 s, read 10 s, total 20 s, no automatic redirects, each hop through `download::check_url`, bodies capped at 256 KB). A POST redirect is followed only for 307 or 308 within the same origin, so the code can never be forwarded to another host. `releases.rs` was not touched; its helpers are private, so the small agent is duplicated here.

Cache `<root>/catalog/site.json`: upcoming for 15 minutes (a failure is not retried for 60 s and the last good answer is returned as `stale`); a supporter answer is keyed by the SHA-256 of the code (the cache never holds the code), positive until min(`until`, 7 days) and rechecked after 1 day, negative for 1 day; a failed check keeps the last answer and marks it `stale`. The code format `d1.<digits>.<32 hex>.<43 base64url>` is checked before anything is sent; a malformed code answers `no` without a request and is not stored. The code is stored only in Preferences (`supporter_code`, `#[serde(default)]`), and only when the site confirms it as a supporter. `Portal::supporter(None)` re-checks the stored code, `Some("")` forgets (clears the code and the cached names, `forget_supporter`), `Some(code)` checks it afresh and stores it. Neither the view nor any log carries the code. States: `none`, `supporter`, `no`, `unreachable`. Note: `Preferences` still derives `Debug`, which would print the code; nothing prints it.

## v0.56.0 · formai.studio only, the schedule and the app caps {#formai-studio}

### links.rs · PREFIXES
- refers-to: core/src/links.rs :: PREFIXES · core/tests/open_links.rs
- kind: fix
- logged: v0.56.0 · 2026-11-06

The owner, 2026-11-06: formai.dev is another company's product, never owned or built by them, and must be gone from FormPortal entirely; the family's one domain is formai.studio, and formai.tools and formai.design redirect to it. `https://formai.dev/` and `https://docs.formai.dev/` are no longer opened. `https://formai.studio/support/` is, for the Support the Form apps link under On the way (`frontend/HASHOUT_LOG.md#live`); `open_links.rs` reads every `data-web` link in `index.html`, so it covers it. The rest of formai.studio stays refused, as the test requires.

### catalog/ · the schemas, the fixtures, schedule.json, apps/
- refers-to: catalog/schema/*.schema.json :: $id · catalog/fixtures/apps.json :: origin · catalog/fixtures/extensions.json :: authorities[formai].url, packages[contact-sheet].url · catalog/schedule.json · catalog/apps/*.json
- kind: decision
- logged: v0.56.0 · 2026-11-06

formai_dev v0.56.1 (`e81656e`) already names formai.studio in each schema's `$id` and in the fixtures; FormPortal's copies still said formai.dev, so those lines are formai_dev's now. The copies were not replaced whole: they had drifted both ways (FormPortal's schema keeps the catalogue `agents` fields and the extension `support` link that formai_dev's lacks; formai_dev renamed `formai` to `formportal`, which FormPortal's installs and state still use), so only the domain lines changed. `schedule.json` (the release groups: Launch 2026-11-03, Group 1 2026-11-06, Group 2 2026-11-09, Group 3 2026-11-12) and `apps/*.json` (each app's content file: kind, runs on, what it does) are copied unchanged from formai_dev v0.56.1; formai_dev ids map onto FormPortal's as `formportal` to `formai`, `formdeck` to `formslide`, `formskill` to `formskills`, `formbench` to `formranker`. `products.json` is not replaced for the same reason as the schemas; its stale statuses no longer show, because only released apps are listed.

## v0.55.0 · releases read from each app's GitHub release {#releases}

### releases.rs · discover
- refers-to: core/src/releases.rs :: discover, check, read_release, classify, merge, yanked · core/src/portal.rs :: Portal::catalog
- kind: decision
- logged: v0.55.0 · 2026-11-06

Why: on 2026-11-06 the signed catalogue in the download store was still the one generated 2026-11-04T17:21Z. It listed 26 products and gave a build to three (FormPortal 0.53.5, Form.md 0.47.7, FormTray 0.9.8), while formMCP 0.7.8, FormPDF 0.57.3, formskills 0.7.7, formdeck 0.30.7, FormVFX 0.52.8, FormPortal 0.54.3, Form.md 0.48.0 and FormTray 0.10.2 were published on their own repositories on 2026-11-05 and none of their files were in the store (each `dl.formai.studio/<app>/<version>/` path 404). formpipe, which copies releases into the store and signs the catalogue, had not run since; FormPortal had nothing newer to offer, including its own 0.54.x with the scroll fix.

What: after the signed catalogue is verified and parsed, `discover` reads, for each product whose signed `repository` is a `https://github.com/<owner>/<repo>` address, that repository's newest published release: `releases/latest/download/form-app.json`, then `releases/download/<tag>/SHA256SUMS.txt` for that exact tag. The release is used only when every check holds: `format` is `form-app`, its `repository` is the signed catalogue's repository (case ignored), the version is plain `x.y.z` and the tag is `v<version>`, the version is not in formcompiler's `yanked.json` (read from `raw.githubusercontent.com/<catalogue origin>/main/yanked.json`; when that list cannot be read, nothing is discovered at all), the sums list `form-app.json` with the digest of the bytes just read, and at least one file classifies as an installer. Files are classified as formcompiler's `catalog.py classify` does (same skip list, same architecture tokens, `-setup.exe` as nsis), each artifact's SHA-256 comes from the sums, its size from a HEAD request (0 when unknown, which `download` already handles). `published` is the manifest's `Last-Modified`, `notes` the release page, `commit` the manifest's, `agents` the manifest and the `-skills-v<version>.zip` from the sums, and `origin` is `github`. `merge` replaces the stable channel only when the release is newer, and moves the catalogue's release into `history` so rollback still reaches it. Every install still checks the file's SHA-256 before unpacking; this is formcompiler's own `--asset-origin github` shape, read by the client instead of by formpipe, without formpipe's build attestation. Results are kept in `<root>/catalog/releases.json` and rechecked after 15 minutes; a network failure keeps the last result, a 404 (a private repository, or no release) clears it. The signed `apps.json` kept beside it is never rewritten.

Hardening after an independent review (same day): `releases.json` is not signed, so a kept release is used only while it is sound (`sound`): its version plain, its tag `v<version>`, origin `github`, no history of its own, every artifact and agent asset at `<web>/<repo>/releases/download/v<version>/<file>` with a plain file name, and none of the names it was published under (catalogue id, manifest `app` and `id`, kept as `names`) yanked at that version in the current yank list. That check runs on every call, so a yank reaches a cached release at once, and a tampered entry is dropped and read again. The yank list is kept for the same 15 minutes (`yanks`, `yanks_checked`); when it cannot be read, nothing is discovered. Requests go through one agent with a 5 s connect, 15 s read and 30 s total timeout, so a stalled host cannot hold `Portal::catalog`, and follow redirects by hand with `check_url` on every hop (https or loopback only). A failed fetch of the manifest or of the sums (`Outcome::Failed`) keeps the last sound result and is retried after a minute instead of being stored as "no release" for 15. Sizes come from HEAD, then a `Range: bytes=0-0` GET's `Content-Range`. Sums lines whose file name is not plain (`plain_name`) are ignored, and an owner or repository name starting with a dot is refused. Verified 2026-11-06 through the loopback relay: a cached run made 2 requests, a cache entry pointed at another host was replaced by the real address, yanking FormTray 0.10.2 in a served yank list brought FormTray back to the catalogue's 0.9.8 on the next call, an unreachable yank list gave the catalogue's three, and formskills 0.7.7 installed with its SHA-256 verified. Not done: the formcompiler copy is not compared with the kept catalogue's `generated`, so a blocked store can still mean an older signed catalogue, as the kept copy already could.

### portal.rs · Portal::catalog, the formcompiler copy
- refers-to: core/src/portal.rs :: Portal::catalog · core/src/releases.rs :: STORE_CATALOG, COMPILER_CATALOG
- kind: fix
- logged: v0.55.0 · 2026-11-06

When the catalogue address is the store's (`https://dl.formai.studio/catalog/apps.json`) and it cannot be fetched, the signed copy formcompiler publishes on its `catalog` release (`github.com/nodemode-dev/formcompiler/releases/download/catalog/apps.json` and `.sig`) is tried before the kept copy. The same signature check applies to whichever was read.

### releases.rs · Portal::reads_releases
- refers-to: core/src/releases.rs :: Portal::reads_releases, RELEASES_ENV, RAW_ENV · core/src/policy.rs :: Policy::github_releases
- kind: decision
- logged: v0.55.0 · 2026-11-06

Discovery runs only for a catalogue fetched over https or loopback (a local file, as the tests use, is read as it is). `FORMPORTAL_RELEASES=off` (or 0, false, no) turns it off. An organisation's policy decides with `github_releases`; when the policy leaves it out, discovery is on unless the policy names its own `catalog`, so a managed mirror is not mixed with public releases. `FORMPORTAL_GITHUB_WEB` (as for sign-in) and `FORMPORTAL_GITHUB_RAW` point the reads elsewhere; verification on 2026-11-06 used a loopback relay through both.

### lib.rs · Catalog::view and versions, prelaunch with a release
- refers-to: core/src/lib.rs :: Catalog::view, Catalog::versions · ../frontend/src/engine/index.ts :: Engine.view
- kind: fix
- logged: v0.55.0 · 2026-11-06

A prelaunch product is `Unreleased` only while it has no release on any channel. FormTray was prelaunch in the catalogue with a stable 0.9.8 and FormPortal offered nothing; formMCP, FormPDF and formskills are prelaunch with published releases. The interface's `Engine.view` has the same rule. `Release` reads the catalogue's own `origin` (`store` or `github`), which formcompiler emits and the vendored schema does not list yet (formai_dev's schema should add it).

## v0.54.1 · FormSlide's identifier and repository {#formslide}

### catalog/products.json · formslide
- refers-to: catalog/products.json :: formslide.identifier, formslide.repository
- kind: decision
- logged: v0.54.1 · 2026-11-04

The launch sweep (2026-11-04): the compiled-in entry for FormSlide named `dev.formai.formslide` and `https://github.com/nodemode-dev/formslide`, a repository that does not exist. The app is formdeck: its bundle identifier is `ai.nodemode.formdeck` (its `tauri.conf.json`, formcompiler's `apps/formdeck.json` and the live catalogue agree) and its source is `nodemode-dev/formdeck`, so the offline app list and the readme, issues and discussions links now name those. The id stays `formslide`, the catalogue's id. Other entries whose identifier differs from formcompiler's registry (formmd, formdam, formdesign, formlit, formpath, formsurface, formvfx, formweb) are left for their own releases; installs read the live catalogue, which takes identifiers from the registry.

## v0.53.5 · the production catalogue key {#catalog-key}

### catalog_keys.txt · trusted
- refers-to: core/catalog_keys.txt · core/src/signature.rs :: compiled_keys, trusted_keys, verify · core/tests/catalogue_trust.rs
- kind: decision
- logged: v0.53.5 · 2026-11-02

formcompiler's production catalogue key pair now exists (`scripts/catalog.py keygen`; the private seed is the formcompiler secret `FORMCOMPILER_CATALOG_KEY`, which signs `catalog/apps.json` in the download store). Its public half, `P3Cgp37EmB2jOBtTWRNFtO8xMq8hsb+Ii3U5+UrYNtY=`, is the one key line in `catalog_keys.txt`, the same line as formMCP's and formskills', so the published catalogue verifies; before, every catalogue was refused with "this build trusts no catalogue key yet" unless `FORMAI_CATALOG_PUBKEY` or an organisation's policy keys added one, and both still can. The file's comment still names formai_dev's signing script, from before formcompiler took the catalogue over; the key itself comes from formcompiler. `catalogue_trust.rs` checks that `compiled_keys()` holds it and that it is a valid Ed25519 point, that the compiled-in list plus a test key verifies the test key's signature, and that the compiled-in keys alone refuse it. The private half is never used.

## v0.53.5 · the links FormPortal opens {#links}

### links.rs · may_open
- refers-to: core/src/links.rs :: PREFIXES, EXACT, may_open, shared_repository · core/tests/open_links.rs · ../src-tauri/src/main.rs :: open_web
- kind: fix
- logged: v0.53.5 · 2026-11-02

https only, and never a URL with whitespace, a control character, a quote or a backslash (the browser is started with it as an argument). Allowed by prefix, each ending in a slash so a look-alike host (`formai.dev.example.com`) cannot pass: `https://github.com/nodemode-dev/` (the family's repositories, the catalogue's `repository`), `https://github.com/sponsors/` (a maker's support page; other support hosts in an extension index stay refused), `https://formai.dev/`, `https://docs.formai.dev/`, and only the download page of formai.studio, `https://formai.studio/download/`. Exactly `https://github.com/login/device`, the device-flow page. And GitHub repositories FormPortal makes for the person: `https://github.com/<owner>/formportal-library-<name>` and `https://github.com/<owner>/formportal-public` with anything under them, the owner a GitHub login (letters, digits, hyphens, at most 39). The share and portfolio links are built from `github::web()`, which `FORMPORTAL_GITHUB_WEB` can point elsewhere; links there are not allowed. `open_links.rs` reads every `data-web` link in `frontend/index.html`, the literal pages in `vite.config.ts`, each family repository's `#readme`, `/issues/new` and `/discussions` from `catalog/products.json`, the sign-in page and sample share links, and asserts each is allowed; a second test holds a list that must be refused. Against the old three-entry list it fails (`https://formai.studio/download/` refused). The support link's placeholder in `index.html` was `https://github.com/nodemode-ai`, never shown while hidden; it is `#`, like the share links' placeholders.

## unreleased · install trust hardening {#trust-hardening}

### extensions.rs, portal.rs, lib.rs · plain_name for every folder name from outside
- refers-to: core/src/lib.rs :: plain_name · core/src/extensions.rs :: read_manifest · core/src/portal.rs :: install_with
- kind: fix
- logged: unreleased · 2026-10-29

`place_package` joins the manifest's `version` to the extension's folder and removes whatever is there before the rename. `read_manifest` checked `id` and `product` but not `version`, so a `.formpkg` whose version was `../../../../Documents` removed that folder, and the window installs a double-clicked package without asking. `plain_name` (letters, digits, `.`, `-`, `+`, `_`, not starting with a dot) is now required of the manifest's version, id and product (id and product also without a dot, as before; the old check let `C:` through, which on Windows makes `Path::join` leave the folder), and of the product and version `install_with` joins for an app, where they come from the catalogue. Tests: extension_trust.rs (a climbing version removes nothing outside), install_lifecycle.rs (a version that is not a plain name installs nothing).

### portal.rs · links in a zip stay inside the folder
- refers-to: core/src/portal.rs :: unzip, link_stays_inside, through_a_link, links_stay_inside
- kind: fix
- logged: unreleased · 2026-10-29

`unzip` refused only absolute link targets, so a link `out -> ../../..` followed by an entry `out/file` wrote anywhere the person can write (a login item in ~/Library/LaunchAgents, say). Three rules now: a link's target, read from the link's own folder, never climbs above the top (`link_stays_inside`); no entry is written through an existing link, including one the archive made earlier (`through_a_link`), which also stops a chain such as `here -> .` then `up -> here/..`; and after unpacking every link is followed by hand, link by link inside the folder, and must never climb above its top (`resolves_inside`, at most 40 hops), so a chain such as `d1/d2/l1 -> ..` then `l2 -> d1/d2/l1/../../x` is refused. A link to something missing is followed as far as it goes and allowed, because shipped frameworks often keep `Headers -> Versions/Current/Headers` with the headers stripped; `canonicalize` was tried first and refused those. Links that stay inside, such as `Versions/Current -> A`, still install. Tests: install_lifecycle.rs, the zip link tests.

### portal.rs, signature.rs · a catalogue or index from a file is checked like one from an address
- refers-to: core/src/signature.rs :: read_local · core/src/portal.rs :: catalog · core/src/extensions.rs :: extension_index · core/src/fonts.rs :: font_index · core/src/media.rs :: media_index · core/src/learn.rs :: learn_index
- kind: fix
- logged: unreleased · 2026-10-29

A file path skipped the signature: `install --source ./apps.json`, and the MCP tools with `source` set to a file an agent was talked into writing, installed anything the file named. `read_local` reads the file and `<file>.sig` beside it and applies the same rule as an address: a signature is always verified, a missing one is refused unless `allow_unsigned`. `Portal::catalog` now takes a file path itself (before, a path failed the URL check and fell back to the kept copy) and does not keep a catalogue read from a file. Tests: catalogue_trust.rs and extension_trust.rs, the local file tests.

### portal.rs · a rollback holds the automatic update that would undo it
- refers-to: core/src/portal.rs :: rollback, hold, hold_if_older
- kind: fix
- logged: unreleased · 2026-10-29

A rollback swapped the record and nothing else, so the next automatic update (the window runs `apply_updates` when it opens) put the newer version straight back. Installing an older version by number already turned automatic updates off for the app (`hold_if_older`); `rollback` now does the same through the shared `hold` when the version it goes back to is older, unless the organisation's policy forces automatic updates, and clears "update later" for the app, because `apply_updates` installs a later update even when automatic updates are off. The hold is per product, as `hold_if_older`'s always was, so rolling back a beta also stops the stable channel's automatic updates. Rolling forward again leaves the hold alone: the person turns automatic updates back on. Test: install_lifecycle.rs, a_rollback_holds_the_automatic_update_that_would_undo_it.

### lib.rs · prerelease order follows semver
- refers-to: core/src/lib.rs :: version_newer, prerelease_newer
- kind: fix
- logged: unreleased · 2026-10-29

Prerelease tags were compared as text, so `beta.10` was older than `beta.9` and a beta install stopped updating at the tenth beta. `prerelease_newer` compares the dot-separated parts left to right, numbers by value and below words, and a longer list wins when the shorter is its prefix (semver 2.0 section 11). Numbers are compared as digit strings (length, then text), so one too long for u64 still orders. Build metadata after `+` is ignored, as semver says; before, `1.0.1+b` read as 1.0.0. Test: version_order.rs.

## v0.53.3 · the test suite {#tests}

- refers-to: core/tests/support/mod.rs, core/tests/catalogue_trust.rs, core/tests/install_lifecycle.rs, core/tests/family_contract.rs
- kind: decision
- logged: v0.53.3 · 2026-10-26

`FAMILY_TEST_PLAN.md` P1 for formportal, and the family layers F4 and F9 (`family_contract.rs` is the formai_dev sidecar's template, unchanged; its version sites are this repo's). Nothing reaches the network: `support::Server` is a one-thread HTTP server on 127.0.0.1 that serves bytes put into it and counts hits (loopback http is what `check_url` allows besides https), the catalogue keys are made from fixed seeds in the test (`signing_key`), and every archive is a zip built in memory, its `bin/` entries marked 0755 because the Linux launch target is the first executable file. The catalogue key (`FORMAI_CATALOG_PUBKEY`) and the policy path (`FORMPORTAL_POLICY`) are process environment, so the tests that set or rely on them take `env_lock()`; the system policy path (`/etc/formportal/policy.json`) must be absent where they run, as it is on CI. Every portal works in a `Scratch` folder under the system temp folder that removes itself, never the person's data folder. Each test checks what a person or a script would see: the files left on disk listed exactly, the record in `installed.json`, the error kind, and the hit count on the server (a refused app is refused before anything is downloaded). Proven on a copy of the tree: skipping the SHA-256 check, accepting any signature, ignoring the policy's app list, not keeping the previous version, not checking the catalogue's signature and dropping the policy check before the download each fail the suite. Not tested here (FAMILY_TEST_PLAN P2): deep links, the MCP tools against the command line.

## v0.53.0 · installs agents can reach {#q9}

Family plan Q9 (a). Built first as v0.46.0 on v0.45.1 (the `v0.46.0-mcp` branch, commits f535e67, 5a7ad02, c99c44a) while the main line went on to v0.52.1, and carried onto v0.52.1 by hand, region by region. The regions it touches (portal.rs install and sweep, apply_updates, agents.rs from AppFile to agent_surface, state.rs InstalledVersion, repair.rs fix, cli ops install, update and app_agents, the window's install) were unchanged on the main line since v0.45.1, so nothing had to be reconciled in code; only the version, the changelog and the logs. The main line's own v0.46.0 (the login item) keeps its number; this work is v0.53.0.

### portal.rs, agents.rs · the release's form-app.json in the install
- refers-to: core/src/portal.rs :: install, install_from, install_with · core/src/agents.rs :: fetch_app_file, search, parse_app, AppFile::id, AppFile::version · core/src/repair.rs :: fix (missing, broken) · cli/src/ops.rs :: install, update · src-tauri/src/main.rs :: install
- kind: decision
- logged: v0.53.0 · 2026-10-25

The apps' bundles carry no `form-app.json`, so `app-mcp` could start nothing an install held. formcompiler already attaches the release's `form-app.json` as an asset, and the catalogue lists it under `agents.manifest`; `install_with` fetches it after unpacking (only when `search` finds none in the bundle, four folders deep), checks its SHA-256 against the catalogue and its `id` and `version` against what is being installed, and writes it at the install's top before the rename. A mismatch removes the staging folder and stops the install, as a bad download does. `install` keeps its signature (core/examples/install.rs still uses it) and passes no release; `install_from` looks the release up in the catalogue, and every caller (install, update one, apply updates, repair, the window) uses it.

### agents.rs · agents.mcp.binary
- refers-to: core/src/agents.rs :: AppMcp.binary, resolve_binary, agent_surface, mcp_available, parse_app
- kind: decision
- logged: v0.53.0 · 2026-10-25

A path relative to `form-app.json` cannot be one value for every package: the program sits in `X.app/Contents/MacOS/x` from a dmg or zip, `usr/bin/x` from a deb or rpm, `x.exe` on Windows, and an AppImage is the program itself. So version 2 may name the program, and FormPortal finds it: macOS bundle, `usr/bin`, `.exe`, a file of that name, then the single AppImage at the top. The name is refused unless it is a plain file name, and the program found must resolve inside the install. Two AppImages, or no match, is "not found" rather than a guess.

### agents.rs, state.rs · every file's digest
- refers-to: core/src/agents.rs :: FilesRecord, FILES_FORMAT, install_files, files_record_path, write_files_record · core/src/state.rs :: InstalledVersion.files · core/src/portal.rs :: install_with, sweep
- kind: decision
- logged: v0.53.0 · 2026-10-25

FormPortal recorded only the downloaded archive's SHA-256. After the rename it now writes `<version>.files.json` beside the version folder (outside it) with each file's SHA-256 and each symlink's target, and records the path as `files` in `installed.json` (absent on older records, which still read). Writing the record never fails an install. `sweep` removes a record whose version folder is gone; `uninstall` removes the channel folder with its records. formMCP 0.7.1 reads it.

## v0.52.0 · the managed package {#deploy}

Parity rows 61 and 62: one package an organisation's own deployment tool runs, holding FormPortal and the policy together.

- deploy.rs `package(policy, installer, out)`: copies FormPortal's own installer and the policy file into `out` (which must be new or empty), writes `SHA256SUMS` (the `sha256sum -c` format, which `shasum -a 256 -c` and the PowerShell loop also read), the install script for the installer's kind and a `README.txt`. The script refuses to run unless root or administrator, stops if a sum no longer matches, copies the policy to `policy::system_path()`'s place for that platform first, so the first start is already managed, then installs silently: deb with `dpkg -i` (then `apt-get install -f` for missing dependencies), rpm with `rpm -U --replacepkgs`, the AppImage into `/opt/formportal` with a `/usr/local/bin/formportal` link, the dmg mounted read-only and `FormPortal.app` copied into Applications with `ditto` (only after checking the image holds it), the msi with `msiexec /i /qn /norestart` (3010, restart needed, counts as success), from `install.ps1` behind `install.cmd`.
- Refused: the NSIS setup, since Tauri's NSIS default (`installMode` currentUser, which FormPortal does not change) installs for the one account that runs it, while the msi is `InstallScope="perMachine"` (both read in Tauri's own sources, `tauri-utils` config.rs and the bundler's main.wxs); anything not deb, rpm, AppImage, dmg or msi; an installer name with anything but letters, digits, dots, dashes, underscores and plus (the script names it inside single quotes) or starting with a dash; a missing or invalid policy.
- policy.rs `check(path)`: the same reading FormPortal does at start (`read`), with a missing file an error rather than "no policy".

## v0.51.0 · the portfolio page, extension support links {#portfolio}

- share.rs `write_portfolio`, `portfolio_text`: after every `publish` and `unpublish`, `README.md` at the root of `formportal-public` is rewritten from the person's public links in that repository: a heading per file linking to its own page, and the image itself for png, jpg, webp, gif and svg. GitHub shows that README as the repository's front page, which is the portfolio (parity row 54); there is no feed of other people's work. It is written only when its blob sha changes. If the link is made but the page cannot be written, the error says so; publishing again retries. `SharesView.portfolio` is `<github web>/<login>/formportal-public` while anything is published (`github::web` is now `pub(crate)` for it). Checked against the stand-in GitHub: two files, then one removed, then none ("Nothing is published right now"); names with brackets and spaces are escaped.
- extensions.rs `Entry.support` (parity row 33): an optional address where people can pay or sponsor the maker. `parse_index` drops any that is not https, since the window opens it in the browser. The extension stays free; FormPortal handles no payment. `catalog/schema/extensions.schema.json` gains the field; the fixture's warm-dust carries one.

## v0.48.0 · sharing through the person's GitHub account {#share}

### share.rs · libraries, invitations, public links
- refers-to: core/src/share.rs :: ShareState (shares.json), blob_sha, slug, encode, safe_relative, ensure_repo, remote_tree, local_files, put_file, send, Portal::shares, share_folder, share_accept, share_pull, share_send, publish, unpublish · core/src/github.rs :: signed_in, Signed::call, Signed::raw · core/Cargo.toml :: sha1
- kind: decision
- logged: v0.48.0 · 2026-10-25

Parity rows #37 (share by invite), #38 (Shared with you) and #43 (public links), the owner's "connect the cloud rows to formcompiler": formcompiler has no server, so each person's GitHub account is the storage. A shared library is a private repository `formportal-library-[slug of the folder name]` in the sharer's account; only folders already listed in Files can be shared. Sending lists the repository's tree (`git/trees/[branch]?recursive=1`, an empty repository answers 409 and counts as no files) and compares each local file's git blob hash (SHA-1 of `blob [len]\0` and the bytes, hence the `sha1` crate) so only changed files are sent, through the contents API (`PUT .../contents/[path]` with base64 content, and the old blob `sha` when replacing). Hidden files (a leading dot) and files over 100 MB stay home; GitHub's contents API does not return files over 100 MB. Inviting is `PUT .../collaborators/[login]` (201 a new invitation, 204 already there); the invitee accepts in their own FormPortal: `shares` lists their pending invitations to repositories named with the prefix, `share_accept` accepts (`PATCH /user/repository_invitations/[id]`, 204), records the library in `shares.json` and downloads it into `[projects folder]/Shared/[name] from [owner]`, which is then added to Files. `share_pull` downloads only files whose blob hash differs, through the raw media type, writing to a hidden temporary name and renaming; tree paths that are absolute or contain `..` are refused. Public links go to one public repository, `formportal-public`, under `[first 12 of the blob hash]/[file name]`, so two files with the same name never collide; the link is the contents API's `html_url`, and unpublishing deletes it with the stored blob hash. GitHub has no list of the person's joined libraries in this design (its user repositories listing could not be read from GitHub's documentation in this session), so joined libraries are remembered in `shares.json`. Creating the repository uses the body GitHub documents for organisation repositories (`name`, `description`, `private`, `auto_init`), applied to `POST /user/repos`. Checked against a stateful stand-in GitHub (two accounts, repositories, contents, trees, collaborators, invitations) with a real Secret Service: share refused for a folder not in Files, share and invite, send again with nothing changed, send after a change (one file), publish, the invitee sees and accepts the invitation, a 2 MB binary arrives byte for byte, a hidden file stays home, pull again with nothing changed, the folder appears in Files, unpublish; the blob hash equals `git hash-object`. Not run against github.com.

## v0.47.0 · the optional GitHub sign-in {#github}

### github.rs · device flow, keychain, no secret
- refers-to: core/src/github.rs :: client_id, start, poll, whoami, store, token, status, sign_out · core/github_client.txt · core/Cargo.toml :: keyring per target · core/src/error.rs :: CoreError::Account
- kind: decision
- logged: v0.47.0 · 2026-10-24

The family plan's Phase 1b (owner: the sign-in and cloud rows connect to formcompiler). FormPortal signs in with GitHub's device flow: `start` posts `client_id` and `scope` to `/login/device/code`, the person enters the code on github.com, and `poll` posts `client_id`, `device_code` and the device-code grant to `/login/oauth/access_token` (GitHub's docs: no client secret is needed for the device flow, and device flow must be turned on in the app's settings). Both requests send `Accept: application/json`. `authorization_pending` keeps waiting, `slow_down` takes the new interval (or adds 5 seconds), `expired_token` (and `token_expired`, which GitHub's prose also uses), `access_denied` and `device_flow_disabled` end with a plain reason. The token goes to the system keychain (keyring 3.6.3: Keychain on macOS, Credential Manager on Windows, the Secret Service over D-Bus on Linux) under service `FormPortal GitHub`; with no keychain, signing in is refused before a code is shown, and nothing is ever written to a file. `whoami` reads `/user` and the granted scopes from `X-OAuth-Scopes`. There is no refresh-token handling: the app is registered with "Expire user access tokens" off (formcompiler's `docs/ACCOUNTS.md`), since GitHub turns it on by default and its expiring tokens last 8 hours; if a token is ever refused, `whoami` answers 401 with "sign in again". Supporting expiring tokens is a later change. `status` answers "not set up" before touching the keychain, so a computer without one does not show a keychain error for a feature it cannot use anyway. Scopes: `read:user` at sign-in, plus `repo` only when sharing asks (`SHARE_SCOPE`), because GitHub's docs give OAuth apps no narrower scope for private repositories and collaborators. The client ID is public and comes from the one-line `core/github_client.txt` (empty until the owner registers the app, then sign-in says it is not set up) or `FORMPORTAL_GITHUB_CLIENT_ID`; `FORMPORTAL_GITHUB_WEB` and `FORMPORTAL_GITHUB_API` point at a stand-in, and `check_url` still allows only https or this computer. `CoreError::Account` prefixes "GitHub sign-in:". Checked against a stand-in GitHub on loopback inside a D-Bus session with an unlocked gnome-keyring: not set up, signed out, sign-in through pending and slow_down (4 s), the token in the Secret Service (secret-tool finds it), status, sign-out, the share scope, a cancelled sign-in, device flow off, a plain http host refused, and no keychain (refused before the code). Not run against github.com (no client ID yet), macOS or Windows.

### login.rs · the Windows failure's wording
- refers-to: core/src/login.rs :: sync (Windows)
- kind: fix
- logged: v0.47.0 · 2026-10-24

A failed `reg add` was `CoreError::State`, which reads "the record of installed apps could not be read"; it is `Invalid` with "the login item could not be added" and reg's message.

## v0.46.0 · the login item {#login}

### login.rs · sync and location
- refers-to: core/src/login.rs :: sync, location, entry · core/src/prefs.rs :: Preferences.open_at_login
- kind: decision
- logged: v0.46.0 · 2026-10-24

Parity row #68. `open_at_login` (default false, absent in older files reads false) says whether the window opens at login. `sync(on, program)` makes the system agree, with no new dependency: Linux writes `$XDG_CONFIG_HOME/autostart/formportal.desktop` (the XDG autostart folder; `Exec` quoted, with backslash and double quote escaped), macOS a LaunchAgent `~/Library/LaunchAgents/dev.formai.portal.login.plist` with `RunAtLoad` (the label follows the app identifier `dev.formai.portal`), Windows the per-user `HKCU\...\CurrentVersion\Run` value `FormPortal` through `reg`, started with CREATE_NO_WINDOW (0x08000000) so no console flashes. Off removes it, and removing what is not there is not an error. Files are written to a `.tmp` beside them and renamed, and rewritten only when the text differs. The core does not decide the program path: the shell passes it, because only the window knows its own path (an AppImage runs from a temporary mount, so `APPIMAGE` wins). Checked on Linux through a scratch harness: on writes the file, on again leaves it, off removes it, off again succeeds. macOS and Windows not run.

## v0.45.1 · family registration {#family-v1}

### agents.rs · Claude Code: user scope only
- refers-to: core/src/agents.rs :: client_state (Client::Claude)
- kind: fix
- logged: v0.45.1 · 2026-10-24

`claude mcp get <name>` also finds a project's `.mcp.json`, so FormPortal started inside a project that names the app's server (as formMCP's and FormPortal's own checkouts do for their servers) reported Claude Code "connected" with nothing at user scope, and Disconnect then removed nothing. The check now runs in the home folder and counts an entry only when the output says `Scope: User`, which is the scope `connect` writes; a project entry is left out of the state and never touched. The same fix as formMCP 0.4.0's. Checked with the real `claude` command in a scratch home and a stand-in install of formvis with a launcher: inside a project whose `.mcp.json` names `formvis`, not connected; after `connect`, connected (Scope: User); after `disconnect`, not connected, the project file unchanged.

### catalog/products.json · formMCP and formskills by their registry names
- refers-to: catalog/products.json :: formmcp, formskills · design/tokens.css :: [data-product="formskills"]
- kind: decision
- logged: v0.45.1 · 2026-10-24

The owner's names (family plan, Q5): `formmcp`, display name formMCP, `ai.nodemode.formmcp`, `nodemode-ai/formMCP`; `formskills` (was `formskill`, FormSkill), `ai.nodemode.formskills`, `nodemode-ai/formskills`, with the summaries formcompiler's registry carries. Both stay `in-development` in the `next` group until their first release. The product hue moves with the id. FormTray already used these ids and identifiers; FormRanker changes in its 0.6.5.

## v0.45.0 · form-app.json format_version 2 {#app-v2}

### agents.rs · parse_app reads 1 and 2
- refers-to: src/agents.rs :: AppFile, parse_app, mcp_available, Portal::app_file, agent_manifest, agent_surface
- kind: decision
- logged: v0.45.0 · 2026-10-24

formcompiler 0.4.0 writes `form-app.json` with `format_version` 2 into every release (family plan, Phase 2). A missing `format_version` means 1, so every file written before still reads. In 2, `agents.mcp` carries `available` and the launcher (`command`, `args`) is optional, because no app's bundle has a stdio launcher yet; `agent_surface` returns none for an empty command, so nothing is offered to the clients that could not start. Version 1 keeps its rule that `agents.mcp` names a command (the serde default would otherwise let an empty one through), and a version above 2 is refused with "update FormPortal" rather than half-read. `agents.skills` is kept as written (file, bytes, sha256, root, each skill's folder, name, description and file count) and returned by `agent_manifest`; FormPortal never downloads or installs skills (family plan non-goal). Checked with the CLI against a stand-in formvis install served from loopback through formcompiler's own `catalog.py`: v2 read, v1 with a command gives a surface, v1 without one and a version 3 are refused.

### lib.rs · agents on Product and Release
- refers-to: src/lib.rs :: ProductAgents, ReleaseAgents, AgentAsset
- kind: decision
- logged: v0.45.0 · 2026-10-24

The catalogue stays `format_version` 1: the new fields are optional additions, and serde here does not refuse unknown fields, so a FormPortal older than 0.45.0 reads a catalogue that has them and ignores them. Both are `Option` with `skip_serializing_if`, so a catalogue without them serialises as before. `catalog/schema/apps.schema.json` gains `agents` on a product and a release, and `agentAsset` (https url, sha256), validated against a catalogue built by formcompiler's `catalog.py` and against `catalog/fixtures/apps.json`.

## v0.44.0 · a version on each save; previews {#saves}

### keep_saved
- refers-to: src/files.rs :: Portal::keep_saved
- kind: decision
- logged: v0.44.0 · 2026-10-12

Creative Cloud keeps a version of a cloud document on every save. Without a resident process FormPortal can do that only while it runs, so the shell polls: `keep_saved` walks the folders that keep versions and keeps a version of each project whose size or time moved, but only once the time is two seconds old, so a file still being written is never copied. It reports only versions that are really new (the same SHA-256 updates the last one's time instead). Polling over a file-system watcher: no new dependency, the same walk the scan already does, and the same result on every system. Verified with `watch --interval 1`: two saves a second apart kept one version, a save after a pause another, a touch with no change none, a new project in a subfolder was first seen, a text file ignored.

### Previews
- refers-to: src/files.rs :: ProjectFile.preview, preview_of, PREVIEW_LIMIT, Portal::preview_data_url
- kind: decision
- logged: v0.44.0 · 2026-10-12

A preview is the app's to write, as `[file].preview.webp`. FormPortal lists it when it is at most 256 KB and returns it only when the canonical path is inside a projects folder, the name ends in `.preview.webp` and the bytes are WebP, so the window cannot be made to read anything else. Verified: a real WebP listed, a 300 KB one ignored.

## v0.43.0 · font updates {#font-updates}

### font_updates
- refers-to: src/fonts.rs :: Portal::font_updates
- kind: explainer
- logged: v0.43.0 · 2026-10-12

An installed style from the index whose index entry now has a different SHA-256 is an update; the person's own fonts never are. `install_font` already replaces the file and the record. Verified with two signed local indexes (the same family, then a changed Regular): no update, then one, then none after installing it.

## v0.42.0 · repair, update later, files from the web {#repair}

### repair.rs · check, then fix only what was found
- refers-to: src/repair.rs :: Finding, Report, Portal::repair
- kind: decision
- logged: v0.42.0 · 2026-10-12

Creative Cloud's Cleaner Tool removes old installs and repairs the hosts file. FormPortal has no hosts entries; what can go wrong is a record whose folder vanished, a folder with nothing to open, a kept earlier version deleted by hand, and leftovers (versions no record names, `.tmp` staging, old downloads). The scan and the fix are one function with a flag, so the report the person approves is the list that is fixed. A broken app is reinstalled only when the catalogue's file for that version has the recorded SHA-256; anything else would silently change what is installed. Anything younger than ten minutes or holding a running process is skipped. A path already gone counts as fixed, because `install` sweeps its channel's leftovers when it reinstalls. Verified with a signed local catalogue: a broken app reinstalled, a missing earlier version forgotten, a leftover, a staging folder and an old download deleted, a fresh folder left alone, a missing folder reinstalled.

### later.rs · put an update off until the app is closed
- refers-to: src/later.rs :: later, is_later, set_later · src/portal.rs :: Update.later, apply_updates, uninstall
- kind: decision
- logged: v0.42.0 · 2026-10-12

Creative Cloud's Later applies when the app is not running. `apply_updates` with `automatic_only` now also takes put-off updates, always waiting for the app to close, and clears them once installed; removing an app clears it too. Verified: with automatic updates off, a put-off FormCut update was installed by the next automatic pass and the list emptied.

### web.rs · a Form project file from a web page
- refers-to: src/web.rs :: WebPlan, web_plan, fetch_web_file
- kind: decision
- logged: v0.42.0 · 2026-10-12

A link from any page can ask for a download, so only a file whose extension the registry gives to a Form app is accepted, only from https or this computer, up to 4 GB, written to a `.part` file and renamed, into From the web in the first projects folder with a numbered name if one exists. Verified: a percent-encoded name saved and numbered on a second fetch; an `.exe`, a plain-http remote address and an unreachable host refused.

## v0.41.0 · the language preference {#language}

### prefs.rs · language and page
- refers-to: src/prefs.rs :: Preferences.language, LANGUAGES, Preferences::page
- kind: decision
- logged: v0.41.0 · 2026-10-12

`language` is `None` for English; `page()` maps it to the built page the shell opens (`es/index.html`), falling back to `index.html` for anything unknown, so a hand-edited file can never leave the window blank.

## v0.40.0 · tutorials, the assistant, quiet notices {#learn}

### learn.rs · bundled tutorials, a signed index, local progress
- refers-to: src/learn.rs :: LearnIndex, Tutorial, Step, Progress, bundled, learn_index, learn_progress, learn_mark, learn_reset · data/learn-portal.json
- kind: decision
- logged: v0.40.0 · 2026-10-12

FormPortal's own six tutorials are compiled in with `include_str!`, so they work offline and need no index; each step's text uses the interface's real labels. The apps' tutorials come from `formai-learn` beside the catalogue (or the policy's locked one), verified like fonts and media; "the tutorial index was refused" on a bad signature. Progress is a map of tutorial id to finished step indexes (from 0 in the file, from 1 everywhere a person or agent sees it), written atomically to `learn-progress.json`; an empty set removes the entry.

### assistant.rs · ask the person's own agent, reading only
- refers-to: src/assistant.rs :: AgentCli, Server, assistant_agents, ask_agent · src/agents.rs :: which, quote (now pub(crate))
- kind: decision
- logged: v0.40.0 · 2026-10-12

Creative Cloud's assistant is Adobe's model in Adobe's window; the Form family's is whichever agent the person already runs. `ask_agent` finds Claude Code or Codex on PATH and runs it once, non-interactively, in FormPortal's `assistant` folder (so no project's instructions are picked up), with FormPortal's server attached and a short guide appended. Claude Code gets `--strict-mcp-config` and `--allowedTools` listing only the reading tools; Codex gets `--sandbox read-only` and the server through `-c` overrides. The server itself is the reading-only mode, so a refusal does not depend on the client honouring its allow list. Questions are capped at 4000 characters and the agent is stopped after 240 seconds. Verified with Claude Code 2.1.296 here; Codex was not on this machine, so its arguments are unverified.

### prefs.rs · quiet
- refers-to: src/prefs.rs :: Preferences.quiet
- kind: explainer
- logged: v0.40.0 · 2026-10-12

The notice categories that go to the bell without a pop-up; serde default empty, so older files load unchanged.

## v0.39.0 · stock media and templates {#media}

### media.rs · a signed open media index, a Library with credits, templates
- refers-to: src/media.rs :: MediaIndex, MediaItem, Saved, library_dir, credit_line, media_index, saved_media, save_media, use_template, remove_media, thumbnail_data_url
- kind: decision
- logged: v0.39.0 · 2026-10-12

The index (`formai-media`) is fetched beside the catalogue (or the policy's locked catalogue) and verified with the same keys, like fonts and extensions; a bad or missing signature reads "the media index was refused". Only CC0-1.0, CC-BY-4.0, CC-BY-SA-4.0, Apache-2.0, MIT and OFL-1.1 items are saved; others are listed and refused with "it was not saved". Each file goes through the checked `download` into the Library (`Documents/Form/Library`, or `FORMPORTAL_LIBRARY`), with `<file>.credit.txt` beside it and an entry in `credits.json`, so the credit travels with the file. `use_template` saves first, then copies into the chosen or first projects folder with a numbered name when one exists, and the caller opens it with the app that owns the extension. `thumbnail_data_url` returns a data URL capped at 512 KB, PNG, JPEG or WebP only, because the window's content security policy loads no remote images. Openverse was the intended live source, but its API could not be reached or verified from here, so the index is curated and signed instead; a live provider is a later decision. Verified with a signed local index: filters, a saved image with its credit file, a closed licence refused, a template copied twice and opened, removal, a tampered index refused.

## v0.38.0 · fonts {#fonts}

### fonts.rs · a signed open index, per-user installs, the person's own files
- refers-to: src/fonts.rs :: FontIndex, font_index, install_font, add_own_font, remove_font, font_dir, font_kind
- kind: decision
- logged: v0.38.0 · 2026-10-12

The index (`formai-fonts`) is fetched beside the catalogue (or the policy's locked catalogue) and verified with the same keys; a bad signature reads "the font index was refused". Only OFL-1.1, Apache-2.0 and MIT families install. Each style downloads through the ordinary checked `download`, is sniffed for a TrueType, OpenType or collection header (WOFF refused), and is copied into the per-user font folder as `FormPortal-[family]-[style].[ext]`, so FormPortal's files are recognisable and removal touches only them. Linux runs `fc-cache -f` on its folder; Windows adds a per-user registry value with `reg`; macOS needs nothing. The person's own font needs `rights_confirmed`, the same promise Creative Cloud asks for before an upload. `FORMPORTAL_FONTS_DIR` redirects for tests and skips the system steps. Verified with Liberation fonts (OFL-1.1) served from a signed local index: family and single style installed, a proprietary family refused, a text file and a WOFF refused, a tampered index refused, removal by style and family, and without the test variable `fc-list` saw the installed font.

## v0.37.0 · Files {#files}

### files.rs · folders, scan, versions, open, storage
- refers-to: src/files.rs :: add_folder, remove_folder, scan_files, keep_version, file_versions, save_version, revert_file, open_file, storage, extensions_from_registry, suggested_folder
- kind: decision
- logged: v0.37.0 · 2026-10-12

Creative Cloud's Files tab is cloud storage; FormPortal's answer is the person's own folders. `files.json` in the install root lists them (absolute paths only; FormPortal's own folder refused; `remove` never touches files). A scan walks each folder six levels deep, skips dot entries, follows no symlinks, stops at 5,000 projects, and keeps files whose extension a registry app claims (`extensions_from_registry`, so the command line and the window agree). In folders with versions on, a file whose size changed or whose modification time passed its last version's is copied into `history/[folder id of the path]/[time]-[sha prefix]` with an index in `history/index.json`; identical content is never stored twice, 20 versions are kept, files over 256 MB are not versioned. Reverting keeps the current file as a version first, checks the kept copy's SHA-256, writes through a hidden staging file and renames, then records the result. `open_file` picks the app by extension, the stable install first, and passes the path (macOS through `open -a`). `storage` sums the install root's parts and each folder. Versions are taken when FormPortal reads the folder, not on each save inside an app; the apps can hook their saves later.

## v0.36.0 · the family bridge {#bridge}

### agents.rs · form-app.json, app-mcp, three clients
- refers-to: src/agents.rs :: agent_surface, run_app_mcp, agent_clients, connect_agents, Launcher, server_name
- kind: decision
- logged: v0.36.0 · 2026-10-12

An app declares its MCP server in `form-app.json` (format `form-app`) anywhere up to four levels inside its install; `command` is relative to the file and must canonicalise inside the install folder, or the file is refused. Client entries never point into a version folder, which an update or a sweep deletes: they point at FormPortal's own program with `app-mcp [product] [--channel C]`, and `run_app_mcp` resolves the current install each time and runs the server with stdio inherited. The server name is the product id (`-beta` for a beta). Claude Code goes through `claude mcp add --scope user` (the name precedes `-e`, which is variadic and swallowed it in a first try); Codex is a `[mcp_servers.NAME]` table in `$CODEX_HOME/config.toml` replaced or appended by section; Cursor is `mcpServers.NAME` in `~/.cursor/mcp.json`. An entry is FormPortal's when it mentions `app-mcp`; any other server of the same name is reported `taken` and never touched. Both files are copied to `.bak-[time]` before a write. `FORMPORTAL_ROOT`, when set, is written into each entry, because clients do not start servers with the person's shell.
## v0.34.0 · organisations {#organisations}

### policy.rs · a system file, read every time
- refers-to: src/policy.rs :: Policy, load, system_path, allows, allows_extensions, unsigned, catalog_url, apply, locked
- kind: decision
- logged: v0.34.0 · 2026-10-12

The policy is a JSON file in a system folder (`/etc/formportal`, `/Library/Application Support/FormPortal`, `%ProgramData%\FormPortal`) that a standard account cannot write. It is read on every call rather than cached, so a pushed change applies without restarting anything, and there is no resident process to notify. `FORMPORTAL_POLICY` is consulted only when the system file is absent, so it can test a policy but never loosen a real one. `deny_unknown_fields` and the format check make a typo or a broken file an error, and every operation that loads the policy then refuses: failing closed is the point, a misspelt `aps` must not silently allow every app.

### Where it is enforced
- refers-to: src/portal.rs :: source, catalog, install, preferences, set_preferences, hold_if_older · src/extensions.rs :: extension_index, install_extension, install_extension_file
- kind: decision
- logged: v0.34.0 · 2026-10-12

In the core, so the window, the command line and MCP cannot disagree. `source` turns the asked address and developer setting into the effective ones and adds the policy's keys; `catalog` and `extension_index` use it (the index moves beside the locked catalogue). `install` checks apps and channels before downloading. `preferences` overlays the fixed fields on the person's own file; `set_preferences` keeps the file's own values for locked fields, so the overlay is never written back and lifting the policy restores the person's choices. `hold_if_older` does nothing while `auto_update` is fixed, since a per-app hold would be cleared anyway.

### mirror.rs · copy, check, rewrite, re-sign
- refers-to: src/mirror.rs :: Portal::mirror, MirrorOptions, MirrorReport, signing_key
- kind: decision
- logged: v0.34.0 · 2026-10-12

The mirror starts from a verified catalogue (`catalog`, so it obeys the same keys and policy), downloads each artifact with the ordinary `download` (resumable, SHA-256 checked, an existing good file reused) into `files/[product]/[channel]/[version]/`, and rewrites `url` and `origin` to the base address. Product ids and versions become folder names only if they are plain (letters, digits, `.-_+`). History is dropped unless asked for. The new body is signed with the seed from `FORMPORTAL_MIRROR_KEY`, since rewriting addresses invalidates formai.dev's signature; the result carries the public key for the policy's `catalog_keys`. Extension indexes are not mirrored yet.

## v0.32.0 · every installer kind {#installers}

### Unpack, never run an installer as administrator
- refers-to: src/installers.rs :: deb, rpm, dmg, msi, nsis · src/portal.rs :: install
- kind: decision
- logged: v0.32.0 · 2026-10-11

Each kind lands in the same per-user staging folder as a zip, so versions, rollback, the hash check and the open-app guard work unchanged. deb: `dpkg-deb -x` (no root, no maintainer scripts). rpm: `bsdtar -xf`, else `rpm2cpio | cpio -idm` (no scriptlets). dmg: `hdiutil attach -nobrowse -readonly` to a private mount point, `ditto` each .app into staging, always detach. msi: `msiexec /a` (an administrative image: files only, no registration, no administrator). nsis: the installer with `/S /D=[staging]`, which Tauri's NSIS installers honour in per-user mode. A missing tool is a sentence naming it, not a crash. Verified on Linux: a deb built with dpkg-deb and an rpm built with rpmbuild both installed, and the deb's `usr/bin/formcut` opened and showed in `open_processes`. dmg, msi and nsis are written to their tools' documented switches and were not run (no macOS or Windows here).

### Finding what to open in a package tree
- refers-to: src/portal.rs :: deep_find, launch_target
- kind: decision
- logged: v0.32.0 · 2026-10-11

deb and rpm trees put the program under `usr/bin` or `opt`, below where `find_target` looks. When it finds nothing, `deep_find` walks five levels for a .app (macOS), an .exe that is not an uninstaller (Windows) or an executable (Linux), preferring the product's own name, then any name containing it, then anything in a `bin` folder.

## v0.31.0 · extensions {#extensions}

### Packages land in FormPortal's folder; apps read enabled.json
- refers-to: src/extensions.rs :: place_package, ext_save
- kind: decision
- logged: v0.31.0 · 2026-10-11

formai_dev's plan said the hub hands a checked package to the app (its loader, command line or an inbox) and never writes into an app's internals. The hand-over is a file: each package is unpacked into `extensions/[product]/[id]/[version]/` under FormPortal's root, and `extensions/[product]/enabled.json` (format `formportal-enabled-extensions`) lists the enabled ones with path, kind, permissions and whether they run native code. An app reads that file at start and runs its own checks on each package; that is the app-side contract, written as an executor plan for formcut (sidecar `EXECUTOR_PLAN_formcut_extensions_v0.31.0.md`). Installing or toggling while an app is open takes effect at its next start.

### What is checked, in order
- refers-to: src/extensions.rs :: install_extension, install_extension_file, check_signature, read_manifest
- kind: decision
- logged: v0.31.0 · 2026-10-11

The index itself: signed by a trusted catalogue key, or refused unless `allow_unsigned`. A package from the index: SHA-256 against the index (in `download`), then its publisher signature (Ed25519 over the package bytes, with the key the index lists for that publisher) when present, refused when the package runs native code and has none unless `allow_unsigned`; then its manifest must agree with the index on id, product, version and native. A package by path: its manifest, then, when the index lists a file with the same SHA-256, that entry's signature; otherwise it is a sideload, and a native sideload needs `allow_unsigned`. ids and products must be plain names, so a manifest cannot point the unpack outside the folder; `unzip` already refuses paths that leave it. The schema does not say what a package signature covers; "the package's bytes" is this build's reading, to be written into the contract in formai_dev with Phase 9.

### Products beyond the schema's four
- refers-to: src/extensions.rs :: Entry::product, Manifest::product
- kind: warning-context
- logged: v0.31.0 · 2026-10-11

The extension and package schemas list four products (formcut, formvis, formwav, formai). The core reads `product` as text so packages for the other Form apps work; the schema enum is a Phase 9 contract change.

### download with no size
- refers-to: src/download.rs :: download
- kind: decision
- logged: v0.31.0 · 2026-10-11

`bytes` is optional in the extension index. With a size of 0 the download now always fetches (no resume) instead of skipping straight to a hash of an empty file.

## v0.30.0 · versions {#versions}

### History in the catalogue
- refers-to: src/lib.rs :: Release::history, Catalog::versions, Catalog::release_of, VersionView
- kind: decision
- logged: v0.30.0 · 2026-10-11

formai_dev 0.27.0 added `history` to a channel's release (earlier releases, newest first, each with artifacts and hashes); `serde(default)` reads catalogues without it. `versions` is the latest plus its history with this computer's artifact; `release_of` finds one version so any of them installs through the same `install`, hash check and all.

### keep_previous
- refers-to: src/prefs.rs :: keep_previous · src/portal.rs :: install
- kind: decision
- logged: v0.30.0 · 2026-10-11

On by default (rollback needs it). Off, an update records no previous and `sweep` deletes the replaced folder unless a copy of it is open; that is Creative Cloud's "remove older versions" choice.

### hold_if_older
- refers-to: src/portal.rs :: hold_if_older
- kind: decision
- logged: v0.30.0 · 2026-10-11

Installing an older version on purpose while automatic updates would replace it at the next open would undo the person's choice. After such an install, the surfaces call `hold_if_older`, which sets `per_app[product] = false` and says so. Only an explicit version triggers it; an ordinary install or update never does.

## v0.29.0 · updates {#updates}

### Preferences live in the install folder
- refers-to: src/prefs.rs :: Preferences, automatic
- kind: decision
- logged: v0.29.0 · 2026-10-11

`preferences.json` beside `installed.json`, so the window, the command line and the MCP server read one set. Defaults: automatic updates on (Creative Cloud's default, and FormPortal applies them only while it is open), betas off, only when the app is closed on, notices on. `per_app` overrides the global switch for one product; a beta still needs `auto_update_beta`. A missing file is the defaults; a broken one is a State error rather than silently reset.

### Only newer versions
- refers-to: src/lib.rs :: version_newer · src/portal.rs :: updates
- kind: decision
- logged: v0.29.0 · 2026-10-11

Numeric comparison of the dotted parts, a release ranking above its own pre-release, and pre-release labels compared as text (so `beta.10` sorts before `beta.9`; good enough until a catalogue carries such labels). The interface's old rule (offered differs from installed) would have offered an older catalogue's version as an update.

### apply_updates
- refers-to: src/portal.rs :: apply_updates
- kind: decision
- logged: v0.29.0 · 2026-10-11

One pass over `updates`, each through `install`, each failure recorded beside its row rather than stopping the pass. With `automatic_only` it skips what the preferences exclude and, under `only_when_closed`, apps with an open copy; the next time FormPortal opens, they are tried again.

## v0.28.0 · open apps {#open-apps}

### Finding open copies
- refers-to: src/process.rs :: under, all
- kind: decision
- logged: v0.28.0 · 2026-10-11

A process counts as an open copy of an install when its executable, its first two command-line arguments (Linux) or its working folder (Linux) lies inside that install's folder. The working folder catches apps started through a script that hands over to another program (`launch` starts every app with its own folder as the working folder). macOS reads `ps -axo pid=,args=` and Windows asks PowerShell for `Win32_Process` paths; both are written but run only on Linux so far. No dependency added.

### What the guard refuses and allows
- refers-to: src/portal.rs :: install, uninstall, sweep, running
- kind: decision
- logged: v0.28.0 · 2026-10-11

Each version installs into its own folder, so an update while the app is open never touches the open copy: the new folder becomes current, the open one stays as previous, and the new version opens next time. That is Creative Cloud's "updates apply when the app is not in use" without a background process to wait for the close. Refused with `CoreError::Running`: replacing the folder of the version that is open (reinstalling the same version) and removing a channel with any copy open. A previous version that is open is never pruned; `sweep` removes any version folder that is neither current nor previous once nothing runs from it, so a skipped prune is cleaned up on the next install.

### Catalogue keys in a file
- refers-to: catalog_keys.txt · src/signature.rs :: TRUSTED_KEYS, compiled_keys
- kind: decision
- logged: v0.28.0 · 2026-10-11

The trusted public keys are lines of `core/catalog_keys.txt`, compiled in with `include_str!` (comments start with `#`). Adding formai.dev's key is a one-line edit to a text file, reviewable in a diff, with no Rust touched. The pair is formai_dev's: `python -m app.signing` in `site/backend` prints the private seed for the site's `FORMAI_CATALOG_KEY` and the public key for this file. The file ships empty because the owner has not published a key; a key made in a build session would be a key nobody controls. Verified with a throwaway pair: a catalogue signed with it installed through `FORMAI_CATALOG_PUBKEY`, and through the file when the key was put in it for that run and taken out again; a catalogue signed with another key was refused.

### Invalid
- refers-to: src/error.rs :: CoreError::Invalid
- kind: explainer
- logged: v0.28.0 · 2026-10-11

A plain sentence for a wrong call (no product, an unknown channel). The command line used `Unavailable` for these in 0.27.0, which wrapped them in "the catalogue offers this computer nothing for", a wrong sentence.

## v0.27.0 · the move {#move}

### Names
- refers-to: Cargo.toml :: package.name · src/portal.rs :: Portal · src/lib.rs :: pub mod portal
- kind: decision
- logged: v0.27.0 · 2026-10-11

The crate is `formportal-core`, the module `portal`, the type `Portal` (was `formai-core`, `hub`, `Hub`), because FormHub is the family's GitHub alternative and "hub" for FormPortal reads as that app. What stays named formai on purpose: `CATALOG_FORMAT` "formai-catalog" and the extension index's "formai-extensions" (formai.dev publishes them, they are the contract), `FORMAI_CATALOG_PUBKEY` (the key the site signs with), and the error sentence "this is not a formai catalogue", which names that contract.

### Where installs live
- refers-to: src/portal.rs :: Portal::default_root
- kind: decision
- logged: v0.27.0 · 2026-10-11

macOS `~/Library/Application Support/dev.formai.portal`, Windows `%LOCALAPPDATA%\FormPortal`, Linux `$XDG_DATA_HOME/formportal` (was `dev.formai.hub` and `formai`). Nothing was released under the old names, so no migration is written. `FORMPORTAL_ROOT` overrides all three; the command line and the MCP server use it so an agent or a developer can work in a scratch folder without touching real installs.

---

## Org-navi-map

```
hub/
├── Cargo.toml              the workspace: core and src-tauri; release profile
├── Cargo.lock              committed, the hub is an application
└── core/
    ├── Cargo.toml          formai-core; serde, serde_json, sha2, ureq, zip
    ├── src/
    │   ├── lib.rs          the catalogue's types, parsing, the channel view; declares the modules
    │   ├── error.rs        CoreError: one sentence a person can read per failure
    │   ├── download.rs     which addresses are fetched; download with resume; SHA-256
    │   ├── state.rs        installed.json: what is installed, and the version kept behind it
    │   └── hub.rs          Hub: install, roll back, uninstall, find what to open, open it
    └── examples/
        ├── catalog.rs      prints what a catalogue file offers this computer
        └── install.rs      installs, opens, rolls back and removes from the command line
```

---

## Table of contents

- [../Cargo.toml](#workspace)
- [src/lib.rs](#lib)
- [examples/catalog.rs](#example)

---

## ../Cargo.toml {#workspace}

### hub/Cargo.toml · workspace
- refers-to: hub/Cargo.toml :: `[workspace]`, `[profile.release]`
- kind: explainer
- logged: v0.1.0 · 2026-10-04

One workspace so the core and the shell share a lockfile and a `target` folder. The release profile (`strip`, `lto`) is here because Cargo reads profiles only from the workspace root. `hub/cli` joins as a third member in Phase 6.

---

## src/lib.rs {#lib}

### src/lib.rs · no window, no interface, no network
- refers-to: src/lib.rs :: the whole crate
- kind: rationale
- logged: v0.1.0 · 2026-10-04

The crate depends on serde and serde_json and nothing else. It does not know Tauri exists. The shell and, later, the command-line tool are thin surfaces over it, which is what lets the hub's real work be run and checked with no window. Fetching, hashing, unpacking and launching arrive in Phase 4 as modules of this crate.

### src/lib.rs · the types
- refers-to: src/lib.rs :: Catalog, Product, Release, Artifact and the enums
- kind: warning-context
- logged: v0.1.0 · 2026-10-04

These mirror `catalog/schema/apps.schema.json` and `hub/frontend/src/engine/types.ts`; a field added to the schema is added in all three. Unknown fields are accepted on purpose (no `deny_unknown_fields`), so a catalogue that gains a field does not break hubs already installed. An unknown enum value (a new platform, a new artifact kind) does fail the parse; that is the price of typed values and the reason `format_version` exists.

### src/lib.rs · Catalog::from_json
- refers-to: src/lib.rs :: Catalog::from_json, CatalogError
- kind: explainer
- logged: v0.1.0 · 2026-10-04

Parses, then refuses a document whose `format` is not `formai-catalog` or whose `format_version` is not 1, each with a sentence a person can read. The signature check is not here yet: Phase 4 verifies the detached signature over the bytes before this function ever sees them.

### src/lib.rs · Catalog::view and Release::artifact_for
- refers-to: src/lib.rs :: Catalog::view, Release::artifact_for
- kind: explainer
- logged: v0.1.0 · 2026-10-04

The same rule as the interface's `Engine.view`, so the two cannot disagree once the bridge is real: prelaunch or unknown product is `Unreleased`; no release on the channel is `NoRelease`; an artifact for this operating system is `Available`, preferring the exact architecture and otherwise any for the system (an x86-64 build runs on an ARM Mac or ARM Windows under translation); otherwise `OtherPlatform`.

### src/lib.rs · Platform::current
- refers-to: src/lib.rs :: Platform::current
- kind: explainer
- logged: v0.1.0 · 2026-10-04

Decided at compile time from the target, which is the right answer for a native binary: an x86-64 build of the hub running under translation reports x86-64 and is offered x86-64 apps.

---

## src/download.rs {#download}

### src/download.rs · check_url
- refers-to: src/download.rs :: check_url, LOOPBACK
- kind: warning-context
- logged: v0.9.0 · 2026-10-05

Every address the core fetches passes through this. It allows `https://` and, for development, plain `http://` to `127.0.0.1` or `localhost` only. Anything else is refused before a connection is made, with the address in the message. The loopback exception exists so the core can be exercised against a local server; a catalogue in the wild is https by its schema.

### src/download.rs · download
- refers-to: src/download.rs :: download, sha256_file
- kind: explainer
- logged: v0.9.0 · 2026-10-05

Writes to `<name>.part` beside the final name. If a part file exists, it asks for the rest with a `Range` header; a server that answers 206 is appended to, one that answers anything else restarts the file. A finished file already present with the right hash is used as it is. When the bytes are all there the whole file is hashed and compared with the catalogue's SHA-256: a mismatch deletes the part file and returns `CoreError::Hash`, and nothing is ever unpacked from a file that failed. Only then is the part renamed to the final name. `progress` is called with bytes so far and the catalogue's size. TLS is rustls with the bundled web roots (`ureq`'s `tls` feature), so the core needs no system library to fetch.

Not here yet: a check of the catalogue's own signature. The hash protects a file against the catalogue; the signature will protect the catalogue against whoever serves it. That waits on the signing key's owner and lands with the site's half.

## src/lib.rs · ProductKind is text {#kind}

### src/lib.rs · ProductKind
- refers-to: src/lib.rs :: `pub type ProductKind = String`; Product.kind
- kind: warning-context
- logged: v0.19.0 · 2026-10-06

It was an enum of four (`Hub, Video, Image, Audio`). When the family grew to twenty apps with kinds such as `photo`, `vector` and `encoder`, one unknown kind made serde reject the whole catalogue, so the portal would have read nothing. Nothing in the core branches on the kind, so it is now plain text: a catalogue whose kinds this build has never seen still reads. The portal's own kind is `portal`, no longer `hub`, because FormHub is the GitHub alternative. Run: the catalog example read the twenty-product catalogue the site served from the registry.

## src/signature.rs {#signature}

### src/signature.rs · verify, trusted_keys
- refers-to: src/signature.rs :: verify, trusted_keys, TRUSTED_KEYS, KEY_ENV; src/hub.rs :: Hub::catalog; src/download.rs :: fetch_bytes
- kind: warning-context
- logged: v0.10.0 · 2026-10-05

The catalogue's signature is a detached ed25519 signature over the exact bytes the site serves, base64, at the catalogue's address with `.sig` added. `verify` accepts it if any trusted key verifies it. Trusted keys are the public keys compiled into `TRUSTED_KEYS` plus any in the `FORMAI_CATALOG_PUBKEY` environment variable (comma-separated), which exists for development. **`TRUSTED_KEYS` is empty**: the production key pair has not been made, so a build as it stands trusts nothing and refuses every signed catalogue unless the variable is set. When the owner makes the pair (`venv/bin/python -m app.signing` in `site/backend`), the public half goes in this array and the private half in the site's secrets.

`Hub::catalog(url, allow_unsigned)` is the one way a catalogue enters from an address: fetch the bytes, fetch the signature, verify, parse, and only then keep both in `<root>/catalog/`. If the site cannot be reached, the kept copy is read instead and verified the same way, so a copy changed on disk is refused like any other. The rules, each run for this version: signed and a trusted key verifies it, accepted; signed and no trusted key verifies it, refused; signed and no key is trusted at all, refused, even with `allow_unsigned` (that flag forgives a missing signature, never a failed one); not signed, refused unless `allow_unsigned`; unreachable with nothing kept, the connection error. `fetch_bytes` reads at most 16 MB.

A catalogue read from a file path (the example's `--catalog <file>`) is not checked: a file on the user's own disk is the user's own. Superseded for `Portal::catalog` and the indexes, see [install trust hardening](#trust-hardening); the example still reads its file unchecked.

## src/state.rs {#state}

### src/state.rs · State
- refers-to: src/state.rs :: State, Install, InstalledVersion
- kind: explainer
- logged: v0.9.0 · 2026-10-05

`installed.json` in the hub's folder. One `Install` per product and channel: the `current` version and, when there is one, the `previous` it replaced, each with its folder, the hash it was verified against and when. Saved by writing a sibling file and renaming it over the old one, so a crash mid-write leaves the last good record. A missing file is an empty record, not an error.

## src/hub.rs {#hub}

### src/hub.rs · where things go
- refers-to: src/hub.rs :: Hub::default_root, Hub::install
- kind: rationale
- logged: v0.9.0 · 2026-10-05

One per-user folder, no administrator: `~/Library/Application Support/dev.formai.hub` on macOS, `%LOCALAPPDATA%\formai` on Windows, `$XDG_DATA_HOME/formai` or `~/.local/share/formai` on Linux. Inside it: `apps/<product>/<channel>/<version>/`, `downloads/`, `installed.json`. The plan put the apps under `~/Applications/formai` on a Mac; here they sit under the hub's folder on all three so one rule covers every system, and a visible place in Applications is a packaging question for the shell.

### src/hub.rs · install
- refers-to: src/hub.rs :: Hub::install, unzip, place
- kind: explainer
- logged: v0.9.0 · 2026-10-05

Download and verify; unpack into `<version>.tmp`; rename to `<version>`; then record. The rename is what makes a version appear, so a failed unpack leaves nothing half-installed (the staging folder is removed). The version that was current becomes `previous` and its folder is kept; the version that was previous before that is deleted, so at most two versions of a product and channel are on disk. Installing the version already current replaces its folder and leaves `previous` alone. The downloaded archive is deleted after a successful install.

A `.zip` is unpacked; an `.AppImage` is copied and made executable. Every other kind returns `Unsupported` for now: a `.dmg` needs mounting, which is macOS only and unwritten; installers (`msi`, `nsis`, `deb`, `rpm`) need the system's own installer and are not a per-user unpack. formcut's release shape, the family template, is a zip on all three desktops, which is why the zip came first.

### src/hub.rs · unzip
- refers-to: src/hub.rs :: unzip
- kind: warning-context
- logged: v0.9.0 · 2026-10-05

Each entry's path comes from `enclosed_name`, which is `None` for a path that would leave the folder (`../x`, an absolute path); such an archive is refused whole. A symbolic link in the archive is recreated as a link (macOS app bundles contain them) unless its target is absolute, which is refused. Unix permissions stored in the archive are applied, which is what keeps an AppImage or a binary executable.

### src/hub.rs · find_target and launch
- refers-to: src/hub.rs :: find_target, Hub::launch_target, Hub::launch
- kind: explainer
- logged: v0.9.0 · 2026-10-05

What to open inside an installed version: on macOS the first `.app`; on Windows an `.exe` whose name contains the product's id, else the first `.exe`; on Linux the first `.AppImage`, else the first executable file. If the archive unpacked to a single folder that is not an `.app`, the search goes into it. `launch` starts it and returns its process id without waiting (on macOS through `open`). Nothing tracks the process afterwards; "is it running" is the shell's work in a later phase.

### src/hub.rs · rollback and uninstall
- refers-to: src/hub.rs :: Hub::rollback, Hub::uninstall
- kind: explainer
- logged: v0.9.0 · 2026-10-05

`rollback` swaps `current` and `previous`; nothing is downloaded and nothing deleted, so rolling back twice returns to where you were. `uninstall` removes the product's channel folder and its record. It does not touch the app's own data, which lives wherever the app keeps it.

## examples/install.rs {#install-example}

### examples/install.rs · what it is for
- refers-to: examples/install.rs :: run
- kind: explainer
- logged: v0.9.0 · 2026-10-05

The core driven from a terminal, with no window: `cargo run -p formai-core --example install -- formcut --catalog <file or address> [--channel beta] [--root <folder>]` installs what the catalogue offers this computer and prints the verified hash, where it went, what was kept and what it opens. `--launch`, `--rollback`, `--uninstall` and `--status` do the rest. It is how every function in `hub.rs` was run for this version. It is the seed of the command-line tool, which becomes its own crate later.

## examples/catalog.rs {#example}

### examples/catalog.rs · what it is for
- refers-to: examples/catalog.rs :: main
- kind: explainer
- logged: v0.1.0 · 2026-10-04

A developer's tool, not a test: `cargo run -p formai-core --example catalog -- ../catalog/fixtures/apps.json` from `hub/` prints, for each product and channel, what this computer would be offered. It is how the core is exercised with no window. Exit code 2 for no argument, 1 for an unreadable or refused file.
