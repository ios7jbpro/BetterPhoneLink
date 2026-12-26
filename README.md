<div align="center">

<img src="doc/img/logo.png" width="112" height="112" alt="BetterPhoneLink">

# BetterPhoneLink

> **BetterPhoneLink is a Windows + Android fork of [Open Android DeX](https://github.com/dotnetdreamer/open-android-dex)**
> by Idrees Khan, GPL-3.0-or-later. It focuses on Windows 10/11 desktop
> integration (a tray icon and flyout, phone batteries, a Windows 11 look,
> native Win32/D3D11 app windows, and more) and ships Open Android DeX's
> lightweight (~1.76 MB) pure-Java universal launcher APK and window daemon.
> The heavy on-phone Linux / Docker / Remote / WebRTC stack (~180 MB of native
> binaries and assets) has been extracted into the standalone public repository
> **[BetterPhoneLink-Linux](https://github.com/ios7jbpro/BetterPhoneLink-Linux)**
> and can be downloaded and installed onto your phone on demand from the app.

### Your phone is already a computer. This gives it a desktop

Connect your Android phone to your Windows PC to use a real desktop on your
screen, with a taskbar, an app drawer, and windows you can drag, resize and
snap side by side

Unplug it and your phone goes back to being a phone

Or install **Open Android DeX directly on your phone** and use it without a PC.
Run the launcher on the phone itself or on a compatible external monitor.

[![Download](https://img.shields.io/github/v/release/dotnetdreamer/open-android-dex?label=Download&style=for-the-badge&color=2ea043)](https://github.com/dotnetdreamer/open-android-dex/releases/latest)
[![Licence](https://img.shields.io/badge/Licence-GPL--3.0-blue?style=for-the-badge)](LICENSE)
[![Platform](https://img.shields.io/badge/Android%20%7C%20Windows-lightgrey?style=for-the-badge)](https://github.com/dotnetdreamer/open-android-dex/releases/latest)

**Free. Open source. No account. No subscription. No root**


<a href="https://youtu.be/oD22eESSDv4" title="Watch the demo on YouTube">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="doc/img/demo-video-dark.jpg">
    <img src="doc/img/demo-video.jpg" alt="Play the Open Android DeX demo video on YouTube (4:09)" width="100%">
  </picture>
</a>

</div>

---

## Top features

- **Your phone becomes a computer** when you plug it into your Windows PC
- **Open apps side by side** and move or resize them, just like on a laptop
- **Use any phone app on your computer**, like WhatsApp, without opening the whole desktop
- **Play your phone's games on your computer**, with a controller, or with your keyboard and mouse
- **Get your messages and calls on your computer**, and reply or answer without picking up your phone
- **Copy and paste between your phone and computer**, and drag files onto your phone
- **Send anything from your phone to your computer** from the share menu, and see new photos there as you take them
- **Use your phone as a touchpad** to move the mouse and click
- **Pull out the cable and keep working** over Wi-Fi
- **Works without a computer too**, right on your phone or on a monitor
- **Optional Ubuntu Linux, Docker & remote access on your phone**, installed on demand from **[BetterPhoneLink-Linux](https://github.com/ios7jbpro/BetterPhoneLink-Linux)** without bloating the ~1.76 MB launcher APK
- **Make it yours** with themes, wallpapers, nine languages and a Windows 11 look
- **Works on almost any Android phone** with Android 8 or newer, not just Samsung
- **Your phone goes back to normal** when you are done
- **Free and open source**, with no account, no subscription and no root

---

## Get started

### On a Windows PC

1. **Download** the Windows installer or portable zip and run BetterPhoneLink
2. **Turn on USB debugging** on your phone. Go to Settings, then About phone,
   tap *Build number* seven times, go back, open Developer options and switch on
   USB debugging
3. **Plug the phone in** and tap *Allow* when it asks

Select **Open desktop** on the Desktop tab when your phone is ready. The desktop
app installs the lightweight (~1.76 MB) pure-Java phone-side launcher for you.
Everything it needs comes inside the download.

> **The PC setup works with Android 8 or newer.** You do not need a Samsung,
> a special cable, a monitor, or root.

### On Android, without a PC

1. **Download `OpenAndroidDeX-Launcher-v<version>.apk`** from the latest release
   using your phone's browser
2. **Open the APK and install it.** If Android asks, allow your browser or file
   manager to *install unknown apps*
3. **Launch Open Android DeX** from your phone's app list. You can use it on the
   phone's screen, or connect a compatible monitor and open it there, including
   inside Samsung DeX

The standalone launcher (~1.76 MB pure-Java universal APK) includes the app
drawer, widgets, settings, and file transfer. **No PC, USB debugging or root is
needed.** You can also choose it as your default home app when prompted, so the
phone's Home button or gesture returns to Open Android DeX.

To keep the dock or taskbar visible over other apps, allow **Display over other
apps** for Open Android DeX in Android settings. Tap the notification bell to
enable notification access if you want notifications in the launcher. Enable
the Open Android DeX accessibility service for the Mouse touchpad.

**Window support depends on your phone.** On a monitor, standalone mode uses
the phone's own desktop mode and window controls, such as Samsung DeX. An
external monitor needs compatible video output and an adapter. On the phone's
screen, apps may open fullscreen if Android does not support freeform windows.
Open Android DeX's custom title bars require the PC app and Android 14 or newer.

For **Ubuntu Linux, Docker, and remote/browser access on your phone**, install
`BetterPhoneLink-Linux.apk` (`com.ccrstech.linuxondroid`) from
**[BetterPhoneLink-Linux](https://github.com/ios7jbpro/BetterPhoneLink-Linux)** —
or install it in one click from BetterPhoneLink on Windows. See
[the Linux section below](#optional-ubuntu-linux-docker-and-remote-access-on-your-phone)
for details.

---

## What you get

### A desktop that behaves like one

This is not a copy of your phone screen stretched out. It is a desktop, running
at your monitor's size, sitting next to your other windows.

- **A taskbar** along the bottom with your open apps, a clock and calendar, a
  battery indicator, and quick switches for Wi-Fi, Bluetooth, mobile data,
  airplane mode, torch and rotation, plus one that turns the phone's own screen
  off while the desktop keeps running
- **Your phone's notifications**, on the desktop. They pop up in the bottom
  corner as they arrive, the way your computer's own do, and stay in a bell at
  the far right of the taskbar with a count on it. Each one carries the same
  buttons the phone would give you — reply, mark as read, whatever the app
  offers. **A call comes in and a banner drops down across the top with Answer
  and Decline**, so you never have to go and find the handset
- **Volume and what's playing** in the quick settings panel. Sliders for media
  and ringer, and play, pause and skip for whatever the phone is playing
- **Your phone as a touchpad.** While the desktop is open, a notification on the
  phone turns its screen into a touchpad for it: slide a finger to move the
  pointer, tap to click, two fingers to scroll or right-click, and three-finger
  swipes for the gestures you have chosen — show what is open, clear to the
  desktop, step through your windows. It is under Touchpad in quick settings
  too
- **Proper windows.** Every app gets a title bar with close, minimise, maximise
  and snap left or right, plus the same Back, ☰ and speaker buttons as the app
  windows on your computer. Back goes to that window's app, even if another
  window was in front. ☰ has Copy, Paste, Phone size, Tablet size and Use phone
  as touchpad, and the speaker picks where the sound plays. Drag them where you
  want. On Android 14 and newer, resize them from any edge or corner: the grab
  area reaches past the window's border, and your pointer turns into a resize
  arrow over it. Put two apps side by side and get something done
- **A way out of full screen apps.** The desktop's own window has
  Back, Home and Recent apps buttons at the left end of its title bar. They work
  even when an app covers the whole desktop and its taskbar, like a video made
  full screen. With the desktop itself full screen, move the mouse to the top
  middle of the screen to find them
- **Windows stay where you put them.** Move an app or resize it, and that is
  where it opens next time. Every app remembers its own spot
- **An app drawer** you can search, and a desktop you can drop shortcuts onto
- **Your home screen widgets**, the real ones, live and working, on the desktop.
  Your calendar, your music, your weather. Click inside one and the app opens in
  a window instead of taking over the screen
- **Drag files from your computer** onto the phone. App files install
  themselves
- **Two looks.** A DeX style desktop, or a Windows 11 style one with a Start
  button. Switch between them in one click

Open the app drawer and the built-in tools (Settings, File transfer, and Task
Manager) sit at the top, above everything else you have installed. File transfer
shows your computer's files next to your phone's so you can copy between them.

### Or just your apps, each in its own window

Sometimes you only want WhatsApp or your calendar on the big screen, not a
whole desktop. Open the **Apps** tab on your computer and you will see the apps
on your phone, with their real names and icons. Click one and it opens in its
own window, right next to your other programs. It is usually there in under
half a second.

![The Apps tab listing the phone's apps, with Clock and Google Maps open in windows of their own](doc/img/apps-on-pc.png)

- **They behave like your computer's own windows.** Move them, resize them,
  snap them side by side, minimise them. Each app gets its own button on the
  taskbar
- **Pin an app and it opens from there, like any other.** Click it on your
  taskbar, even after a restart, even with BetterPhoneLink
  closed: it starts by itself and you get just that app's window. If your phone
  takes a moment to connect, BetterPhoneLink shows you what it is waiting for.
  Pins keep working when you move the portable version or swap it for a newer
  one: run the new copy once and they follow it
- **Phone or tablet, you choose.** A window opens the shape of a phone, and the
  app looks the way it does on your phone. Make the window bigger and an app
  that has a tablet look can change to it, with more room for what you are
  doing. Many apps change, some at their own sizes, and some never do.
  ☰ → **Tablet size** makes the window a tablet's size in one click, and
  ☰ → **Phone size** goes back. Each app opens at the size you last left it,
  or as big as fits if your screen is smaller. Your phone's own screen is not
  changed
- **Use your mouse and keyboard.** Click, scroll and type, in your own keyboard
  layout. Copy something on your computer and paste it into the phone app, or
  the other way round
- **One clipboard, both ways.** What you copy on your computer is on your phone
  the moment you copy it, so it is in your phone keyboard's clipboard history
  too, and what you copy in a phone app is in your computer's (Win+V on
  Windows). A password your password manager copies stays on your computer,
  unless you paste it into the app yourself
- **Choose where the sound plays.** The speaker in each window's title bar
  sends it to your computer, to your computer and your phone, or keeps it on
  your phone — its speaker or your earbuds, where the phone lets us choose —
  just like the sound menu on the desktop
- **Drop files on a window** to put them in your phone's Downloads folder, or
  drop an app's APK to install it. A file is never overwritten: a second
  `report.pdf` arrives as `report (2).pdf`
- **Full screen when you want it.** The ☰ button next to Back has **Full
  screen** (F11). Move the mouse to the top of the screen and a
  small bar comes down with Back, the way out of full screen, and close.
  Press Esc to get your window back
- **Your phone as the touchpad.** ☰ → **Use phone as touchpad** turns your
  phone's screen into a touchpad for these windows: slide a finger to move
  your computer's pointer, tap to click, hold or tap with two fingers to
  right-click, two fingers to scroll, ◁ for Back. It works in your phone's
  windows only — it never clicks anything else on your computer. If your
  phone already lets Open Android DeX show notifications, it is in its
  notification shade too while a window is open
- **Close the window and the app closes on your phone too,** as if you had
  swiped it away from your recent apps, instead of staying open there. The
  window asks first, in case the ✕ was a slip. Whatever was on your phone's
  screen stays there
- **Unplug and carry on.** If your phone is on the same Wi‑Fi as your
  computer (Android 11 and newer), pulling the cable doesn't close anything:
  each window keeps going over Wi‑Fi, and moves back to the cable when you plug
  it in again. The title bar says which one it's using. The first time on a
  network, your phone asks whether to allow wireless debugging there: tap
  Allow, and tick “Always allow on this network” so it doesn't ask again. On a
  Xiaomi phone, turn Wireless debugging on yourself, in Developer options. It
  also needs “Always allow from this computer” ticked when you first plugged
  the phone in. With no way back at all, the window waits half a minute for
  your phone before giving the app back to it
- **It is light.** Only the app you are looking at gets sent, and an app that is
  sitting still costs next to nothing. Your phone does not have to run a
  desktop at all
- **Optional Linux apps too.** Click the **Linux** tile in the Apps tab (or
  **Install / Update Linux on phone** in the menu) to download and install the
  standalone **[BetterPhoneLink-Linux](https://github.com/ios7jbpro/BetterPhoneLink-Linux)**
  APK onto your phone. Once set up, Linux apps appear alongside your Android
  apps

If that is all you ever want, tick **Open my apps here when my phone
connects**, and the Apps tab opens instead of the desktop when you plug the
phone in. The desktop is still one click away.

### Play your phone's games on your computer

Open a game from the **Apps** tab and it runs on your phone, in a window on
your computer. No emulator, and nothing to install twice.

- **Use a controller.** Plug one into your computer, or pair it, and click
  the game's window. The game sees an ordinary controller, as if it were
  plugged into your phone. It works on the phone's desktop too
- **Or use your phone as the controller.** While a game's controls are on, a
  notification on your phone turns its screen into a controller for the game:
  two sticks, a d-pad and the buttons. ☰ → **Use phone as game controller**
  opens it from any window. Your presses go straight to the game on the
  phone, so they are just as quick over Wi‑Fi
- **Or your keyboard and mouse.** For a game that only has buttons on the
  screen, ☰ → **Set up game controls…** shows the game with a stick, a few
  buttons and an **Aim** on top. Drag each one onto the game's button, then
  click it to pick a key. W A S D moves, the mouse aims, and a key
  presses a button for as long as you hold it
- **Each game remembers its controls.** Once a game has them, F8 turns them
  on and off in its window; in every other window F8
  stays the app's. **Export** saves them as a small file you can send to
  someone, and **Import** takes one
- **Esc always gives your mouse back**
- **Check the game's rules first.** Some online games do not allow a
  keyboard and mouse, and can suspend an account that uses them. Open
  Android DeX asks you once for each game

How it works: [doc/game-mode.md](doc/game-mode.md).

### Your phone's notifications, on your computer

When a message arrives on your phone, it comes up on Windows as one of
its own notifications — from the app itself, with its name and icon, just like
an app installed on your PC.

- **Reply without picking up your phone.** A message has a reply box right in
  the notification, and the app's own buttons — mark as read, archive,
  whatever it offers
- **Click it and the conversation opens** in a window of its own on your
  computer, right at that conversation. With the phone's desktop running, it
  opens there instead
- **Calls ring here too**, with Answer and Decline
- **Read it on your phone and it goes from your computer as well**
- **It knows when to stay quiet.** No pop-up for the app whose window you
  are using (it waits quietly in the notification center), nothing your
  phone would have kept quiet itself (Do Not Disturb, an app you set to
  silent), and nothing while the phone's desktop is in front, which shows
  its own
- **The bell at the top of the window** turns it on and off. It is also where
  you choose whether notifications say what they say or only which app has
  something, whether calls ring here, and which apps come through: each has
  its own switch. *Send a test* shows you one arriving. You can also
  right-click a notification to turn its app off

Nothing is installed or changed on your phone for this: the part that reads
its notifications runs only while the phone is attached and notifications
are on. How it works: [doc/phone-notifications.md](doc/phone-notifications.md).

### Send it to your computer, and your photos are already there

In any app on your phone, tap Share, then **Send to computer**. A photo or a
file is in your computer's Downloads folder a moment later. A link opens in
your browser. Text is on your clipboard, ready to paste. Your computer tells
you with one of its own notifications, and nothing is ever written over: a
second `report.pdf` arrives as `report (2).pdf`.

The **Photos** tab shows the newest photos and screenshots on your phone.
Take one, and it is there by itself. Open it, save it, or copy it and paste
it into what you are writing.

- **Save photos to your computer.** Turn on *Save photos to this PC* and every
  new photo is saved into a folder you choose, now and
  each time your phone connects. Choose *New photos only*, or *All photos*
  to take everything already on the phone too.
  Nothing is deleted from your phone, nothing is saved twice, and a cable
  pulled half way just means it carries on later
- **Nothing runs by itself.** A file is saved, never opened. A link opens
  only if it is a web address, and *Open links automatically* turns even that
  off
- **It stays between the two of them.** Photos and files go straight from
  your phone to your computer, over the cable or your own Wi‑Fi. There is no
  account and no cloud
- **It works however your phone is connected**, with the desktop open, with
  one app in a window, or with neither

The photos need nothing installed on your phone. *Send to computer* needs
the Open Android DeX app on it, which the desktop puts there; if you only
use your apps in windows, the Photos tab has a button for it. How it works:
[doc/send-to-computer.md](doc/send-to-computer.md).

### Optional Ubuntu Linux, Docker, and remote access on your phone

To keep the bundled launcher APK small and fast (**~1.76 MB**, pure Java,
universal Android), the heavy on-phone Linux, Docker, remote-access, and
WebRTC/browser stack (~180 MB of native binaries and assets) has been extracted
into the standalone public repository
**[BetterPhoneLink-Linux](https://github.com/ios7jbpro/BetterPhoneLink-Linux)**
(`BetterPhoneLink-Linux.apk`, package `com.ccrstech.linuxondroid`).

- **Install on demand from Windows:** Click the **Linux** tile in the **Apps**
  tab, or select **Install / Update Linux on phone** from the menu.
  BetterPhoneLink downloads the latest `BetterPhoneLink-Linux.apk` from
  `ios7jbpro/BetterPhoneLink-Linux` GitHub Releases via Windows WinHTTP, caches
  it locally, and installs it onto your connected phone over ADB.
- **Or install directly on Android:** Grab `BetterPhoneLink-Linux.apk` from the
  [BetterPhoneLink-Linux releases page](https://github.com/ios7jbpro/BetterPhoneLink-Linux/releases/latest)
  and install it on your phone with no PC required.

See **[BetterPhoneLink-Linux](https://github.com/ios7jbpro/BetterPhoneLink-Linux)**
for full documentation on Ubuntu 24.04 on Android, Docker, SSH/remote desktop
access, and browser streaming.

### Make it look how you want

There is a proper Settings app inside the desktop. Ten sections, around forty
things you can change, and every change shows up straight away. No Apply button
and no restart.

- **Themes.** Dark, light, and a warm paper theme
- **Wallpapers.** Eleven of them, plus a dimmer slider
- **Languages.** Nine, including Hindi, Gujarati, Arabic, Chinese, Spanish,
  French, German and Portuguese, or just follow whatever your phone is set to
- **Mouse pointers.** Pick a shape, a colour, an outline and a size
- **Trackpad gestures.** Five three finger gestures, and you choose what each
  one does — on your laptop's touchpad and on your phone's
- **Picture quality.** Resolution, frame rate, sharpness and sound, so you can
  trade smoothness for battery life on an older phone
- **Smoothness.** Keep the desktop at one of your phone's own refresh rates
  (up to 120 Hz on a Galaxy S25 Ultra), even with the phone's screen switched
  off, where it would otherwise drop to 60. Browsers keep their own 60 frames a
  second, on the desktop as on the phone. The gauge at the top right and the
  Task Manager show the frames per second the desktop is streaming
- **Display size.** Make everything on the desktop bigger or smaller, from five
  sizes or to the exact dpi. A live preview shows the result first, and whether
  most apps are likely to use their phone or tablet layout
- **Window behaviour and clipboard sharing**, among others

<img src="doc/img/settings.png" alt="The settings app showing desktop style, themes and the glass sliders" width="560">
<img src="doc/img/quick-settings.png" alt="The quick settings tray in the taskbar" width="200" align="top">

### Cut the cable

Start over USB, switch to Wi-Fi, then pull the cable out. Your phone gets
remembered, so next time it connects on its own. If the connection drops it
comes back by itself.

You can also connect wirelessly from the start by scanning a QR code the app
puts on your screen.

### It leaves your phone alone

Everything it changes gets put back when you are done, automatically. That
happens even if you yank the cable out mid session, because the phone tidies up
after itself a short while later. Nothing keeps running and nothing stays
switched on behind your back. Display size only ever changes the desktop, never
your phone's own screen.

---

## How it compares

|  | **Open Android DeX** | Samsung DeX | Android 16 desktop mode | scrcpy | Vysor / AirDroid |
| --- | :---: | :---: | :---: | :---: | :---: |
| Works on any Android phone | ✅ Android 8+ | ❌ Samsung only | ❌ recent Pixels and tablets | ✅ | ✅ |
| Needs a monitor or special cable | ❌ uses your PC or phone screen | ✅ required | ✅ required on phones | ❌ | ❌ |
| Needs root | ❌ never | ❌ | ❌ | ❌ | ❌ |
| Resizable windows with title bars | ✅ | ✅ | ✅ | ❌ one mirror window | ❌ one mirror window |
| Live home screen widgets on the desktop | ✅ | ❌ | ❌ | ❌ | ❌ |
| Phone notifications, and answering calls | ✅ | ✅ | ✅ | ❌ | ⚠️ paid tiers |
| Full Ubuntu desktop | ✅ via [BetterPhoneLink-Linux](https://github.com/ios7jbpro/BetterPhoneLink-Linux) | ❌ dropped in 2019 | ⚠️ separate terminal app | ❌ | ❌ |
| Docker | ✅ via [BetterPhoneLink-Linux](https://github.com/ios7jbpro/BetterPhoneLink-Linux) | ❌ | ❌ | ❌ | ❌ |
| Free and open source | ✅ GPL 3.0 | ❌ | part of the OS | ✅ Apache 2.0 | ❌ |
| Account or subscription | ❌ none | ❌ none | ❌ none | ❌ none | ✅ required |

<sub>Put together from each project's public documentation in August 2026. If
something here is wrong,
[tell us](https://github.com/dotnetdreamer/open-android-dex/issues) and we will
fix it.</sub>

Samsung DeX only works on Samsung phones and needs a monitor. Google's desktop
mode needs a recent phone and a monitor as well. scrcpy is excellent software,
but it mirrors your phone rather than giving it a desktop. The commercial
mirroring apps put your phone in a window and then charge you every month for
the useful half of it. Open Android DeX runs on almost any phone, using the
screen already in front of you, for nothing.

---

## What you need

| | |
| --- | --- |
| **Your computer** | Optional. For the PC app: Windows 10 or 11 (64-bit) |
| **Your phone** | Any Android 8.0 or newer |
| **A cable** | None for the phone alone. For the PC app: a USB data cable or Wi-Fi. For a monitor: compatible video output and an adapter |
| **Root** | No |
| **An account** | No |
| **Money** | No |

**Which download?**

| Your machine | File |
| --- | --- |
| Windows 10 / 11 (x64) | `..._windows_x64-setup.exe` (installer) or `..._windows_x64_portable.zip` |
| **Android — standalone launcher** (phone screen, compatible monitor or Samsung DeX) | `OpenAndroidDeX-Launcher-v<version>.apk` (~1.76 MB pure-Java universal APK) |
| **Optional Linux, Docker & remote access on phone** | `BetterPhoneLink-Linux.apk` from [BetterPhoneLink-Linux releases](https://github.com/ios7jbpro/BetterPhoneLink-Linux/releases/latest) (or installed on demand from BetterPhoneLink on Windows) |

---

## Questions people ask

<details>
<summary><b>Do I need to root my phone?</b></summary>

No. Nothing here needs root or Shizuku. The PC app connects through Android's
USB or wireless debugging. The standalone Android apps do not need debugging
enabled.
</details>

<details>
<summary><b>Does this change my phone permanently?</b></summary>

The PC app switches a few display settings on while the desktop is running and
puts them all back afterwards, including when you unplug without closing the
app. One setting stays changed: Android's limit on how many background
programs apps may run, which the PC app turns off because Ubuntu needs more
than it allows (see "Ubuntu closes by itself" below, which also says how to
turn it back on). In standalone mode, making Open Android DeX your default home
app is optional, and you can switch back in Android's default-app settings.
</details>

<details>
<summary><b>Why does it want to read my notifications?</b></summary>

Because that is the only way Android lets an app show them. It is the same
permission your smartwatch asks for. It powers three things: the cards that pop
up in the corner, the bell in the taskbar, and the play and pause buttons in
quick settings.

Nothing is sent anywhere. The notifications are read on the phone and drawn on
the phone, and what you see on your monitor is the same video the rest of the
desktop arrives in. When you press Answer, the desktop presses the button your
dialler already put on the notification — the app itself holds no permission to
make, answer or end a call.

Plug in with a cable and the desktop app turns this on for you and turns it back
off when you finish. Without a cable, tap the bell in the taskbar and it will
show you the phone screen that switches it on. Either way you can turn it off
for good in Settings → Notifications, and the bell disappears with it.
</details>

<details>
<summary><b>Do my photos go through anyone's server?</b></summary>

No. *Send to computer*, the Photos tab and *Save photos* all work over the
same connection as everything else here: the cable, or your own Wi‑Fi. If
the folder you keep copies in is one your computer syncs somewhere (OneDrive
does this with Pictures on some PCs), that program uploads them as it does
everything else in that folder; the app says so when it sees it.
</details>

<details>
<summary><b>Will it work on my phone?</b></summary>

The PC setup works with Android 8 or newer and does not need Samsung hardware,
DisplayPort, a dock or an adapter. The standalone launcher also runs on the
phone's screen; using it on an external monitor requires compatible video
output, and resizable windows depend on the phone's desktop support. A few
phones with unusual software handle windows differently, so if yours
misbehaves please
[open an issue](https://github.com/dotnetdreamer/open-android-dex/issues).
</details>

<details>
<summary><b>Can I use the Ubuntu / Docker / remote part without a computer?</b></summary>

Yes. Install `BetterPhoneLink-Linux.apk` (`com.ccrstech.linuxondroid`) from the
[BetterPhoneLink-Linux releases page](https://github.com/ios7jbpro/BetterPhoneLink-Linux/releases/latest)
directly on your phone — no cable and no desktop app required. When connected to
BetterPhoneLink on Windows, you can also install or update the exact same APK on
demand from the Apps tab's **Linux** tile or **Install / Update Linux on phone**
in the menu.
</details>

<details>
<summary><b>The Ubuntu install stops halfway on my Xiaomi, Samsung or Huawei.</b></summary>

Those phones are aggressive about killing apps that run for a long time with the
screen off, and the first Ubuntu setup takes a while. Turn off battery
optimisation for the app before you start the install. If you are using it
through the desktop app this is handled for you.
</details>

<details>
<summary><b>Ubuntu closes by itself while I use it, often with a browser open.</b></summary>

Android 12 and newer lets apps run 32 background programs between them, across
the whole phone, and closes some once there are more. Ubuntu gets there easily:
the desktop is about twenty on its own, and one busy browser tab can be fifteen
more. When it looks like that is what happened, the Linux window says "Android
probably closed Linux".

Connect the phone to Open Android DeX on a computer and the desktop app turns
that limit off, every time it finds it on. It stays off after you unplug,
unless something turns it back on, such as an Android update. On a phone with
no computer, on Android 14 or newer, open Settings → Developer options and turn
on Disable child process restrictions. The Linux window has a button that takes
you there.

Once the desktop app has turned it off, the Developer options switch can no
longer turn it back on. To have Android's limit back, run these with the phone
connected, and know that the desktop app turns it off again the next time it
sees the phone:

```
adb shell settings delete global settings_enable_monitor_phantom_procs
adb shell device_config delete activity_manager max_phantom_processes
```
</details>

<details>
<summary><b>Is my screen going through someone else's server?</b></summary>

No. Over USB or your own Wi-Fi nothing leaves your network. If you set up remote
access from anywhere, you point it at a server you run yourself, and even then
only a small amount of connection setup passes through it. Your screen and your
access code never do.
</details>

<details>
<summary><b>Something went wrong. What do I send you?</b></summary>

Open the **?** menu at the top right of the app and choose **Create a
diagnostics report**. It writes one file with everything needed to work out
what happened, so attach that to an issue.

The plain log lives here if you want to read it yourself:

```
%LOCALAPPDATA%\com.betterphonelink\logs\BetterPhoneLink.log
```
</details>

---

## For developers

<details>
<summary><b>Building it yourself, and how the project is laid out</b></summary>

**You will need (Windows 10/11):** Node 20 or newer, Rust (stable), VS Build
Tools with the C++ workload, JDK 17 or newer, and the Android SDK (platform
`android-36`, build-tools with `d8` and `aidl`), with `ANDROID_HOME` and
`JAVA_HOME` set.

```powershell
cd open-android-dex-tauri
npm install
npm run tauri dev
```

`npm run tauri dev` is **the** way to run this. It runs `npm run apk`
(`scripts/build-launcher-apk.mjs`) to build and stage the phone-side payloads
(`openandroiddex-launcher.apk`, `openandroiddex-wmd.dex`, and patched
`scrcpy-server`), deploys them, and applies permissions in the order that
matters. Hand launching scrcpy or sideloading the APK skips all of that.

```powershell
npm run tauri build     # Windows NSIS installer -> src-tauri/target/release/bundle/nsis/
npm run apk             # phone-side payloads only (SHA-256 cached)
cargo test              # from open-android-dex-tauri/src-tauri/

# The launcher APK on its own, from openandroiddex-launcher/
.\gradlew.bat :app:assembleDebug      # ~1.76 MB pure-Java universal APK

# Play / release-signed build. Needs the release key — see
# openandroiddex-launcher/release-signing.gradle and .github/workflows/android.yml.
.\gradlew.bat :app:bundleRelease

# Build-pipeline overrides for scripts/build-launcher-apk.mjs:
#   FORCE_REBUILD=1       ignore SHA-256 input stamps and rebuild every enabled leg
#   SKIP_LAUNCHER_APK=1   skip :app:assembleDebug
#   SKIP_WMD_DEX=1        skip openandroiddex-wmd.dex
#   SKIP_SCRCPY_SERVER=1  skip patched scrcpy-server
# Example — frontend-only work, no JDK or Android SDK needed:
$env:SKIP_LAUNCHER_APK="1"; $env:SKIP_WMD_DEX="1"; $env:SKIP_SCRCPY_SERVER="1"
npm run tauri dev

# Raise the log level (default: debug)
$env:OADX_LOG="trace"; npm run tauri dev
```

**Build pipeline optimizations:**

- `open-android-dex-tauri/src-tauri/Cargo.toml` sets `[lib] crate-type = ["rlib"]`,
  uses `[profile.dev]` `debug = "line-tables-only"` (with `debug = 0` for
  dependencies), and strips release symbols (`debug = false`, `strip = "symbols"`,
  `opt-level = "s"`).
- `open-android-dex-tauri/src-tauri/.cargo/config.toml` links Windows MSVC
  targets with rustc's bundled `rust-lld` linker.
- `openandroiddex-launcher/gradle.properties` enables Gradle caching,
  parallelism, VFS watching, and the configuration cache.
- `open-android-dex-tauri/scripts/build-launcher-apk.mjs` hashes each payload's
  inputs (SHA-256, stored in `.cache/apk-build-stamps.json`) so unchanged APK,
  WMD, and `scrcpy-server` legs are skipped in milliseconds.

A fresh clone has an empty `src-tauri/resources/bin/`. Unpack the matching
Windows `scrcpy-win64` release into it, flattened, for a local bundle. Its
client draws the pointer as an arrow everywhere; the release build's resize
arrows over window edges come from scrcpy's Windows client built with our
patches (`openandroiddex-scrcpy/build-client.sh win64`, cross-built on Linux)
and staged automatically by `npm run apk` when present.

**Releasing.** One dispatch versions everything, builds the Windows installer,
portable zip, and standalone launcher APK, and cuts the release:

```bash
gh workflow run desktop.yml -f bump=patch      # or -f version=0.4.0, or -f dry_run=true
```

**Testing a branch on Windows.** Tick "Windows portable only" (or pass the flag)
for a quick build of just the portable zip, downloadable from the run's page for
two weeks — no installer, no version bump, no release:

```bash
gh workflow run desktop.yml --ref <branch> -f windows_portable_only=true
```

**Where things live**

| Path | What it is |
| --- | --- |
| [open-android-dex-tauri/](open-android-dex-tauri/) | The Windows PC app. Tauri v2 (Rust) plus React 19, TypeScript, Vite and Tailwind v4 |
| [openandroiddex-launcher/](openandroiddex-launcher/) | The pure-Java universal desktop launcher (`:app`, ~1.76 MB) that runs on the phone |
| [openandroiddex-wmd/](openandroiddex-wmd/) | The small uid-2000 window daemon that moves and resizes app windows |
| [openandroiddex-scrcpy/](openandroiddex-scrcpy/) | Our patches and build scripts for `scrcpy-server` and Windows `scrcpy.exe` |
| [test/](test/) | Host- and device-side checks for the Windows + Android stack |
| [doc/](doc/) | Design records explaining why things are built the way they are. **Read these before changing window management** |
| [.agents/AGENTS.md](.agents/AGENTS.md) | Rules for AI coding agents and contributors |
| [BetterPhoneLink-Linux](https://github.com/ios7jbpro/BetterPhoneLink-Linux) | Separate public repository for the optional on-phone Linux, Docker, Remote, and WebRTC stack (`BetterPhoneLink-Linux.apk`) |

Contributions are welcome. Please read the relevant record in [doc/](doc/)
first, because several decisions there look arbitrary until you see what was
measured.
</details>

---

## Licence

Copyright © 2026

Open Android DeX and BetterPhoneLink are free software under the **GNU General
Public License v3.0 or later**. See [LICENSE](LICENSE). It ships alongside
independent third-party software that keeps its own licences, including scrcpy,
adb, FFmpeg, dav1d, SDL3, libusb, and gilrs. See [COPYRIGHT](COPYRIGHT) and
[THIRD_PARTY_LICENSES.md](open-android-dex-tauri/src-tauri/resources/THIRD_PARTY_LICENSES.md).

<div align="center">

**If this is useful to you, a ⭐ helps other people find it.**

[Download](https://github.com/dotnetdreamer/open-android-dex/releases/latest) ·
[Report a problem](https://github.com/dotnetdreamer/open-android-dex/issues) ·
[Discussions](https://github.com/dotnetdreamer/open-android-dex/discussions)

</div>
