//! Starting with the computer, hidden to the tray.
//!
//! This app is tray-first: closing the main window hides it (`quit.rs`), and
//! the tray icon is how it is used while the window is away. So "start with
//! the computer" means the app is here at login, with its icon and no window:
//! the phones reconnect, notifications come through, and nothing appears on
//! the desktop at boot.
//!
//! The switch is the user's alone. Nothing here turns itself on at install
//! time or on first run — an app that starts by itself the first time it is
//! installed is a surprise, and on a shared machine an unwelcome one.
//!
//! On Windows the entry is `HKCU\…\Run` under [`NAME`], its command line
//! pointing at this copy of the app with [`ARG`] after it: `apps::pin` reads
//! that flag as a run with no window, the same way it reads a pinned app's.
//! On macOS a LaunchAgent does the same with the bundle's own executable.
//! Linux is left out: every desktop there has its own autostart standard, and
//! a `.desktop` file written into the wrong one is a silent no-op.
//!
//! The command line is rewritten on every start while the switch is on
//! ([`heal`]). A portable folder that was moved, an update installed elsewhere,
//! an AppImage mounted at a new path — each leaves the entry naming a file that
//! is no longer there, and the run then simply does not happen, with nothing
//! said about it.

use serde::Serialize;
use tauri::AppHandle;

/// What an autostart run is started with: no window, only the tray.
pub const ARG: &str = "--autostart";

/// The name this app is known by in the system's startup list.
///
/// Fixed, so an entry that is on can always be found again and switched off. An
/// update that changed the name would leave a second one behind, and the user
/// would have no way to remove the entry that no longer does anything.
const NAME: &str = "BetterPhoneLink";

/// Whether a run was started by the system at login, rather than by hand.
pub fn from_args(argv: &[String]) -> bool {
    argv.iter().any(|a| a == ARG)
}

/// What the switch shows, and why it is not drawn at all on some hosts.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// The feature exists on this host, so the switch is drawn.
    pub supported: bool,
    /// The app is set to start with the computer.
    pub on: bool,
    /// Why the switch is not there, in a sentence, when it is not.
    pub reason: Option<String>,
}

pub fn state() -> State {
    #[cfg(windows)]
    {
        State {
            supported: true,
            on: windows_impl::read().is_some(),
            reason: None,
        }
    }
    #[cfg(target_os = "macos")]
    {
        State {
            supported: true,
            on: macos_impl::read(),
            reason: None,
        }
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        State {
            supported: false,
            on: false,
            reason: Some("Set this in your desktop's own startup settings".into()),
        }
    }
}

/// Turn it on or off.
pub fn set(app: &AppHandle, on: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        let _ = app;
        windows_impl::write(on)
    }
    #[cfg(target_os = "macos")]
    {
        let _ = app;
        macos_impl::write(on)
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = (app, on);
        Err(state()
            .reason
            .unwrap_or_else(|| "Not supported on this PC".into()))
    }
}

/// At start: an entry that is on is pointed at this copy of the app.
pub fn heal() {
    #[cfg(windows)]
    if windows_impl::read().is_some() {
        if let Err(e) = windows_impl::write(true) {
            log::warn!("autostart: could not point the startup entry at this copy: {e}");
        }
    }
    #[cfg(target_os = "macos")]
    if macos_impl::read() {
        if let Err(e) = macos_impl::write(true) {
            log::warn!("autostart: could not point the startup entry at this copy: {e}");
        }
    }
}

// ── Windows ────────────────────────────────────────────────────────────

#[cfg(windows)]
mod windows_impl {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows::Win32::System::Registry::{
        RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
    };

    use super::NAME;

    /// Where Windows reads what to start at login, for this user.
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    /// The command line stored for this app, if it is on.
    pub fn read() -> Option<String> {
        let mut size = 0u32;
        let found = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(RUN),
                &HSTRING::from(NAME),
                RRF_RT_REG_SZ,
                None,
                None,
                Some(&mut size),
            )
        };
        // Nothing there is the ordinary "off", not a failure to report.
        if found != ERROR_SUCCESS || size < 2 {
            return None;
        }
        let mut buffer = vec![0u16; size as usize / 2];
        let found = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(RUN),
                &HSTRING::from(NAME),
                RRF_RT_REG_SZ,
                None,
                Some(buffer.as_mut_ptr() as *mut core::ffi::c_void),
                Some(&mut size),
            )
        };
        if found != ERROR_SUCCESS {
            return None;
        }
        let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        Some(String::from_utf16_lossy(&buffer[..len]))
    }

    /// Set it on, naming this copy of the app, or take it off.
    pub fn write(on: bool) -> Result<(), String> {
        if on {
            let command = super::command()?;
            let wide: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
            let rc = unsafe {
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    &HSTRING::from(RUN),
                    &HSTRING::from(NAME),
                    REG_SZ.0,
                    Some(wide.as_ptr() as *const core::ffi::c_void),
                    (wide.len() * 2) as u32,
                )
            };
            return (rc == ERROR_SUCCESS)
                .then_some(())
                .ok_or_else(|| format!("Windows refused the startup entry ({})", rc.0));
        }
        let rc = unsafe {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(RUN), &HSTRING::from(NAME))
        };
        // Already gone is the state that was asked for, and is not a failure.
        if rc == ERROR_SUCCESS || rc == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        Err(format!(
            "Windows refused to remove the startup entry ({})",
            rc.0
        ))
    }
}

// ── macOS ──────────────────────────────────────────────────────────────

#[cfg(target_os = "macos")]
mod macos_impl {
    use std::path::PathBuf;
    use std::process::Command;

    /// The label macOS files this agent under, and how it is found again.
    const LABEL: &str = "com.betterphonelink.autostart";

    fn plist_path() -> Option<PathBuf> {
        let home = std::env::var_os("HOME").map(PathBuf::from)?;
        Some(
            home.join("Library/LaunchAgents")
                .join(format!("{LABEL}.plist")),
        )
    }

    pub fn read() -> bool {
        plist_path().is_some_and(|p| p.is_file())
    }

    /// The agent's file, as XML. Separated out so the shape can be tested
    /// without touching the disk.
    pub fn plist(command: &str) -> String {
        let (program, args) = split_command(command);
        let mut items = String::new();
        items += &format!("    <string>{}</string>\n", xml(&program));
        for arg in &args {
            items += &format!("    <string>{}</string>\n", xml(arg));
        }
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\">\n\
             <dict>\n\
             \x20   <key>Label</key>\n\
             \x20   <string>{label}</string>\n\
             \x20   <key>ProgramArguments</key>\n\
             \x20   <array>\n{items}\x20   </array>\n\
             \x20   <key>RunAtLoad</key>\n\
             \x20   <true/>\n\
             </dict>\n\
             </plist>\n",
            label = LABEL,
            items = items,
        )
    }

    /// `"…/App.app/Contents/MacOS/…" --autostart` back into its two parts.
    fn split_command(command: &str) -> (String, Vec<String>) {
        let trimmed = command.trim();
        match trimmed.strip_prefix('"') {
            Some(rest) => match rest.split_once('"') {
                Some((program, args)) => (
                    program.to_string(),
                    args.split_whitespace().map(str::to_string).collect(),
                ),
                None => (rest.to_string(), Vec::new()),
            },
            None => {
                let mut parts = trimmed.split_whitespace();
                (
                    parts.next().unwrap_or_default().to_string(),
                    parts.map(str::to_string).collect(),
                )
            }
        }
    }

    fn xml(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    /// Write it on, naming this copy of the app, or take it off.
    pub fn write(on: bool) -> Result<(), String> {
        let Some(path) = plist_path() else {
            return Err("Could not find your home folder".into());
        };
        // Unloaded first either way, so a login that already holds the old one
        // picks up its replacement rather than keeping what it started with.
        if path.is_file() {
            let _ = Command::new("launchctl")
                .args(["unload", &path.to_string_lossy()])
                .status();
        }
        if !on {
            return match std::fs::remove_file(&path) {
                Ok(()) => Ok(()),
                // Nothing there is the state that was asked for.
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(format!("Could not remove the startup agent ({e})")),
            };
        }
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        std::fs::write(&path, plist(&super::command()?))
            .map_err(|e| format!("Could not write the startup agent ({e})"))
    }
}

// ── the command line both systems store ────────────────────────────────

/// The switch, as the page asks for it.
#[tauri::command]
pub fn autostart_state() -> State {
    state()
}

/// Flip it. Answered with what is true afterwards, so the page never draws a
/// switch in a position the system did not accept.
#[tauri::command]
pub fn autostart_set(app: AppHandle, on: bool) -> Result<State, String> {
    set(&app, on)?;
    log::info!("autostart: {}", if on { "on" } else { "off" });
    Ok(state())
}

/// This app, told to keep to the tray.
#[cfg(windows)]
fn command() -> Result<String, String> {
    let exe = crate::apps::pin::launcher().ok_or("Could not tell where this app is")?;
    Ok(format!("\"{}\" {ARG}", exe.display()))
}

#[cfg(target_os = "macos")]
fn command() -> Result<String, String> {
    let exe =
        std::env::current_exe().map_err(|e| format!("Could not tell where this app is ({e})"))?;
    Ok(format!("\"{}\" {ARG}", exe.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_login_flag_is_read_off_the_command_line() {
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(from_args(&args(&["app.exe", ARG])));
        assert!(from_args(&args(&["app.exe", "--other", ARG])));
        assert!(!from_args(&args(&["app.exe"])));
        // Near misses are not it: a pinned app's run is a different one.
        assert!(!from_args(&args(&[
            "app.exe",
            "--phone-app",
            "R58T51N3G2X",
            "com.whatsapp"
        ])));
        assert!(!from_args(&args(&["app.exe", "--autostart=1"])));
    }
}
