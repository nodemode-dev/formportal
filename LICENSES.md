# Licences · formportal

FormPortal is GPL-3.0-only (LICENSE, NOTICE), as FormPromo, FormMCP and FormSkills are. Everything in it is distributed to people's machines, so the distributed-build rules apply to all of it. Nothing is added to the tree before it is entered here. The full licence texts of everything shipped (every Rust crate in Cargo.lock that the desktop app reaches, the npm packages a production build bundles, and every font folder) are in THIRD-PARTY-NOTICES.txt, written by `python3 setup/notices.py` and checked in CI by `python3 setup/notices.py --check`. Crates that publish no licence file take the upstream licence files kept in `setup/licence_texts/<name>-<version>/`, each with a SOURCE.txt naming the repository and commit it came from (or the SPDX standard text it was reconstructed from); the notice names that source, and the check fails for a crate with no text. It ships inside every installer beside LICENSE, NOTICE and this ledger (`bundle.resources`), is compiled into the desktop app, and shows under Preferences, About, Third-party notices.

## Desktop app

| Component | Version | Licence | Where |
| --- | --- | --- | --- |
| tauri, tauri-build | 2 (as in Cargo.lock) | MIT or Apache-2.0 | src-tauri, the shell |
| tauri-plugin-single-instance, tauri-plugin-deep-link | 2 (as in Cargo.lock) | Apache-2.0 or MIT | src-tauri: one running copy, and formai:// links |
| tauri-plugin-updater | 2.13.3 | Apache-2.0 or MIT | src-tauri: FormPortal's own signed updates |
| tauri-plugin-dialog | 2.8.2 | Apache-2.0 or MIT | src-tauri: the folder picker for Files |
| What the dialog plugin brings (rfd 0.16, tauri-plugin-fs 2.7, windows-sys and windows-targets builds, read from `cargo metadata` in 0.37.0) | as locked | MIT (rfd); Apache-2.0 or MIT (the rest) | src-tauri |
| What the updater brings (minisign-verify, tar, reqwest, infer, osakit, semver, tempfile and others, read from `cargo metadata`) | as locked | MIT, or MIT or Apache-2.0; no GPL, AGPL or new MPL crate (the MPL-2.0 crates are still Tauri's four, unedited; see the crate audit below) | src-tauri |
| serde, serde_json | 1 | MIT or Apache-2.0 | core, cli |
| ed25519-dalek 2, base64 0.22, and what ed25519-dalek brings | as locked | BSD-3-Clause (the dalek crates); MIT or Apache-2.0 (the rest) | core, checking the catalogue's signature |
| sha2 0.10, ureq 2, zip 2 | as locked | MIT or Apache-2.0 (sha2, ureq); MIT (zip) | core: hashing, fetching, unpacking |
| hmac 0.12, getrandom 0.2 | as locked (already present through keyring and ureq) | MIT or Apache-2.0 | core: the seal on the stored choice for outside agents and its random key (0.65.0) |
| sha1 0.10 | as locked (already present through keyring) | MIT or Apache-2.0 | core: git blob hashes, so sharing sends only changed files (0.48.0) |
| regex 1 | as locked (already present through Tauri's dependencies) | MIT or Apache-2.0 | core: reading an npm, pnpm or bun .cmd shim on Windows, so the agent it names starts without the command interpreter (0.80.0) |
| keyring 3.6.3 (macOS: apple-native; Windows: windows-native; Linux: sync-secret-service with crypto-rust) | 3.6.3 | MIT or Apache-2.0 | core: the optional GitHub sign-in's token, kept in the system keychain (0.47.0) |
| What keyring brings (read from `cargo metadata` in 0.47.0): dbus-secret-service 4.1.0, dbus 0.9, libdbus-sys 0.2, aes, cbc, cipher, hkdf, hmac, inout, block-padding, the num crates, rand 0.8 and rand_chacha, sha1, zeroize_derive, security-framework 2.11 on macOS; the lockfile also lists secret-service 4.0.0 and the zbus 4 crates, which the Linux build does not use | as locked | MIT or Apache-2.0; MIT (nix, cfg_aliases, xdg-home, the zbus and zvariant crates); BSD-2-Clause or Apache-2.0 or MIT (zerocopy, under MIT). Nothing GPL, LGPL, AGPL or MPL | core |
| libdbus-1 (the system's D-Bus library, which libdbus-sys links on Linux) | the operating system's | AFL-2.1 or GPL-2.0-or-later, used under AFL-2.1 | Linux only, dynamically linked from the system, never shipped |
| What those bring (read from `cargo metadata` in formai_dev 0.17.0) | as locked | MIT or Apache-2.0 for most; Unicode-3.0; ISC; Apache-2.0 and ISC (ring); CDLA-Permissive-2.0 (webpki-roots); BSD-3-Clause (subtle); Zlib. Nothing GPL, LGPL, AGPL or MPL in core | core |
| Tauri's own dependencies (wry, tao and the rest of Cargo.lock) | as locked | permissive, plus the crates under other licences listed in "Crate audit" below | src-tauri |
| objc2 0.6, objc2-app-kit 0.3, objc2-foundation 0.3 (already in Cargo.lock through tao; direct since 0.56.0 and 0.57.0) | as locked | MIT | src-tauri, macOS only: the rounded splash, the traffic lights, the Dock icon |
| reveal.rs, traffic_lights.rs and the splash card, from formvis v1.99.7 (nodemode-dev/formvis, the same owner) | 0.56.0 | Apache-2.0 in formvis, compatible with GPL-3.0-only here | src-tauri/src, frontend/public/splash.* |
| The Form app icons, v3 dark and light (the owner's own artwork) | 0.57.0 | the owner's, shipped as part of FormPortal | frontend/public/apps, frontend/public/favicon*.png, src-tauri/icons |
| Form Extension Contract kit, API 1 (nodemode): the four schemas package, extensions, enabled and dev, unedited copies | 0.63.0 | Apache-2.0, compatible with GPL-3.0-only here | catalog/schema |
| The form.ext icon, dark and light, from nodemode-dev/form.ext's app icon artwork (`assets/app-icon/`) scaled to 256 px (the owner's own artwork) | 0.63.3 | GPL-3.0-only in form.ext, the same licence as here | frontend/public/apps/formext.webp, formext-light.webp |
| The FormRec icon, dark and light, from the owner's FormRec app tile artwork (`formrec_icon_dark.png`, `formrec_icon_light.png`, 1024 px) scaled to 256 px (the owner's own artwork) | 0.63.6 | Apache-2.0 in FormRec (nodemode-dev/formREC), compatible with GPL-3.0-only here | frontend/public/apps/formrec.webp, formrec-light.webp |
| The FormPublisher icon, dark and light, from the owner's FormPublisher app tile artwork (`formpublisher_icon_dark.png`, `formpublisher_icon_light.png`, 1024 px) scaled to 256 px (the owner's own artwork) | 0.71.0 | GPL-3.0-only in FormPublisher (nodemode-dev/formpublisher), as here | frontend/public/apps/formpublisher.webp, formpublisher-light.webp |
| The FormLedger icon, dark and light, from the owner's FormLedger app tile artwork (`assets/brand/formledger_icon_dark.png`, `formledger_icon_light.png`, 1024 px) scaled to 256 px (the owner's own artwork) | 0.74.0 | Apache-2.0 in FormLedger (nodemode-dev/formledger), compatible with GPL-3.0-only here | frontend/public/apps/formledger.webp, formledger-light.webp |
| The FormCite icon, dark and light, from the owner's FormCite app tile artwork (`assets/brand/formcite_icon_dark.png`, `formcite_icon_light.png`, 1024 px) scaled to 256 px (the owner's own artwork) | 0.74.0 | GPL-3.0-only in FormCite (nodemode-dev/formcite), as here | frontend/public/apps/formcite.webp, formcite-light.webp |
| The FormBlocks icon, dark and light, from the owner's FormBlocks app tile artwork (`assets/app-icon/formblocks_icon_dark.png`, `formblocks_icon_light.png`, 1024 px) scaled to 256 px (the owner's own artwork) | 0.76.0 | Apache-2.0 in FormBlocks (nodemode-dev/formblocks), compatible with GPL-3.0-only here | frontend/public/apps/formblocks.webp, formblocks-light.webp |
| The FormChem icon, dark and light, from the owner's final FormChem app tile artwork of 5 December 2026 (`formchem_icon_dark.png`, `formchem_icon_light.png`, 1024 px) scaled to 256 px (the owner's own artwork) | 0.76.0 | Apache-2.0 in FormChem (nodemode-dev/formchem), compatible with GPL-3.0-only here | frontend/public/apps/formchem.webp, formchem-light.webp |
| The FormShot icon, dark and light, from the owner's final FormShot app tile artwork of 5 December 2026 (`formshot_icon_dark.png`, `formshot_icon_light.png`, 1024 px) scaled to 256 px (the owner's own artwork) | 0.76.0 | Apache-2.0 in FormShot (nodemode-dev/formshot), compatible with GPL-3.0-only here | frontend/public/apps/formshot.webp, formshot-light.webp |
| The FormAvatar icon, dark and light, from the owner's FormAvatar app tile artwork as formai.studio serves it at 256 px (`site/frontend/public/media/icons/formavatar-256.webp`, `formavatar-light-256.webp`) (the owner's own artwork) | 0.79.0 | Apache-2.0 in FormAvatar (nodemode-dev/formavatar), compatible with GPL-3.0-only here | frontend/public/apps/formavatar.webp, formavatar-light.webp |
| The FormDepth icon, dark and light, from the owner's FormDepth app tile artwork as formai.studio serves it at 256 px (`site/frontend/public/media/icons/formdepth-256.webp`, `formdepth-light-256.webp`) (the owner's own artwork) | 0.79.0 | Apache-2.0 in FormDepth (nodemode-dev/formdepth), compatible with GPL-3.0-only here | frontend/public/apps/formdepth.webp, formdepth-light.webp |
| The FormSocial icon, dark and light, from the owner's FormSocial app tile artwork as formai.studio serves it at 256 px (`site/frontend/public/media/icons/formsocial-256.webp`, `formsocial-light-256.webp`) (the owner's own artwork) | 0.79.0 | GPL-3.0-only in FormSocial (nodemode-dev/formsocial), as here | frontend/public/apps/formsocial.webp, formsocial-light.webp |
| The form.ext screenshot on its app page: the main capture of nodemode-dev/form.ext's README (`assets/formext-preview.webp`, the Studio previewing its own starter extension), scaled to 1600 by 1000 WebP, used for the dark and the light look (the owner's own app) | 0.71.0 | GPL-3.0-only in form.ext, the same licence as here | frontend/public/heroes/formext.webp, formext-light.webp |
| The FormFabric screenshot on its app page: the main capture of nodemode-dev/formfabric's README (`docs/images/formfabric-pattern-and-drape.png`, its own pattern and print), cropped to 16:10 from the centre and scaled to 1600 by 1000 WebP, used for the dark and the light look (the owner's own app) | 0.71.0 | Apache-2.0 in FormFabric, compatible with GPL-3.0-only here | frontend/public/heroes/formfabric.webp, formfabric-light.webp |
| The FormPublisher page and screenshot: the website's page-content file for FormPublisher (`catalog/apps/formpublisher.json`, a copy without the Home capture since 0.71.5) and its hero capture of FormPublisher's preview stage with the routes strip and the inspector, 1600 by 1000 WebP, dark and light (the owner's own app) | 0.71.4, hero 0.71.5 | GPL-3.0-only in FormPublisher, the same licence as here | catalog/apps/formpublisher.json, frontend/public/heroes/formpublisher.webp, formpublisher-light.webp |
| The FormLedger, FormCite, FormBlocks, FormChem and FormShot screenshots on their app pages: the owner's own screen captures of each app sent on 5 December 2026 (FormLedger's sales invoice, FormCite's library, FormBlocks' car model, FormChem's paclitaxel with its analysis, FormShot's racing helmet), scaled to 1600 by 1000 WebP, each used for the dark and the light look (the owner's own apps) | 0.76.2 | FormCite GPL-3.0-only, the same licence as here; FormLedger, FormBlocks, FormChem and FormShot Apache-2.0, compatible with GPL-3.0-only here | frontend/public/heroes/formledger.webp, formcite.webp, formblocks.webp, formchem.webp, formshot.webp and each one's -light.webp |
| The FormREC screenshot on its app page: the website's capture of FormREC's Studio in camera mode (`/media/formrec/ui-studio-1` and `ui-studio-light-1`, 2400 by 1500), scaled to 1600 by 1000 WebP, dark and light (the owner's own app) | 0.76.2 | Apache-2.0 in FormREC, compatible with GPL-3.0-only here | frontend/public/heroes/formrec.webp, formrec-light.webp |
| The page text of form.ext and FormSkills (`catalog/apps/formext.json`, `formskills.json`), copies of the website's page-content files for those apps, with form.ext's registry sections written from nodemode-dev/form.ext-registry's README, SUBMITTING.md and POLICY.md | 0.71.0 | the owner's, as the rest of `catalog/` | catalog/apps |
| Vite, TypeScript, @types/node | as in frontend/package-lock.json | MIT, Apache-2.0, MIT | frontend, build time only |
| Inter variable font | 4 | SIL OFL 1.1 | frontend/public/fonts, shipped with LICENSE-Inter.txt |
| The browser demo (0.62.0): Vite, TypeScript and @types/node pinned as in frontend, and six starter-library font families and the nine stock files already listed under "Starter library", gzipped or encoded into demo/assets/store.js | as in demo/package-lock.json | MIT, Apache-2.0, MIT; the fonts SIL OFL 1.1 and the files CC0-1.0 or Apache-2.0 as listed below | demo, a static folder; since 0.64.0 its built files and its CREDITS.md are also copied into the interface (frontend/dist) the desktop app embeds, unchanged, so the demo opens inside FormPortal |
| The browser demo's sample media (0.62.1): four Pexels photographs, one Pexels video clip, a Musopen piano recording from Wikimedia Commons, a PDF typeset from the photographs, and four verified demo screenshots of sibling Form apps (formvis, formcut, formlit, formwav; their own Apache-2.0 interfaces, with the Pexels, public-domain and NASA media visible in them listed in demo/CREDITS.md), each as a data pack in demo/assets/media/ | per file in demo/CREDITS.md | Pexels License (the photographs and clip), public domain (the recording), Apache-2.0 (the screenshots' interfaces), Pexels, public domain and NASA media as credited (inside the screenshots), SIL OFL 1.1 (Instrument Serif in the PDF); the source page, author and licence of each file are in demo/CREDITS.md | demo, a static folder; since 0.64.0 its built files and its CREDITS.md are also copied into the interface (frontend/dist) the desktop app embeds, unchanged, so the demo opens inside FormPortal |
| The updates demo (0.62.4): the repository's own app icons and Inter face, the catalogue fixtures, and release notes shortened from the Apache-2.0 change logs of formvis, formlit, formskills and formcut; no photographs, video or audio | per row in demos/updates/CREDITS.md | GPL-3.0-only (this repository), SIL OFL 1.1 (Inter), Apache-2.0 (the notes, compatible with GPL-3.0-only) | demos/updates, a static folder; since 0.64.0 its built files and its CREDITS.md are also copied into the interface (frontend/dist) the desktop app embeds, unchanged, so the demo opens inside FormPortal |
| The library demo (0.62.4): eight CC0 photographs from Wikimedia Commons, eight FormEncoder looks, FormVFX text animator presets and FormCut's pulse shader (Apache-2.0, same owner), and twelve open font families, as data packs in demos/library/assets/store.js and thumbnails in demos/library/store/ | per file in demos/library/CREDITS.md | CC0-1.0 (the photographs, checked on each Commons file page through its API), Apache-2.0 (the looks, presets and shader), SIL OFL 1.1 (the fonts); the source page, author and licence of each file are in demos/library/CREDITS.md | demos/library, a static folder; since 0.64.0 its built files and its CREDITS.md are also copied into the interface (frontend/dist) the desktop app embeds, unchanged, so the demo opens inside FormPortal |
| The system web view (WKWebView, WebView2, WebKitGTK) | the operating system's | the operating system's | never shipped |

## Crate audit

Audited 2026-10-23 with `cargo metadata --format-version 1 --locked` on the one Rust workspace (`core`, `cli`, `src-tauri`; Cargo.lock at the repository root, FormPortal 0.44.4). The audit covered the 439 crates linked into a shipped binary through normal dependencies, excluding build-dependencies and proc-macros, on all target platforms. Every crate is MIT, Apache-2.0, MIT OR Apache-2.0, BSD, ISC, Zlib, Unicode, CC0 or a combination of these, except the crates below. No GPL, AGPL or LGPL-only crate is linked. Crates offered as Unlicense OR MIT (aho-corasick, memchr, jiff and others), 0BSD OR MIT OR Apache-2.0 (adler2) and MIT OR Apache-2.0 OR BSD-1-Clause (fiat-crypto) are used under MIT.

## Desktop shell: crates under other licences

Tauri links these crates unedited (no `[patch]` and no vendored copy):

| Crate | Licence | Why it is there |
| --- | --- | --- |
| cssparser 0.37.0, selectors 0.38.0, dtoa-short 0.3.5, option-ext 0.2.0 | MPL-2.0 | Tauri's HTML handling (tauri-utils); used unmodified, source at crates.io |
| ring 0.17.14 | Apache-2.0 AND ISC | TLS for the updater and for ureq (rustls) |
| webpki-roots 0.26.11 and 1.0.9, webpki-root-certs 1.0.9 | CDLA-Permissive-2.0 | root certificates for TLS |
| r-efi 5.3.0 and 6.0.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | used under MIT |

The Linux AppImage also carries the build machine's WebKitGTK, GTK and GLib (LGPL-2.1-or-later) as separate shared libraries.

## Command line and MCP server

`cli/` (the `formportal` command and its `mcp` server) adds no crate beyond those core already uses.

## Starter library (Fonts, Stock and templates)

Since v0.60.0 FormPortal ships a starter library in `frontend/public/store/`, built into the app and listed by `core/data/store-fonts.json` and `store-media.json` (extensions were listed by `store-extensions.json`, which never held a package and was removed in v0.63.1: extensions come only from form.ext-registry). Every file is unmodified from its source except the photographs, which are resized to their published size and stripped of metadata, and the font files, which are renamed only (the fonts themselves are untouched, so no Reserved Font Name is affected).

| Item | Licence | Copyright or author | Source |
|---|---|---|---|
| Inter | OFL-1.1 | Copyright 2020 The Inter Project Authors | https://github.com/google/fonts/tree/main/ofl/inter |
| Manrope | OFL-1.1 | Copyright 2018 The Manrope Project Authors | https://github.com/google/fonts/tree/main/ofl/manrope |
| DM Sans | OFL-1.1 | Copyright 2014 The DM Sans Project Authors | https://github.com/google/fonts/tree/main/ofl/dmsans |
| Space Grotesk | OFL-1.1 | Copyright 2020 The Space Grotesk Project Authors | https://github.com/google/fonts/tree/main/ofl/spacegrotesk |
| Bricolage Grotesque | OFL-1.1 | Copyright 2022 The Bricolage Grotesque Project Authors | https://github.com/google/fonts/tree/main/ofl/bricolagegrotesque |
| Syne | OFL-1.1 | Copyright 2017 The Syne Project Authors | https://github.com/google/fonts/tree/main/ofl/syne |
| Fraunces | OFL-1.1 | Copyright 2018 The Fraunces Project Authors | https://github.com/google/fonts/tree/main/ofl/fraunces |
| Lora | OFL-1.1 | Copyright 2011 The Lora Project Authors, Reserved Font Name "Lora" | https://github.com/google/fonts/tree/main/ofl/lora |
| Instrument Serif | OFL-1.1 | Copyright 2022 The Instrument Serif Project Authors | https://github.com/google/fonts/tree/main/ofl/instrumentserif |
| JetBrains Mono | OFL-1.1 | Copyright 2020 The JetBrains Mono Project Authors | https://github.com/google/fonts/tree/main/ofl/jetbrainsmono |
| IBM Plex Mono | OFL-1.1 | Copyright 2017 IBM Corp., Reserved Font Name "Plex" | https://github.com/google/fonts/tree/main/ofl/ibmplexmono |
| Caveat | OFL-1.1 | Copyright 2014 The Caveat Project Authors | https://github.com/google/fonts/tree/main/ofl/caveat |
| Eight photographs (portrait in a headwrap, coffee at a market, alpine valley, sunset storm cloud, bicycle in snow, peppers, Trajan's Market, tea with lemon) | CC0-1.0 | Wilfredor, DimiTalen, Jebulon, Nayan j Nath on Wikimedia Commons | each item's `source_url` in `core/data/store-media.json` |
| FormCut gentle warm colour LUT | Apache-2.0 | Copyright 2026 NodeAgentc, Inc. | https://github.com/nodemode-dev/formcut/blob/1e9b4f3bb664b7b0fae0ab9d209d9e2d8a3852e9/examples/gentle-warm.cube |

Fonts came from google/fonts at commit 86aced91de05cd4f96a06838124cca45be337b2b; each family's full OFL text is beside its files. CC0 covers copyright only: two photographs show identifiable people and no model release is known, so they are offered for editorial and creative use and the credit line travels with them. Items the formai.tools store adds at run time carry their own licences in the signed store index; FormPortal refuses any licence outside the allow lists in `core/src/fonts.rs` and `core/src/media.rs`.

## Rules

- Permissive licences (MIT, Apache-2.0, BSD, ISC, zlib) anywhere. MPL-2.0 only with its files unedited. LGPL only as a separable binary. Nothing GPL in anything distributed. Nothing AGPL anywhere.
- FormPortal ships no media tools and no models. The apps it installs carry their own ledgers. The only content it ships is the starter library above.
