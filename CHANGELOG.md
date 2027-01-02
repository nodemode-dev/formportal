# Changelog

FormPortal's own release notes. Each Form app publishes its own; FormPortal shows them under Details.

## v0.93.0 · 2027-01-02

### Added

- Android: FormPortal updates itself. When a newer FormPortal is out it says so at the start, and **Install FormPortal** in the notification, in Updates or in Preferences downloads it, checks it and hands it to Android, which asks you to confirm. FormPortal closes to finish; open it again from your apps. **Update all apps** offers it first, as on a computer (#82).

### Fixed

- Android: FormCut installs and updates from FormPortal. Before, every try stopped with `INSTALL_FAILED_INVALID_APK` (#82).
- Android: FormPortal sees the FormCut that is on your device, also when you installed it from GitHub, and can open and remove it. Before, it was listed as an app to install (#82).

To get this version, install FormPortal's APK by hand once more. From then on FormPortal offers its own updates.

## v0.92.0 · 2027-01-01

### Fixed

- Linux: a FormPortal installed from the `.deb` or the `.rpm` updates itself. **Install and restart** downloads the same kind of package, asks for your password and starts the new version. Before, every update stopped with "invalid updater binary format", because the release offered Linux only the AppImage (#80). A FormPortal installed from an earlier `.deb` or `.rpm` gets this update with the same button; there is nothing to uninstall.
- After an update that did not work, the button stays, so you can try again without checking first.

### Changed

- FormPortal says beforehand that your computer will ask for your password, shows how far the download is, and says when to look for the password window. A second click while it works starts nothing twice.
- When the package cannot be installed, the message gives the reason and the one command that installs the downloaded, checked file. Closing the password window changes nothing.
- On Debian, Ubuntu, Linux Mint and their relatives the update goes through `apt-get`, which fetches anything new the package needs, waits up to two minutes for another install to finish, and never removes a package to make room.
- FormPortal offers **Install and restart** only when the release has a file for the way your copy was installed, and the download page otherwise.

## v0.91.2 · 2026-12-31

### Fixed

- macOS: an install or update no longer stops with "attach failed - Resource busy". When the Mac still has the app's disk image open from an earlier try, FormPortal lets go of it and carries on by itself. Before, every further try failed until the image was ejected by hand or the Mac was restarted.
- macOS: an install that stops halfway no longer leaves its disk image open behind it, and a disk image that cannot be opened at once is tried again before FormPortal gives up.
- macOS: the install script that `org-package` makes does the same.

## v0.91.1 · 2026-12-31

### Fixed

- Every app's page has a picture of the app. FormAnything, FormAvatar, FormDeck, FormDepth, FormLingo, FormMark and FormSocial had only their icon there.
- FormBench's page shows FormBench as it is today, in dark and light, and its text says what it does now. Its picture was from the time it was called FormRanker.
- New pictures for form.ext, FormNET, FormSlot, FormSubstrate and FormWAV, whose windows have changed since.

## v0.91.0 · 2026-12-30

### Added

- Benchmarks, in the side bar: every Form app with its FormBench scores, Parity and Beyond, its ranks among the open apps and the product it is compared with. Sort by any column, search by app or product.
- A Benchmark tab on every app's page: the scores, the rivals, and the last two graded versions before this one. A version graded under older rules says so. With FormBench installed, Test it in FormBench opens it.
- `formportal-cli benchmarks` and the MCP tool `benchmarks` give agents and scripts the same scores.

### Changed

- FormPortal reads one public file from formai.tools when you open Benchmarks or a Benchmark tab, at most once in six hours. Nothing about you or your apps is sent, and a copy is built in for working offline.
- The three demos have Benchmarks too. They ask formai.tools nothing.

## v0.90.0 · 2026-12-25

### Changed

- Windows: installing or updating an app never closes the copy you have open. Update says the app is still running and updates it when you close it; a first install, or another version, asks you to close the app first, and automatic updates wait for it. Before, the app's own setup program closed it without asking, unsaved work included. On macOS and Linux an open app keeps running while it is updated, as before.
- `mirror` and `org-package` take only an https address, also on an internal network, and say so before they write anything. Before, a mirror with an http address was made and signed, and then no computer accepted it.
- Files keeps versions, and goes back to one, only for projects inside the folders you listed.

### Fixed

- Check and repair, updates and Remove delete only what FormPortal itself installed. Before, your own folders could be deleted when they were inside the folder you chose for apps. On a Mac with apps installed before 0.58.0, Check and repair no longer lists the installed apps as leftovers.
- Installing a version again, or repairing it, keeps the old copy until the new one is in place, for apps and extensions. Before, one file in use could leave an app that no longer opened. An earlier version that cannot be deleted no longer stops updates, and an app that cannot be moved to another drive stays where it was.
- Removing an app, or going back to its earlier version, while its update downloads now stays that way. Before, the finished download put the app or the newer version back.
- Opening or searching Files while a project is being saved no longer keeps a cut-short version of it. A version is kept once the file has not changed for two seconds.
- The window stays usable while you remove an app, go back, open an app's page or use Files. Before, it stood still until the work was done.
- macOS: an app whose disk image was still in use after an install can be installed again. Before, it failed until the Mac was restarted.
- Android: your preferences and the language are kept when you close FormPortal.
- Linux: a terminal or a file window left in an app's folder no longer stops Remove or moving your apps.
- Updates found on GitHub always show their size and progress. Before, some showed 0 MB and a bar that did not move.
- Disconnect takes the whole entry out of Codex and Grok. Before, a part of it could stay behind and show a server that did not start.
- An update you put off and then installed by hand no longer makes the version after it install itself.
- A preference that cannot be saved goes back to what it was, and the message says why.

## v0.89.3 · 2026-12-25

### Fixed

- The Discord icon in the sidebar opens the FormAI server again. The invite behind it had expired, so Discord said to try a different link. The new one does not expire. The three demos have it too.

## v0.89.2 · 2026-12-24

### Fixed

- Updates no longer fail now and then with "does not match the catalogue" or "No such file or directory (os error 2)", only to work when tried again. The automatic updates and Update all (or Update on one app) could download the same app at the same time into the same file and spoil it for each other. Each app is now downloaded once, and whichever comes second uses that install.
- When a download is cut off, the server does not answer, or a file or the catalogue does not check out, FormPortal tries again up to three times, three seconds apart, before it says anything. A message now means it kept failing. A download that stops moving is picked up again where it was, instead of waiting for ever.
- Linux: FormCut installs and updates again after FormPortal has updated itself. Until FormPortal was closed and opened by hand, it said "dpkg-deb could not unpack the deb package ... version `XZ_5.4' not found". Apps opened from FormPortal in that state no longer get its older libraries either.
- Update all no longer downloads an app a second time when the automatic updates finished it a moment before.

## v0.89.1 · 2026-12-23

### Fixed

- Right-clicking the window no longer opens the browser's menu (Back, Refresh, Save as, Print). Text fields keep Cut, Copy and Paste. The demos inside FormPortal and the small window shown while it starts follow the same rule.

## v0.89.0 · 2026-12-21

### Added

- The Form family's 26 themes, from FORM-DARK to Cocoa, six of them light. Pick one in Preferences, Interface, Appearance or in the View menu. Match the system, Dark, Light and AMOLED Black are still there, and FormPortal still starts in Dark.
- Check the MCP server, on an app's page beside its agent options: FormPortal starts the app's server, asks it for its tools and tells you its name, version and how many tools it has, or what is wrong and what to do. `formportal-cli mcp-check` does the same for one app or for all of them.
- FormPortal starts its own MCP server with `run mcp`, the same words every Form app uses. The older `mcp` still works, and `run mcp --check` prints the version and the number of tools.
- The menus work from the keyboard: Alt or F10 reaches the menu bar, Alt with a menu's first letter opens it, and the arrows, Home, End, Enter, Escape and typed letters work inside.

### Changed

- Agents can use the MCP server of apps whose installed release does not say which program to start: FormPortal takes the missing line from its signed catalogue. When there is no line at all, the message names the newer release to update to, if there is one.
- A long menu stays inside a small window, scrolls, and shows when there is more below.
- Where the system has no keychain, the keys you save are now encrypted in FormPortal's own file. Keys saved there before are encrypted the first time they are read.

### Fixed

- Linux: an agent that started the MCP server of an app installed as an AppImage could get the app's window instead. FormPortal now starts the server program inside the AppImage. On a system that cannot mount AppImages (no FUSE) it works as before.

## v0.88.0 · 2026-12-19

### Added

- Latest updates, at the top of Updates: a square for every day since the launch on 5 November, coloured from blue to gold as more Form apps were released or updated that day. Hover or arrow to a day to see each release by name, in the app's own colour. It starts with all 533 releases so far and adds new ones as they come.
- Versions now lists every release of an app. FormPortal installs the five newest, as before; each older one shows its date and a Release page link to it on GitHub, only where GitHub has that page, and Older versions on GitHub opens the full list.

### Changed

- Updates lists the apps A to Z, with form.ext at the bottom, and no longer moves an app to the top when an update arrives.
- Apps is now one section per kind of app. Instead of Adobe is gone and its apps sit in their own sections; FormDAM and FormRef are in the new Media Apps, FormLingo in the new Language Apps, and form.ext in Extensions at the bottom.

## v0.87.0 · 2026-12-19

### Added

- Star the apps you use, a new tile in Buffering..., first of the three tiles, followed by Leave a Review and then Request a new Form App. It opens a list of the Form apps that are out; pick one and its GitHub repository opens in your browser, where you can give it a star.

### Changed

- Buffering... shows when each app opens, not only the day: FormBench at 11:59 PM EST on Monday, December 21, and FormField.io at 11:59 PM EST on Wednesday, December 23. Both had been due on December 17 and showed "Being prepared". Times appear in your own time zone, and each card's title stays on one line at any window size.
- Leave a Review has a review icon; the star now marks Star the apps you use.

### Fixed

- The "Sun, Dec 13" card no longer stays at the bottom of Buffering.... It came from the formai.tools schedule after that day had passed; FormPortal now leaves out any day from the website that is already over.

## v0.86.1 · 2026-12-18

### Fixed

- Updating or installing FormDeck works again. In 0.86.0 it stopped at "Unpack into a staging folder" with "form-app.json describes formslide 0.51.0, not formdeck 0.51.0", because FormDeck's releases so far still call it by its old name inside. FormPortal now treats the old name and the new one as the same app, so every published FormDeck release installs.

## v0.86.0 · 2026-12-18

### Fixed

- FormDeck opens on Windows. After FormDeck 0.51.0 was installed, Open said "anything to open in ...\apps\formslide\stable\0.51.0 is not installed", because FormPortal did not look inside the FormDeck folder its Windows download unpacks to. It does now, and it also knows an app's program by the name the app's release gives it.

### Changed

- FormDeck is called `formdeck` everywhere in FormPortal, its own name, instead of the old `formslide`. A FormDeck already installed moves over by itself the first time this FormPortal starts: its folder becomes `apps\formdeck`, and its update settings, "update later" choice and shortcut follow. If FormDeck is open at that moment, its folder moves at a later start. `formslide` still works on the command line.

## v0.85.1 · 2026-12-17

### Fixed

- Android: the Form apps now show. FormPortal for Android started with an empty list, because one of the things it asks for at start (the updates held until an app closes) had no answer on Android, and that stopped the catalogue from loading. That question now has an answer on Android, and a missing answer to it no longer stops the start on any platform.
- Android: Extensions, Files, Fonts, Learn and Stock & templates are no longer offered, since they work with apps and folders on a computer. They stay on macOS, Windows and Linux.
- The interface's development tools move to Vite 8.3.8, so the dependency check reports no known vulnerabilities again. Vite is not part of the app.

## v0.85.0 · 2026-12-15

### Added

- FormPortal for Android, on Android 14 or newer with 64-bit Arm: tablets, Samsung DeX, Chromebooks and phones. It lists the Form family from the same signed catalogue, installs each app's Android build, updates it when a newer version is out, opens it and removes it. Each file's SHA-256 is checked before Android's own installer takes it, and each install ends on Android's confirm screen. The first time, FormPortal walks you through Android's "Install unknown apps" setting, which Android asks for once.
- On Linux and Windows, FormPortal draws one titlebar with its menus inside: File, Edit, View, Go, Window and Help at the left, the title in the middle, and minimise, maximise and close at the right. Drag it by any empty space, double-click it to maximise, and resize from any edge.
  - **Linux:** Preferences, Interface, Use the desktop's titlebar gives the window your desktop's own titlebar, with the menus in a row under it.
  - **macOS:** the same menus are in the menu bar at the top of the screen, and none is drawn inside the window.
- Your own language model for FormPortal's assistant, in Preferences, Keys, Language model. It is off until you turn it on, and it only reads. Choose OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama or LM Studio, or add your own OpenAI-compatible provider; List models fills in what the provider offers. Keys stay in the system keychain and go only to the provider you chose.
- Ask your agent lists OpenCode and Ollama beside the agents it knew, and a Not found list with the line that installs each missing one.

### Changed

- When an agent's formportal entry starts another copy of FormPortal, FormPortal points it at the copy you are running and tells you in Preferences, Apps and in Notifications. Before, it showed "Connected to another copy" and left the agent talking to the old copy.
- Grok is named Grok Build everywhere, as xAI names its coding agent.
- The three browser demos are rebuilt.

### Fixed

- `formportal app-mcp` finds an app in the apps folder you chose, or in an app's own folder, when FormPortal's record of it went stale. When it still cannot start the app's server it says why: the app is not installed, it has no server, or its release names no program to start.
- On KDE and other Linux desktops, FormPortal no longer shows the desktop's titlebar above its own bar.

## v0.84.1 · 2026-12-14

### Fixed

- Buffering... no longer shows a "Dec 13" card with one sealed "?" tile after FormAnything came out. FormAnything is in the Finale beside FormLingo and FormMark, and the sealed card is gone, in the window, the command line and the three browser demos.

## v0.84.0 · 2026-12-14

### Added

- FormMark is in the family: the icon and font studio, with its page and icons, in Design. It is in the Finale of 13 December beside FormLingo, so its tile shows FormMark until it is live and opens then.

### Changed

- The three browser demos are rebuilt for FormMark.

## v0.83.0 · 2026-12-14

### Added

- FormAnything is in the family: the app studio that makes, checks and submits a new Form app, with its page and icons. It is the sealed app of the Finale of 13 December, so its tile opens once it is live.

### Changed

- An app's colour may be the Form spectrum, FormPortal's own accent, and FormAnything's is: its name and its progress bars are drawn in the gradient. Every other app looks as before.
- The three browser demos are rebuilt for FormAnything.

## v0.82.0 · 2026-12-14

### Added

- FormLingo is in the family: local first language learning and translation, instead of Duolingo and Google Translate, with its page, icons and yellow green colour, under Tools. It opens in the Finale of 13 December at 11:59 PM Eastern.

### Changed

- The Finale names FormMark, the icon and font design studio, in FormSplat's place. FormSplat is scrapped.
- The three browser demos are rebuilt, so they show FormLingo, the new Finale and the current interface.

## v0.81.0 · 2026-12-13

### Changed

- Update all offers to update FormPortal first when a newer FormPortal exists, because FormPortal installs and updates every app and each version brings its own fixes to that.
  - **Install:** FormPortal updates itself, restarts and then updates the apps.
  - **Dismiss:** the apps update with the FormPortal you have, and it doesn't ask again for that version until FormPortal restarts.
  - **Download page instead:** where FormPortal can only open its download page, it opens the page and updates the apps.
- Automatic updates are unchanged.

## v0.80.2 · 2026-12-13

### Fixed

- A long updates notice in Notifications no longer covers the heading or hides the kinds. The whole panel used to scroll, so the kinds (All, Updates, Installs and the rest) scrolled out of view, and each row's old version and arrow showed over "Notifications". Now only the list scrolls, under a heading and kinds that stay in place.

## v0.80.1 · 2026-12-11

### Fixed

- FormPortal's own catalogue page said it serves 39 MCP tools, one fewer than the server has listed since 0.64.0. It now names no number, so it cannot fall behind again: `./formportal mcp` lists every tool in `tools/list`, and the README's count is written from it by `./formportal agents sync`.

## v0.80.0 · 2026-12-11

### New

- Grok (xAI's Grok Build) is the fifth agent beside Claude Code, Codex, Cursor and Antigravity: Preferences, FormPortal in your agent and every app's AI tools tab connect it (in `~/.grok/config.toml`), Ask your agent can ask it, and `./formportal agents install grok` sets it up.
- The Form spectrum, the gradient of the FormAI mark, is FormPortal's new default accent for new users: a soft tint on buttons, pressed choices and the active Preferences tab, and the full gradient on small marks such as switches and dots. It is also a choice beside the colour picker (in place of Reset). FormPortal keeps its four looks: Match the system, Dark, Light and AMOLED Black.
- Interface size in Preferences, Interface: 75, 90, 100, 110, 125 or 150%, or any size from 50 to 200%. Ctrl or Cmd with +, - and 0 change it anywhere, and on macOS the View menu has Zoom In, Zoom Out and Actual Size. The window applies the size before it shows.
- Linux: the AppImage adds FormPortal to your applications menu, with its icons, the first time it starts, says so once with a Remove button, and Preferences, General can turn it off at any time.
- Linux: an app FormPortal installs as an AppImage gets its applications-menu entry and icons, kept pointing at the installed version after updates and going back, and taken out when the app is removed.
- About shows FormPortal's version.

### Changed

- Text on the accent colour is black or white, whichever reads better, so an orange or yellow accent now has black text. A saved accent colour, and your chosen look, stay exactly as they were; only the default for new users changed, and you can switch at any time.
- The app pages of FormTools, FormRig, FormFabric, FormCraft, FormBlocks, FormAvatar, FormSocial and FormNET give the new ports those apps moved to so that no two Form apps use the same one: FormTools 5360, 5361 and 8360, FormRig 5370 and 8370, FormFabric 5380 and 8380, FormCraft 5400, 5401 and 8400, FormBlocks 5410, 5411 and 8410, FormAvatar 8420, FormSocial 8790, and FormNET's development client 5186. FormPortal's own ports do not change.

### Fixed

- Linux AppImage no longer crashes at start on Wayland desktops; it uses the system's Wayland libraries when present; FORMPORTAL_BUNDLED_WAYLAND=1 keeps the AppImage's own copies; deb, rpm and Flatpak are not affected.
- Windows: Ask your agent no longer puts your question on the command line where the command interpreter could change or act on it. Claude Code and Codex read it on standard input and Grok from a private file, Claude Code's settings come from private files, an agent installed with npm starts as its node script, and any other .cmd starts only with words the command interpreter passes unchanged.
- Ask your agent's "Asking" and "It could not answer" lines are translated in Spanish, and so is the sentence on each app's AI tools tab.

## v0.79.1 · 2026-12-10

### Changed

- The release dates follow the website's again, each opening at 11:59 PM Eastern: FormAvatar, FormDepth and FormSocial on 9 December, FormSplat and FormLingo on 13 December, and FormBench and FormField.io on 17 December.

## v0.79.0 · 2026-12-09

### New

- Three apps join the family: FormAvatar (2.5D characters rigged, animated and given a voice), FormDepth (depth maps, masks and 3D from pictures and video) and FormSocial (social posts for your own accounts). Each has its page, its dark and light icon and its colour, and installs from FormPortal once its first release is out. Home counts 45 of the family's 49.

### Changed

- The release dates follow the website's: FormAvatar, FormDepth and FormSocial on 9 December, and FormBench, FormSplat and FormField.io on 17 December.

## v0.78.1 · 2026-12-09

### Fixed

- Linux: installing an app shipped as a .deb (such as FormCut) from FormPortal's AppImage could stop with "dpkg-deb could not unpack the deb package ... liblzma.so.5: version 'XZ_5.4' not found", seen on Arch. The unpacking tools now use the system's own libraries, not the ones packed in FormPortal's AppImage.
- Linux: a .deb now unpacks through bsdtar when dpkg-deb is missing or fails, so Arch and other systems without dpkg can install it.

## v0.78.0 · 2026-12-08

### Added

- The first time FormPortal opens, it asks where to keep your Form apps: choose a folder, or paste a path (D:\Form apps on Windows, /Volumes/Drive/Form apps on a Mac, /media/you/Drive/Form apps on Linux). Use the default folder keeps today's place.
- Preferences, Catalogue: the apps folder also takes a pasted path, and Where things go sets the folder for projects and files, extensions and plugins, stock media and fonts, each on any drive.
- Each app's Versions tab: Where it goes moves that one app to a folder of its own.
- Preferences, Apps: Graphics. Automatic picks Compatibility for older graphics cards (such as a Radeon HD 7670 or a GeForce GT 730) on Windows and Linux, so the apps FormPortal opens, and FormPortal itself after a restart, stay off Vulkan and the newest OpenGL paths those cards lack. Standard and Software can be chosen too.
- Linux: Flatpak is a package choice. FormPortal installs an app's Flatpak into your own Flatpak installation, goes back a version and removes it, and runs inside a Flatpak itself.

### Changed

- An app's download now waits next to the app's folder instead of in FormPortal's own folder on the system drive.

## v0.77.0 · 2026-12-08

### Added

- Preferences, Catalogue, This computer: "Apps go in" now shows the real folder, and Change folder... picks another one, on any drive. The apps already installed move with it, and later installs and updates go there too. Use the default folder moves them back. Close the apps first; FormPortal says which one is still open.
- On Windows, if FormPortal itself is installed outside your user folder and Program Files (on another drive, say), and no app is installed yet, apps go in an Apps folder next to FormPortal.

### Fixed

- On Windows an app's launcher no longer disappears right after FormPortal installs it. The app's own installer made Start menu and desktop shortcuts into a temporary folder that FormPortal then renamed. FormPortal now asks it to make none and keeps its own Start menu entry for each app, under Form apps. The entry follows updates, Go back and a folder move, and is removed with the app.

## v0.76.2 · 2026-12-05

### Fixed

- Every app page shows its screenshot. FormBench's was there but no longer found under its name, and FormREC, FormLedger, FormCite, FormBlocks, FormChem and FormShot had none, so their pages showed the icon instead.

### Changed

- FormShot has its final icon.

## v0.76.1 · 2026-12-05

### Fixed

- FormChem and FormShot say which app each stands in for: FormChem is in place of ChemDraw and FormShot of KeyShot, on Apps, Home and their own pages. They showed no such line before.

## v0.76.0 · 2026-12-05

### Added

- FormBlocks (brick building on the open LDraw parts library), FormChem (structure drawing for molecules and reactions) and FormShot (3D product rendering) are in FormPortal, with their own icons, colours and pages. Each shows on Apps and Home as soon as its release is in the catalogue.
- Apps: FormBlocks and FormShot are under 3D Editor Apps, FormChem under Design Editor Apps.
- Home: The Form family counts 49 apps. Each app not released yet, including those not announced, shows as a "?" in the family's row of icons, and a "+" at the end of the row opens Request a new Form App, as the tile at the foot of Home does.
- For the owners: `./formportal family add` brings a new app in from the website (its entry, page, icons, colour and category) in one step, and `./formportal family size` sets how many apps the family counts.

### Changed

- Buffering... follows the schedule of 5 December: today is FormBlocks, FormChem and FormShot; 9 December is FormBench and two more apps; 13 December shows one more app beside the sealed day.

## v0.75.0 · 2026-12-01

The first published release since v0.73.2. It holds everything listed under v0.74.1 and v0.74.0 below, which were not published on their own.

## v0.74.1 · 2026-12-01

### Changed

- formai.tools is now the Form apps' website. Every link FormPortal opens (Official Site, Leave a Review, Every release, supporter codes, form.ext's page) goes to the same page on formai.tools. formai.studio is a full mirror of it, and its links still open.
- The catalogue is read from dl.formai.tools. If dl.formai.tools cannot be reached, FormPortal reads the same catalogue from dl.formai.studio. Apps install from either address, as the signed catalogue names them.
- FormPortal's own updates are looked for on dl.formai.tools first, then on dl.formai.studio. Copies of FormPortal already installed keep using dl.formai.studio, which stays.
- What is on the way and the supporter check ask formai.tools, and ask formai.studio only when formai.tools cannot be reached.

### Fixed

- Make one on the Extensions page opens form.ext's page on the website. Before, FormPortal refused to open it.

## v0.74.0 · 2026-12-01

### Added

- FormLedger (books for a small company) and FormCite (a reference library that cites into the app you write in) are in FormPortal, with their own icons and pages, and FormREC is listed as available. Each shows on Apps and Home as soon as its release is in the catalogue.
- Home's upcoming apps section is now called Buffering... and follows the new dates. 1 December is FormREC, FormLedger and FormCite. 5 December is FormBench and two more apps, and 9 December is three more. 13 December shows 1 app, still sealed. With a supporter code the names show: FormBench, FormBlocks and FormShot on 5 December; FormSocial, FormSplat and FormField.io on 9 December.
- Leave a Review, a tile beside Request a new Form App, opens the formai.studio reviews page in your browser.
- Help is in the top bar, between Notifications and Preferences, and GitHub joins the links at the foot of the side panel.
- Preferences, About has Third-party notices: the licence text of every component that ships inside FormPortal, shown when you open the section.

### Changed

- The cards in Buffering... are all the same height, Request a new Form App and Leave a Review included. They are taller while supporter names are shown, so that three names fit in every card.

### Fixed

- Apps puts every newer app in the section that matches what it does, instead of under Tooling & Utilities. FormCraft is under Image Editor Apps; FormLedger and FormCite under Document Editor Apps; FormPromo and FormREC under Video Editor Apps; FormRig under 3D Editor Apps; FormNET under Code Editor Apps; FormSlot under Agentic Apps. FormDAM, FormTools, FormTray and FormBench stay under Tooling & Utilities.
- Every app has its own colour in the window again. FormPromo, FormNET, FormCAD, FormCraft, FormFabric, FormMorpheus, FormRig, FormSlot, FormTools, FormSubstrate, FormPublisher and FormREC showed in a plain cream or grey in their name, version pill, cards and dock tile; they now take their colours, and every app uses the same colour as on formai.studio. The three demos inside FormPortal show the colours too.
- A newer release on an app's GitHub page is offered only when its checksums are signed by the catalogue's key or by a key the catalogue lists for that app. Otherwise the app's page lists it under "Newer on GitHub" with the reason, and it is not installed.
- When outside agents are set to Ask or Blocked, an agent or the command line can no longer share, publish, add a folder, send a shared folder's changes again, or install, turn on, turn off or remove an extension. It is told to ask you to do it in the window. The window itself is unchanged.
- A public link is made only for a file inside one of your Files folders, and never for a file that a link inside such a folder points to elsewhere.
- Two FormPortal processes installing at the same time (the window and the command line, for example) take turns, so one no longer removes a version the other has just put in place.

## v0.73.2 · 2026-11-26

### Fixed

- On Linux, nothing that FormPortal's AppImage sets for its own window reaches the apps it starts any more. 0.73.1 stopped apps from closing; two settings were still passed on. An app opened from FormPortal now draws its system parts (title bar, file windows) in your desktop's theme and no longer in the AppImage's light or dark Adwaita, and it reads the system's data folders in their usual order.

## v0.73.1 · 2026-11-26

### Fixed

- On Linux, an app installed from a deb or an rpm no longer closes when FormPortal's AppImage starts it. FormPortal's AppImage carries its own copy of the system's window toolkit and tells its own window where to find it; every app it started was told the same, and an app using the system's own copy then closed as soon as it had to draw an icon. FormVis from its rpm closed at once ("it closed right after starting"); others would have closed when a system file window appeared. FormPortal now starts apps, terminals, the file manager, the browser and agent programs without those settings. Apps installed as AppImages were not affected, nor was FormPortal installed from its own deb or rpm.

## v0.73.0 · 2026-11-26

### Added

- On Linux, Preferences, Updates has a Linux package choice: Automatic, AppImage, deb or rpm. It decides which kind of file an install or an update takes when an app offers more than one. An app without the kind you chose takes the next one in the automatic order, and an app that is already installed keeps its file until it is next installed or updated. On the command line it is `preferences --linux-package`.

### Fixed

- On Linux, FormPortal no longer takes whichever file happens to come first in the catalogue. Automatic means the AppImage, then the deb, then the rpm. FormVis was installed from its rpm on every Linux computer, because of how its file names sort; it now installs from its AppImage unless you choose otherwise.
- Repair recognises an installed app's file whatever kind it is.

## v0.72.0 · 2026-11-25

### Added

- FormSlot installs from FormPortal. FormSlot is a command line program with a plugin for coding agents, not an app with a window, and on a Mac its install stopped at "the disk image holds no .app". FormPortal now unpacks a disk image that holds a program instead of an app, and Open starts the program's own guided installer in a terminal window: Terminal on a Mac, a console window on Windows. Linux has no FormSlot file in the catalogue yet.

### Fixed

- On the way no longer names an app that is already out. After the dates of two groups changed places, 28 November still showed FormNET, FormSlot and FormSubstrate, from names FormPortal had kept from an earlier answer by formai.studio. A kept name that belongs to an app that is out is now left off; Check again in Preferences brings the current names.

## v0.71.8 · 2026-11-25

### Fixed

- Home counts FormPortal itself among the Form apps that are out. With 32 apps out it said "31 of 36 out" above a grid of 37 tiles; it now says "32 of 37 out", and the first line of Apps says 32 as well.

## v0.71.7 · 2026-11-25

### Changed

- The schedule built into FormPortal follows the new dates: FormNET, FormSlot and FormSubstrate on 25 November, and FormPromo, FormRig and FormCraft on 28 November. On the way shows the same two dates as before; the three apps counted under each have changed places. An app still appears only once it is in the signed catalogue.

## v0.71.6 · 2026-11-23

### Changed

- Preferences is a third button in the top right corner, after Ask your agent and the notifications bell, with the same gear and the same size. It opens the same Preferences window as before. The Preferences entry is gone from the side panel and from its collapsed rail, which now end with the row of links.

## v0.71.5 · 2026-11-23

### Fixed

- FormPublisher's page shows FormPublisher's preview stage, with a sample site, its routes and the inspector, instead of the app's Home screen.

## v0.71.4 · 2026-11-23

### Fixed

- Apps has its "Instead of Adobe" section back, first, as in 0.70.2. Every other app is under "A tool for every canvas", in its sub-sections: FormCAD under 3D Editor Apps, FormMorpheus under Video Editor Apps, FormPublisher under Web Editor Apps.
- On Apps and Updates the text between an app's name and its buttons starts at the same place in every row and moves toward the middle as the window widens, instead of hugging the name. "Available", "Update to" and "Installing" start at the same place in every row, left aligned. The version pill stays directly left of the first button.
- Dates (a release, each version, the catalogue, the opening days) are shown in your own time zone. A release made on the evening of 22 November in New York no longer reads 23 November.
- An app page no longer says "Opens: Not yet" for a released app; the line appears when the catalogue names the files the app opens.

### Changed

- Every `···` opens the app's side window, the same window an install shows its steps in. With nothing running it shows the installed copy: PASSED, when it was installed, and the install's steps with what FormPortal kept about each ("not kept" where nothing was kept). Below are a card per version (Back to, with its date, size, What changed and Go back or Install) and one card with Update automatically and Remove from this computer. A job started from it shows its steps in the same place. It closes with its cross, Escape or a click outside. The `···` on Extensions and on Fonts open the same window with what they held; no dropdown is left.
- FormPublisher's page has its text, what it does, how it works and a screenshot.

## v0.71.3 · 2026-11-22

### Changed

- Your API keys (Pexels, Pixabay, Freesound, Google Fonts) are set in a new Preferences panel, Keys. It shows for each key what it is for, whether one is kept, its last four characters and where it is kept, with Save, Remove and Get a free key. Stock & templates and Fonts no longer hold key fields: a source chip that needs a key reads "add a key" and opens the panel, and Fonts has one button to it.
- FormPortal asks the system keychain only when you save or remove a key or use a feature that needs it, and then once a session. Opening FormPortal, any page or Preferences reads a small index of which keys are kept, never a key.
- Where a computer has no keychain FormPortal can use, a key, or the GitHub sign-in, is kept in a file in FormPortal's folder that only you can read, and the panel says so; it moves to the keychain the first time it is used once one is there. Before, such a key was refused.
- Profile shows who is connected to GitHub without asking the keychain or GitHub; the sign-in is read when sharing or the fork needs it. The outside-agents seal is read from the keychain once per run instead of on every check.

### Known issues

- A key or GitHub sign-in saved by 0.71.0 to 0.71.2 shows as not kept until you save it again (or connect again) in this version, because FormPortal no longer searches the keychain at start to find it.

## v0.71.2 · 2026-11-22

### Improved

- The three browser demos (Install and files, Updates and trust, Fonts and stock) show the 0.71 interface, with FormSubstrate and FormPublisher under their new names and icons. The Files inspector works on the demo's own files. Nothing in a demo asks the outside world: a stock search, the web font sources, the templates list, the extension registry and Connect to GitHub show their screens and say the demo does not connect, and On the way shows the built-in schedule.
- Stock & templates shows its page in one piece once its sources are read, so nothing below them moves when they arrive.

## v0.71.1 · 2026-11-22

### Changed

- FormPortal asks formai.studio nothing about what is on the way unless you turn on Preferences, General, Ask formai.studio what is on the way. It is off by default, also when you update from an earlier FormPortal. Off, On the way shows the schedule FormPortal was built with, or the last answer it kept. On, FormPortal asks once each time it starts and never again in that run; turning the switch on asks once then. Showing Home or coming back to the window no longer asks anything.
- FormPortal knows the launch is complete from the signed catalogue it already reads: every app of the built-in schedule is out, the sealed day has passed and a new app is in the catalogue. The section then becomes Request (or New app on the horizon) an hour later, as before, without asking formai.studio.
- A kept supporter code is checked again at start only when Ask formai.studio what is on the way is on. Off, the kept answer is shown for 7 days after the last check (or until the code's end date, if sooner); after that Profile says so, and Check again asks formai.studio once.
- `apps` on the command line and in the MCP server asks formai.studio only when given `--ask-site` (`ask_site`). `preferences` reads and sets `ask_site`.
- Connect to GitHub appears in Preferences, Profile: this build carries FormPortal's GitHub app id. Nothing is sent to GitHub until you press Connect to GitHub.
- SubForm is now FormSubstrate (installed as Substrate), the family's code and text editor in place of VS Code, listed under Code Editor Apps; its id is `formsubstrate`.
- FormPublisher stands in for Wix and Squarespace, is licensed GPL-3.0-only and has its own green. FormCAD stands in for AutoCAD, SolidWorks and Rhino, and FormMorpheus's line reads "Animation studio: draw frame by frame, keyframe or perform live on a timeline."

## v0.71.0 · 2026-11-21

### New

- Stock & templates searches Pexels, Pixabay, Openverse, Freesound and ccMixter for images, video and audio. Pexels, Pixabay and Freesound need your own free API key, pasted under Your sources; Openverse and ccMixter need none. Results fill a steady grid, and each opens in a viewer with its licence, its credit line and Save. Saved items go to your Library with a text file beside each holding the title, author, source, page and licence. Non-commercial (NC) and no-derivatives (ND) items are shown with that limit in plain words. From Freesound, Save keeps the high-quality preview MP3, because the original file needs a sign-in its API keys cannot give.
- Templates and demos for every public Form app, one section per app, from the public repository nodemode-dev/formai-templates on GitHub. Nothing is fetched until you choose Get the list; each file is downloaded only when you choose Download (or Download all for an app), kept only if its SHA-256 matches the list, and saved in a Templates folder that Files also shows. Show in folder, and Open in the app when it is installed.
- Fonts can come from Fontsource, with no account, and from Google Fonts, with your own API key. Nothing is asked of either until you press Browse Fontsource or Browse Google Fonts on the Fonts page. Preview a family in its own face with your own sample line, see its licence, and install it; a family is installed only when its source states OFL-1.1, Apache-2.0 or MIT, and the licence is saved beside the files.
- API keys you give FormPortal are kept in the system keychain, never in a file, never logged, and sent only to the service they belong to.
- An install or a going back shows a card under the app's row that ticks each check as the engine really does it: the catalogue's signature again, the file for this computer, the address, the download, the SHA-256, unpacking, and moving into place (or, going back, finding the kept version, swapping it and holding automatic updates). All the numbers shows the file, sizes, addresses, both SHA-256 values, where it was installed and how long it took. A finished card stays until you close it.
- Files: a project's name opens an inspector with its path, preview, size, kind, versions kept, the last kept SHA-256 and the SHA-256 of the file as it is now, saying whether they match. A text project shows its lines and words and its first lines. Download copies the project into your Downloads folder under a free name (a folder project as a zip), with Show in folder; Keep as a new version keeps one at once.
- On the way can show a sealed day: its date and a seal, nothing else. A supporter's tiles show each app's icon, name and what it stands in for ("Instead of ...", or "A FormAI original"). Date to come appears only for apps the schedule lists without a date. The last tile is always Request a new Form App, which opens a prefilled GitHub discussion in your browser; FormPortal sends nothing itself. After the launch the section is titled Request, or New app on the horizon while a new app is announced.
- The sidebar has the social links under Preferences: formai.studio, YouTube, r/FormAI, Reddit, Discord, Instagram, Threads, TikTok and X, with Help last. In the folded rail they turn one at a time like a wheel.
- Profile can set up your own fork of form.ext-registry on GitHub, after you connect GitHub and approve the public_repo permission, with the steps to submit an extension.

### Improved

- Every app row on Updates and Apps is one line high. The installed version sits in a pill in the app's own colour, reading "installed v0.30.0 | 142 MB" with the download size, right beside the buttons; the whole tagline is in the line's tooltip, and the description uses the row's whole width. While an app installs or updates, its row keeps its buttons (disabled) and nothing in it moves.
- On the way's tiles are as tall as their own content.
- What changed opens in place under the row, set as headings, lists and paragraphs, without moving the rows above.
- Notices show five lines at most and scroll beyond that, lay out one app per line with its versions, keep long values such as a SHA-256 on one line, and leave by themselves after 5 seconds unless the pointer or the keyboard is on them. Updates are never red: only a failure is, and each failed update is its own notice.
- The "..." menu is a small panel in FormPortal's own look, with the keyboard able to move through it.
- The Your apps list in the sidebar scrolls smoothly with a trackpad or a drag and no longer jumps back or shows a blank band. Sidebar tooltips wait until the pointer rests on an icon for a moment.
- Every app page reads its own text and has a How it works section; form.ext and FormFabric have their screenshots. The size of an app is named as the download size.
- The page fills the window at any width, with the same margin on both sides.

### Changed

- The Apps page is one section, A tool for every canvas, in ten categories.
- Preferences, Account is now Profile, and its GitHub part is Connect to GitHub, with a plain statement of what is asked, what is kept and where it goes before you connect. Disconnect says how to withdraw FormPortal's access on github.com too. Version and Check & repair moved to General.
- The tutorial Try a beta beside stable is greyed until a Form app has a beta.
- The sidebar's title block is tighter, and its icons take the accent colour.
- README and SECURITY list every host FormPortal itself may contact, and what goes to each.
- FormPortal asks formai.studio what is on the way once at start, and again only when you show Home and the last answer is 15 minutes old or more. It no longer asks every 15 minutes in the background.
- FormPublisher is in the app list with its own icon, and FormREC is written as the website writes it.
- Each app's "Instead of" line follows what its repository says today: FormTools (QuickLook, HandBrake and Permute), FormWeb (Figma, Framer and Webflow), FormDesign (InDesign and Affinity), FormDAM (Apple Photos and Adobe Bridge), FormDeck (PowerPoint, Keynote and Google Slides), FormSurface (Substance 3D Painter) and FormSculpt (Nomad Sculpt and ZBrush).

### Fixed

- A file the download server does not have yet is reported as that ("The download server does not have [file] yet"), not as a file that does not match the catalogue. Nothing is written or installed in either case.

### Known issues

- The stock sources, Fontsource, Google Fonts, the templates download and GitHub's connect and fork were built to each service's documentation and have not yet been tried against the live services. The keychain has not yet been tried on a real system either.
- A fork that GitHub had to name differently (for example form.ext-registry-1) is shown, but its address does not open from FormPortal.
- The website's `/api/upcoming` answered with an error when version 0.71.0 of the site was first deployed on 21 November, and a site fix (0.71.1) is on its way. Until it is live, FormPortal shows its built-in schedule under On the way, and the supporter view cannot be checked against the live site.
- In a small window, a notice can cover the bottom of the install card.
- The Spanish has not been read by a native speaker.
- The desktop window was not built for this release on the machine that prepared it, and nothing was run on macOS or Windows, or in WebKit.

## v0.70.2 · 2026-11-20

- `formportal cli extension-install --path` (and the MCP tool `extension_install` with a path) follows the choice for outside agents, as installing, updating, rolling back and removing an app do: under Ask and Blocked it is refused with the same sentences, under Allowed it goes on to the usual package checks. Installing by id from the signed index is unchanged.
- The catalogue's pages for FormWav and FormRef name Antigravity where those apps offer it (FormWav's Settings, Agents, and FormRef's terminal dock), and three sentences for FormFabric, FormSculpt and FormTools have their missing space back.

## v0.70.1 · 2026-11-20

- An extension package that reaches FormPortal from outside its window, by a `formai://extensions?install=` link, by opening a `.formpkg` with FormPortal or from another program, is shown in a dialog with its file and path, and installs only when you press Install. Cancel leaves nothing installed. A file you drop on the window installs at once, as before. The new sentences are in Spanish too.
- The catalogue's pages for other Form apps name Claude Code, Codex, Cursor and Antigravity wherever that app's own README names all four, and the three browser demos are rebuilt with that text.

## v0.70.0 · 2026-11-20

- The two other browser demos, Updates and trust and Fonts, stock and templates, are rebuilt from the current interface: every sentence of FormPortal's that names the agent programs names all four, Claude Code, Codex, Cursor and Antigravity, and they offer the AMOLED Black appearance and FormRec's icon.
- The README's status now says released: FormPortal is built and bundled for macOS, Windows and Linux.

## v0.69.0 · 2026-11-20

- Every sentence that names the agent programs names all four: Claude Code, Codex, Cursor and Antigravity. This covers the line Ask your agent shows when it finds none, FormMCP's line in the app list, and the last line the install scripts print, in English and in Spanish.
- The hub's text follows the rest of the Form family: on macOS it is the system's San Francisco, as in FormVis; on Windows and Linux it is still Inter. Code and version numbers use the family's monospaced fonts. Colours, spacing and layout did not change.
- The browser demo is rebuilt from the current interface, so it names the four agent programs and offers the AMOLED Black appearance.
- The desktop window was not built for this release on the machine that prepared it, and nothing was run on Windows or macOS.

## v0.68.0 · 2026-11-19

- Antigravity, Google's `agy` program, is the fourth agent program FormPortal knows, beside Claude Code, Codex and Cursor.
- "FormPortal in your agent" in Preferences, Apps has a fourth row. Connect adds FormPortal's own MCP server to Antigravity, in the file Antigravity reads its servers from (`.gemini/config/mcp_config.json` in your home folder); Disconnect takes it out. Only FormPortal's entry changes: every other server and setting in that file stays as you wrote it, a copy of the file is kept before any change, and a second Connect or Disconnect with nothing to change writes nothing. A server named formportal that something else set up is left alone, and FormPortal says so.
- An app's AI tools tab lists Antigravity too, and Connect adds the app's own MCP server to it along with the other three.
- Ask your agent offers Antigravity when it is on this computer. Antigravity asks you before it uses a tool it has no rule for, and it cannot ask when FormPortal runs it in the background, so until you have allowed FormPortal's tools inside Antigravity its answer may not have read your apps. FormPortal never turns that question off. If Antigravity finishes without an answer, FormPortal says so instead of showing an empty reply.
- If Antigravity's settings are only in the place earlier versions of it used, FormPortal writes the current place and tells you the older file was seen and left alone.
- FormPortal finds `agy` the way it finds the other programs: on your PATH, in the PATH your shell reports and in the usual install folders. On Windows it also looks in Antigravity's own folder under your local app data. Nobody has yet tried this against a real install of Antigravity, on any system: it was built and checked with a stand-in program.
- When an agent program stops with an error, FormPortal no longer shows a line from the system's `env` tool about passing options as the reason; it shows the program's own last line.
- Cursor's and Antigravity's settings files are now replaced in one step, so a crash in the middle of a write cannot leave half a file.
- On the command line, `--clients` and `ask --client` take `antigravity`, and `./formportal agents install antigravity` adds FormPortal to it from a source folder.
- The desktop window was not built for this release on the machine that prepared it, and nothing was run on Windows or macOS.

## v0.67.0 · 2026-11-19

- FormPortal can add itself to Claude Code, Codex and Cursor. Preferences, Apps has a new group, "FormPortal in your agent", with one row for each program: what state it is in, and one button, Connect or Disconnect. Once connected, the agent can see and manage your Form apps through FormPortal's own MCP server. Before, FormPortal could connect an app's server to an agent but not its own, and that took a script from the source folder.
- A program FormPortal does not find on this computer gets no button; the row says where FormPortal looked. Cursor is looked for as its command and as the installed app.
- The entry is named formportal. If an agent already has a server of that name that something else set up, FormPortal leaves it alone and says so, on Connect and on Disconnect.
- An entry made by an earlier copy of FormPortal, or by `./formportal agents install`, is shown as connected to another copy; Connect points it at the FormPortal that is running, and Disconnect removes it. From an AppImage, the entry points at the AppImage file.
- Connecting changes only FormPortal's entry in the agent's settings file. The rest of Codex's and Cursor's file stays as you wrote it, a copy of the file is kept before any change, and a second Connect or Disconnect with nothing to change writes nothing. Connecting an app's server to Cursor now keeps the rest of that file as you wrote it too; before, its keys were sorted and the file was laid out again.
- On the command line, `connect`, `disconnect` and `app-agents` with no app named are about FormPortal itself; `--clients` narrows them. With an app named they do what they did.
- FormPortal's MCP server cannot add or remove FormPortal in an agent. Only the person can, in the window or on the command line.
- The three browser demos' Preferences say FormPortal 0.67.0. They were not rebuilt and do not show the new group.

## v0.66.0 · 2026-11-19

- A newer FormPortal can be acted on. The notice, Preferences and the Updates page now agree, and each has one button: "Install FormPortal [version] and restart" when this copy can update itself, otherwise "Get FormPortal [version]", which opens the download page. Before, the notice said a version was available, Preferences said FormPortal was up to date, and nothing could be clicked.
- The menu bar's Settings item opens Preferences (macOS).
- Claude Code, Codex and Cursor are found when FormPortal is started from the Dock, the Finder or the Start menu. Before, it looked only where the system's own short program path points, so a program installed by Homebrew, npm or in your home folder was reported as missing. Ask your agent offers Cursor's agent too.
- The side panel keeps its top row, its whole menu and its bottom group with any number of apps installed; only the app list scrolls. With 22 apps the menu had lost Fonts, Stock and templates, Extensions and Learn, and the top row was cut in half.
- The app list in the side panel goes round when scrolled, and fades at an edge that has more.
- Every "..." menu opens whole, inside the window. The menus of the last rows of a list and the menu on an app's page were cut off.
- Preferences shows a gear, not a sun.
- Files rows show Open, Versions and Public link. They were hidden by mistake.
- Going back to the version before says what it did, names the version in the menu ("Go back to 2.1.1"), and the Update automatically switch shows what was set. Before, the switch could stay on and the next settings change could turn automatic updates back on for that app.
- An app's Versions and beta tab lists the versions with date, size and notes, with Install beside each, and shows the version kept to go back to.
- Updates rows show what changed and the download size.
- Remove from this computer asks first.
- An app's page shows where the app is installed and the SHA-256 of what is installed.
- Every app row has a line under its name. FormCel, FormTxt, FormRef, FormTray and FormSculpt had none.
- The README's "Latest release" opens this repository's newest release.

## v0.65.0 · 2026-11-19

- On Windows, Open now starts the app's own program. Before, for 14 of the 23 apps (FormVis, FormLit, FormRef and others) it started the app's helper in a console window and the app never appeared. Apps already installed are fixed without reinstalling.
- FormPortal never opens a console window when it starts an app or looks at running programs.
- A helper left running by the earlier Open, which kept the app from starting, is stopped when you press Open, as long as the app itself is not open.
- If an app closes right after starting, FormPortal says so, with the exit code, instead of showing nothing.
- If FormPortal cannot tell for certain which program opens an app, it says so and names the folder, and starts nothing.
- An app's package can name its program for Windows in form-app.json (`launch.windows`); FormPortal uses it when it is a program inside the app's own folder.
- Installing, updating, rolling back and removing apps through FormPortal's MCP server or command line follow the person's choice for outside agents (Ask, the default; Allowed; Blocked), set only in the window under Preferences, Apps, Outside agents. Under Ask the request is refused and the agent is told to ask the person to do it in the window. The saved choice is sealed, and a choice changed outside FormPortal goes back to Ask. `status` reports it as `outside_agents`.
- An install whose record of files cannot be written now fails with a message instead of being reported as done without the record.
- New theme: AMOLED Black, a true-black theme for OLED screens, in Preferences, Interface, Appearance. The window opens in it with no other theme shown first.
- FormPortal writes agents/manifest.json (its MCP tools and which only read, its skills), kept in step with the server by `./formportal agents sync`; the README's MCP tool count is generated, and documents no longer state how many Form apps load extensions.
- The documents describe the outside-agents choice (README, wiki Agents, the harness skill), AMOLED Black (wiki), and the supported-versions table in SECURITY.md.
- The three browser demos' Preferences say FormPortal 0.65.0.

## v0.64.1 · 2026-11-11

- Asking FormPortal's MCP server for a tool it does not have now says that tools/list names every tool, instead of claiming there are thirty-three (there are forty). A test now holds that message.
- The three browser demos' Preferences say FormPortal 0.64.1.

## v0.64.0 · 2026-11-09

- FormPortal's three demos open inside the app: Installs and files, Updates and trust, and Fonts, stock and templates. Home has a Demos section with a card for each, and Preferences has them under Help.
- A demo shows FormPortal in a prepared state, with sample apps and files, under a bar that says it is a demo. Nothing in it installs, changes or removes your apps, settings or files. Start over resets the demo; End demo returns to where you were.
- Agents can open a demo with the new `demo` tool, and `formai://demo/install`, `formai://demo/updates` and `formai://demo/library` open one from a link.

## v0.63.7 · 2026-11-10

- On a Mac that had apps installed before FormPortal's data folder moved (v0.58.0), Check and repair no longer calls the installed apps leftovers and deletes them, and updating an app no longer deletes the earlier version kept for Go back.
- Removing an extension and turning it on or off now work for FormDeck's and FormPortal's own extensions. Both used to fail with "not installed".
- Going back to the oldest of a file's 20 kept versions restores it. It used to delete that version and fail.
- Sharing a second folder with the same name as one already shared now makes its own private repository. Its files used to go into the first folder's repository, where the people invited to the first folder could read them.
- Publishing a changed file again now removes the earlier copy from your public repository, so Unpublish leaves nothing behind.
- Updates now treats beta.10 as newer than beta.9, as automatic updates already did, so the update is shown, counted and included in Update all.
- Pressing Install every released app or Update all a second time while they run no longer starts a second install of the app already downloading.
- On Windows, apps that come as an NSIS or MSI installer now install into FormPortal's folder when your user folder's name has a space. They used to land in their default folder and could not be opened from FormPortal.
- On Windows, Ask your agent and connecting Claude Code or Codex work when they were installed with npm.
- On Windows, `formportal.bat cli` and `agents` pass on lists with commas, values with `=` and more than eight arguments as typed.
- `./formportal mcp` and `./formportal cli` rebuild when the release schedule changes, so `apps` reports the current dates.
- Learn no longer lists tutorials for apps that are not out yet.
- When turning an extension on or off fails, its switch goes back to where it was.
- Storage lists each project folder, also when two of them have the same name.
- The updates demo's development server uses its own port, so it runs beside the first demo's preview.

## v0.63.6 · 2026-11-10

- On Windows, `formportal.bat mcp`, `cli` and `agents` now pass on the real exit code of what they ran. They used to exit 0 even when the command line, the MCP server or the agents setup failed, so a script or an agent host could not tell.
- FormRec, the recorder for walkthroughs, podcasts, corporate messages and live feeds, is in the catalogue as in development, with its own icon on the dark and the light tile and its own hue. It appears in FormPortal once its first release is in the catalogue, as formcompiler now builds it.

## v0.63.5 · 2026-11-09

- FormPortal installs the build made for your Mac's chip. It used to go by how FormPortal itself was built, so an Intel copy of FormPortal running under Rosetta on Apple silicon installed Intel builds of some apps and Apple silicon builds of others. It now asks the Mac. An Apple silicon Mac takes an Intel build only when an app has no Apple silicon build, and Details says it runs under Rosetta; an Intel Mac is never given an Apple silicon build and the app reads "Not built for this computer yet". Windows follows the same rule; Linux never mixes architectures.

## v0.63.4 · 2026-11-09

- Extensions from form.ext-registry load: this build trusts the registry's index key (`core/registry_keys.txt`), so the signed extension index and block list are read instead of refused with "this build trusts no registry key yet".

## v0.63.3 · 2026-11-09

- form.ext shows its real icon, the tilted puzzle piece, in the family row, Apps, the sidebar and Details, on a dark tile in dark themes and a light tile in light ones. FormPortal had kept an early placeholder, a flat upright piece, and the same dark picture for light themes.

## v0.63.2 · 2026-11-08

- form.ext, the extension studio, is listed as available like the other apps, now that FormCompiler builds and signs it.
- form.ext's licence is shown as GPL-3.0-only, as its repository says; it was listed as Apache-2.0.

## v0.63.1 · 2026-11-07

- Extensions come from form.ext-registry, the one place where Form extensions are reviewed, built and signed. FormPortal reads the registry's signed index and checks it with registry keys only; the app catalogue's keys never verify extensions. Until this build carries the registry's key, the Extensions page says "this build trusts no registry key yet"; while the registry is private it says "the registry is private or unreachable".
- Every extension from the index must carry its publisher's signature; one without it installs only with the developer setting.
- The registry's signed block list: a blocked extension or version cannot be installed, and one already installed is turned off at once, with a notice naming the reason, and stays off while it is blocked.
- Each extension shows Verified and links its source in the registry. Make an extension still opens form.ext.
- FormPortal no longer ships a starter list of extensions, and its browser preview no longer carries extension packages; developers point it at a test index with `?extindex=`.

## v0.63.0 · 2026-11-07

- FormPortal is the hub for extensions in every Form app that loads them: FormVis, FormCut, FormWav, FormPDF, FormDeck, FormLit, form.md, FormEncoder, FormVFX, FormMCP, FormTray, FormSkills and FormPortal. The Extensions page has a filter per app, and an extension's details say which app it goes to and the panels and commands it adds.
- An app picks an install, a switch on or off, or a removal up while it runs: the notice says "{name} {version} is ready in {app}", with Open {app} when the app is installed. An app older than its first extension-aware release still uses the change the next time it starts.
- Extensions made for a newer extension API, and native extensions, are refused with the reason.
- `formai://extensions?product=...` opens the Extensions page for that app (each app's Manage in FormPortal), and `formai://extensions?install=...` installs a package file through the usual checks.
- Make an extension opens form.ext, the new extension studio, or its page on formai.studio. form.ext is listed with the other apps.
- The command line and the MCP tools name the thirteen apps and report live pickup.

## v0.62.4 · 2026-11-07

- Two more browser demos open offline beside the first: `demos/updates` (updates, go back, a beta beside stable, release notes, and a Trust page that runs every check step by step and refuses a tampered catalogue, download or package) and `demos/library` (fonts, stock with credit lines, templates and Learn). The first demo links to both.

## v0.62.3 · 2026-11-07

- The loading bar on the start-up card moves again; the last release left it stopped at the start.

## v0.62.2 · 2026-11-07

- The start-up card matches the other Form apps: the same rounded card, icon and loading bar, held for 2.6 seconds before the window appears whole.

## v0.62.1 · 2026-11-07

- The browser demo opens on real media instead of generated placeholders: four photographs, a golden-hour clip, a piano piece and a PDF of field notes under Files, plus screenshots of Form apps. Open plays the video and the music, shows a PDF's pages and title, and every file's source and licence is listed in `demo/CREDITS.md`. App pages in the demo show each app's icon instead of a window capture, because those captures contain photographs without a verifiable licence.

## v0.62.0 · 2026-11-07

- A browser demo: open `demo/index.html` to run FormPortal offline. Installs check a signed catalogue and each download's SHA-256, updates keep the version they replace, your own files keep versions, and Open shows what is inside what you drop.

## v0.61.0 · 2026-11-06

- Every app shows its own new icon, in dark and light, following your theme.
- Apps go by their true names everywhere: form.md, FormDeck, FormBench, FormMCP, FormSkills and FormAT.
- FormBench's releases are found again: FormPortal now uses the same id for it as the catalogue.
- On the way follows the new release plan: Groups 1 to 7 open from November 10 to November 28.
- FormCompiler is no longer listed as an app. It builds and publishes the Form apps on GitHub and is never installed.

## v0.60.0 · 2026-11-06

- FormPortal opens straight onto your apps. It shows the catalogue it already has the moment the window appears, then checks formai.studio and GitHub for anything newer in the background, instead of waiting on the network every time it starts.
- The start-up check is much quicker when it does run: connections are reused, every request gives up after a few seconds instead of hanging, each app's release files are sized at the same time instead of one by one, and the catalogue is fetched once per start instead of twice.
- The splash screen no longer holds the window back for a fixed 2.6 seconds.
- Fonts is no longer empty: twelve open fonts ship inside FormPortal (Inter, Manrope, DM Sans, Space Grotesk, Bricolage Grotesque, Syne, Fraunces, Lora, Instrument Serif, JetBrains Mono, IBM Plex Mono and Caveat), each shown in its own typeface, and they install without a download.
- Stock & templates is no longer empty: eight public-domain photographs and FormCut's warm colour look ship inside FormPortal, each with its credit line.
- Fonts, Stock & templates and Extensions now connect to the formai.studio store. Whatever the store offers is added to the starter library, and each page says whether the store answered.
- Extensions explains that no Form app has published one yet, instead of showing a blank page, and checks again each time you open it.

## v0.59.0 · 2026-11-06

- Installing works on macOS again. Form apps come as disk images with a licence, and FormPortal now accepts it for you instead of the install being cancelled.
- A new look, the Form family's own: the same window, controls and themes as FormVis, FormDeck, FormLit and FormVFX, with every app in its own colour.
- Home: the whole family at a glance (34 apps, the ones that are out lit, the rest waiting with their dates), your installed apps with Open and Update, one button to install every released app, and the apps still to get.
- Drop a file on FormPortal to find the app that opens it, or open it straight away if that app is installed.
- Every app has its own page with its screenshot (light or dark, following your theme), what it does, what's new, versions and beta, and its AI tools.
- The sidebar collapses to icons with the handle on its edge, and drags wider or narrower; FormPortal remembers it.
- Messages appear at the bottom centre in a clear glass outline: red for anything that went wrong, and in the app's own colour for anything about that app.
- The family is the 34 apps and names from formai.studio: FormDeck, FormSkills, FormMCP, FormAT and the rest. Each app shows one state everywhere: Install, Installing, Open or Update.
- The Included and Beta pages are gone; there is no plan to show. Betas are on each app's page.
- Learn no longer shows an error while the apps' own tutorials are not published yet.

## v0.58.0 · 2026-11-06

- FormPortal's identifier is now `studio.formai.portal`, on formai.studio's domain. On macOS your installs, settings and sign-in move to `~/Library/Application Support/studio.formai.portal` the first time v0.58.0 starts, and a link is left at the old folder so FormTray and formMCP still find them. Nothing is deleted. The login item is renamed the same way.
- Apps, On the way, matches formai.studio: the apps coming on a date, then those with a date to come, as numbers only.
- Supporters can paste the desktop code from formai.studio's thank-you page into Preferences, Account, Supporter, to see the names of the apps on the way. The code stays on your computer; formai.studio is asked only to check it, and Forget removes it.
- Nothing shows before the window is ready, and a first launch with no connection names no app until FormPortal has heard which apps are released.

## v0.57.0 · 2026-11-06

- Every Form app's icon is the new v3 icon, in a dark and a light version, and FormPortal shows the one that matches the theme you choose: in Apps, Home, Files, the app pages and FormPortal's own icon in the sidebar.
- FormPortal's own icon follows your theme too: the starting card, the window and taskbar icon on Windows and Linux, and the Dock icon on macOS while FormPortal runs. The installed app shows the dark icon.
- Apps that are not released yet stay hidden, icons included, as on formai.studio.

## v0.56.0 · 2026-11-06

- FormPortal shows only the Form apps that are released, as formai.studio does: an app appears once it has a published release (or you have it installed), and the rest stay unnamed. Under Apps, On the way shows how many apps open next and when, with a link to support the project on formai.studio.
- Each app's page says what it does and what it runs on, from the same descriptions as its page on formai.studio.
- FormPortal opens like the other Form apps: a small card with the loading bar, then the window appears whole once it is ready.
- The Form family look: dark by default, the family's surfaces, type and orange accent (shared with the other Form apps on this computer, and changeable in Preferences), no scrollbars, and on macOS a slim title row with the window buttons inside it.
- Preferences is rebuilt like the other Form apps': sections in a rail on the left, every section as a card in one scrolling page, and a Done button.
- formai.dev is gone from FormPortal: it is not a Form site. formai.studio is the family's address.

## v0.55.0 · 2026-11-06

- FormPortal offers the newest release each Form app has published on GitHub when it is newer than the catalogue's, so apps released since the catalogue was last signed can be installed and updated: on 2026-11-06 that is FormPDF 0.57.3, formMCP 0.7.8, formskills 0.7.7, FormSlide 0.30.7, FormVFX 0.52.8, Form.md 0.48.0 and FormTray 0.10.2. The release must name the same repository as the signed catalogue, not be withdrawn in formcompiler's list, and list its files' SHA-256 sums, which every download is checked against before anything is unpacked. The catalogue's release stays in Other versions. An organisation's policy can turn this off with `github_releases: false`, and `FORMPORTAL_RELEASES=off` does too.
- Apps marked prelaunch in the catalogue can be installed once they have a release (FormTray, formMCP, FormPDF, formskills).
- When the download store cannot be reached, FormPortal reads formcompiler's signed copy of the catalogue on GitHub before the copy it kept.
- Reopening FormPortal on Included shows Included at once instead of an empty page until it finished loading.
- The update notices, the catalogue line in Preferences and the command line's update link name formai.studio instead of formai.dev.

## v0.54.3 · 2026-11-04

- README in the Form family template (Mackin's #8), merged with main. Nothing in the app changed.

## v0.54.2 · 2026-11-04

- The README is rewritten in the Form family layout, with screenshots of the app library, Home and Files. Nothing in the app changed.

## v0.54.1 · 2026-11-03

- The installers and the app metadata name NodeAgentc, Inc. as the publisher, with the licence (GPL-3.0-only): the bundle sets `publisher`, `copyright`, `license` and `licenseFile`, so the macOS About panel, the Windows file properties and installer, and the Linux packages say the same.
- The built-in app list names FormSlide's real identifier (`ai.nodemode.formdeck`) and its repository (`nodemode-dev/formdeck`); it named a `formslide` repository that does not exist.
- The app icon is the Form family's unified icon on the desktop and in the browser tab. The repo now has a CODEOWNERS file. Nothing else in the app changed.

## v0.54.0 · 2026-11-03

- Every page scrolls again. The main column grew to the height of its content instead of the window, so the window clipped it and nothing could scroll.
- The release ships the installers as they are, with no zip around them: `formportal-[version]-macos-[arch].dmg`, `formportal-[version]-windows-[arch]-setup.exe`, and `.AppImage`, `.deb` and the new `.rpm` for Linux. The licence texts sit beside them as `LICENSE.txt` and `LICENSES.md`.
- On Linux and Windows the installer is also the update file, so the separate `-update.AppImage` and `-update.exe` copies are gone. macOS keeps `-update.app.tar.gz`.

## v0.53.5 · 2026-11-02

- FormPortal's own updates are read from the public download store, `https://dl.formai.studio/formportal/updates/latest.json`, and point at the release files there, instead of formcompiler's private release page.
- Links to the Form repositories (Guide, What changed, Report a problem, the app pages and the catalogue) point at the `nodemode-dev` organisation, and FormPortal opens those addresses.
- FormPortal opens every link it shows: "Every release" on an app page (formai.studio's download page), GitHub's sign-in page, your shared libraries and published files, your portfolio, and a maker's GitHub Sponsors page. Before, the desktop app refused them. Only https addresses on that list open.
- This build trusts the family's production catalogue key (`P3Cgp37EmB2jOBtTWRNFtO8xMq8hsb+Ii3U5+UrYNtY=`), so the catalogue formcompiler signs and publishes is used instead of being refused as untrusted.

## v0.53.4 · 2026-10-30

- The Windows release builds only the NSIS setup, the installer it ships; `FORMPORTAL_BUNDLES=nsis,msi` still builds the msi for a managed rollout. Nothing in the app changed.
- The build scripts use Tauri CLI 2.12.3 on every run instead of the newest 2.x of the day.
- Line endings are fixed for Windows checkouts: CRLF for .bat, .cmd and .ps1 scripts, LF for everything else.

## v0.53.3 · 2026-10-26

- The command line no longer reports a crash when the program reading its output stops early (`formportal-cli apps | head -1`): it ends quietly with success, since the action had already finished.
- A test suite now checks the catalogue's signature, the downloaded file's SHA-256, installing, updating, rolling back and removing, the organisation's policy and the closed output pipe, and runs on every change.

## v0.53.2 · 2026-10-26

- Release builds keep their symbols (`strip = false`), because macOS builds fail when the release profile strips the binary. Nothing in the app changed.

## v0.53.1 · 2026-10-25

- The interface's development server moves to vite 8.3.5, which clears two command-injection advisories in its `launch-editor`. A development dependency only: nothing in the app changed.

## v0.53.0 · 2026-10-25

- Installed apps can be reached by agents: when a release's bundle carries no `form-app.json`, FormPortal writes the release's own (from the catalogue, checked) into the install, so `app-mcp`, `app-agents` and Connect work for every app that declares an MCP server.
- `form-app.json` can name the app's program (`agents.mcp.binary`) instead of a path; FormPortal finds it whether the install is a macOS app, a deb or rpm, a Windows program or an AppImage.
- Every install now has a record of each file's SHA-256 beside it (`<version>.files.json`, listed in `installed.json`), removed with the version; formMCP 0.7.1 checks an app against it before starting it.

## v0.52.1 · 2026-10-25

- The MCP tools `shares` and `extensions` describe the portfolio address and support links, and FormPortal's agent skills know `org-package`, FormRanker, the Included tab and the engine's policy, deploy and sharing files.

## v0.52.0 · 2026-10-25

- `org-package` makes one folder for a managed rollout: FormPortal's msi, dmg, deb, rpm or AppImage, the organisation's policy, their SHA-256 sums and an install script that puts the policy in place before FormPortal's first start.
- The Organisations page now says which installers need an administrator: the msi installs for every user, the NSIS setup for one person.

## v0.51.0 · 2026-10-25

- Included, in the sidebar after Learn: what the free plan covers, every app and tool with its licence, and the fonts, stock, extensions and tutorials that come with it. Nothing is sold, so there are no offers.
- An extension can carry a link to support its maker, shown in its details; the extension stays free either way.
- Your public links now make a portfolio: the front page of `formportal-public` lists every public file, with pictures shown, and the Public link dialog shows its address.

## v0.50.1 · 2026-10-25

- FormRanker, the family's parity, testing and feedback app, is listed in Family tools.

## v0.50.0 · 2026-10-25

- Each app's page says whether its releases carry agent skills, with a link to read them in formskills.
- Each app's Use with your AI tools section points to formMCP, one connection to every Form app at once.

## v0.49.0 · 2026-10-25

- Every app is shown with its own icon, in every list, card, app page and in Files; no more two letters on a coloured square.
- The app list is the family formcompiler builds: FormPDF, FormTxt, FormCel, FormRef, FormSculpt, Format and FormTray join; FormSim, FormUI, FormApp and FormHub leave. formMCP, formskills and FormTray sit under a new heading, Family tools.

## v0.48.0 · 2026-10-25

- Files, Share: share a folder as a private repository in your own GitHub account and invite people by their GitHub username; run it again to send what changed.
- Files, Shared with you: accept a library someone shared with you; it arrives in Shared inside your projects folder, and Get the latest brings what changed.
- Files, Public link: give a file a link anyone can open (kept in formportal-public in your account) and remove it again.
- Preferences, Account: Allow sharing, when you signed in with profile access only.
- Command line: `shares`, `share`, `share-send`, `share-accept`, `share-pull`, `publish`, `unpublish`; MCP tools for each.

## v0.47.0 · 2026-10-24

- Preferences, Account: sign in to your own GitHub account, optionally, with a code you enter on github.com. Nothing in FormPortal needs it; sharing from Files will use it. FormPortal asks only to read your profile, and keeps the sign-in in this computer's keychain.
- `formportal-cli account`, `sign-in` and `sign-out`; the MCP server's read-only `account` tool.
- On Linux, building FormPortal needs the D-Bus headers (`libdbus-1-dev`).
- A failed Windows login item now says so, instead of mentioning the record of installed apps.

## v0.46.1 · 2026-10-24

- Notices, the self-update status and the Versions dialog follow the chosen language; only error text from the engine itself stays English.
- A slow first start no longer swaps the font after the window is shown, so nothing on Home moves (it showed in Spanish).

## v0.46.0 · 2026-10-24

- Preferences, General: Open FormPortal when I log in, off by default. It opens the window and nothing else; turn it off and the login item is removed.
- Other versions shows each release's date. With formcompiler 0.4.2 the list keeps the newest release of every earlier major version, not only the last five.
- The `preferences` command and MCP tool take `open_at_login`; the window applies it when it next starts.

## v0.45.1 · 2026-10-24

- Claude Code counts as connected only when the app is in your user settings; opening FormPortal inside a project whose `.mcp.json` names the app no longer reads as connected.
- formMCP and formskills are listed under their own names (`formmcp`, `formskills`, identifiers `ai.nodemode.*`); formskills replaces the planned FormSkill.
- The agent skill explains formMCP (one connection to every Form app, installs through FormPortal) and formskills (the apps' released skills).

## v0.45.0 · 2026-10-24

- Reads an app's `form-app.json` in format 2, which formcompiler now writes into every release: whether the app has an MCP server, and its skills. Format 1 files still work. `app-agents` shows the file as read, and an app is only offered to Claude Code, Codex and Cursor when its install names a server FormPortal can start.
- The catalogue's new agents fields (whether an app has an MCP server and skills; each release's manifest and skills archive with its digest) are read and kept, and the catalogue schema accepts them.

## v0.44.6 · 2026-10-24

- LICENSE, NOTICE and the README name the copyright holder, NodeAgentc, Inc., and Preferences, About shows "by nodemode.ai" under the version.

## v0.44.5 · 2026-10-23

- The installed app and every release zip carry FormPortal's licence and third-party licence ledger (LICENSE, LICENSES.md, NOTICE). The crate audit is recorded in LICENSES.md, with the crates under other licences in their own table.

## v0.44.4 · 2026-10-23

- A trademark notice in the README and NOTICE, and the README, wiki and agent notes no longer describe FormPortal as a Creative Cloud alternative or layout. No change to the app itself.

## v0.44.3 · 2026-10-22

- FormPortal reads the Form family's signed catalogue from formcompiler (`nodemode-ai/formcompiler`), where every Form app is now released. A custom catalogue address in Settings still wins.
- FormPortal's own updates come from formcompiler's `formportal-updates` feed, and each app's "Every release" link opens formcompiler's release page.
- The repository's GitHub Actions now run checks only (interface, engine and scripts); releases are built by formcompiler as `formportal-vX.Y.Z`.

## v0.44.2 · 2026-10-20

- A new app icon: an app rising out of a glowing portal, in the Form family colours. The same mark in the dock, the taskbar, the installers and the browser tab.

## v0.44.1 · 2026-10-13

- `./formportal desktop build` builds the desktop app from the repo root: the macOS build on a Mac, the Linux .deb and AppImage elsewhere.

## v0.44.0 · 2026-10-12

- Files keeps a version each time you save while FormPortal is open, not only when you look. An open Versions window tells you when a new one was kept.
- A project's preview shows in Files when its app writes one beside it (`[file].preview.webp`).
- `formportal cli watch` keeps versions the same way from a terminal.

## v0.43.0 · 2026-10-12

- Steadier start: the window no longer shows a half-built page for a moment on a busy computer, and notices no longer push each other around (one shows at a time; the bell keeps them all).
- Font updates: when the font library has a newer version of a font you installed, the bell says so and Fonts offers Update.
- A troubleshooting page for extensions that will not install, linked from Extensions.

## v0.42.0 · 2026-10-12

- Check and repair, in Preferences, About: finds apps whose files went missing or have nothing to open, earlier versions that are gone, unfinished installs, leftovers and old downloads, and repairs them with one button. `formportal cli repair` reports, and `--fix` repairs, with no window.
- Update when I close it, in an app's More menu: the update waits until the app is closed, then installs while FormPortal is open or the next time it starts.
- A web page can link to a Form project file (`formai://file/formcut?url=...`): FormPortal asks first, saves it in From the web in your projects folder and opens it in its app. Only Form project files are accepted.
- Command line and MCP: `repair`; `update` takes `later`; `formportal cli later`, `open-url`.

## v0.41.0 · 2026-10-12

- Language: Preferences, General now offers English and a first draft in Spanish. FormPortal opens directly in the language you choose. The Spanish has not been reviewed by a Spanish speaker yet, and some messages are still in English.
- When FormPortal opens: Home, or where you left off. It opens straight on that screen.

## v0.40.0 · 2026-10-12

- Learn: tutorials you follow step by step, six for FormPortal itself and the Form apps' own from a signed index, with your progress kept on this computer. Each step can take you to the screen it is about.
- Home ends with Suggested for you: your next tutorial step, a projects folder if you have none, and an app you could add. Worked out on this computer; nothing is sent.
- Notifications are filed by kind (updates, installs, files and library, agents, learning, FormPortal). Show one kind in the bell, and choose in Preferences which kinds pop up.
- Ask your agent: ask Claude Code or Codex, already on your computer, about your apps from the top bar. It can read FormPortal but cannot install or remove anything from there.
- Ask the community beside every app's help links.
- `FormPortal mcp` serves the tools from the desktop app too, and `--read-only` serves only the reading ones.
- Command line and MCP: `learn`, `learn_progress`; `formportal ask`.
- The small dialogs fit their content again.

## v0.39.0 · 2026-10-12

- Stock & templates: open-licensed images, video, audio and Form app templates (CC0, CC BY, CC BY-SA, Apache-2.0, MIT, OFL) with search and kinds. Save one to your Library and its credit line is kept beside it and in `credits.json`; anything under another licence is not saved.
- Use template copies a FormCut, FormVis or FormWav template into your projects folder and opens it in its app.
- Your Library lists what you saved, with its licence and credit, and Remove.
- Command line and MCP: `media`, `media_save`, `media_remove`.

## v0.38.0 · 2026-10-12

- Fonts: an open font library (OFL, Apache-2.0, MIT) with search and kinds. Install a whole family or one style, for you only and with no administrator, and remove it again. Every app on the computer can use them, usually after it restarts.
- Add your own TTF or OTF files once you confirm you have the right to use them.
- Command line and MCP: `fonts`, `font_install`, `font_remove`.

## v0.37.0 · 2026-10-12

- Files: choose folders on your own disk (the system's folder picker, or the suggested Documents/Form). FormPortal lists the Form projects in them, newest first, with search; opens each in the app that makes it; and keeps up to 20 earlier versions of each, with Go back to this. Nothing leaves your computer.
- Storage: what FormPortal uses on disk, and each projects folder.
- Command line and MCP: `files`, `folders`, `open_file`, `file_versions`, `storage`.

## v0.36.0 · 2026-10-12

- A Form app that ships its own MCP server can be connected to Claude Code, Codex and Cursor from its page, or with `connect_agents`. FormPortal starts whichever version is installed, so the connection survives updates and going back a version. It never replaces a server of the same name that it did not add, and backs up each config file first.
- Command line and MCP: `app_agents`, `connect_agents`; `installs` says which apps have a server; `formportal app-mcp` is what the clients start.
- With no network, installed apps still open, and Home says the catalogue could not be reached, with Try again.

## v0.35.0 · 2026-10-12

- A new window, laid out like the Creative Cloud desktop app: a sidebar with Home, Apps (Updates and Beta beneath it), Extensions and Learn; a top bar with search, a notifications bell and Preferences.
- Home is about your apps: the ones you have, each with Open or Update; how many updates wait, with Update all; the whole family as cards with one action each; and what is new in your apps.
- Apps is a list you can filter (all, installed, not installed) and search: one action per app and a More menu with automatic updates, other versions, going back a version and removing.
- Every app has its own page with its facts, its beta, and its guide, releases and problem report links.
- Preferences is a dialog: General (appearance, notices), Apps (automatic updates and a switch for each app), Catalogue, About (version, FormPortal's own updates, help, managed).
- Notices go to the bell, with a red dot until you read them, and show briefly in the lower right; installs say when they finish.

## v0.34.0 · 2026-10-12

- Organisations: a policy file in a system folder can lock the catalogue address and add its keys, refuse unsigned catalogues, fix the update settings, limit which apps and builds install, and turn extensions or sideloading off. Settings shows who manages the computer and what is fixed; locked settings cannot be changed, and apps that are not allowed say so. A policy that cannot be read stops installs until it is fixed.
- `formportal cli mirror` copies the catalogue and every file it names to a folder for an internal server, checks each file, rewrites the addresses and signs the copy with the organisation's key. Computers pointed at it install with no access to the internet.
- Command line and MCP: `policy`.
- See the Organisations page in the wiki for the file, the mirror and silent installs.

## v0.33.0 · 2026-10-12

- Help on every app page (its guide and docs, every release, report a problem), Send feedback on each installed beta, and a Help row in Settings with FormPortal's guide, what changed, issues and FormHub. Links open in your browser.
- What's new in your apps, on Home: each installed app's version, whether an update waits, and its release notes.
- After an install, FormPortal says when an earlier copy is still open; it keeps running and the new version opens next time.
- Notices use the apps' proper names, and good news is no longer drawn in the error colour.
- A `formai://` link no longer reshuffles the sidebar; the group holding the current page is marked instead.

## v0.32.0 · 2026-10-11

- Every desktop release kind installs, per user and without administrator: dmg, deb, rpm, msi and NSIS, besides zip and AppImage. Install scripts never run.
- Builds for six systems: macOS on Apple silicon and Intel, Linux and Windows on x86-64 and ARM64.
- FormPortal can update itself, signed, from Settings, Version, once the updater key is set for releases.

## v0.31.0 · 2026-10-11

- Extensions: install, update, turn off and remove packages from the open catalogue on the Extensions screen.
- Every package is checked against the catalogue's hash, its publisher's signature when it has one, and its own manifest; a package that runs native code must be signed unless you turn on the developer setting.
- Open a `.formpkg` file with FormPortal to install it; a package the catalogue does not list is labelled as sideloaded.
- Apps pick up their extensions from FormPortal the next time they start.
- Command line and MCP: `extensions`, `extension_install`, `extension_remove`, `extension_enable`.

## v0.30.0 · 2026-10-11

- Other versions: every app's More menu lists the versions the catalogue offers (the latest and up to five before it) and installs any of them, newer or older.
- Installing an older version on purpose turns that app's automatic updates off, so it stays, and says so.
- Settings: Keep the version before, to go back to (on by default).
- Command line and MCP: `versions`, and `install` with a version.

## v0.29.0 · 2026-10-11

- Automatic updates while FormPortal is open, on by default, for all apps or app by app, with beta builds as a separate choice and open apps left alone unless you say otherwise.
- Settings, Updates: automatically, beta builds too, only apps that are not open, tell me what was updated. Each app's More menu: Update automatically.
- What's new in each app's Details, from its release notes.
- One notice after each check: what was updated, what failed, what is still waiting, and when a newer FormPortal is available.
- Only a newer version is ever offered as an update.
- Command line and MCP: `updates`, `update` and `preferences`.

## v0.28.0 · 2026-10-11

- An app that is open is never replaced or removed underneath itself: updating installs the new version beside it for next time; removing waits until it is closed.
- Trusted catalogue keys live in `core/catalog_keys.txt`.
- `formai://app/<id>` links open the app's own page.
- Appearance: System (the default), Dark or Light.

## v0.27.0 · 2026-10-11

- FormPortal moves to its own repository, with its history, from formai_dev 0.26.0.
- Named FormPortal throughout: `formportal-core`, the `formportal` shell, `dev.formai.portal`, `./formportal`.
- A command line and an MCP server for Claude Code, Codex and Cursor, with the `formportal-harness` skill.
