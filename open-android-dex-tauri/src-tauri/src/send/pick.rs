//! The system's own folder chooser, for Keep a copy's Change…: the shell's
//! IFileOpenDialog on Windows. Written here rather than taken from
//! tauri-plugin-dialog, which would have moved other packages in Cargo.lock
//! (doc/send-to-computer.md).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager};
use windows::core::HSTRING;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS,
    SIGDN_FILESYSPATH,
};

/// A chooser is open: Change… pressed again brings no second one.
static OPEN: AtomicBool = AtomicBool::new(false);

/// A folder the person chose, starting at `start`; None if they cancelled.
pub fn folder(app: &AppHandle, start: Option<&Path>) -> Result<Option<PathBuf>, String> {
    if OPEN.swap(true, Ordering::SeqCst) {
        return Err("The folder chooser is open already.".into());
    }
    let chosen = pick_folder(app, start);
    OPEN.store(false, Ordering::SeqCst);
    chosen
}

fn pick_folder(app: &AppHandle, start: Option<&Path>) -> Result<Option<PathBuf>, String> {
    let start = start.map(|p| p.to_path_buf());
    // Owned by the app's window, so it stays in front of it and the window waits for it.
    let owner = app.get_webview_window("main").and_then(|w| w.hwnd().ok()).map(|h| h.0 as isize);
    // A thread of its own, its own apartment: it blocks only that thread.
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let r = (|| -> windows::core::Result<Option<PathBuf>> {
            let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let options = dialog.GetOptions()?;
            dialog.SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
            dialog.SetTitle(&HSTRING::from("Choose where to save your phone's photos"))?;
            if let Some(s) = &start {
                if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(s.as_os_str()), None) {
                    let _ = dialog.SetFolder(&item);
                }
            }
            let owner = owner.map(|h| windows::Win32::Foundation::HWND(h as *mut core::ffi::c_void));
            if dialog.Show(owner).is_err() {
                return Ok(None);
            }
            let item = dialog.GetResult()?;
            let name = item.GetDisplayName(SIGDN_FILESYSPATH)?;
            let path = name.to_string().ok().map(PathBuf::from);
            CoTaskMemFree(Some(name.0 as *const _));
            Ok(path)
        })();
        CoUninitialize();
        r.map_err(|e| e.to_string())
    })
    .join()
    .map_err(|_| "The folder chooser didn't open.".to_string())?
}
