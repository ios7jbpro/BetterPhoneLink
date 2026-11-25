//! Which of a phone's apps are opened most, for the tray flyout's "most used".
//!
//! Counted when an app's window opens here, whichever way it was asked for (a
//! click, a pinned button, a notification), and kept per phone in the app's
//! config folder. Small enough to read whole and write whole: an app is opened
//! a few times a minute at the most.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// What the app is called, as its window's title bar said.
    pub label: String,
    pub opened: u32,
    /// When it was last opened, in ms since the epoch.
    pub last: i64,
}

/// Phone (its own serial) → package → how it is used.
type Table = HashMap<String, HashMap<String, Entry>>;

fn table() -> &'static Mutex<Option<Table>> {
    static T: OnceLock<Mutex<Option<Table>>> = OnceLock::new();
    T.get_or_init(Default::default)
}

fn path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("app-usage.json"))
}

/// The table, read off disk the first time it is wanted, handed to `f`.
fn with<R>(app: &AppHandle, f: impl FnOnce(&mut Table) -> R) -> R {
    let mut slot = table().lock().unwrap_or_else(|e| e.into_inner());
    let table = slot.get_or_insert_with(|| {
        path(app)
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    });
    f(table)
}

fn save(app: &AppHandle, table: &Table) {
    let Some(path) = path(app) else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string(table) {
        let _ = std::fs::write(path, json);
    }
}

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// `pkg` of `phone` was opened.
pub fn record(app: &AppHandle, phone: &str, pkg: &str, label: &str) {
    with(app, |t| {
        let e = t.entry(phone.to_string()).or_default().entry(pkg.to_string()).or_default();
        e.opened = e.opened.saturating_add(1);
        e.last = now_ms();
        if !label.is_empty() && label != pkg {
            e.label = label.to_string();
        }
        save(app, t);
    });
}

/// The `n` apps of `phone` opened most, the more recent first among equals.
pub fn top(app: &AppHandle, phone: &str, n: usize) -> Vec<(String, Entry)> {
    with(app, |t| t.get(phone).map(|apps| rank(apps, n)).unwrap_or_default())
}

/// When anything of `phone` was last opened; 0 for never.
pub fn last_used(app: &AppHandle, phone: &str) -> i64 {
    with(app, |t| t.get(phone).and_then(|a| a.values().map(|e| e.last).max()).unwrap_or(0))
}

fn rank(apps: &HashMap<String, Entry>, n: usize) -> Vec<(String, Entry)> {
    let mut all: Vec<(String, Entry)> = apps.iter().map(|(p, e)| (p.clone(), e.clone())).collect();
    all.sort_by(|a, b| b.1.opened.cmp(&a.1.opened).then(b.1.last.cmp(&a.1.last)).then(a.0.cmp(&b.0)));
    all.truncate(n);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(opened: u32, last: i64) -> Entry {
        Entry { label: String::new(), opened, last }
    }

    #[test]
    fn the_most_opened_come_first_and_a_tie_goes_to_the_newer() {
        let mut apps = HashMap::new();
        apps.insert("a".to_string(), entry(3, 10));
        apps.insert("b".to_string(), entry(9, 5));
        apps.insert("c".to_string(), entry(3, 20));
        apps.insert("d".to_string(), entry(1, 99));
        let order: Vec<String> = rank(&apps, 3).into_iter().map(|(p, _)| p).collect();
        assert_eq!(order, ["b", "c", "a"]);
    }

    #[test]
    fn fewer_than_asked_for_is_all_there_is() {
        let mut apps = HashMap::new();
        apps.insert("only".to_string(), entry(1, 1));
        assert_eq!(rank(&apps, 5).len(), 1);
        assert!(rank(&HashMap::new(), 5).is_empty());
    }
}
