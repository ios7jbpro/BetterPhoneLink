// Build the Open Android DeX launcher APK, wmd daemon dex, and patched
// scrcpy-server, then stage them where Tauri bundles them.
//
// The desktop ships the launcher as a resource and reinstalls it on every
// connect (see adb.rs, adb_start_launcher). Wiring this into beforeDevCommand /
// beforeBuildCommand guarantees the bundled payloads stay in step with the
// repo's sources while SHA-256 input-hash stamps skip unchanged legs in a few
// milliseconds.
//
// Release builds of the launcher are unsigned (no signingConfig), so they
// cannot be installed — :app:assembleDebug is what ships.
//
// Environment flags:
//   SKIP_LAUNCHER_APK=1   bypass the :app APK build
//   SKIP_WMD_DEX=1        bypass the wmd dex build
//   SKIP_SCRCPY_SERVER=1  bypass the scrcpy-server build
//   FORCE_REBUILD=1       ignore SHA-256 input stamps and rebuild every enabled leg

import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  renameSync,
  statSync,
  writeFileSync,
} from 'node:fs'
import { basename, dirname, join, relative, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const repoRoot = resolve(here, '..', '..')
const launcherDir = join(repoRoot, 'openandroiddex-launcher')
const builtApk = join(launcherDir, 'app', 'build', 'outputs', 'apk', 'debug', 'app-debug.apk')
const bundledApk = resolve(here, '..', 'src-tauri', 'resources', 'bin', 'openandroiddex-launcher.apk')
const stampFile = resolve(here, '..', '.cache', 'apk-build-stamps.json')

const onWindows = process.platform === 'win32'
const gradlew = join(launcherDir, onWindows ? 'gradlew.bat' : 'gradlew')
const forceRebuild = process.env.FORCE_REBUILD === '1'

function hashFile(filePath) {
  return createHash('sha256').update(readFileSync(filePath)).digest('hex')
}

function filesMatch(src, dst, srcHash) {
  if (!existsSync(dst)) return false
  if (statSync(src).size !== statSync(dst).size) return false
  return (srcHash ?? hashFile(src)) === hashFile(dst)
}

function collectFiles(dir, out = []) {
  if (!existsSync(dir)) return out
  const entries = readdirSync(dir, { withFileTypes: true }).sort((a, b) =>
    a.name < b.name ? -1 : a.name > b.name ? 1 : 0
  )
  for (const entry of entries) {
    const full = join(dir, entry.name)
    if (entry.isDirectory()) {
      collectFiles(full, out)
    } else if (entry.isFile()) {
      out.push(full)
    }
  }
  return out
}

function hashInputs(paths) {
  const unique = [...new Set(paths)]
    .map((abs) => ({ abs, rel: relative(repoRoot, abs).replace(/\\/g, '/') }))
    .sort((a, b) => (a.rel < b.rel ? -1 : a.rel > b.rel ? 1 : 0))

  const hash = createHash('sha256')
  for (const { abs, rel } of unique) {
    if (existsSync(abs)) {
      hash.update(`F:${rel}\0`)
      hash.update(readFileSync(abs))
      hash.update('\0')
    } else {
      hash.update(`M:${rel}\0`)
    }
  }
  return hash.digest('hex')
}

function loadStamps() {
  try {
    const parsed = JSON.parse(readFileSync(stampFile, 'utf8'))
    return parsed && typeof parsed === 'object' ? parsed : {}
  } catch {
    return {}
  }
}

function saveStamps(stamps) {
  mkdirSync(dirname(stampFile), { recursive: true })
  writeFileSync(stampFile, `${JSON.stringify(stamps, null, 2)}\n`, 'utf8')
}

// Copying into resources/bin is not enough. At runtime the app resolves its
// resources from the *staged* copy Tauri makes under target/<profile>/resources,
// and tauri-build only refreshes that when its build script re-runs — which it
// does not for these files, because they are not in the rerun-if-changed set it
// emits. Refresh any staged copy that already exists, skipping destinations
// whose size and SHA-256 hash already match so we avoid pointless rewrites and
// mtime bumps.
function stage(built, bundled) {
  const builtHash = hashFile(built)
  let bundledChanged = false
  if (!filesMatch(built, bundled, builtHash)) {
    mkdirSync(dirname(bundled), { recursive: true })
    copyFileSync(built, bundled)
    bundledChanged = true
  }
  const name = basename(bundled)
  for (const profile of ['debug', 'release']) {
    const staged = resolve(here, '..', 'src-tauri', 'target', profile, 'resources', 'bin', name)
    if (!existsSync(dirname(staged))) continue
    if (filesMatch(built, staged, builtHash)) continue
    try {
      copyFileSync(built, staged)
      console.log(`[stage] refreshed ${staged}`)
    } catch (e) {
      // Locked by a running dev instance. Worth saying out loud: the app will
      // keep deploying the stale artifact until it is restarted.
      console.warn(`[stage] could not refresh ${staged} (${e.code}) — restart the dev app`)
    }
  }
  return bundledChanged
}

// Find the Android SDK when ANDROID_HOME is not explicitly exported.
// Every candidate is tested for platforms/ so a stale ANDROID_HOME does not
// mask a valid ANDROID_SDK_ROOT or default Android Studio SDK install.
function androidHome() {
  const home = process.env.HOME || process.env.USERPROFILE || ''
  return [
    process.env.ANDROID_HOME,
    process.env.ANDROID_SDK_ROOT,
    ...(onWindows
      ? [join(process.env.LOCALAPPDATA || join(home, 'AppData', 'Local'), 'Android', 'Sdk')]
      : [join(home, 'Android', 'Sdk')]),
  ].find((dir) => dir && existsSync(join(dir, 'platforms')))
}

const sdk = androidHome()
const buildEnv = { ...process.env }
if (sdk) {
  buildEnv.ANDROID_HOME = sdk
  buildEnv.ANDROID_SDK_ROOT = sdk
}

function runGradle(task) {
  if (!existsSync(gradlew)) {
    console.error(`[launcher-apk] no Gradle wrapper at ${gradlew}`)
    process.exit(1)
  }
  // A .bat is not directly executable via CreateProcess, so it goes through
  // cmd.exe explicitly rather than passing shell: true.
  const [command, args] = onWindows
    ? ['cmd.exe', ['/d', '/s', '/c', gradlew, task, '--console=plain']]
    : [gradlew, [task, '--console=plain']]
  execFileSync(command, args, { cwd: launcherDir, stdio: 'inherit', env: buildEnv })
}

const stamps = loadStamps()

// ── launcher APK (:app only) ────────────────────────────────────────────────
if (process.env.SKIP_LAUNCHER_APK === '1') {
  console.log('[launcher-apk] SKIP_LAUNCHER_APK=1 — keeping the bundled APK as is')
} else {
  const apkHash = hashInputs([
    ...collectFiles(join(launcherDir, 'app', 'src', 'main')),
    join(launcherDir, 'app', 'build.gradle'),
    join(launcherDir, 'build.gradle'),
    join(launcherDir, 'settings.gradle'),
    join(launcherDir, 'gradle.properties'),
    join(launcherDir, 'gradle', 'wrapper', 'gradle-wrapper.properties'),
  ])

  if (!forceRebuild && stamps.launcherApk === apkHash && existsSync(builtApk)) {
    console.log(`[launcher-apk] unchanged (${apkHash.slice(0, 12)}) — skipping :app:assembleDebug`)
  } else {
    console.log('[launcher-apk] building :app:assembleDebug…')
    try {
      runGradle(':app:assembleDebug')
    } catch {
      console.error(
        '[launcher-apk] Gradle build failed. A JDK (JAVA_HOME) and the Android SDK\n' +
          '               (ANDROID_HOME) are required. Set SKIP_LAUNCHER_APK=1 to skip\n' +
          '               this step and keep the APK that is already bundled.'
      )
      process.exit(1)
    }

    if (!existsSync(builtApk)) {
      console.error(`[launcher-apk] Gradle reported success but ${builtApk} is missing`)
      process.exit(1)
    }

    stamps.launcherApk = apkHash
    saveStamps(stamps)
  }

  const changed = stage(builtApk, bundledApk)
  console.log(
    `[launcher-apk] ${changed ? 'bundled' : 'up to date'} ${statSync(bundledApk).size} bytes → ${bundledApk}`
  )
}

// ── wmd: the shell-uid daemon ───────────────────────────────────────────────
// Bundled for the same reason as the APK: adb.rs pushes it on every connect, so
// a stale dex would silently downgrade whatever is on the device. It is not an
// Android project — javac + d8, no Gradle — hence its own build script.
const wmdDir = join(repoRoot, 'openandroiddex-wmd')
const builtDex = join(wmdDir, 'openandroiddex-wmd.dex')
const bundledDex = resolve(here, '..', 'src-tauri', 'resources', 'bin', 'openandroiddex-wmd.dex')

if (process.env.SKIP_WMD_DEX === '1') {
  console.log('[wmd] SKIP_WMD_DEX=1 — keeping the bundled dex as is')
} else {
  const launcherSharedDir = join(
    launcherDir,
    'app',
    'src',
    'main',
    'java',
    'com',
    'ccrstech',
    'openandroiddex',
    'launcher'
  )
  const wmdHash = hashInputs([
    ...collectFiles(join(wmdDir, 'src')),
    join(wmdDir, 'build.cmd'),
    join(wmdDir, 'build.sh'),
    join(launcherSharedDir, 'LinuxStreamEncoder.java'),
    join(launcherSharedDir, 'DexLog.java'),
  ])

  if (!forceRebuild && stamps.wmdDex === wmdHash && existsSync(builtDex)) {
    console.log(`[wmd] unchanged (${wmdHash.slice(0, 12)}) — skipping build`)
  } else {
    console.log('[wmd] building the daemon dex…')
    const [wmdCommand, wmdArgs] = onWindows
      ? ['cmd.exe', ['/d', '/s', '/c', join(wmdDir, 'build.cmd')]]
      : [join(wmdDir, 'build.sh'), []]
    try {
      execFileSync(wmdCommand, wmdArgs, { cwd: wmdDir, stdio: 'inherit', env: buildEnv })
    } catch {
      console.error(
        '[wmd] build failed. Needs the Android SDK (platform android-36 + build-tools d8)\n' +
          '      and a JDK 17+ (JAVA_HOME, or the Android Studio JBR). Set SKIP_WMD_DEX=1 to\n' +
          '      skip this step and keep the dex that is already bundled.'
      )
      process.exit(1)
    }
    if (!existsSync(builtDex)) {
      console.error(`[wmd] build reported success but ${builtDex} is missing`)
      process.exit(1)
    }
    stamps.wmdDex = wmdHash
    saveStamps(stamps)
  }

  const changed = stage(builtDex, bundledDex)
  console.log(`[wmd] ${changed ? 'bundled' : 'up to date'} ${statSync(bundledDex).size} bytes → ${bundledDex}`)
}

// ── scrcpy's server, with the flex display following the screen's pixels ────
const scrcpyDir = join(repoRoot, 'openandroiddex-scrcpy')
const builtServer = join(scrcpyDir, 'build', 'scrcpy-server')
const bundledServer = resolve(here, '..', 'src-tauri', 'resources', 'bin', 'scrcpy-server')

if (process.env.SKIP_SCRCPY_SERVER === '1') {
  console.log('[scrcpy-server] SKIP_SCRCPY_SERVER=1 — keeping the bundled server as is')
} else {
  const scrcpyPatches = existsSync(scrcpyDir)
    ? readdirSync(scrcpyDir)
        .filter((name) => name.endsWith('.patch'))
        .map((name) => join(scrcpyDir, name))
    : []
  const serverHash = hashInputs([
    ...scrcpyPatches,
    join(scrcpyDir, 'build.mjs'),
    join(scrcpyDir, 'desktop-splash-wordmark.png'),
  ])

  if (!forceRebuild && stamps.scrcpyServer === serverHash && existsSync(builtServer)) {
    console.log(`[scrcpy-server] unchanged (${serverHash.slice(0, 12)}) — skipping build`)
  } else {
    console.log('[scrcpy-server] building the server…')
    try {
      execFileSync(process.execPath, [join(scrcpyDir, 'build.mjs')], { stdio: 'inherit', env: buildEnv })
    } catch {
      console.error(
        '[scrcpy-server] build failed. Needs git and network the first time (it clones\n' +
          '               scrcpy at the bundled release), a JDK, and the Android SDK\n' +
          '               (android-36, build-tools with d8 and aidl). Set SKIP_SCRCPY_SERVER=1\n' +
          "               to keep the release's own server."
      )
      process.exit(1)
    }
    if (!existsSync(builtServer)) {
      console.error(`[scrcpy-server] build reported success but ${builtServer} is missing`)
      process.exit(1)
    }
    stamps.scrcpyServer = serverHash
    saveStamps(stamps)
  }

  const changed = stage(builtServer, bundledServer)
  console.log(
    `[scrcpy-server] ${changed ? 'bundled' : 'up to date'} ${statSync(bundledServer).size} bytes → ${bundledServer}`
  )
}

// ── scrcpy's Windows client, with the phone's pointer shapes ────────────────
// Replaced by a rename, never copied over: a scrcpy still running from an
// earlier dev run keeps the file it was started from, where writing into it
// would kill it.
if (onWindows) {
  const clientExe = 'scrcpy.exe'
  const builtClient = join(scrcpyDir, 'build', 'client', 'win64', clientExe)
  if (existsSync(builtClient)) {
    const clientHash = hashFile(builtClient)
    const places = [resolve(here, '..', 'src-tauri', 'resources', 'bin', clientExe)]
    for (const profile of ['debug', 'release']) {
      const bin = resolve(here, '..', 'src-tauri', 'target', profile, 'resources', 'bin')
      if (existsSync(bin)) places.push(join(bin, clientExe))
    }
    for (const to of places) {
      if (filesMatch(builtClient, to, clientHash)) continue
      try {
        mkdirSync(dirname(to), { recursive: true })
        copyFileSync(builtClient, `${to}.new`)
        chmodSync(`${to}.new`, 0o755)
        renameSync(`${to}.new`, to)
        console.log(`[scrcpy-client] pointer shapes: staged ${to}`)
      } catch (e) {
        console.warn(`[scrcpy-client] could not stage ${to} (${e.code}) — restart the dev app`)
      }
    }
  } else {
    // CI lays its own build straight into resources/bin; say what is there, not a guess.
    const bundled = resolve(here, '..', 'src-tauri', 'resources', 'bin', clientExe)
    let shapes = false
    try {
      shapes = readFileSync(bundled).includes('Pointer shapes: read from stdin')
    } catch {
      // no client bundled at all: the build's own checks say so
    }
    console.log(
      shapes
        ? `[scrcpy-client] ${bundled} already takes pointer shapes`
        : `[scrcpy-client] the bundled client does not take pointer shapes — the cursor stays an\n` +
            `               arrow over window edges (openandroiddex-scrcpy/build-client.sh ` +
            `win64 builds one, which the next run stages)`
    )
  }
}
