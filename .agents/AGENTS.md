# Agent Guide

BetterPhoneLink (forked from Open Android DeX) is an original **Windows + Android**
project: the Windows PC app, the pure-Java universal launcher APK (`:app`, ~1.76 MB),
the uid-2000 window daemon (`openandroiddex-wmd`), and our scrcpy patches are all
maintained here. Nothing in this repository is derived from another product's source.

- **Windows + Android only.** macOS/Linux desktop builds and postmarketOS (`pmos`)
  support have been removed.
- **Standalone Linux stack lives elsewhere.** The heavy on-phone Linux / Docker /
  Remote / WebRTC stack (~180 MB of native binaries and assets) has been extracted
  into **https://github.com/ios7jbpro/BetterPhoneLink-Linux** (`BetterPhoneLink-Linux.apk`,
  package `com.ccrstech.linuxondroid`). The Windows app downloads it on demand from
  that repository's GitHub Releases via WinHTTP (`src-tauri/src/linux_app.rs`),
  caches it locally, and installs it over ADB when the user selects the Apps tab's
  **Linux** tile or the menu's **Install / Update Linux on phone** item.

## Architecture rules

These are settled and expensive to relitigate — see `doc/custom-titlebar-v2.md`
for the measurements behind them.

- **Privilege separation is fixed.** `openandroiddex-wmd` (uid 2000) is the sole
  holder of `MANAGE_ACTIVITY_TASKS`. It does task enumeration, bounds, z-order,
  focusability and caption-strip reservation — no UI, no policy. All policy and
  rendering live in `CaptionService` in the launcher APK.
- **Window chrome is a child of the task's own caption window**
  (`attachAccessibilityOverlayToWindow`). The two alternatives were built and
  measured worse: inside the app window it is invisible below One UI's caption
  at z=30000; as a display-level overlay it needs manual repositioning with
  visible drag lag.
- **`applyTransaction(setBounds)` is the per-frame drag mover** (~2.5 ms, skips
  the transition queue). `startNewTransition` / the `RESIZE` verb is for one-shot
  user resizes, so bounds and caption inset land in one relayout.
- **Launcher → PC commands must not ride the `content query` queue** (~990 ms per
  round; it boots a JVM per invocation). Use the resident daemon on loopback TCP
  7191 (~0.35 ms).
- **One shared desktop display, real Android freeform windows.** Per-app virtual
  displays are out of scope: they hit the encoder-instance ceiling, break
  cross-app drag and drop, and would delete the launcher.

## UI rules

- The UI reads CSS variables from `open-android-dex-tauri/src/index.css` —
  `--glass-blur`, `--surface-alpha`, `--item-radius`, `--accent` — driven live by
  the settings surface. Change those, not hard-coded values.
- The taskbar is fixed at 52dp, and "maximized" must not fill the display exactly.
- **A titlebar and its window must never visibly separate.** A trailing window
  reads as a slow machine; detached chrome reads as broken.

## New / existing logic changes

- Read the relevant design record in `doc/` before writing new window-management
  logic. `doc/custom-titlebar-v2.md` is the current one; `custom-titlebar.md` and
  `custom-titlebar-proposal.md` are superseded, kept for the reasoning.
- Competitive analysis of a third-party closed-source product, and the decompiled
  sources behind it, are kept **locally only** and are deliberately untracked (see
  `.gitignore`). They are reference material about someone else's app, not prior
  art for ours — never copy from them, never let them set our design, and never
  commit them. If you do not have them locally, you are not missing anything you
  need.

## Testing & build pipeline

- Run the app with `npm run tauri dev` from `open-android-dex-tauri/`. That is the
  only flow that stages the payloads and applies permissions in the order that
  matters — never hand-launch scrcpy or sideload the APK to test.
- `open-android-dex-tauri/scripts/build-launcher-apk.mjs` (`npm run apk`) builds
  the `:app` launcher APK, `openandroiddex-wmd.dex`, and patched `scrcpy-server`,
  skipping unchanged legs via SHA-256 input-hash stamps in `.cache/apk-build-stamps.json`.
  Use `FORCE_REBUILD=1` to bypass stamps, or `SKIP_LAUNCHER_APK=1`,
  `SKIP_WMD_DEX=1`, and `SKIP_SCRCPY_SERVER=1` to skip individual legs.
- Rust builds use `[lib] crate-type = ["rlib"]`, tuned dev/release debuginfo and
  symbol-stripping profiles (`src-tauri/Cargo.toml`), and the bundled `rust-lld`
  linker (`src-tauri/.cargo/config.toml`). Gradle builds enable caching,
  parallelism, VFS watching, and configuration cache (`openandroiddex-launcher/gradle.properties`).
- When phones that are not under test are plugged in (someone else's, or ones
  another session is using), start the app with `OADX_ONLY_PHONES` naming the
  phone under test: its serial as `adb devices` shows it, or its `ro.serialno`,
  which also matches it on wireless debugging. Several go with commas. Without it,
  starting the app touches every attached phone: it switches off the child-process
  limit, pushes a helper and starts its app server and notifications, calls
  remembered Wi-Fi phones back, and can open a desktop on the first phone that is
  ready. With it, the other phones are left out of the device list and the log says
  `phones: leaving … alone`.
- Always kill any server or port you launch when you are done.
- The launcher's desktop windows have unit tests that run on the computer
  (Robolectric): `./gradlew :app:testDebugUnitTest` from `openandroiddex-launcher/`,
  with `JAVA_HOME` set to Android Studio's `jbr`. They build the real activities at
  a desktop's size. `DesktopWindowsTest` reads the desktop windows from the
  manifest, so a new window fails there unless it wears a bar, keeps clear of it,
  and has a taskbar tile and a Task Manager row. `DesktopRaiseTest` runs a fake
  window daemon on 127.0.0.1:7191: run it with no PC app session open, since the
  PC app forwards that port.
