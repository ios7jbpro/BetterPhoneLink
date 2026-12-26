//! A phone app pinned to this computer's taskbar or Dock, and opened from
//! there again: this app started for it if it is not running, with that app's
//! window and nothing else (doc/apps-on-pc.md, "Pinned apps").
//!
//! A pin names a phone by its `ro.serialno` and an app by its package. Not
//! the way the phone was attached — a Wi-Fi address changes with every
//! connection — and not, for long, where this app is: a portable copy is
//! moved, or replaced by the next version's beside it, and an AppImage is
//! mounted somewhere new every run. Each system pins in its own way, and this
//! app keeps the pins pointing at itself:
//!
//! - Windows pins a window. A phone app's window says how to start it again
//!   (`--phone-app <phone> <pkg>`, apps/win), Windows makes a shortcut of
//!   that — kept with the shortcuts it makes of apps' windows as they show,
//!   not only in the taskbar's own folder — and every run points the ones
//!   that are ours at itself ([`heal`]).
//! - Linux pins a desktop entry, which a dock matches a window to by its app
//!   id. Each phone app opened has one ([`entry`]), named as scrcpy's window
//!   for it is (`SDL_APP_ID`), and every run points them at itself.
//! - A Mac pins applications, never windows. A phone app kept in the Dock from
//!   its window's More menu is a small application of its own
//!   ([`keep_in_dock`]) that hands this app a URL, and LaunchServices finds
//!   this app wherever it is. A URL opens only such an app, and only from the
//!   phone it was kept for.
//!
//! A pin opens its app from the phone the app was last opened from here: a
//! new phone takes each pin over the first time that app is opened from it.
//!
//! A run a pin started is that app's window and nothing else. The main window
//! stays out of sight unless the phone takes a while ([`SHOW_MAIN_AFTER`]) —
//! then it comes up, where the phone's absence is explained — and on Windows
//! and Linux the run ends with the last window it had, as closing the app
//! would. Starting this app by hand, or clicking its own Dock icon, shows the
//! main window, and from then on the run is an ordinary one.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

/// What a pin starts this app with: `--phone-app <phone> <pkg>`.
pub const ARG: &str = "--phone-app";

/// The window whose showing makes a run an ordinary one.
const MAIN: &str = "main";

/// How long a pinned app may take to open, in a run it started, before the
/// main window comes up to say why: about twice what a phone on the cable
/// takes from a cold start, adb's own start included.
const SHOW_MAIN_AFTER: Duration = Duration::from_secs(4);

/// How long a pin waits for its phone, and how often it looks meanwhile.
const OPEN_FOR: Duration = Duration::from_secs(45);
const OPEN_EVERY: Duration = Duration::from_millis(1500);

/// How often a pin waiting for its phone has the phone's Wi-Fi link made
/// again, where this computer has one to make: nothing else brings it back.
const WIFI_EVERY: Duration = Duration::from_secs(10);

// ── what a pin names ──

/// One phone app, as a pin names it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Pin {
    /// The phone's `ro.serialno`. An older pin has the adb serial its window
    /// opened over instead: a cable's is the same, and a Wi-Fi one's is read
    /// back where that can be known ([`legacy_phone`]).
    pub phone: String,
    pub pkg: String,
}

impl Pin {
    /// None unless both are what they say they are: a command line or a URL
    /// can carry anything.
    pub fn new(phone: &str, pkg: &str) -> Option<Pin> {
        (is_phone(phone) && is_package(pkg)).then(|| Pin {
            phone: phone.to_string(),
            pkg: pkg.to_string(),
        })
    }

    /// The pin a command line asks for: `--phone-app <phone> <pkg>`.
    pub fn from_args(argv: &[String]) -> Option<Pin> {
        let i = argv.iter().position(|a| a == ARG)?;
        Pin::new(argv.get(i + 1)?, argv.get(i + 2)?)
    }

    /// What follows the program on a pin's command line.
    fn args(&self) -> String {
        format!("{ARG} \"{}\" \"{}\"", self.phone, self.pkg)
    }
}

/// A phone as a pin names it: its `ro.serialno` — or, an older pin, an adb
/// serial, a Wi-Fi address or an mDNS name among them.
fn is_phone(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._:-".contains(c))
}

/// An Android package: dotted names, each a letter first.
fn is_package(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 255
        && s.split('.').all(|part| {
            let mut chars = part.chars();
            chars.next().is_some_and(|c| c.is_ascii_alphabetic())
                && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
}

/// A command line's arguments as Windows reads a pin's: spaces between
/// them, quotes around them (a pin's own never hold one).
fn split_args(line: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut arg = String::new();
    let (mut quoted, mut any) = (false, false);
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    args.push(std::mem::take(&mut arg));
                    any = false;
                }
            }
            c => {
                arg.push(c);
                any = true;
            }
        }
    }
    if any {
        args.push(arg);
    }
    args
}

/// The file that starts this app, wherever it is this run.
pub fn launcher() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

/// How Windows starts `pin`'s app again from its taskbar button: what a phone
/// app's window gives the taskbar to pin (apps/win).
pub fn relaunch_command(pin: &Pin) -> Option<String> {
    Some(format!("\"{}\" {}", launcher()?.display(), pin.args()))
}

// ── a run a pin started ──

/// A pin started this run, and nothing has shown the main window since.
static HEADLESS: AtomicBool = AtomicBool::new(false);

/// The system started this run at login (`autostart.rs`). The window is not
/// made shown, but this is not a pin's run: nothing here ends with a window,
/// and opening one does not make the run an ordinary one.
static FROM_LOGIN: AtomicBool = AtomicBool::new(false);

/// At start, before [`start`]: this run was the system's, at login.
pub fn from_login() {
    FROM_LOGIN.store(true, Ordering::SeqCst);
    log::info!("autostart: started at login — the tray, and no window");
}

/// At start, before anything else: the main window, made here rather than from
/// the config (`create: false`) so that it is made shown — as it always was,
/// at once — or, when a pin started this run, made hidden: then the app's
/// window is the run's only one, and the main window waits until it is
/// wanted. Either way, the pins are pointed at this copy of the app.
pub fn start(app: &AppHandle, argv: &[String]) -> tauri::Result<()> {
    let pinned = Pin::from_args(argv);
    if let Some(pin) = &pinned {
        HEADLESS.store(true, Ordering::SeqCst);
        log::info!(
            "pin: this run is for {} from {} — its window, not this app's",
            pin.pkg,
            pin.phone
        );
    }
    if let Some(config) = app.config().app.windows.iter().find(|w| w.label == MAIN) {
        let shown = pinned.is_none() && !FROM_LOGIN.load(Ordering::SeqCst);
        let window = tauri::WebviewWindowBuilder::from_config(app, config)?
            .visible(shown)
            .build()?;
        // Asked for while it was being made — this app started again by hand
        // as its webview started — when it was not there to show yet.
        if pinned.is_some() && !HEADLESS.load(Ordering::SeqCst) {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
    refresh(app);
    Ok(())
}

/// The main window, shown and in front: the run is an ordinary one from now on.
pub fn show_main(app: &AppHandle) {
    HEADLESS.store(false, Ordering::SeqCst);
    if let Some(w) = app.get_webview_window(MAIN) {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// The app is exiting: nothing ends it a second time.
pub fn exiting() {
    HEADLESS.store(false, Ordering::SeqCst);
}

/// A phone app's window has gone — `failed`, if it went because its app could
/// not be shown. The last one of a run a pin started ends the run, as closing
/// the app would, and one that failed brings the main window up instead, where
/// the phone's state is shown. Not while another pinned app is on its way.
pub fn window_gone(app: &AppHandle, failed: bool) {
    if !HEADLESS.load(Ordering::SeqCst) {
        return;
    }
    let open = !super::apps_windows().is_empty() || !crate::scrcpy::running(app).1.is_empty();
    if open || !pending().lock().unwrap().is_empty() {
        return;
    }
    if failed {
        log::info!("pin: the only window of a run a pin started could not show its app; the main window says why");
        show_main(app);
        return;
    }
    HEADLESS.store(false, Ordering::SeqCst);
    log::info!("pin: the last window of a run a pin started has closed; quitting");
    crate::quit::quit(app);
}

// ── opening a pinned app ──

/// The pins on their way to a window, with what each app is called. One asked
/// for again meanwhile — a second click, or a Mac's URL beside the command
/// line it started this app with — is the same one.
fn pending() -> &'static Mutex<HashMap<Pin, String>> {
    static P: OnceLock<Mutex<HashMap<Pin, String>>> = OnceLock::new();
    P.get_or_init(Default::default)
}

/// A pinned app on its way to a window, for the Apps page: a spinner on its
/// icon, and the app named while the phone it waits for is not here.
#[derive(Debug, Clone, Serialize)]
pub struct Pending {
    pub pkg: String,
    pub label: String,
}

pub fn pending_now() -> Vec<Pending> {
    let mut all: Vec<Pending> = pending()
        .lock()
        .unwrap()
        .iter()
        .map(|(p, label)| Pending {
            pkg: p.pkg.clone(),
            label: label.clone(),
        })
        .collect();
    all.sort_by(|a, b| a.label.cmp(&b.label));
    all
}

/// Whether `pkg` from `phone` is on its way to a window by its pin: a click on
/// the Apps page then leaves it to that one, rather than open a second.
pub fn is_pending(phone: &str, pkg: &str) -> bool {
    pending()
        .lock()
        .unwrap()
        .keys()
        .any(|p| p.pkg == pkg && p.phone == phone)
}

fn pending_changed(app: &AppHandle) {
    let _ = app.emit("apps:pending", pending_now());
}

/// Open `pin`'s app as soon as its phone is here — adb may still be starting,
/// a Wi-Fi phone still on its way back — for at most [`OPEN_FOR`]. `clicked`
/// is what its first picture is timed from, and `since` says what it was.
pub fn open(app: &AppHandle, pin: Pin, clicked: Instant, since: &'static str) {
    match pending().lock().unwrap().entry(pin.clone()) {
        std::collections::hash_map::Entry::Occupied(_) => {
            log::info!("pin: {} from {} is on its way already", pin.pkg, pin.phone);
            return;
        }
        std::collections::hash_map::Entry::Vacant(v) => {
            v.insert(pin.pkg.clone());
        }
    }
    let app = app.clone();
    std::thread::spawn(move || {
        // What the page calls it while it waits: its pin's name, read off the main thread.
        let label = label_of(&app, &pin.pkg);
        if let Some(named) = pending().lock().unwrap().get_mut(&pin) {
            *named = label.clone();
        }
        pending_changed(&app);
        let done = Arc::new(AtomicBool::new(false));
        if HEADLESS.load(Ordering::SeqCst) {
            let (app, done) = (app.clone(), done.clone());
            std::thread::spawn(move || {
                std::thread::sleep(SHOW_MAIN_AFTER);
                if !done.load(Ordering::SeqCst) && HEADLESS.load(Ordering::SeqCst) {
                    log::info!(
                        "pin: no window yet after {}s; the main window says why",
                        SHOW_MAIN_AFTER.as_secs()
                    );
                    show_main(&app);
                }
            });
        }
        let opened = open_when_here(&app, &pin, clicked, since);
        done.store(true, Ordering::SeqCst);
        pending().lock().unwrap().remove(&pin);
        pending_changed(&app);
        if let Err(message) = opened {
            log::warn!("pin: {} from {}: {message}", pin.pkg, pin.phone);
            show_main(&app);
            let _ = app.emit(
                "apps:problem",
                serde_json::json!({"serial": pin.phone, "pkg": pin.pkg, "label": label, "message": message}),
            );
        }
    });
}

fn open_when_here(
    app: &AppHandle,
    pin: &Pin,
    clicked: Instant,
    since: &'static str,
) -> Result<(), String> {
    let Some(wanted) = phone_of_pin(app, &pin.phone) else {
        return Err(UNKNOWN_PHONE.into());
    };
    let until = Instant::now() + OPEN_FOR;
    let mut wifi: Option<Instant> = None;
    let mut failed = None;
    loop {
        let devices = crate::adb::recent_devices(app, Duration::from_secs(1));
        // `wanted` names a phone, never a Wi-Fi address: a device attached by
        // that serial is that phone, on its cable.
        let phone = super::phone_of(&devices, &wanted);
        match super::best_serial(&devices, &phone) {
            Some(serial) => {
                match super::open(app, &serial, &pin.pkg, String::new(), clicked, since) {
                    Ok(()) => return Ok(()),
                    // Its window is open, and could not be brought forward: asking
                    // again would not either.
                    Err(e) if super::has_window(app, &phone, &pin.pkg) => return Err(e),
                    Err(e) => failed = Some(e),
                }
            }
            // Not here yet. Over Wi-Fi, it may be waiting to be asked: adb's
            // own server is new after a restart, and knows no phone.
            None if wifi.is_none_or(|at| at.elapsed() >= WIFI_EVERY) => {
                wifi = Some(Instant::now());
                let (app, phone) = (app.clone(), phone.clone());
                std::thread::spawn(move || {
                    let back = crate::wireless::reconnect_phone(&app, &phone);
                    if !back.is_empty() {
                        log::info!("pin: {phone} is back over Wi-Fi, as {}", back.join(", "));
                    }
                });
            }
            None => {}
        }
        if Instant::now() >= until {
            return Err(failed.unwrap_or_else(|| not_here(&devices)));
        }
        std::thread::sleep(OPEN_EVERY);
    }
}

/// Why a pin cannot open its app: it is an older one, made from a window over
/// Wi-Fi, and names an address no phone this computer remembers was at.
const UNKNOWN_PHONE: &str = "This pin was made by an older version over Wi\u{2011}Fi and does not say which phone it is for. Open the app once from the Apps page: its pin opens it from that phone from then on";

/// The phone a pin names: a phone's own serial is itself, and an older pin's
/// adb serial is read back where that can be known — see [`legacy_phone`].
fn phone_of_pin(app: &AppHandle, token: &str) -> Option<String> {
    legacy_phone(token, |address| {
        crate::wireless::wireless_known(app.clone())
            .unwrap_or_default()
            .into_iter()
            .find(|d| d.address == address)
            .and_then(|d| d.hardware_serial)
    })
}

/// The phone an adb serial was: a cable's serial is the phone's own, and an
/// mDNS name carries it. A Wi-Fi address is only the phone `remembered` there,
/// never one attached at it now — another phone may have that address since,
/// and its app would be opened instead. Otherwise None: the pin cannot say.
fn legacy_phone(token: &str, remembered: impl FnOnce(&str) -> Option<String>) -> Option<String> {
    if super::on_cable(token) {
        return Some(token.to_string());
    }
    if token.contains("._adb-tls-connect.") {
        return Some(super::phone_of(&[], token)).filter(|phone| phone != token);
    }
    remembered(token)
}

/// Why a pinned app did not open when its phone never came.
fn not_here(devices: &[crate::adb::DeviceInfo]) -> String {
    if devices.iter().any(|d| d.state == "unauthorized") {
        "Your phone is asking whether to allow USB debugging. Tap Allow on it, then open the app again".into()
    } else {
        "Your phone isn't connected. Plug it in, or connect it over Wi\u{2011}Fi, then open the app again".into()
    }
}

/// What `pkg` is called before its phone is here to say: as its pin names it
/// (the taskbar shortcut, the desktop entry, the app in the Dock), else as the
/// Apps page last listed it.
pub(crate) fn label_of(app: &AppHandle, pkg: &str) -> String {
    pinned_label(app, pkg)
        .or_else(|| {
            super::rows()
                .lock()
                .unwrap()
                .values()
                .find_map(|t| t.get(pkg).map(|r| r.label.clone()))
        })
        .unwrap_or_else(|| pkg.to_string())
}

// ── keeping the pins pointing here ──

/// Whether this run changes the pins, rather than only saying what it would:
/// not a development build's, whose pins would outlive it, unless asked to.
fn writes() -> bool {
    !cfg!(debug_assertions) || std::env::var_os("OADX_PINS").is_some()
}

/// Every pin of ours pointed at this copy of the app, off the main thread: a
/// portable copy moved or replaced, or the app installed again elsewhere.
fn refresh(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || heal(&app, None));
}

/// `pin`'s app has a window here: its pin opens it from this phone from now on.
pub fn opened(app: &AppHandle, pin: &Pin) {
    let (app, pin) = (app.clone(), pin.clone());
    std::thread::spawn(move || heal(&app, Some(&pin)));
}

// ── Windows: the taskbar's shortcuts ──

/// Where Windows keeps what is pinned, under the roaming AppData folder: the
/// taskbar's own shortcuts (`TaskBar`), and the ones it makes of an app's
/// windows as they show (`ImplicitAppShortcuts\<hash>\`), which a window
/// pinned from the taskbar is — made once, from the first window of the app,
/// and never changed by a window of another copy of this app after it.
#[cfg(windows)]
const PINNED: &str = r"Microsoft\Internet Explorer\Quick Launch\User Pinned";

/// What each pinned phone app's shortcut is called, by package: what the app is
/// called before its phone is here to say.
#[cfg(windows)]
fn labels() -> &'static Mutex<HashMap<String, String>> {
    static L: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    L.get_or_init(Default::default)
}

/// Whether this run has looked at the taskbar's shortcuts yet: until it has,
/// a pinned app's name is still to be read.
#[cfg(windows)]
fn looked() -> &'static (Mutex<bool>, std::sync::Condvar) {
    static L: OnceLock<(Mutex<bool>, std::sync::Condvar)> = OnceLock::new();
    L.get_or_init(Default::default)
}

#[cfg(windows)]
fn pinned_label(_app: &AppHandle, pkg: &str) -> Option<String> {
    // Read as this run starts, off the main thread: a moment's wait for it, at most.
    let (done, bell) = looked();
    let _ = bell.wait_timeout_while(done.lock().unwrap(), Duration::from_secs(1), |done| !*done);
    labels().lock().unwrap().get(pkg).cloned()
}

/// Each taskbar shortcut of ours — one with a phone app's AppUserModelID —
/// pointed at this copy of the app; at the phone its app was last opened from
/// (`opened`), else the phone an older shortcut's adb serial was; and at an
/// icon that is still there. Squirrel and Chrome keep their pins working
/// through updates the same way.
#[cfg(windows)]
fn heal(app: &AppHandle, opened: Option<&Pin>) {
    // One at a time: a run's first look and windows opening together would
    // otherwise rewrite the same shortcut at once.
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    heal_links(app, opened);
    let (done, bell) = looked();
    *done.lock().unwrap() = true;
    bell.notify_all();
}

#[cfg(windows)]
fn heal_links(app: &AppHandle, opened: Option<&Pin>) {
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    let Some(exe) = launcher() else { return };
    let Some(pinned) = std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join(PINNED)) else {
        return;
    };
    let entries = |dir: PathBuf| -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .map(|r| r.filter_map(|e| Some(e.ok()?.path())).collect())
            .unwrap_or_default()
    };
    let mut dirs = vec![pinned.join("TaskBar")];
    dirs.extend(
        entries(pinned.join("ImplicitAppShortcuts"))
            .into_iter()
            .filter(|p| p.is_dir()),
    );
    let links: Vec<PathBuf> = dirs
        .into_iter()
        .flat_map(entries)
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")))
        .collect();
    if links.is_empty() {
        return;
    }
    let write = writes();
    let phone_for = |pin: &Pin| match opened {
        Some(o) if o.pkg == pin.pkg => o.phone.clone(),
        // An older pin whose phone cannot be known is left as it is: its
        // click says why, and opening its app once re-points it.
        _ => phone_of_pin(app, &pin.phone).unwrap_or_else(|| pin.phone.clone()),
    };
    let icon_for = |phone: &str, pin: &Pin| {
        super::icons::newest(app, phone, &pin.pkg)
            .and_then(|(updated, png)| super::icons::ico_file(app, phone, &pin.pkg, updated, &png))
    };
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
    for link in &links {
        match unsafe { heal_link(link, &exe, write, &phone_for, &icon_for) } {
            Ok(Some(healed)) => {
                labels()
                    .lock()
                    .unwrap()
                    .insert(healed.pkg, healed.name.clone());
                if healed.changes.is_empty() {
                    continue;
                }
                let changes = healed.changes.join(", ");
                if write {
                    log::info!(
                        "pin: \"{}\" on the taskbar opens with {changes} now",
                        healed.name
                    );
                } else {
                    log::debug!(
                        "pin: \"{}\" on the taskbar would open with {changes} — not changed by a development build (OADX_PINS=1 lets it)",
                        healed.name
                    );
                }
            }
            Ok(None) => {}
            Err(e) => log::debug!("pin: {}: {e}", link.display()),
        }
    }
    if com {
        unsafe { CoUninitialize() };
    }
}

/// One of the taskbar's shortcuts that is ours, looked at: the app it opens,
/// the name the taskbar shows, and what was changed in it (`write`) or would be.
#[cfg(windows)]
struct Healed {
    pkg: String,
    name: String,
    changes: Vec<String>,
}

/// The shortcut at `path`, if it is a phone app's, pointed at `exe`, at the
/// phone `phone_for` says, and at the icon `icon_for` makes if its own has
/// gone. None for a shortcut that is not ours.
#[cfg(windows)]
unsafe fn heal_link(
    path: &std::path::Path,
    exe: &std::path::Path,
    write: bool,
    phone_for: &dyn Fn(&Pin) -> String,
    icon_for: &dyn Fn(&str, &Pin) -> Option<PathBuf>,
) -> windows::core::Result<Option<Healed>> {
    use windows::core::{Interface, HSTRING, PCWSTR};
    use windows::Win32::System::Com::{
        CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ, STGM_READWRITE,
    };
    use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

    let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
    let file: IPersistFile = link.cast()?;
    file.Load(
        &HSTRING::from(path),
        if write { STGM_READWRITE } else { STGM_READ },
    )?;
    let store: IPropertyStore = link.cast()?;
    let ours = super::app_user_model_id("");
    if !app_id_of(&store).is_some_and(|id| id.starts_with(&ours)) {
        return Ok(None);
    }
    let mut args = vec![0u16; 2048];
    link.GetArguments(&mut args)?;
    let Some(pin) = Pin::from_args(&split_args(&wide(&args))) else {
        return Ok(None);
    };
    let name = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();

    let mut changes = Vec::new();
    if !target_of(&link).is_some_and(|t| same_file(&t, exe)) {
        changes.push(format!("this copy of the app ({})", exe.display()));
        if write {
            link.SetPath(&HSTRING::from(exe))?;
            if let Some(dir) = exe.parent() {
                link.SetWorkingDirectory(&HSTRING::from(dir))?;
            }
        }
    }
    let phone = phone_for(&pin);
    if phone != pin.phone {
        changes.push(format!("the phone {phone}"));
        if write {
            let to = Pin {
                phone: phone.clone(),
                pkg: pin.pkg.clone(),
            };
            link.SetArguments(&HSTRING::from(to.args()))?;
        }
    }
    let mut icon = vec![0u16; 1024];
    let mut index = 0;
    let _ = link.GetIconLocation(&mut icon, &mut index);
    let icon = wide(&icon);
    if icon.is_empty() || !std::path::Path::new(&icon).is_file() {
        if let Some(ico) = icon_for(&phone, &pin) {
            changes.push("its icon".to_string());
            if write {
                link.SetIconLocation(&HSTRING::from(ico.as_path()), 0)?;
            }
        }
    }
    if write && !changes.is_empty() {
        file.Save(PCWSTR::null(), true)?;
    }
    Ok(Some(Healed {
        pkg: pin.pkg,
        name,
        changes,
    }))
}

/// A shortcut's AppUserModelID, which Windows copies from the window it was pinned from.
#[cfg(windows)]
unsafe fn app_id_of(
    store: &windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore,
) -> Option<String> {
    use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
    use windows::Win32::System::Com::StructuredStorage::PropVariantClear;
    use windows::Win32::System::Variant::VT_LPWSTR;
    let mut value = store.GetValue(&PKEY_AppUserModel_ID).ok()?;
    let id = {
        let inner = &value.Anonymous.Anonymous;
        let text = inner.Anonymous.pwszVal;
        (inner.vt == VT_LPWSTR && !text.is_null())
            .then(|| text.to_string().ok())
            .flatten()
    };
    let _ = PropVariantClear(&mut value);
    id
}

/// The file a shortcut starts.
#[cfg(windows)]
unsafe fn target_of(link: &windows::Win32::UI::Shell::IShellLinkW) -> Option<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{SHGetPathFromIDListEx, GPFIDL_DEFAULT};
    let items = link.GetIDList().ok()?;
    if items.is_null() {
        return None;
    }
    let mut path = vec![0u16; 1024];
    let found = SHGetPathFromIDListEx(items, &mut path, GPFIDL_DEFAULT).as_bool();
    CoTaskMemFree(Some(items as *const core::ffi::c_void));
    found.then(|| PathBuf::from(wide(&path)))
}

#[cfg(windows)]
fn wide(text: &[u16]) -> String {
    let len = text.iter().position(|&c| c == 0).unwrap_or(text.len());
    String::from_utf16_lossy(&text[..len])
}

#[cfg(windows)]
fn same_file(a: &std::path::Path, b: &std::path::Path) -> bool {
    let plain = |p: &std::path::Path| {
        p.to_string_lossy()
            .trim_start_matches(r"\\?\")
            .replace('/', "\\")
            .to_lowercase()
    };
    plain(a) == plain(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn argv(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_pin_is_read_off_its_command_line() {
        let pin = Pin::from_args(&argv(&[
            "C:\\x\\oadx.exe",
            "--phone-app",
            "R58T51N3G2X",
            "com.whatsapp",
        ]))
        .unwrap();
        assert_eq!(
            pin,
            Pin {
                phone: "R58T51N3G2X".into(),
                pkg: "com.whatsapp".into()
            }
        );
        // Older pins: the adb serial the window opened over, Wi-Fi ones included.
        for phone in [
            "192.168.1.20:37159",
            "adb-R58T51N3G2X-vWgJpq._adb-tls-connect._tcp",
            "emulator-5554",
        ] {
            assert_eq!(
                Pin::from_args(&argv(&["oadx", "--phone-app", phone, "com.whatsapp"]))
                    .unwrap()
                    .phone,
                phone
            );
        }
        assert_eq!(Pin::from_args(&argv(&["oadx"])), None);
        assert_eq!(
            Pin::from_args(&argv(&["oadx", "--phone-app", "R58T51N3G2X"])),
            None
        );
    }

    #[test]
    fn a_pin_carries_nothing_but_a_phone_and_a_package() {
        assert!(Pin::new("R58T51N3G2X", "com.whatsapp").is_some());
        assert!(Pin::new("R58T51N3G2X", "com.google.android.apps.maps").is_some());
        assert!(Pin::new("R58T51N3G2X", "com.my_app.v2").is_some());
        assert!(Pin::new("", "com.whatsapp").is_none());
        assert!(Pin::new("R58T51N3G2X", "").is_none());
        assert!(
            Pin::new("R58T51N3G2X", "linux:firefox").is_none(),
            "a Linux app's window is not pinned"
        );
        assert!(Pin::new("R58T51N3G2X", "com..whatsapp").is_none());
        assert!(Pin::new("R58T51N3G2X", "com.2fa").is_none());
        assert!(Pin::new("R58T51N3G2X\" --evil", "com.whatsapp").is_none());
        assert!(Pin::new("R58T51N3G2X", "com.whatsapp' && rm -rf ~ '").is_none());
        assert!(Pin::new(&"R".repeat(129), "com.whatsapp").is_none());
    }

    /// An older pin's adb serial names its phone where that can be known — and
    /// a Wi-Fi address no phone is remembered at names none, rather than
    /// whichever phone is attached at it now.
    #[test]
    fn an_older_pins_serial_names_its_phone_only_where_that_can_be_known() {
        let nobody = |_: &str| None;
        assert_eq!(
            legacy_phone("R58T51N3G2X", nobody).as_deref(),
            Some("R58T51N3G2X")
        );
        assert_eq!(
            legacy_phone("adb-R58T51N3G2X-vWgJpq._adb-tls-connect._tcp", nobody).as_deref(),
            Some("R58T51N3G2X")
        );
        assert_eq!(legacy_phone("adb-._adb-tls-connect._tcp", nobody), None);
        let remembered =
            |address: &str| (address == "192.168.1.20:37159").then(|| "R58T51N3G2X".to_string());
        assert_eq!(
            legacy_phone("192.168.1.20:37159", remembered).as_deref(),
            Some("R58T51N3G2X")
        );
        assert_eq!(legacy_phone("192.168.1.20:5555", remembered), None);
        assert_eq!(legacy_phone("192.168.1.20:5555", nobody), None);
    }

    #[test]
    fn a_windows_command_line_is_split_as_windows_does_ours() {
        let pin = Pin::new("R58T51N3G2X", "com.whatsapp").unwrap();
        assert_eq!(
            split_args(&pin.args()),
            argv(&["--phone-app", "R58T51N3G2X", "com.whatsapp"])
        );
        assert_eq!(
            split_args("\"C:\\Program Files\\Open Android DeX\\oadx.exe\"  --phone-app R58 \"com.whatsapp\""),
            argv(&["C:\\Program Files\\Open Android DeX\\oadx.exe", "--phone-app", "R58", "com.whatsapp"])
        );
        assert_eq!(split_args("a \"\" b"), argv(&["a", "", "b"]));
        assert!(split_args("   ").is_empty());
    }

    /// A pin made by an older copy of the app, from a window over Wi-Fi: that
    /// copy's folder has gone, as a portable one replaced by the next version's
    /// does, and its icon with it. Healed, the pin starts this copy, for the
    /// phone the address was, with an icon that is there. A shortcut that is
    /// not a phone app's is left alone.
    #[cfg(windows)]
    #[test]
    fn a_taskbar_pin_is_pointed_at_this_copy_its_phone_and_an_icon() {
        use windows::core::{Interface, HSTRING};
        use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER,
            COINIT_APARTMENTTHREADED, STGM_READ,
        };
        use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
        use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

        let dir = std::env::temp_dir().join(format!("oadx-pin-{}", std::process::id()));
        let old = dir.join("Open.Android.DeX_0.3.29_x64_portable");
        let old_exe = old.join("Open Android DeX.exe");
        let new_exe = dir
            .join("Open.Android.DeX_0.3.31_x64_portable")
            .join("Open Android DeX.exe");
        let ico = dir.join("com.whatsapp@1.ico");
        for file in [&old_exe, &new_exe, &ico] {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, b"").unwrap();
        }
        let ours = dir.join("WhatsApp.lnk");
        let theirs = dir.join("Something else.lnk");
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let make = |file: &Path, id: Option<String>| {
                let link: IShellLinkW =
                    CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
                link.SetPath(&HSTRING::from(old_exe.as_path())).unwrap();
                link.SetArguments(&HSTRING::from(
                    "--phone-app \"192.168.1.20:37159\" \"com.whatsapp\"",
                ))
                .unwrap();
                link.SetIconLocation(&HSTRING::from(old.join("com.whatsapp@0.ico").as_path()), 0)
                    .unwrap();
                if let Some(id) = id {
                    let store: IPropertyStore = link.cast().unwrap();
                    store.SetValue(&PKEY_AppUserModel_ID, &lpwstr(&id)).unwrap();
                    store.Commit().unwrap();
                }
                link.cast::<IPersistFile>()
                    .unwrap()
                    .Save(&HSTRING::from(file), true)
                    .unwrap();
            };
            make(&ours, Some(super::super::app_user_model_id("com.whatsapp")));
            make(&theirs, None);
        }
        std::fs::remove_dir_all(&old).unwrap();

        let phone_for = |pin: &Pin| {
            if pin.phone == "192.168.1.20:37159" {
                "R58T51N3G2X".to_string()
            } else {
                pin.phone.clone()
            }
        };
        let icon_for = |_: &str, _: &Pin| Some(ico.clone());
        unsafe {
            let healed = heal_link(&ours, &new_exe, true, &phone_for, &icon_for)
                .unwrap()
                .unwrap();
            assert_eq!(
                (healed.pkg.as_str(), healed.name.as_str()),
                ("com.whatsapp", "WhatsApp")
            );
            assert_eq!(healed.changes.len(), 3, "{:?}", healed.changes);
            assert!(heal_link(&theirs, &new_exe, true, &phone_for, &icon_for)
                .unwrap()
                .is_none());

            // Read back as Windows reads it when the pin is clicked.
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            link.cast::<IPersistFile>()
                .unwrap()
                .Load(&HSTRING::from(ours.as_path()), STGM_READ)
                .unwrap();
            assert!(same_file(&target_of(&link).unwrap(), &new_exe));
            let mut args = vec![0u16; 512];
            link.GetArguments(&mut args).unwrap();
            assert_eq!(wide(&args), "--phone-app \"R58T51N3G2X\" \"com.whatsapp\"");
            let (mut icon, mut index) = (vec![0u16; 512], 0);
            link.GetIconLocation(&mut icon, &mut index).unwrap();
            assert!(same_file(Path::new(&wide(&icon)), &ico));

            // Healed once, there is nothing left to change.
            assert!(heal_link(&ours, &new_exe, true, &phone_for, &icon_for)
                .unwrap()
                .unwrap()
                .changes
                .is_empty());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A VT_LPWSTR PROPVARIANT, as apps/win sets a window's AppUserModelID with.
    #[cfg(windows)]
    fn lpwstr(s: &str) -> windows::Win32::System::Com::StructuredStorage::PROPVARIANT {
        use windows::core::PWSTR;
        use windows::Win32::System::Com::CoTaskMemAlloc;
        use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
        use windows::Win32::System::Variant::VT_LPWSTR;
        let wide: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let mem = CoTaskMemAlloc(wide.len() * 2) as *mut u16;
            std::ptr::copy_nonoverlapping(wide.as_ptr(), mem, wide.len());
            let mut pv = PROPVARIANT::default();
            let inner = &mut pv.Anonymous.Anonymous;
            inner.vt = VT_LPWSTR;
            inner.Anonymous.pwszVal = PWSTR(mem);
            pv
        }
    }
}
