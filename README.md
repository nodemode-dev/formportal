<p align="center"><img src="assets/app-icon/formportal-256.png" width="128" height="128" alt="FormPortal icon: a translucent app tile floating above a glowing orange and violet ring"></p>

<h1 align="center">FormPortal</h1>

<p align="center">
  <b>App management; one place to install, update and roll back every Form app.</b><br>
  Signed catalogue, SHA-256 checks, one step back after every update,<br>
  with no account and no background process. Free and open source.
</p>

<p align="center">
  <img alt="version 0.92.0" src="https://img.shields.io/badge/version-0.92.0-eef0f4?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-B7410E?style=flat-square&logo=rust&logoColor=white">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square">
  <img alt="macOS, Windows, Linux" src="https://img.shields.io/badge/macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-native-2f7bf5?style=flat-square">
  <img alt="License: GPL-3.0" src="https://img.shields.io/badge/license-GPL--3.0-3a3a3a?style=flat-square">
  <img alt="Status: Live - v0.92.0" src="https://img.shields.io/badge/status-Live%20--%20v0.92.0-2ea043?style=flat-square">
</p>

<p align="center">
  <a href="https://formportal.formai.tools/"><b>Download FormPortal on formai.tools</b></a> ·
  <a href="https://github.com/nodemode-dev/formportal/releases/latest">Latest release</a> ·
  <a href="#run-it-from-source">Run it from source</a>
</p>

<br>

<p align="center">
  <img src="docs/images/formportal-hero.png" alt="The FormPortal Updates page: installed Form apps in rows with their installed version and size, install progress bars, Update to buttons with What changed, Open buttons and Update all at the top" width="100%">
  <br><sub>Updates: every installed Form app with its version and size, what has a newer one and what changed, updated one by one or all at once.</sub>
</p>

<p align="center">
  <a href="#features">Features</a> · <a href="#everything-in-the-box">In the box</a> · <a href="#built-for-agents">Agents</a> · <a href="#under-the-hood">Under the hood</a> · <a href="#download">Download</a> · <a href="#run-it-from-source">Run from source</a>
</p>

<br>

<table>
  <tr>
    <td width="25%" valign="top"><h3>Rollback built in</h3>Every update keeps the version it replaced, so one step back is always there. Betas install beside the stable build.</td>
    <td width="25%" valign="top"><h3>Checked before unpacking</h3>The catalogue is Ed25519-signed and every download's SHA-256 must match before anything is unpacked.</td>
    <td width="25%" valign="top"><h3>Nothing resident</h3>No account and no tray process. FormPortal checks when it is open and stops when you close it.</td>
    <td width="25%" valign="top"><h3>Agent-ready</h3>The same engine runs the window, a command line and an MCP server, so Claude Code, Codex, Cursor, Antigravity and Grok Build can manage the family.</td>
  </tr>
</table>

<br>

## Features

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/formportal-home.png" alt="FormPortal Home: the Form family grid with Install every released app, and below it Your apps as cards, each installed with its version and an Open button" width="100%">
      <br><sub>Home shows the apps you have first, then the family.</sub>
      <h3>Home built around your apps</h3>
      Open an installed app in one click and see at a glance whether everything is up to date.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/formportal-hero.png" alt="The Updates page: installed Form apps in rows with their installed version and size, install progress bars, Update to buttons with What changed, Open buttons and Update all at the top" width="100%">
      <br><sub>Every installed app with its version, what has a newer one and what changed.</sub>
      <h3>Updates in one place</h3>
      See what you have, what has a newer version and what changed in it, then update one app or all of them. Automatic updates run while FormPortal is open, and every update keeps the version it replaced.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/images/formportal-fonts.webp" alt="The Fonts page: the font library with Inter and Manrope installed and Remove buttons, and DM Sans, Space Grotesk, Fraunces and the other open families each shown in its own typeface with Install family" width="100%">
      <br><sub>Open-licensed fonts, installed for you alone.</sub>
      <h3>Fonts without an account</h3>
      Twelve open families ship inside FormPortal, each shown in its own typeface; the formai.tools store adds more, and Fontsource and Google Fonts (with your own key) add their whole catalogues. Your own TTF and OTF files install the same way, with no administrator.
    </td>
    <td width="50%" valign="top">
      <img src="docs/images/formportal-stock.webp" alt="The Stock and templates page: public-domain photographs and a FormCut colour template included with FormPortal, two of them saved in the Library with their credit lines" width="100%">
      <br><sub>Stock and templates, each saved with its credit line.</sub>
      <h3>Stock and templates</h3>
      Public-domain photographs and Form app templates ship inside FormPortal, and the formai.tools store adds more. Search Pexels, Pixabay, Openverse, Freesound and ccMixter for images, video and audio, and get the templates and demos of every public Form app from nodemode-dev/formai-templates. Each saves with its credit line, and a template opens in its app in one step.
    </td>
  </tr>
</table>

## Benchmarks

Benchmarks lists every Form app with its FormBench scores: Parity, how much of the product it stands in for it covers, and Beyond, what it does that the product does not, each with its rank among the open apps. Sort by any column, search by app or product, and open an app for its rivals and its last graded versions. A version graded under older rules says so and is not set against today's numbers. The scores come from [formai.tools/benchmarks](https://formai.tools/benchmarks/) when you open the page; a copy is built in, so it also works offline. With FormBench installed, Test it in FormBench opens it.

## Extensions from form.ext-registry

Extensions for the Form apps that host them come from one place, [form.ext-registry](https://github.com/nodemode-dev/form.ext-registry), where each is reviewed, built and signed. FormPortal reads the registry's signed index and block list, checks them with registry keys only (`core/registry_keys.txt`, plus `FORMEXT_REGISTRY_PUBKEY` for testing; the app catalogue's keys never verify extensions), and checks every package's SHA-256 and its publisher's signature before it installs. Each extension shows Verified and links its source in the registry. A blocked extension cannot be installed, and an installed one is turned off with a notice naming the reason. Until the owners add the registry key, a build refuses the index with "this build trusts no registry key yet"; while the registry is private, the page says "the registry is private or unreachable". Make an extension opens form.ext. See [Extensions Troubleshooting](.docs/wiki/Extensions-Troubleshooting.md).

## What FormPortal keeps and sends

No account and no telemetry: FormPortal sends no usage data and no identifiers. Your profile is kept only on this computer. A supporter code is kept locally and sent only to formai.tools (or its mirror formai.studio when formai.tools cannot be reached), to be checked when you choose Check, or once at start if you turned on asking formai.tools. Connecting GitHub is optional: the token is kept in the system keychain (or, on a computer without one, in a file in FormPortal's folder that only you can read), used only against github.com and api.github.com, and asks for `read:user` to connect, `repo` only if you allow sharing, and `public_repo` only if you set up your own fork of form.ext-registry, which is made only when you confirm it. API keys for Pexels, Pixabay, Freesound and Google Fonts are set in Preferences, Keys and kept in the keychain, or, where there is none, in that user-only file (never logged), and sent only to their own service; the keychain is asked only when you save or remove a key or use a feature that needs it; Openverse, ccMixter and Fontsource need no key. A stock search goes from this computer straight to the sources you chose, and the previews and files you save come from the addresses their answers give. Fontsource and Google Fonts are asked nothing until you press Browse on the Fonts page, and a font family is installed only when its source states an open licence (OFL-1.1, Apache-2.0 or MIT), saved beside the files. The templates list comes from the public repository nodemode-dev/formai-templates on GitHub only when you choose Get the list or Check again, and each file only when you choose Download, kept only if its SHA-256 matches. Request a new Form App and the social links open in your browser; FormPortal sends nothing for them. The update checks fetch the signed catalogue from dl.formai.tools (from dl.formai.studio when dl.formai.tools cannot be reached) and each app's newest release from GitHub. formai.tools is asked nothing about what is on the way unless you turn on Preferences, General, Ask formai.tools what is on the way, and then only once each time FormPortal starts; off, FormPortal shows the schedule it was built with and learns that the launch is complete from the signed catalogue. Your own TTF and OTF files are added with your confirmation alone, with no web source, key or network. [SECURITY.md](SECURITY.md) has the full statement, and what you take on when you connect FormPortal to GitHub, an agent or an outside API.

## Everything in the box

<table>
  <tr>
    <td width="33%" valign="top"><h4>41 MCP tools</h4>status · apps · install · update · rollback · remove · open · files · fonts · media · learn · repair · policy</td>
    <td width="33%" valign="top"><h4>In the window</h4>Home · Apps · Updates · Files · Fonts · Stock &amp; templates · Extensions · Benchmarks · Learn, and a page for every Form app</td>
    <td width="33%" valign="top"><h4>Install formats</h4>zip · AppImage · deb · rpm · dmg · msi · NSIS, per user, with no administrator; APK through Android's own installer</td>
  </tr>
</table>

## Built for agents

The window, the command line and the MCP server call one engine in `core/`, so an agent and a person see the same installs.

```sh
./formportal cli apps                             # the family and what this computer is offered
./formportal cli status                           # what is installed, and outside_agents: the choice described below
./formportal cli benchmarks formcad               # an app's FormBench scores, its rivals and earlier versions (--ask-site: the newest)
./formportal cli install formcut --channel beta   # install the beta beside the stable build (see "Outside agents" first)
./formportal agents install                       # add FormPortal to Claude Code, Codex, Cursor, Antigravity and Grok Build (and its skill to the first three)
./formportal run mcp                              # MCP server on stdio for Claude Code, Codex, Cursor, Antigravity and Grok Build (--check: version and tool count)
./formportal cli mcp-check formcut                # start an installed app's own MCP server and say whether it answers
```

`.mcp.json`, `.codex/config.toml` and `.cursor/mcp.json` are already wired in this repo. See [`AGENTS.md`](AGENTS.md).

### Outside agents

An agent that is not the FormPortal window, whether it reaches FormPortal through the MCP server or through `./formportal cli`, may install, update, roll back or remove an app only as far as the person allows. The command line counts as an outside agent. The choice is in the window, Preferences, Apps, Outside agents:

- **Ask: the agent asks you to do it here** is the default. The request is refused, and the agent is told to ask the person to do it in the FormPortal window, or to allow outside agents there.
- **Allowed**: the request goes ahead.
- **Blocked**: the request is always refused, and the message says the person can change that in the window.

Only the window can change the choice; no tool or command can. It covers `install`, `update`, `rollback` and `remove` (and `later` on the command line, which is an update), every extension change (`extension-install` from the index or with a package file, `extension-enable` and `extension-remove`), and sharing, publishing and adding a folder, and nothing else: `status`, `apps`, `installs`, `open` and the rest work under every choice. `status` reports the choice as `outside_agents`. If the saved choice was changed outside FormPortal, it reads as Ask again and the window says so; with no system keychain a saved Allowed is asked as Ask.

So `./formportal cli install formcut --channel beta` works as written once the person has chosen Allowed. Under Ask it is refused with a message saying so, and the person can make the same install in the window instead. A script that installs or updates apps has no flag or environment variable that stands in for the choice: the person sets Allowed first.

### Newer releases on GitHub

FormPortal also looks at each app's own GitHub release, so an app can be updated before the catalogue catches up. It installs such a release only when it is signed: the release's `SHA256SUMS.txt` must come with a `SHA256SUMS.txt.sig` made with the catalogue key, or with a publisher key that the signed catalogue lists for that app. A release that has only its own `SHA256SUMS.txt` is not offered. The app's page then shows the version under "Newer on GitHub" with the reason, and `apps` and `app_info` give it as `held_back`; the catalogue's own release stays the one you can install.

## Under the hood

- **One engine:** `formportal-core` does catalogue, verify, install, rollback, remove and launch with no window in it.
- **Thin layers:** `src-tauri/` is the window and `cli/` holds the commands and the MCP server, both over the core.
- **Install record:** after each install FormPortal records every installed file's SHA-256, which FormMCP checks before it starts the app.
- **Built from a registry:** every app's row and card is written at build time from `catalog/products.json`.
- **Tested:** Rust tests for catalogue trust, install lifecycle, version order, extension trust, open links, the choice for outside agents, machine architecture, the agents manifest and the CLI.

## Android

FormPortal has an Android build for Android 14 or newer on 64-bit Arm: tablets, Samsung DeX, Chromebooks and phones. It does on Android what it does on a computer: it lists the Form family from the same signed catalogue, installs an app's Android build, updates it when a newer version is out, opens it and removes it. Its Rust engine runs inside the APK and checks the catalogue's signature and each APK's SHA-256; Android's own installer does the installing, and each install and update ends on Android's confirm screen. The first time, FormPortal walks you through Android's "Install unknown apps" setting, which Android asks for once. Files, Fonts, Stock, Extensions, going back a version and the agent features stay on the desktop. Build it with `setup/build_android`; [`android/README.md`](android/README.md) has the details.

## Menus and the titlebar

On Linux and Windows FormPortal draws one titlebar: its icon and menus (File, Edit, View, Go, Window, Help) at the left, the title in the middle, the search and tools, and minimise, maximise and close at the right. Drag it by any empty space, double-click it to maximise, and resize the window from any edge. On Linux, Preferences, Interface, Use the desktop's titlebar gives the window your desktop's own titlebar instead, with the menus in a row under it. On macOS the menus are in the menu bar at the top of the screen and nowhere in the window. The same list of commands feeds every one of them, with the same shortcuts.

## Your own language model

FormPortal's assistant answers in Ask your agent with a language model you choose, and only reads: your apps, installs, updates, disk use, fonts, stock, extensions and tutorials. It is off until you turn it on in Preferences, Keys, Language model. Pick OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama or LM Studio, or add your own OpenAI-compatible provider with its address, key and model; List models fills in what the provider offers. Keys stay in the system keychain (or the user-only file where there is none) and go only to the provider you chose. Ask your agent also lists Claude Code, Codex, OpenCode, Grok Build, Cursor, Antigravity and Ollama when they are installed (Ollama also when its server answers), and under Not found the line that installs each of the others.

## Demo

[`demo/index.html`](demo/index.html) runs the real interface offline in any browser, by double-click or from any static server: signed-catalogue installs that check the SHA-256, update and roll back, your own files with kept versions, and a viewer for what you drop. See [`demo/README.md`](demo/README.md). Two more demos open the same way and move between each other from the side panel:

- [`demos/updates/index.html`](demos/updates/index.html): updates and trust. Update, go back, FormCut's beta beside stable, release notes, and a Trust page that runs every check step by step and refuses a tampered catalogue, download or package.
- [`demos/library/index.html`](demos/library/index.html): fonts, stock and templates. Install open fonts, save stock with its credit line, apply a .cube look to a photograph, and read the Learn tutorials.

<!-- formbench:start -->
## FormBench

<p>
  <a href="https://formai.tools/benchmarks/formportal/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://formai.tools/benchmarks/formportal/score-dark.svg">
      <img src="https://formai.tools/benchmarks/formportal/score.svg" alt="FormPortal's current FormBench scores: Parity and Beyond" width="720">
    </picture>
  </a>
</p>

How FormPortal compares with what it replaces and with its open rivals, check by check: [formai.tools/benchmarks/formportal](https://formai.tools/benchmarks/formportal/). The picture always shows the newest scores.
<!-- formbench:end -->

## Download

| Platform | Download | Release |
|---|---|---|
| macOS | [Download FormPortal for macOS](https://formai.tools/get/formportal/macos) | [FormPortal releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formportal-v&expanded=true) |
| Windows | [Download FormPortal for Windows](https://formai.tools/get/formportal/windows) | [FormPortal releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formportal-v&expanded=true) |
| Linux | [Download FormPortal for Linux](https://formai.tools/get/formportal/linux) | [FormPortal releases on FormCompiler](https://github.com/nodemode-dev/formcompiler/releases?q=formportal-v&expanded=true) |

All FormPortal builds are compiled and released from [FormCompiler](https://github.com/nodemode-dev/formcompiler); this repo holds the source.

formai.tools is the Form apps' website; formai.studio is a full mirror of it, served by the same service. Downloads come from dl.formai.tools and dl.formai.studio, which serve the same files, and FormPortal accepts both: it reads the catalogue from dl.formai.tools first and from dl.formai.studio when dl.formai.tools cannot be reached, and it installs a file from whichever of the two the signed catalogue names. Builds before 0.74.1 keep reading dl.formai.studio, which stays.

## Run it from source

Prefer it in your browser, or want to contribute? Run the web UI straight from this repo.

**Requires:** Node 20.19 or newer, Rust stable, git. On Linux the window also needs WebKitGTK 4.1 and `libdbus-1-dev`.

```sh
git clone git@github.com:nodemode-dev/formportal.git
cd formportal/frontend
npm ci              # installs the interface
npm run dev         # web UI at http://localhost:3250, on the sample catalogue
```

`./formportal_oc_install` then `./formportal` opens the desktop window instead (`.bat` files on Windows). The first start compiles the shell. The web UI runs on localhost:3250 only; `npm run preview` serves it on 3251.

> [!IMPORTANT]
> **Status:** live. FormPortal is built and released for macOS, Windows and Linux; the Android build is new in 0.85.0 and starts as an experimental release from formcompiler. The browser preview runs on a bundled sample catalogue, so installs there are simulated. See [`.docs/wiki/Releasing.md`](.docs/wiki/Releasing.md).

**Contributing:** branch from `main`, keep changes to source here, and leave packaging and releases to formcompiler. See [`.docs/BRANCHING.md`](.docs/BRANCHING.md) and [`AGENTS.md`](AGENTS.md).

## Adding an app to the family

For the owners. Home counts the family as "X of N out", where N is the size in [`frontend/family.json`](frontend/family.json); every app not in the registry yet is a "?" tile in the family's dock, beside one "+" tile that opens Request a new Form App.

```sh
./formportal family status                                   # the size, the apps in the registry, the ? tiles left
./formportal family size 52                                  # announce a bigger family: more ? tiles
./formportal family add formxyz --site ../formai.tools --category 3d --group "Group 10"
```

`add` takes one app from a formai.tools checkout, where it is registered first: its registry row, its page, its dark and light icons, its colour, its category on Apps (one of image, design, document, video, audio, 3d, web, code, agentic, tools) and its LICENSES.md row, and with `--group` its place in that schedule group. Each app takes one "?" tile, so the count stays at N; when none is left it stops and says so (`--grow` raises N by one). Then build the interface, rebuild the three demos and commit.

## Repository

| Path | What it is |
|---|---|
| `core/` | `formportal-core`, the engine |
| `cli/` | `formportal-cli`, commands and the MCP server |
| `src-tauri/` | the Tauri 2 shell |
| `frontend/` | the interface (vanilla TypeScript and Vite) |
| `android/` | the Android app: the same window and engine, Android's installer |
| `catalog/`, `design/`, `setup/` | catalogue contract, design tokens, build and agent scripts |

Docs: [`.docs/wiki`](.docs/wiki) · Agents: [`CLAUDE.md`](CLAUDE.md), [`AGENTS.md`](AGENTS.md)

---

## Maintainers

| Maintainer | Role |
|---|---|
| [@nodemode-ai](https://github.com/nodemode-ai) | Owner |
| [@gbarnai](https://github.com/gbarnai) | Co-owner |

Code owners are set in [`.github/CODEOWNERS`](.github/CODEOWNERS).

## License

FormPortal is licensed under the GNU General Public License v3.0 ([`LICENSE`](LICENSE), SPDX `GPL-3.0-only`). Copyright 2026 NodeAgentc, Inc. Third-party notices: [`NOTICE`](NOTICE), [`LICENSES.md`](LICENSES.md) (what each component is and why) and [`THIRD-PARTY-NOTICES.txt`](THIRD-PARTY-NOTICES.txt) (their full licence texts).

<sub>Screenshots show the bundled sample catalogue. Adobe and Creative Cloud are trademarks of Adobe; FormPortal is not affiliated with or endorsed by Adobe or any company named in its catalogue.</sub>
