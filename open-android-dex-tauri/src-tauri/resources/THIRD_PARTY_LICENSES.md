# Third-party software bundled with BetterPhoneLink

BetterPhoneLink is a Windows + Android fork of **Open Android DeX**
(https://github.com/dotnetdreamer/open-android-dex), copyright © 2026 Idrees
Khan, and uses its phone-side launcher app and window daemon. Both Open Android
DeX and the modifications made in BetterPhoneLink are distributed under the
**GNU General Public License, version 3 or later**. The works listed below are
independent projects distributed alongside it — in `resources/bin` on Windows
or compiled into `BetterPhoneLink.exe`. The bundled launcher APK
(`openandroiddex-launcher.apk`) is a pure-Java universal Android APK with no
bundled third-party native libraries. Each work below keeps its own licence and
its own copyright holders; none of them is a work of this project.

---

## scrcpy 5.0.1

Copyright © Genymobile, Romain Vimont and contributors.
Licensed under the **Apache License, Version 2.0**.
Source: https://github.com/Genymobile/scrcpy

Files (Windows): `scrcpy.exe`, `scrcpy-server`, `LICENSE.txt`

`scrcpy-server` is not the release's own file: it is built from scrcpy's source
at that release with patches by this project in `openandroiddex-scrcpy/`:
`display-scale.patch` (a resizable display follows its window in the computer
screen's pixels), `desktop-splash.patch` (the desktop opens on a splash rather
than a black window), `desktop-wake.patch` (a sleeping phone is woken before
the desktop's display is made), `flex-encoder-limit.patch` (resizable display
sizes stay within encoder limits), `desktop-rotation.patch` (clears desktop
rotation lock on exit), `desktop-fps.patch` (reports streamed FPS to the window
daemon), and `desktop-mouse.patch` (treats left-button drags on the desktop
display as mouse events). The files they change say so.

Neither is `scrcpy.exe`, the Windows client: it is built from scrcpy's source
at that release, by scrcpy's own release scripts, with patches by this project
in `openandroiddex-scrcpy/`: `pointer-shapes.patch` (the desktop window's
cursor takes the shape the phone asks for, such as a double arrow over a
window's resize edge) and `hover-leave.patch` (ends Android hover when the
pointer leaves the window). The files they change say so. Everything else in
the Windows release archive — adb, the Windows libraries, the images — is the
release's own.

The scrcpy release archive also carries the Windows DLLs listed under
"Libraries bundled by scrcpy" below, which are **not** Apache-2.0.

## Android Debug Bridge (adb)

Part of the Android Open Source Project platform tools.
Copyright © The Android Open Source Project.
Licensed under the **Apache License, Version 2.0**.
Source: https://android.googlesource.com/platform/packages/modules/adb/

Files (Windows): `adb.exe`, `AdbWinApi.dll`, `AdbWinUsbApi.dll`

Shipped as part of the Windows scrcpy release archive above.

### Apache License 2.0

scrcpy and adb are distributed under the Apache License, Version 2.0. You may
obtain a copy of the licence at:

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software distributed
under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
CONDITIONS OF ANY KIND, either express or implied.

---

## Libraries bundled by scrcpy

These ship inside the Windows scrcpy release archive as separate DLLs beside
`scrcpy.exe`. They are listed separately because they are **not** covered by
scrcpy's Apache-2.0 licence.

### FFmpeg 9.0.2

Copyright © the FFmpeg developers.
Licensed under the **GNU Lesser General Public License, version 2.1 or later**
(portions are GPL-2.0-or-later when built with GPL-enabled options).
Source: https://ffmpeg.org/download.html

Files (Windows): `avcodec-63.dll`, `avformat-63.dll`, `avutil-61.dll`,
`swresample-7.dll`

    https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html

### dav1d 1.5.4

Copyright © VideoLAN and dav1d authors.
Licensed under the **BSD 2-Clause licence**.
Source: https://code.videolan.org/videolan/dav1d

The AV1 decoder. It has no file of its own: it is compiled into
`avcodec-63.dll`.

### SDL3 3.4.18

Copyright © Sam Lantinga and contributors.
Licensed under the **zlib licence**.
Source: https://github.com/libsdl-org/SDL

Files (Windows): `SDL3.dll`

### libusb 1.0.30

Copyright © the libusb contributors.
Licensed under the **GNU Lesser General Public License, version 2.1 or later**.
Source: https://github.com/libusb/libusb

Files (Windows): `libusb-1.0.dll`

### scrcpy images

`scrcpy.png` and `disconnected.png` in `resources/bin` are scrcpy's own
application icon and its "phone disconnected" picture, from the scrcpy release
archive. A copy of `disconnected.png` is also in `resources/icon`, where the
desktop window shows it when the phone disconnects (the `scrcpy.png` beside it
there is this project's own logo, under the file name scrcpy loads).
Copyright © the scrcpy authors; Apache License, Version 2.0.

---

## Compiled into `BetterPhoneLink.exe` (Windows)

### gilrs 0.11.2 and gilrs-core 0.6.8

Copyright © the gilrs project contributors.
Licensed under the **Apache License, Version 2.0** or the **MIT licence**, at
your option.
Source: https://gitlab.com/gilrs-project/gilrs

Reads game controllers for the phone apps' windows (`doc/game-mode.md`) via
`Windows.Gaming.Input`. It has no file of its own: it is compiled directly into
`BetterPhoneLink.exe`.

### SDL_GameControllerDB

Copyright © 1997-2025 Sam Lantinga and the SDL_GameControllerDB contributors.
Licensed under the **zlib licence**.
Source: https://github.com/mdqinc/SDL_GameControllerDB

The controller mappings `gilrs` carries, compiled into `BetterPhoneLink.exe`
with it so PlayStation and Switch controllers map as Xbox ones do.

---

## Optional standalone Linux app (not bundled)

The optional on-phone Linux, Docker, remote-access, and WebRTC/browser stack
(`BetterPhoneLink-Linux.apk`, package `com.ccrstech.linuxondroid` — which
includes PRoot, QEMU, Mesa/Turnip/radv-xclipse, virglrenderer, Ubuntu Base,
cloudflared, and related components) is **not** bundled with BetterPhoneLink.
It is maintained and licensed separately at:

    https://github.com/ios7jbpro/BetterPhoneLink-Linux

BetterPhoneLink only downloads `BetterPhoneLink-Linux.apk` on demand from that
repository's GitHub Releases (over Windows WinHTTP) if the user explicitly
chooses to install Linux on their phone.

---

## Source availability

For the GPL- and LGPL-licensed works above (`FFmpeg` and `libusb`, plus the
patched `scrcpy` binaries), the corresponding upstream source is available from
each project's upstream URL listed in its section. Our scrcpy patches and build
scripts live in `openandroiddex-scrcpy/`.
