#!/usr/bin/env node
// The window daemon's reading of the lock screen (WindowDump.java) against
// captured `dumpsys window -a` listings: the credential window it finds, and
// whether Android hides that window from pictures (FLAG_SECURE).
//
//   node test/apps-keyguard-test.mjs
//
// The MIUI fixture is a Redmi Note 8 Pro (MIUI 12.5, Android 11) with its
// bouncer up: MIUI draws the password prompt in NotificationShade and marks
// that window SECURE, which is what made "Attempt to unlock remotely" open no
// Phone display. The Samsung one is a Galaxy S25 Ultra (Android 17), whose
// Bouncer is a window of its own with a hexadecimal flag mask. The shade
// fixture is the same Redmi locked with no bouncer, which must not be secure.
//
// Needs a JDK.

import { spawnSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..");
const WMD = path.join(ROOT, "openandroiddex-wmd/src/com/ccrstech/openandroiddex/wmd");

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "oadx-keyguard-"));
process.on("exit", () => fs.rmSync(tmp, { recursive: true, force: true }));

const javac = spawnSync(
  "javac",
  [
    "-nowarn",
    "-encoding",
    "UTF-8",
    "-d",
    tmp,
    path.join(WMD, "WindowDump.java"),
    path.join(HERE, "apps-keyguard/WindowDumpCheck.java"),
  ],
  { encoding: "utf8" },
);
if (javac.status !== 0) {
  console.log(javac.stdout + javac.stderr);
  console.log("  FAIL the daemon's WindowDump compiles on a JVM");
  process.exit(1);
}

const fixture = (name) => path.join(HERE, "apps-keyguard", name);
const run = spawnSync(
  "java",
  [
    "-Dstdout.encoding=UTF-8",
    "-cp",
    tmp,
    "com.ccrstech.openandroiddex.wmd.WindowDumpCheck",
    // MIUI's bouncer: the shade keeps focus and Android marks it SECURE.
    fixture("miui-begonia-bouncer.txt"),
    "Window{ab456db mode=0 rootTaskId=1 u0 NotificationShade}",
    "true",
    // The same phone locked with no prompt: the shade is the host, not secure.
    fixture("miui-begonia-shade.txt"),
    "Window{ab456db mode=0 rootTaskId=1 u0 NotificationShade}",
    "false",
    // Android 17's separate Bouncer, its flags a hexadecimal mask.
    fixture("samsung-s25-bouncer.txt"),
    "Window{603e550 u0 Bouncer}",
    "true",
  ],
  { encoding: "utf8" },
);

let passed = 0;
let failed = 0;
console.log("the window daemon's lock screen reading, by captured dumps");
// CRLF from a JVM on Windows: split on either, or nothing matches and it is a pass.
for (const line of run.stdout.split(/\r?\n/)) {
  const m = /^(ok|FAIL) (.*)$/.exec(line);
  if (!m) continue;
  if (m[1] === "ok") passed++;
  else failed++;
  console.log(`${m[1] === "ok" ? "  ok  " : "  FAIL"} ${m[2]}`);
}
if (run.status !== 0 && !run.stdout.includes("done ")) {
  console.log(run.stderr);
  failed++;
}
console.log(`\n${passed} passed, ${failed} failed`);
// Nothing checked is not a pass.
process.exit(failed || !passed ? 1 : 0);
