//! On-demand GitHub Release downloader and ADB installer for the standalone
//! Linux app (`ios7jbpro/BetterPhoneLink-Linux`, package `com.ccrstech.linuxondroid`).
//!
//! Uses Windows' built-in WinHTTP stack (`windows-sys` `Win32_Networking_WinHttp`)
//! so the desktop app fetches release metadata and streams the APK with zero
//! extra HTTP/TLS crates.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

pub const LINUX_REPO: &str = "ios7jbpro/BetterPhoneLink-Linux";
pub const LINUX_PKG: &str = "com.ccrstech.linuxondroid";
pub const LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/ios7jbpro/BetterPhoneLink-Linux/releases/latest";

const PREFERRED_APK_NAME: &str = "BetterPhoneLink-Linux.apk";
const CACHE_PREFIX: &str = "BetterPhoneLink-Linux-";
const CACHE_SUFFIX: &str = ".apk";
const PROGRESS_EVENT: &str = "linux-app:progress";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinuxAppStatus {
    pub installed: bool,
    pub pkg: String,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinuxInstallResult {
    pub tag: String,
    pub pkg: String,
    pub cached: bool,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinuxInstallProgress {
    pub serial: String,
    pub stage: &'static str,
    pub tag: Option<String>,
    pub downloaded: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Deserialize)]
struct ReleaseInfo {
    tag_name: String,
    #[serde(default)]
    assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// Parse the `pm path` + `dumpsys package` probe output into `LinuxAppStatus`.
fn parse_status_output(out: &str) -> LinuxAppStatus {
    let mut installed = false;
    let mut version = None;
    for line in out.lines() {
        let trimmed = line.trim();
        if trimmed == "INSTALLED" {
            installed = true;
        } else if let Some(rest) = trimmed.strip_prefix("versionName=") {
            let v = rest.trim();
            if !v.is_empty() {
                version = Some(v.to_string());
            }
        }
    }
    LinuxAppStatus {
        installed,
        pkg: LINUX_PKG.to_string(),
        version: if installed { version } else { None },
    }
}

/// Sanitize a GitHub release tag for safe inclusion in a local APK filename.
fn sanitize_tag(tag: &str) -> String {
    let raw: String = tag
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let cleaned = raw.trim_matches(|c| c == '.' || c == '_');
    if cleaned.is_empty() {
        "latest".to_string()
    } else {
        cleaned.to_string()
    }
}

/// Parse a GitHub `/releases/latest` JSON payload and select the best `.apk` asset.
fn parse_latest_release(json: &[u8]) -> Result<(String, ReleaseAsset), String> {
    let release: ReleaseInfo = serde_json::from_slice(json)
        .map_err(|e| format!("Could not parse GitHub release metadata: {e}"))?;
    let tag = release.tag_name.trim().to_string();
    if tag.is_empty() {
        return Err("GitHub release metadata has an empty tag_name".into());
    }
    let asset = select_apk_asset(&release.assets).ok_or_else(|| {
        format!(
            "Release {tag} of {LINUX_REPO} does not contain an .apk asset."
        )
    })?;
    Ok((tag, asset.clone()))
}

/// Pick `BetterPhoneLink-Linux.apk` when present, otherwise the first `.apk` asset.
fn select_apk_asset(assets: &[ReleaseAsset]) -> Option<&ReleaseAsset> {
    assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(PREFERRED_APK_NAME))
        .or_else(|| {
            assets.iter().find(|a| {
                let lower = a.name.to_ascii_lowercase();
                lower.ends_with(".apk") && !a.browser_download_url.is_empty()
            })
        })
}

fn cache_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let base = app
        .path()
        .app_cache_dir()
        .or_else(|_| {
            std::env::var_os("LOCALAPPDATA")
                .map(|p| PathBuf::from(p).join("BetterPhoneLink").join("cache"))
                .ok_or_else(|| "could not determine cache directory".to_string())
        })
        .map_err(|e| format!("Could not resolve cache directory: {e}"))?;
    let dir = base.join("linux-apk");
    fs::create_dir_all(&dir)
        .map_err(|e| format!("Could not create cache directory {}: {e}", dir.display()))?;
    Ok(dir)
}

fn cleanup_old_apks(dir: &Path, keep_name: &str) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str == keep_name {
            continue;
        }
        if name_str.starts_with(CACHE_PREFIX)
            && (name_str.ends_with(CACHE_SUFFIX) || name_str.ends_with(".part"))
        {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn emit_progress(
    app: &AppHandle,
    serial: &str,
    stage: &'static str,
    tag: Option<&str>,
    downloaded: u64,
    total: u64,
) {
    let _ = app.emit(
        PROGRESS_EVENT,
        LinuxInstallProgress {
            serial: serial.to_string(),
            stage,
            tag: tag.map(ToString::to_string),
            downloaded,
            total,
        },
    );
}

/// Fast local ADB check — no network call.
#[tauri::command(async)]
pub fn linux_app_status(app: AppHandle, serial: String) -> Result<LinuxAppStatus, String> {
    let script = format!(
        "pm path {LINUX_PKG} >/dev/null 2>&1 && (echo INSTALLED; dumpsys package {LINUX_PKG} | grep -m1 versionName=) || echo ABSENT"
    );
    let out = crate::adb::run_adb_quiet_timeout(
        &app,
        &["-s", &serial, "shell", &script],
        Duration::from_secs(10),
    )?;
    Ok(parse_status_output(&out))
}

/// Download (with local tag cache) the latest GitHub Release APK of
/// `ios7jbpro/BetterPhoneLink-Linux` and install it onto `serial` over ADB.
#[tauri::command]
pub async fn linux_app_install(app: AppHandle, serial: String) -> Result<LinuxInstallResult, String> {
    tauri::async_runtime::spawn_blocking(move || install_blocking(&app, &serial))
        .await
        .map_err(|e| format!("Linux installer task failed: {e}"))?
}

fn install_blocking(app: &AppHandle, serial: &str) -> Result<LinuxInstallResult, String> {
    log::info!("linux-app: checking latest release of {LINUX_REPO} for {serial}");
    emit_progress(app, serial, "checking", None, 0, 0);

    let release_json = http::get_bytes(
        LATEST_RELEASE_URL,
        &[("Accept", "application/vnd.github+json")],
    )?;
    let (tag, asset) = parse_latest_release(&release_json)?;
    log::info!(
        "linux-app: latest release {tag}, asset {} ({} bytes)",
        asset.name,
        asset.size
    );

    let dir = cache_dir(app)?;
    let file_name = format!("{CACHE_PREFIX}{}{CACHE_SUFFIX}", sanitize_tag(&tag));
    let final_path = dir.join(&file_name);

    let mut cached = false;
    let final_size = if final_path.is_file() {
        let on_disk = fs::metadata(&final_path).map(|m| m.len()).unwrap_or(0);
        if asset.size > 0 && on_disk == asset.size {
            cached = true;
            log::info!(
                "linux-app: using cached {} ({on_disk} bytes)",
                final_path.display()
            );
            on_disk
        } else {
            0
        }
    } else {
        0
    };

    let size = if cached {
        final_size
    } else {
        let part_path = dir.join(format!("{file_name}.part"));
        emit_progress(app, serial, "downloading", Some(&tag), 0, asset.size);

        let mut last_emit = Instant::now();
        let mut last_bytes: u64 = 0;
        let dl_result = http::download_file(
            &asset.browser_download_url,
            &part_path,
            asset.size,
            |downloaded, total| {
                let bytes_delta = downloaded.saturating_sub(last_bytes);
                if last_emit.elapsed() >= Duration::from_millis(100)
                    || bytes_delta >= 256 * 1024
                    || (total > 0 && downloaded >= total)
                {
                    last_emit = Instant::now();
                    last_bytes = downloaded;
                    emit_progress(app, serial, "downloading", Some(&tag), downloaded, total);
                }
            },
        );

        let downloaded_size = match dl_result {
            Ok(n) => n,
            Err(e) => {
                let _ = fs::remove_file(&part_path);
                return Err(e);
            }
        };

        if final_path.exists() {
            let _ = fs::remove_file(&final_path);
        }
        fs::rename(&part_path, &final_path).map_err(|e| {
            let _ = fs::remove_file(&part_path);
            format!(
                "Could not finalize downloaded APK at {}: {e}",
                final_path.display()
            )
        })?;
        cleanup_old_apks(&dir, &file_name);
        log::info!(
            "linux-app: downloaded {downloaded_size} bytes → {}",
            final_path.display()
        );
        downloaded_size
    };

    emit_progress(app, serial, "installing", Some(&tag), size, size);
    let apk_str = final_path.to_string_lossy().into_owned();
    log::info!("linux-app: installing {apk_str} onto {serial}");
    crate::adb::install_apk(app, serial, &apk_str)
        .map_err(|e| format!("Could not install Linux app on phone: {e}"))?;

    emit_progress(app, serial, "done", Some(&tag), size, size);
    log::info!("linux-app: installed {LINUX_PKG} ({tag}) onto {serial}");

    Ok(LinuxInstallResult {
        tag,
        pkg: LINUX_PKG.to_string(),
        cached,
        size,
    })
}

#[cfg(windows)]
mod http {
    use super::*;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpAddRequestHeaders, WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl,
        WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData,
        WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
        URL_COMPONENTS, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ADDREQ_FLAG_ADD,
        WINHTTP_ADDREQ_FLAG_REPLACE, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY,
        WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS, WINHTTP_QUERY_CONTENT_LENGTH,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE,
    };

    const INTERNET_SCHEME_HTTPS: i32 = 2;
    const USER_AGENT: &str = "BetterPhoneLink";
    const CHUNK_SIZE: usize = 64 * 1024;

    struct WinHttpHandle(*mut c_void);

    impl WinHttpHandle {
        fn new(raw: *mut c_void, ctx: &str) -> Result<Self, String> {
            if raw.is_null() {
                Err(winhttp_err(ctx))
            } else {
                Ok(Self(raw))
            }
        }
    }

    impl Drop for WinHttpHandle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    WinHttpCloseHandle(self.0);
                }
            }
        }
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn winhttp_err(ctx: &str) -> String {
        let code = unsafe { GetLastError() };
        let hint = match code {
            12002 => "request timed out",
            12007 => "could not resolve host (check internet connection)",
            12029 => "could not connect to server (check internet connection)",
            12030 => "connection was terminated",
            12175 => "TLS/SSL security error",
            _ => "",
        };
        if hint.is_empty() {
            format!("{ctx} (WinHTTP error {code})")
        } else {
            format!("{ctx}: {hint} (WinHTTP error {code})")
        }
    }

    struct CrackedUrl {
        host: Vec<u16>,
        object: Vec<u16>,
        port: u16,
        https: bool,
    }

    fn crack_url(url: &str) -> Result<CrackedUrl, String> {
        let wide = to_wide(url);
        let mut comp: URL_COMPONENTS = unsafe { std::mem::zeroed() };
        comp.dwStructSize = std::mem::size_of::<URL_COMPONENTS>() as u32;
        // Setting pointer to null and length to non-zero tells WinHttpCrackUrl to
        // return pointers & exact lengths into `wide`, avoiding fixed buffer limits.
        comp.dwHostNameLength = 1;
        comp.dwUrlPathLength = 1;
        comp.dwExtraInfoLength = 1;

        let ok = unsafe { WinHttpCrackUrl(wide.as_ptr(), (wide.len() - 1) as u32, 0, &mut comp) };
        if ok == 0 {
            return Err(winhttp_err(&format!("Invalid URL {url}")));
        }

        let base = wide.as_ptr() as usize;
        let slice_from = |ptr: *mut u16, len: u32| -> &[u16] {
            if ptr.is_null() || len == 0 {
                &[]
            } else {
                let offset = (ptr as usize - base) / std::mem::size_of::<u16>();
                &wide[offset..offset + len as usize]
            }
        };

        let host_slice = slice_from(comp.lpszHostName, comp.dwHostNameLength);
        if host_slice.is_empty() {
            return Err(format!("URL has no host: {url}"));
        }
        let mut host = Vec::with_capacity(host_slice.len() + 1);
        host.extend_from_slice(host_slice);
        host.push(0);

        let path_slice = slice_from(comp.lpszUrlPath, comp.dwUrlPathLength);
        let extra_slice = slice_from(comp.lpszExtraInfo, comp.dwExtraInfoLength);
        let mut object = Vec::with_capacity(path_slice.len() + extra_slice.len() + 2);
        if path_slice.is_empty() {
            object.push(b'/' as u16);
        } else {
            object.extend_from_slice(path_slice);
        }
        object.extend_from_slice(extra_slice);
        object.push(0);

        let https = comp.nScheme == INTERNET_SCHEME_HTTPS;
        if !https {
            return Err(format!("Refusing non-HTTPS URL: {url}"));
        }

        Ok(CrackedUrl {
            host,
            object,
            port: comp.nPort,
            https,
        })
    }

    struct OpenRequest {
        _session: WinHttpHandle,
        _connect: WinHttpHandle,
        request: WinHttpHandle,
        content_length: Option<u64>,
    }

    fn open_get(url: &str, extra_headers: &[(&str, &str)]) -> Result<OpenRequest, String> {
        let parts = crack_url(url)?;
        let ua = to_wide(USER_AGENT);
        let session = WinHttpHandle::new(
            unsafe {
                WinHttpOpen(
                    ua.as_ptr(),
                    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                    null(),
                    null(),
                    0,
                )
            },
            "WinHttpOpen failed",
        )?;

        unsafe {
            // resolve 15s, connect 15s, send 30s, receive 60s
            WinHttpSetTimeouts(session.0, 15_000, 15_000, 30_000, 60_000);
        }

        let connect = WinHttpHandle::new(
            unsafe { WinHttpConnect(session.0, parts.host.as_ptr(), parts.port, 0) },
            "WinHttpConnect failed",
        )?;

        let verb = to_wide("GET");
        let flags = if parts.https { WINHTTP_FLAG_SECURE } else { 0 };
        let request = WinHttpHandle::new(
            unsafe {
                WinHttpOpenRequest(
                    connect.0,
                    verb.as_ptr(),
                    parts.object.as_ptr(),
                    null(),
                    null(),
                    null(),
                    flags,
                )
            },
            "WinHttpOpenRequest failed",
        )?;

        // Follow 302 redirects (e.g. GitHub Releases → objects.githubusercontent.com).
        let policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        let opt_ok = unsafe {
            WinHttpSetOption(
                request.0,
                WINHTTP_OPTION_REDIRECT_POLICY,
                &policy as *const u32 as *const c_void,
                std::mem::size_of::<u32>() as u32,
            )
        };
        if opt_ok == 0 {
            return Err(winhttp_err("WinHttpSetOption(REDIRECT_POLICY) failed"));
        }

        for (k, v) in extra_headers {
            let line = to_wide(&format!("{k}: {v}\r\n"));
            let ok = unsafe {
                WinHttpAddRequestHeaders(
                    request.0,
                    line.as_ptr(),
                    (line.len() - 1) as u32,
                    WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE,
                )
            };
            if ok == 0 {
                return Err(winhttp_err("WinHttpAddRequestHeaders failed"));
            }
        }

        let sent = unsafe {
            WinHttpSendRequest(
                request.0,
                null(),
                0,
                null(),
                0,
                0,
                0,
            )
        };
        if sent == 0 {
            return Err(winhttp_err("Could not send HTTPS request"));
        }

        let recv = unsafe { WinHttpReceiveResponse(request.0, null_mut()) };
        if recv == 0 {
            return Err(winhttp_err("No response from server"));
        }

        let mut status: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        let q_ok = unsafe {
            WinHttpQueryHeaders(
                request.0,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                null(),
                &mut status as *mut u32 as *mut c_void,
                &mut status_len,
                null_mut(),
            )
        };
        if q_ok == 0 {
            return Err(winhttp_err("Could not read HTTP status code"));
        }

        if status != 200 {
            let detail = match status {
                404 => format!(
                    "No release found at {LINUX_REPO} (HTTP 404). Make sure a release has been published."
                ),
                403 | 429 => format!(
                    "GitHub API rate limit reached (HTTP {status}). Please wait a moment and try again."
                ),
                _ => format!("Server returned HTTP {status} for {url}"),
            };
            return Err(detail);
        }

        let mut cl_buf = [0u16; 32];
        let mut cl_bytes = (cl_buf.len() * std::mem::size_of::<u16>()) as u32;
        let content_length = unsafe {
            if WinHttpQueryHeaders(
                request.0,
                WINHTTP_QUERY_CONTENT_LENGTH,
                null(),
                cl_buf.as_mut_ptr() as *mut c_void,
                &mut cl_bytes,
                null_mut(),
            ) != 0
            {
                let units = (cl_bytes as usize) / std::mem::size_of::<u16>();
                String::from_utf16_lossy(&cl_buf[..units]).trim().parse::<u64>().ok()
            } else {
                None
            }
        };

        Ok(OpenRequest {
            _session: session,
            _connect: connect,
            request,
            content_length,
        })
    }

    pub fn get_bytes(url: &str, extra_headers: &[(&str, &str)]) -> Result<Vec<u8>, String> {
        let req = open_get(url, extra_headers)?;
        let mut out = Vec::with_capacity(req.content_length.unwrap_or(8192).min(4 * 1024 * 1024) as usize);
        let mut buf = vec![0u8; CHUNK_SIZE];
        loop {
            let mut read: u32 = 0;
            let ok = unsafe {
                WinHttpReadData(
                    req.request.0,
                    buf.as_mut_ptr() as *mut c_void,
                    buf.len() as u32,
                    &mut read,
                )
            };
            if ok == 0 {
                return Err(winhttp_err("Failed while reading HTTPS response"));
            }
            if read == 0 {
                break;
            }
            out.extend_from_slice(&buf[..read as usize]);
        }
        Ok(out)
    }

    pub fn download_file<F>(
        url: &str,
        dest_part: &Path,
        expected_size: u64,
        mut on_progress: F,
    ) -> Result<u64, String>
    where
        F: FnMut(u64, u64),
    {
        let req = open_get(url, &[])?;
        let total = req.content_length.filter(|&n| n > 0).unwrap_or(expected_size);
        let mut file = File::create(dest_part).map_err(|e| {
            format!("Could not create download file {}: {e}", dest_part.display())
        })?;
        let mut buf = vec![0u8; CHUNK_SIZE];
        let mut downloaded: u64 = 0;
        loop {
            let mut read: u32 = 0;
            let ok = unsafe {
                WinHttpReadData(
                    req.request.0,
                    buf.as_mut_ptr() as *mut c_void,
                    buf.len() as u32,
                    &mut read,
                )
            };
            if ok == 0 {
                return Err(winhttp_err("Download interrupted"));
            }
            if read == 0 {
                break;
            }
            file.write_all(&buf[..read as usize])
                .map_err(|e| format!("Failed writing {}: {e}", dest_part.display()))?;
            downloaded += read as u64;
            on_progress(downloaded, total);
        }
        file.flush()
            .map_err(|e| format!("Failed flushing {}: {e}", dest_part.display()))?;
        if downloaded == 0 {
            return Err("Downloaded APK was empty (0 bytes)".into());
        }
        Ok(downloaded)
    }
}

#[cfg(not(windows))]
mod http {
    use super::*;

    pub fn get_bytes(_url: &str, _extra_headers: &[(&str, &str)]) -> Result<Vec<u8>, String> {
        Err("On-demand Linux app downloads are supported on Windows only".into())
    }

    pub fn download_file<F>(
        _url: &str,
        _dest_part: &Path,
        _expected_size: u64,
        _on_progress: F,
    ) -> Result<u64, String>
    where
        F: FnMut(u64, u64),
    {
        Err("On-demand Linux app downloads are supported on Windows only".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_tag_handles_normal_and_special_chars() {
        assert_eq!(sanitize_tag("v1.2.3"), "v1.2.3");
        assert_eq!(sanitize_tag("release/2026-12+rc1"), "release_2026-12_rc1");
        assert_eq!(sanitize_tag("  ..v0.1_beta.. "), "v0.1_beta");
        assert_eq!(sanitize_tag("///"), "latest");
        assert_eq!(sanitize_tag(""), "latest");
    }

    #[test]
    fn parses_release_and_prefers_exact_apk_name() {
        let json = br#"{
            "tag_name": "v0.4.0",
            "assets": [
                {
                    "name": "other-debug.apk",
                    "browser_download_url": "https://example.com/other.apk",
                    "size": 100
                },
                {
                    "name": "BetterPhoneLink-Linux.apk",
                    "browser_download_url": "https://example.com/BetterPhoneLink-Linux.apk",
                    "size": 12345678
                }
            ]
        }"#;
        let (tag, asset) = parse_latest_release(json).expect("should parse");
        assert_eq!(tag, "v0.4.0");
        assert_eq!(asset.name, "BetterPhoneLink-Linux.apk");
        assert_eq!(
            asset.browser_download_url,
            "https://example.com/BetterPhoneLink-Linux.apk"
        );
        assert_eq!(asset.size, 12345678);
    }

    #[test]
    fn falls_back_to_first_apk_asset() {
        let json = br#"{
            "tag_name": "v0.5.0",
            "assets": [
                {
                    "name": "SHA256SUMS.txt",
                    "browser_download_url": "https://example.com/SHA256SUMS.txt",
                    "size": 64
                },
                {
                    "name": "LinuxOnDroid-v0.5.0.apk",
                    "browser_download_url": "https://example.com/LinuxOnDroid-v0.5.0.apk",
                    "size": 9876543
                }
            ]
        }"#;
        let (tag, asset) = parse_latest_release(json).expect("should parse fallback");
        assert_eq!(tag, "v0.5.0");
        assert_eq!(asset.name, "LinuxOnDroid-v0.5.0.apk");
        assert_eq!(asset.size, 9876543);
    }

    #[test]
    fn errors_when_no_apk_asset_present() {
        let json = br#"{
            "tag_name": "v0.5.0",
            "assets": [
                {
                    "name": "notes.txt",
                    "browser_download_url": "https://example.com/notes.txt",
                    "size": 10
                }
            ]
        }"#;
        let err = parse_latest_release(json).unwrap_err();
        assert!(err.contains("does not contain an .apk asset"));
    }

    #[test]
    fn parses_adb_status_probe() {
        let installed = parse_status_output("INSTALLED\n    versionName=0.3.37\n");
        assert!(installed.installed);
        assert_eq!(installed.pkg, LINUX_PKG);
        assert_eq!(installed.version.as_deref(), Some("0.3.37"));

        let absent = parse_status_output("ABSENT\n");
        assert!(!absent.installed);
        assert_eq!(absent.version, None);
    }

    #[test]
    #[ignore = "hits live GitHub API over WinHTTP"]
    fn live_github_release_fetch() {
        let bytes = http::get_bytes(
            LATEST_RELEASE_URL,
            &[("Accept", "application/vnd.github+json")],
        )
        .expect("WinHTTP fetch of latest release should succeed");
        let (tag, asset) = parse_latest_release(&bytes).expect("latest release should parse");
        println!(
            "LIVE RELEASE OK: tag={tag} asset={} size={} url={}",
            asset.name, asset.size, asset.browser_download_url
        );
        assert!(!tag.is_empty());
        assert!(asset.name.to_ascii_lowercase().ends_with(".apk"));
        assert!(asset.size > 0);
        assert!(asset.browser_download_url.starts_with("https://"));
    }
}
