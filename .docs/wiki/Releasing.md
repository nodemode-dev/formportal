# Releasing

Before the bump, run `./formportal scores` so the benchmark scores built into FormPortal are the newest ([[Benchmarks]]).

1. Bump every version site in one commit, `chore(release): X.Y.Z`, the last commit of the branch. The v0.85.1 release commit (`git show --stat 5c92cc4`) changed: `core/Cargo.toml`, `cli/Cargo.toml`, `src-tauri/Cargo.toml`, `Cargo.lock`, `src-tauri/tauri.conf.json`, `frontend/package.json` and `frontend/package-lock.json` (both fields), the README's two badges, the version lines of the HASHOUT logs (`android/`, `cli/`, `core/`, `demo/`, `design/`, `frontend/`, `src-tauri/`), the version shown in the three demos (`demo/index.html`, `demos/library/index.html`, `demos/updates/index.html`), and the `CHANGELOG.md` section.
2. Land it on `main` through a pull request that the owner's `fpush` signs, opens and merges with a merge commit once CI passes. Never squash.
3. The owner runs `formai-build`, which creates or moves `compile_vX.Y.Z` to main's head (by hand: `git push origin main:refs/heads/compile_vX.Y.Z`). FormPortal builds nothing in this repository.
4. formcompiler (`nodemode-dev/formcompiler`) checks that `src-tauri/tauri.conf.json` names X.Y.Z and that `ci.yml` passed on that exact commit, then builds macOS (`setup/build_macos_app`), Linux (`setup/build_linux_app`) and Windows (`setup\build_windows_app.bat`), and runs the experimental `android` extra, `setup/build_android "$FORMCOMPILER_VERSION"` with Node 22, Java 17 and Rust for `aarch64-linux-android`, which adds `formportal-X.Y.Z-android-arm64.apk`. An APK failure never blocks the desktop release.
5. After each desktop build formcompiler runs `setup/package_release.py --platform ... --arch ...`, then `setup/package_release.py --finish`, which names the installers `formportal-[version]-[system]-[arch]` with `manifest.json` and `SHA256SUMS`, and drafts the release `vX.Y.Z` on this repository with them and the APK. Review the draft and publish it. formcompiler's signed family catalogue, the one FormPortal reads by default, then lists it with its sizes and hashes.

macOS disk images are signed and notarised once formcompiler's Apple identity is set; until then they are ad hoc signed and the first start goes through Privacy and Security, Open Anyway. Windows builds are not code signed yet.

## Targets

macOS Apple silicon (`macos-latest`) and Intel (`macos-15-intel`), Linux x86-64 (`ubuntu-22.04`) and ARM64 (`ubuntu-22.04-arm`), Windows x86-64 (`windows-latest`) and ARM64 (`windows-11-arm`), the runner labels GitHub documents for hosted runners.

## FormPortal's own updates

1. Make an updater key pair once: `npx @tauri-apps/cli signer generate -w ~/.tauri/formportal.key`.
2. In formcompiler's repository settings, never FormPortal's: secret `TAURI_SIGNING_PRIVATE_KEY` (the private key's text) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, and variable `FORMPORTAL_UPDATER_PUBKEY` (the public key's text).
3. With both set, formcompiler builds updater bundles and signatures, and `package_release.py --finish` writes `latest.json` with download addresses in formcompiler's public download store, `https://dl.formai.studio/formportal/[version]/[file]`, where formcompiler's feed copies every release's files. Installed copies read it from `https://dl.formai.studio/formportal/updates/latest.json` (`plugins.updater.endpoints` in `src-tauri/tauri.conf.json`), which the feed refreshes on each stable release. Without them, releases build as before and FormPortal's Settings says updates are not set up.

`latest.json` needs one entry for each way FormPortal can be installed, because an installed copy takes only its own kind of file:

| Entry | File | Read by |
| --- | --- | --- |
| `darwin-aarch64`, `darwin-x86_64` | `-update.app.tar.gz` | macOS |
| `windows-aarch64`, `windows-x86_64` | `-setup.exe` | Windows |
| `linux-aarch64`, `linux-x86_64` | `.AppImage` | the AppImage |
| `linux-aarch64-deb`, `linux-x86_64-deb` | `.deb` | the `.deb` |
| `linux-aarch64-rpm`, `linux-x86_64-rpm` | `.rpm` | the `.rpm` |

A copy from the `.deb` or `.rpm` looks for its own entry first and falls back to the plain Linux one, which it then refuses with "invalid updater binary format". `package_release.py` stops the build when one Linux package has an update signature and another has none. After publishing, `curl -s https://dl.formai.tools/formportal/updates/latest.json` must list ten entries.
