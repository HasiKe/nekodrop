// SPDX-License-Identifier: GPL-2.0-only
//! Clash/mihomo TUN detection and `nekodrop-flclash-link.exe` watcher lifecycle (`ClashTun.cs`).

use nekodrop_core::networking::ClashTun;
use std::path::Path;
use std::process::{Command, Stdio};

/// True when a live `"Meta Tunnel"` (or `"Meta Tunnel #N"`) network adapter is `Up`.
pub fn is_meta_tunnel_present() -> bool {
    ClashTun::present()
}

#[cfg(windows)]
fn is_autorun_registered() -> bool {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };

    let subkey: Vec<u16> = ClashTun::RUN_KEY.encode_utf16().chain(Some(0)).collect();
    let val_name: Vec<u16> = ClashTun::RUN_NAME.encode_utf16().chain(Some(0)).collect();
    let mut hkey: HKEY = std::ptr::null_mut();
    let rc = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if rc != ERROR_SUCCESS {
        return false;
    }
    let mut data_type = 0u32;
    let mut size = 0u32;
    let qrc = unsafe {
        RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            std::ptr::null(),
            &mut data_type,
            std::ptr::null_mut(),
            &mut size,
        )
    };
    unsafe {
        RegCloseKey(hkey);
    }
    qrc == ERROR_SUCCESS && size > 0
}

#[cfg(not(windows))]
fn is_autorun_registered() -> bool {
    false
}

/// Starts `nekodrop-flclash-link.exe` inside `app_dir` (`--enable` if not yet registered in HKCU Run).
pub fn start_watcher(app_dir: &Path) -> bool {
    let watcher = ClashTun::watcher_path(app_dir);
    if !watcher.is_file() {
        return false;
    }
    launch(&watcher, !is_autorun_registered())
}

fn launch(watcher: &Path, register: bool) -> bool {
    let mut cmd = Command::new(watcher);
    if register {
        cmd.arg("--enable");
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn().is_ok()
}

// Never treat a registry entry or a stale status file as a running process.
// Refuse to launch on access errors. The watcher's own mutex handles races
// with the sign-in launcher, and we never keep a handle across a restart.
#[cfg(windows)]
fn missing(name: &str) -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_FILE_NOT_FOUND},
        Storage::FileSystem::SYNCHRONIZE,
        System::Threading::OpenMutexW,
    };
    let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let handle = OpenMutexW(SYNCHRONIZE, 0, wide.as_ptr());
        if handle.is_null() {
            return GetLastError() == ERROR_FILE_NOT_FOUND;
        }
        CloseHandle(handle);
    }
    false
}

fn enabled(file: &Path, setting: &str, registered: bool) -> bool {
    use nekodrop_core::modules::{load_enabled_modules, Modules};
    if setting == ClashTun::OFF { return false; }
    let modules = load_enabled_modules(file);
    modules.is_managed() && (modules.listed(Modules::CLASH)
        || (setting == ClashTun::AUTO && registered))
}

/// Start only the local watcher. Never change login registration during repair.
#[cfg(windows)]
pub fn resume_missing_watcher(file: &Path, setting: &str, sid: &str) -> bool {
    let Some(app) = file.parent() else { return false };
    let name = nekodrop_contracts::service_protocol::clash_watcher_mutex(sid);
    if !missing(&name) || !enabled(file, setting, is_autorun_registered()) {
        return false;
    }
    let path = ClashTun::watcher_path(app);
    path.is_file() && launch(&path, false)
}

/// Stops and disables `nekodrop-flclash-link.exe` (`--disable`, matching `SettingsWindow.Store.cs`).
pub fn stop_watcher(app_dir: &Path) -> bool {
    let watcher = ClashTun::watcher_path(app_dir);
    if !watcher.is_file() {
        return false;
    }
    let mut cmd = Command::new(&watcher);
    cmd.arg("--disable")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    match cmd.status() {
        Ok(st) => st.success(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repair_respects_user_choice_and_invalid_module_lists() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("modules.json");
        assert!(!enabled(&path, "", true));
        std::fs::write(&path, "{").unwrap();
        assert!(!enabled(&path, "auto", true));
        std::fs::write(&path, r#"{"modules":[]}"#).unwrap();
        assert!(!enabled(&path, "", true));
        assert!(!enabled(&path, "auto", false));
        assert!(enabled(&path, "auto", true));
        std::fs::write(&path, r#"{"modules":["clash"]}"#).unwrap();
        assert!(!enabled(&path, "off", true));
        assert!(enabled(&path, "", false));
    }

    #[cfg(windows)]
    #[test]
    fn probe_does_not_hold_the_single_instance_mutex() {
        use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::CreateMutexW};
        let name = nekodrop_contracts::service_protocol::clash_watcher_mutex(&uuid::Uuid::new_v4().to_string());
        assert!(missing(&name));
        let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
        let h = unsafe { CreateMutexW(std::ptr::null(), 0, wide.as_ptr()) };
        assert!(!h.is_null());
        assert!(!missing(&name));
        unsafe { CloseHandle(h); }
        assert!(missing(&name));
    }

    #[test]
    fn start_and_stop_return_false_when_binary_absent() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!start_watcher(dir.path()));
        assert!(!stop_watcher(dir.path()));
    }
}
