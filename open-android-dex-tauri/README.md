# BetterPhoneLink (Tauri v2, Windows)

Samsung-DeX-style desktop and native phone-app windows for Android phones on
**Windows 10 / 11**. Forked from Open Android DeX.

## Stack

- **Tauri v2** (Rust backend, `BetterPhoneLink.exe`) + React 19 + TypeScript + Vite + Tailwind v4
- Bundled Windows **adb** + patched **scrcpy** + the ~1.76 MB pure-Java universal
  launcher APK (`openandroiddex-launcher.apk`) + `openandroiddex-wmd.dex` in
  `src-tauri/resources/bin/` (git-ignored — see `.gitignore` for which Windows
  scrcpy archive to unpack there)
- Native Win32 / Direct3D 11 / Media Foundation / Direct2D app-window renderer,
  Windows toast notifications, game controller forwarding (`gilrs` over
  `Windows.Gaming.Input`), and Precision Touchpad gesture hooks
- On-demand Linux installer (`src-tauri/src/linux_app.rs`): downloads the
  standalone `BetterPhoneLink-Linux.apk` (package `com.ccrstech.linuxondroid`)
  from **https://github.com/ios7jbpro/BetterPhoneLink-Linux** GitHub Releases
  over Windows WinHTTP, caches it locally, and installs it via ADB from the
  Apps tab's **Linux** tile or the menu's **Install / Update Linux on phone** item
- Tauri plugins: `opener`, `store`, `log`, `single-instance`, `clipboard-manager`

## Develop

```powershell
npm install
npm run tauri dev
```

Requires **Windows 10/11**, **Node ≥ 20**, **Rust (stable)**, **VS Build Tools
with the C++ workload**, **JDK 17+**, and the **Android SDK** (platform
`android-36`, build-tools with `d8` and `aidl`). Set `ANDROID_HOME` if the SDK
is not in `%LOCALAPPDATA%\Android\Sdk`, and `JAVA_HOME` if you do not have
Android Studio's JBR.

`npm run tauri dev` runs `npm run apk` (`scripts/build-launcher-apk.mjs`) before
starting Vite and Cargo. It builds and stages:

1. `openandroiddex-launcher.apk` (`:app:assembleDebug` — pure-Java universal APK)
2. `openandroiddex-wmd.dex` (uid-2000 window daemon)
3. `scrcpy-server` (patched from upstream scrcpy)

### Fast incremental builds & env flags

`scripts/build-launcher-apk.mjs` hashes each leg's inputs (SHA-256) into
`.cache/apk-build-stamps.json` and skips unchanged legs in a few milliseconds.
Environment overrides:

| Variable | Effect |
|---|---|
| `FORCE_REBUILD=1` | Ignore SHA-256 input stamps and rebuild every enabled leg |
| `SKIP_LAUNCHER_APK=1` | Skip the `:app` Gradle APK build and keep the bundled APK |
| `SKIP_WMD_DEX=1` | Skip the `openandroiddex-wmd.dex` build |
| `SKIP_SCRCPY_SERVER=1` | Skip the patched `scrcpy-server` build |

For frontend-only work with no JDK or Android SDK:

```powershell
$env:SKIP_LAUNCHER_APK="1"; $env:SKIP_WMD_DEX="1"; $env:SKIP_SCRCPY_SERVER="1"
npm run tauri dev
```

## Build

```powershell
npm run tauri build
```

Produces the Windows NSIS installer under `src-tauri/target/release/bundle/nsis/`
and `BetterPhoneLink.exe` under `src-tauri/target/release/`.

### Build pipeline optimizations

- **Rust library output:** `[lib] crate-type = ["rlib"]` in `src-tauri/Cargo.toml`
  avoids building unnecessary `cdylib`/`staticlib` targets.
- **Profile tuning:** `[profile.dev]` uses `debug = "line-tables-only"` with
  `[profile.dev.package."*"] debug = 0`; `[profile.release]` uses
  `debug = false`, `strip = "symbols"`, and `opt-level = "s"`.
- **Fast linking:** `src-tauri/.cargo/config.toml` configures rustc's bundled
  `rust-lld` linker for `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`.
- **Gradle tuning:** `../openandroiddex-launcher/gradle.properties` enables
  `org.gradle.caching=true`, `org.gradle.parallel=true`,
  `org.gradle.vfs.watch=true`, and `org.gradle.configuration-cache=true`.
- **Payload stamp caching:** `scripts/build-launcher-apk.mjs` skips unchanged
  APK/DEX/scrcpy-server builds via SHA-256 input hashes and only refreshes
  staged resource copies when content hashes differ.

## Glass design tokens

The UI reads CSS variables set in `src/index.css` — driven live by the settings
surface:

| Variable | Purpose |
|---|---|
| `--glass-blur` | Blur intensity |
| `--surface-alpha` | Surface transparency |
| `--item-radius` | Item rounding |
| `--accent` | Accent color |
