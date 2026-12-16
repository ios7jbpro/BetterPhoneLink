//! The tray icon, and the flyout a click on it opens.
//!
//! Closing the main window hides it here instead of quitting (quit.rs), so this
//! is what the app is while its window is away: an icon, a right-click menu to
//! bring the window back or to quit, and on a left click a small flyout with
//! each phone's five most used apps and the last three notifications of them
//! all. Clicking one opens that app's window, or the app at that notification,
//! directly.
//!
//! The flyout is a window of its own, made once at start and kept hidden
//! (`#tray`, TrayFlyout.tsx): a page that is already loaded shows at once. It
//! hides when it loses focus, as every flyout does.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::{adb, apps, notifications};

/// The flyout's window.
const LABEL: &str = "tray";
/// The page, in logical pixels: the card and the room around it for its shadow.
const WIDTH: f64 = 384.0;
const HEIGHT: f64 = 492.0;
/// Between the flyout and the icon it came from.
const GAP: f64 = 6.0;
/// How many apps and notifications it lists.
const APPS: usize = 5;
const NOTES: usize = 3;
/// A click on the icon within this long of the flyout hiding itself is the click
/// that hid it (the press took its focus away), not a second one that opens it.
const JUST_HID: Duration = Duration::from_millis(300);

/// The icon exists: the window can be hidden to it and brought back from it.
static READY: AtomicBool = AtomicBool::new(false);

/// The tray menu's switch for starting with the computer: ticked or not.
static STARTS_WITH: AtomicBool = AtomicBool::new(false);

/// The menu's switch item itself, kept so a flip can re-tick it. A tray's own
/// handle can't reach into its menu, but the item can tick itself.
static START_ITEM: Mutex<Option<CheckMenuItem<tauri::Wry>>> = Mutex::new(None);
static HID_AT: Mutex<Option<Instant>> = Mutex::new(None);

/// Whether closing the main window may hide it: there is an icon to bring it back from.
pub fn ready() -> bool {
    READY.load(Ordering::SeqCst)
}

/// At start: the icon and its menu, and the flyout, hidden.
pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Open BetterPhoneLink", true, None::<&str>)?;
    // The window is usually away, so the switch is here as well as on the page
    // (App.tsx). Not drawn where the host has no such thing: a tick that does
    // nothing is worse than none.
    let autostart = crate::autostart::state();
    STARTS_WITH.store(autostart.on, Ordering::SeqCst);
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let start = if autostart.supported {
        Some(CheckMenuItem::with_id(
            app,
            "start-with",
            "Start with the computer",
            true,
            autostart.on,
            None::<&str>,
        )?)
    } else {
        None
    };
    // Two shapes rather than one list with a hole in it: the menu is built once
    // at start, and each arm keeps its items' own types.
    *START_ITEM.lock().unwrap_or_else(|e| e.into_inner()) = start.clone();
    let menu = match &start {
        Some(start) => Menu::with_items(
            app,
            &[
                &show,
                &PredefinedMenuItem::separator(app)?,
                start,
                &PredefinedMenuItem::separator(app)?,
                &quit,
            ],
        )?,
        None => Menu::with_items(app, &[&show, &PredefinedMenuItem::separator(app)?, &quit])?,
    };
    let mut icon = TrayIconBuilder::with_id("main")
        .tooltip("BetterPhoneLink")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => apps::pin::show_main(app),
            "start-with" => {
                let on = !STARTS_WITH.load(Ordering::SeqCst);
                match crate::autostart::set(app, on) {
                    Ok(()) => {
                        STARTS_WITH.store(on, Ordering::SeqCst);
                        if let Some(item) = START_ITEM
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .as_ref()
                        {
                            let _ = item.set_checked(on);
                        }
                        let _ = app.emit("autostart:changed", crate::autostart::state());
                    }
                    Err(e) => log::warn!("autostart: {e}"),
                }
            }
            "quit" => crate::quit::request_quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                rect,
                position,
                ..
            } = event
            {
                toggle(tray.app_handle(), rect, position);
            }
        });
    if let Some(image) = app.default_window_icon() {
        icon = icon.icon(image.clone());
    }
    icon.build(app)?;
    flyout(app)?;
    READY.store(true, Ordering::SeqCst);
    log::info!("tray: the icon is up");
    Ok(())
}

/// The flyout's window, made if it is not there.
fn flyout(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    if let Some(w) = app.get_webview_window(LABEL) {
        return Ok(w);
    }
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html#tray=1".into()))
        .title("BetterPhoneLink")
        .inner_size(WIDTH, HEIGHT)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .focused(false)
        .build()
}

/// The flyout lost the keys: it goes. Called for every window's focus change.
pub fn focus_changed(window: &tauri::Window, focused: bool) {
    if window.label() != LABEL || focused {
        return;
    }
    if window.is_visible().unwrap_or(false) {
        let _ = window.hide();
        *HID_AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Instant::now());
    }
}

fn hide(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.hide();
    }
}

/// A left click on the icon: the flyout, above it (or below, for a taskbar at the top).
fn toggle(app: &AppHandle, rect: tauri::Rect, cursor: PhysicalPosition<f64>) {
    let Ok(w) = flyout(app) else { return };
    if w.is_visible().unwrap_or(false) {
        let _ = w.hide();
        return;
    }
    if HID_AT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .is_some_and(|at| at.elapsed() < JUST_HID)
    {
        return;
    }
    let icon_at = rect.position.to_physical::<f64>(1.0);
    let icon_size = rect.size.to_physical::<f64>(1.0);
    // The icon's own box when the system says it; else the pointer, which just clicked it.
    let (cx, top, bottom) = if icon_size.width > 0.0 {
        (
            icon_at.x + icon_size.width / 2.0,
            icon_at.y,
            icon_at.y + icon_size.height,
        )
    } else {
        (cursor.x, cursor.y, cursor.y)
    };
    let _ = w.set_size(LogicalSize::new(WIDTH, HEIGHT));
    let monitor = app
        .monitor_from_point(cx, top)
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten());
    let scale = monitor.as_ref().map(|m| m.scale_factor()).unwrap_or(1.0);
    let (width, height) = (WIDTH * scale, HEIGHT * scale);
    let gap = GAP * scale;
    let (x, y) = match &monitor {
        Some(m) => {
            let (mx, my) = (f64::from(m.position().x), f64::from(m.position().y));
            let (mw, mh) = (f64::from(m.size().width), f64::from(m.size().height));
            let x = (cx - width / 2.0).clamp(mx, (mx + mw - width).max(mx));
            // Above the icon when it is in the lower half of the screen, which is where a taskbar is.
            let y = if top > my + mh / 2.0 {
                top - height - gap
            } else {
                bottom + gap
            };
            (x, y.clamp(my, (my + mh - height).max(my)))
        }
        None => (cx - width / 2.0, top - height - gap),
    };
    let _ = w.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
    let _ = w.show();
    let _ = w.set_focus();
    let _ = app.emit_to(LABEL, "tray:show", ());
}

// ── what the flyout shows ──

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayPhone {
    /// The phone's own serial: what its apps and notifications are kept under.
    pub phone: String,
    /// The serial adb reaches it by now, for its battery.
    pub serial: String,
    pub name: String,
    /// The apps of this phone opened most.
    pub apps: Vec<TrayApp>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayApp {
    pub pkg: String,
    pub label: String,
    pub icon: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayNote {
    pub phone: String,
    pub phone_name: String,
    pub key: String,
    pub pkg: String,
    pub app: String,
    pub title: String,
    pub text: String,
    pub when: i64,
    pub icon: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TraySummary {
    /// Every phone attached, once each, with its most used apps.
    pub phones: Vec<TrayPhone>,
    /// The one used last (its `phone`): the flyout opens on it. None while none has been used.
    pub last: Option<String>,
    /// The latest, from every phone: with more than one phone, each names its own.
    pub notifications: Vec<TrayNote>,
}

fn icon_of(app: &AppHandle, phone: &str, pkg: &str) -> Option<String> {
    apps::icons::newest(app, phone, pkg).map(|(_, png)| apps::icons::data_url(&png))
}

/// What the flyout lists now.
#[tauri::command(async)]
pub fn tray_summary(app: AppHandle) -> TraySummary {
    let devices = adb::recent_devices(&app, Duration::from_secs(3));
    let mut phones: Vec<(String, String)> = Vec::new();
    for d in devices.iter().filter(|d| d.state == "device") {
        let id = apps::phone_id(d);
        if !phones.iter().any(|(p, _)| *p == id) {
            phones.push((id, apps::device_name(d)));
        }
    }
    // The phone used last, which the flyout opens on; none if no phone's app was ever opened.
    let last = phones
        .iter()
        .map(|(id, _)| (apps::usage::last_used(&app, id), id))
        .filter(|(at, _)| *at > 0)
        .max_by_key(|(at, _)| *at)
        .map(|(_, id)| id.clone());
    let listed: Vec<TrayPhone> = phones
        .iter()
        .map(|(id, name)| TrayPhone {
            serial: apps::best_serial(&devices, id).unwrap_or_default(),
            phone: id.clone(),
            name: name.clone(),
            apps: apps::usage::top(&app, id, APPS)
                .into_iter()
                .map(|(pkg, e)| TrayApp {
                    icon: icon_of(&app, id, &pkg),
                    label: if e.label.is_empty() {
                        pkg.clone()
                    } else {
                        e.label
                    },
                    pkg,
                })
                .collect(),
        })
        .collect();
    let notes = notifications::recent(NOTES)
        .into_iter()
        .map(|n| TrayNote {
            phone_name: phones
                .iter()
                .find(|(p, _)| *p == n.phone)
                .map(|(_, name)| name.clone())
                .unwrap_or_default(),
            icon: icon_of(&app, &n.phone, &n.pkg),
            phone: n.phone,
            key: n.key,
            pkg: n.pkg,
            app: n.app,
            title: n.title,
            text: n.text,
            when: n.when,
        })
        .collect();
    TraySummary {
        phones: listed,
        last,
        notifications: notes,
    }
}

/// An app of the flyout, clicked: its window, as the Apps tab opens it.
#[tauri::command(async)]
pub fn tray_open_app(app: AppHandle, phone: String, pkg: String) -> Result<(), String> {
    hide(&app);
    let devices = adb::recent_devices(&app, Duration::from_secs(3));
    let serial = apps::best_serial(&devices, &phone).ok_or("That phone is not connected.")?;
    apps::apps_open(app, serial, pkg, None)
}

/// A notification of the flyout, clicked: its app's window, at that notification.
#[tauri::command]
pub fn tray_open_notification(app: AppHandle, phone: String, key: String) {
    hide(&app);
    notifications::open_item(&app, &phone, &key);
}

/// The button at the foot: the main window, back.
#[tauri::command]
pub fn tray_show_main(app: AppHandle) {
    hide(&app);
    apps::pin::show_main(&app);
}

/// Escape, or a click on nothing: the flyout goes.
#[tauri::command]
pub fn tray_hide(app: AppHandle) {
    hide(&app);
}
