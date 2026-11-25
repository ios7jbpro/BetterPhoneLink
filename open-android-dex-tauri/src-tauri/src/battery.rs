//! The phones' batteries, for the title bar's phone box: how much is left, whether
//! the phone is charging and from what.
//!
//! Read with `dumpsys battery`, which the shell may always run and which needs no
//! app on the phone, so it works for any phone adb can reach, on the cable or on
//! Wi-Fi. The window asks for every phone it shows at once; one that does not answer
//! in time is left out, and the window keeps what it last knew of it.

use std::time::Duration;

use serde::Serialize;

use crate::adb;

/// A phone that takes longer than this to answer is left out of this round.
const ASK_TIMEOUT: Duration = Duration::from_secs(6);

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Battery {
    pub serial: String,
    /// 0 to 100.
    pub level: u32,
    /// "charging", "discharging", "full", "not-charging" (plugged in, not taking
    /// charge: too hot, or the phone's own limit) or "unknown".
    pub status: String,
    /// What it is plugged into: "ac", "usb", "wireless" or "dock"; None on its own.
    pub plugged: Option<String>,
    /// In degrees Celsius.
    pub temperature: Option<f32>,
}

/// The value of `key` in `dumpsys battery`'s "  key: value" lines, the first time it is said.
fn value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let (k, v) = line.trim().split_once(':')?;
        (k.trim() == key).then(|| v.trim())
    })
}

/// A phone's battery from what `dumpsys battery` printed, or None when it said no level.
fn parse(serial: &str, text: &str) -> Option<Battery> {
    let level: i64 = value(text, "level")?.parse().ok()?;
    let scale: i64 = value(text, "scale").and_then(|s| s.parse().ok()).filter(|s| *s > 0).unwrap_or(100);
    let level = (level.clamp(0, scale) * 100 / scale) as u32;
    let status = match value(text, "status").and_then(|s| s.parse::<u32>().ok()) {
        Some(2) => "charging",
        Some(3) => "discharging",
        Some(4) => "not-charging",
        Some(5) => "full",
        _ => "unknown",
    };
    let on = |key: &str| value(text, key) == Some("true");
    let plugged = if on("AC powered") {
        Some("ac")
    } else if on("USB powered") {
        Some("usb")
    } else if on("Wireless powered") {
        Some("wireless")
    } else if on("Dock powered") {
        Some("dock")
    } else {
        None
    };
    // Tenths of a degree.
    let temperature = value(text, "temperature").and_then(|t| t.parse::<f32>().ok()).map(|t| t / 10.0);
    Some(Battery {
        serial: serial.to_string(),
        level,
        status: status.to_string(),
        plugged: plugged.map(str::to_string),
        temperature,
    })
}

fn ask(app: &tauri::AppHandle, serial: &str) -> Option<Battery> {
    let text = adb::run_adb_quiet_timeout(app, &["-s", serial, "shell", "dumpsys battery"], ASK_TIMEOUT).ok()?;
    parse(serial, &text)
}

/// The battery of each of `serials`, at once; a phone that did not answer is not in the list.
#[tauri::command(async)]
pub fn phone_batteries(app: tauri::AppHandle, serials: Vec<String>) -> Vec<Battery> {
    let asked: Vec<_> = serials
        .into_iter()
        .map(|serial| {
            let app = app.clone();
            std::thread::spawn(move || ask(&app, &serial))
        })
        .collect();
    asked.into_iter().filter_map(|t| t.join().ok().flatten()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verbatim shape of a phone charging over USB.
    const CHARGING: &str = "Current Battery Service state:\n  AC powered: false\n  USB powered: true\n  Wireless powered: false\n  Dock powered: false\n  Max charging current: 500000\n  Charge counter: 2400000\n  status: 2\n  health: 2\n  present: true\n  level: 87\n  scale: 100\n  voltage: 4123\n  temperature: 301\n  technology: Li-ion\n";

    #[test]
    fn a_phone_charging_over_usb() {
        let b = parse("X", CHARGING).expect("a level");
        assert_eq!((b.level, b.status.as_str(), b.plugged.as_deref()), (87, "charging", Some("usb")));
        assert_eq!(b.temperature, Some(30.1));
    }

    #[test]
    fn a_phone_on_its_own_battery() {
        let text = CHARGING.replace("USB powered: true", "USB powered: false").replace("status: 2", "status: 3").replace("level: 87", "level: 14");
        let b = parse("X", &text).expect("a level");
        assert_eq!((b.level, b.status.as_str(), b.plugged), (14, "discharging", None));
    }

    #[test]
    fn full_and_not_charging_and_wireless() {
        let full = CHARGING.replace("status: 2", "status: 5").replace("level: 87", "level: 100");
        assert_eq!(parse("X", &full).map(|b| b.status), Some("full".to_string()));
        let held = CHARGING.replace("status: 2", "status: 4");
        assert_eq!(parse("X", &held).map(|b| b.status), Some("not-charging".to_string()));
        let pad = CHARGING.replace("USB powered: true", "USB powered: false").replace("Wireless powered: false", "Wireless powered: true");
        assert_eq!(parse("X", &pad).and_then(|b| b.plugged), Some("wireless".to_string()));
    }

    #[test]
    fn a_scale_other_than_a_hundred_is_a_percentage() {
        let text = "  status: 3\n  level: 4\n  scale: 5\n";
        assert_eq!(parse("X", text).map(|b| b.level), Some(80));
    }

    #[test]
    fn no_level_is_no_battery() {
        assert_eq!(parse("X", ""), None);
        assert_eq!(parse("X", "Can't find service: battery"), None);
        // The first time a key is said counts: a later one (a fake, a second block) does not.
        assert_eq!(parse("X", "  level: 40\n  level: 99\n").map(|b| b.level), Some(40));
    }
}
