use super::*;
use anyhow::{Context as _, bail, ensure};
use orbit_core::actions::required;
use std::{
    path::{Path, PathBuf},
    process::Command,
    ptr,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};
fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    s.as_ref().encode_wide().chain(Some(0)).collect()
}
fn shell(path: impl AsRef<std::ffi::OsStr>) -> Result<()> {
    let p = wide(path); // No shell argument string: only the path/URI is passed to ShellExecute.
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            ptr::null(),
            p.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    ensure!(
        result as isize > 32,
        "Windows could not open item (code {})",
        result as isize
    );
    Ok(())
}
pub fn foreground() -> usize {
    unsafe { GetForegroundWindow() as usize }
}
// COM is initialized on each worker that uses Shell item operations.
struct ComApartment;
impl ComApartment {
    fn new() -> Result<Self> {
        unsafe {
            ::windows::Win32::System::Com::CoInitializeEx(
                None,
                ::windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
            )
            .ok()?;
        }
        Ok(Self)
    }
}
impl Drop for ComApartment {
    fn drop(&mut self) {
        unsafe {
            ::windows::Win32::System::Com::CoUninitialize();
        }
    }
}
fn recycle(paths: &[PathBuf]) -> Result<()> {
    use ::windows::{
        Win32::{System::Com::*, UI::Shell as shell_api},
        core::PCWSTR,
    };
    let _apartment = ComApartment::new()?;
    unsafe {
        let op: shell_api::IFileOperation =
            CoCreateInstance(&shell_api::FileOperation, None, CLSCTX_INPROC_SERVER)?;
        // Recycle-on-delete with no fallback to permanent deletion. Keep native error prompts.
        op.SetOperationFlags(
            shell_api::FOFX_RECYCLEONDELETE
                | shell_api::FOF_ALLOWUNDO
                | shell_api::FOF_WANTNUKEWARNING,
        )?;
        for path in paths {
            let p = wide(path.canonicalize()?);
            let item: shell_api::IShellItem =
                shell_api::SHCreateItemFromParsingName(PCWSTR(p.as_ptr()), None)?;
            op.DeleteItem(&item, None)?;
        }
        op.PerformOperations()?;
        ensure!(
            !op.GetAnyOperationsAborted()?.as_bool(),
            "Recycle operation cancelled"
        );
    }
    Ok(())
}
pub fn execute(native: &Native, id: &str, ctx: &Context, p: &Params) -> Result<Outcome> {
    match id {
        "orbit.settings" => {
            Command::new(std::env::current_exe()?)
                .arg("--settings")
                .spawn()?;
        }
        "file.open" => {
            for path in &ctx.files {
                shell(path)?;
            }
        }
        "file.reveal" => {
            let _apartment = ComApartment::new()?;
            for path in &ctx.files {
                let item = wide(path);
                let pidl = unsafe { ILCreateFromPathW(item.as_ptr()) };
                ensure!(!pidl.is_null(), "Cannot resolve selected item");
                let hr = unsafe { SHOpenFolderAndSelectItems(pidl, 0, ptr::null(), 0) };
                unsafe { ILFree(pidl) };
                ensure!(hr >= 0, "Explorer request failed: {hr:#x}");
            }
        }
        "file.trash" => recycle(&ctx.files)?,
        "launch.explorer" => shell(
            ctx.directory()
                .map(Path::to_path_buf)
                .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
                .context("No home directory")?,
        )?,
        "launch.terminal" => {
            let mut cmd = Command::new("powershell.exe");
            cmd.arg("-NoLogo");
            if let Some(dir) = ctx.directory() {
                cmd.current_dir(dir);
            }
            cmd.spawn()?;
        }
        "launch.code" => {
            let mut cmd = Command::new("code.exe");
            if let Some(dir) = ctx.directory() {
                cmd.arg(dir);
            }
            cmd.spawn()?;
        }
        "launch.url" => {
            let url = required(p, "url")?;
            ensure!(
                url.starts_with("https://") || url.starts_with("http://"),
                "Only HTTP(S) websites are allowed"
            );
            shell(url)?;
        }
        "launch.app" => {
            let program = PathBuf::from(required(p, "program")?);
            ensure!(
                program.is_absolute() && program.is_file(),
                "Select an existing absolute executable or shortcut path"
            );
            let ext = program
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            ensure!(
                ["exe", "lnk"].contains(&ext.as_str()),
                "Use Custom Commands for scripts or other executable types"
            );
            shell(program)?;
        }
        "system.taskmgr" => {
            Command::new("taskmgr.exe").spawn()?;
        }
        "system.lock" => ensure!(
            unsafe { windows_sys::Win32::System::Shutdown::LockWorkStation() } != 0,
            "Windows refused workstation lock"
        ),
        id if id.starts_with("system.") => {
            let uri = match id {
                "system.settings" => "ms-settings:",
                "system.display" => "ms-settings:display",
                "system.sound" => "ms-settings:sound",
                "system.network" => "ms-settings:network",
                "system.bluetooth" => "ms-settings:bluetooth",
                "system.update" => "ms-settings:windowsupdate",
                _ => bail!("Unknown system action"),
            };
            shell(uri)?;
        }
        id if id.starts_with("window.") => {
            let hwnd = native.target as HWND;
            ensure!(
                !hwnd.is_null() && unsafe { IsWindow(hwnd) } != 0,
                "The previously focused window is no longer available"
            );
            match id {
                "window.minimize" => {
                    unsafe { ShowWindow(hwnd, SW_MINIMIZE) };
                }
                "window.maximize" => {
                    unsafe { ShowWindow(hwnd, SW_MAXIMIZE) };
                }
                "window.restore" => {
                    unsafe { ShowWindow(hwnd, SW_RESTORE) };
                }
                "window.close" => ensure!(
                    unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) } != 0,
                    "Close request was denied"
                ),
                "window.topmost" => {
                    let current = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
                    let after = if current & WS_EX_TOPMOST as isize != 0 {
                        HWND_NOTOPMOST
                    } else {
                        HWND_TOPMOST
                    };
                    ensure!(
                        unsafe {
                            SetWindowPos(
                                hwnd,
                                after,
                                0,
                                0,
                                0,
                                0,
                                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                            )
                        } != 0,
                        "Window operation denied"
                    );
                }
                "window.center" => {
                    let mut rect = RECT::default();
                    ensure!(
                        unsafe { GetWindowRect(hwnd, &mut rect) } != 0,
                        "Cannot read window bounds"
                    );
                    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
                    let mut info = MONITORINFO {
                        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                        ..Default::default()
                    };
                    ensure!(
                        unsafe { GetMonitorInfoW(monitor, &mut info) } != 0,
                        "Cannot read monitor"
                    );
                    let w = rect.right - rect.left;
                    let h = rect.bottom - rect.top;
                    let r = info.rcWork;
                    ensure!(
                        unsafe {
                            SetWindowPos(
                                hwnd,
                                ptr::null_mut(),
                                r.left + (r.right - r.left - w) / 2,
                                r.top + (r.bottom - r.top - h) / 2,
                                0,
                                0,
                                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                            )
                        } != 0,
                        "Window operation denied"
                    );
                }
                _ => bail!("Unknown window action"),
            }
        }
        _ => bail!("No native handler for {id}"),
    }
    Ok(Outcome {
        message: "Action completed".into(),
        ..Default::default()
    })
}
pub fn position(size: [f32; 2]) -> Option<[f32; 2]> {
    // Windows winit initializes per-monitor DPI; cursor and work area are physical.
    unsafe {
        let mut cursor = POINT::default();
        if GetCursorPos(&mut cursor) == 0 {
            return None;
        }
        let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return None;
        }
        let mut x = 96;
        let mut y = 96;
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        let r = info.rcWork;
        Some(orbit_core::geometry::placement(
            [cursor.x as f32, cursor.y as f32],
            [r.left as f32, r.top as f32, r.right as f32, r.bottom as f32],
            size,
            x as f32 / 96.,
        ))
    }
}
pub fn reduced_motion() -> bool {
    unsafe {
        let mut enabled: i32 = 1;
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            &mut enabled as *mut _ as *mut _,
            0,
        );
        enabled == 0
    }
}
pub fn helper(modifiers: u32, key: u32) -> Result<()> {
    ensure!((1..=254).contains(&key), "Invalid virtual key");
    unsafe {
        ensure!(
            RegisterHotKey(ptr::null_mut(), 1, modifiers | MOD_NOREPEAT, key) != 0,
            "Shortcut conflict or unsupported shortcut"
        );
        if RegisterHotKey(
            ptr::null_mut(),
            2,
            MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
            VK_END as u32,
        ) == 0
        {
            UnregisterHotKey(ptr::null_mut(), 1);
            bail!("Cannot register Ctrl+Alt+End helper exit shortcut");
        }
        let mut msg = MSG::default();
        let exe = std::env::current_exe()?;
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_HOTKEY {
                if msg.wParam == 2 {
                    break;
                }
                let _ = Command::new(&exe).spawn();
            }
        }
        UnregisterHotKey(ptr::null_mut(), 1);
        UnregisterHotKey(ptr::null_mut(), 2);
    }
    Ok(())
}
pub fn applications() -> Vec<(String, PathBuf)> {
    fn scan(dir: &Path, depth: usize, out: &mut Vec<(String, PathBuf)>) {
        if depth > 6 || out.len() >= 2000 {
            return;
        }
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if entry.file_type().map(|f| f.is_dir()).unwrap_or(false) {
                    scan(&path, depth + 1, out);
                } else if path
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("lnk"))
                    && let Some(name) = path.file_stem()
                {
                    out.push((name.to_string_lossy().into_owned(), path.clone()));
                }
            }
        }
    }
    let mut out = vec![];
    for var in ["APPDATA", "PROGRAMDATA"] {
        if let Some(dir) = std::env::var_os(var) {
            scan(
                &PathBuf::from(dir).join("Microsoft/Windows/Start Menu/Programs"),
                0,
                &mut out,
            );
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.dedup_by(|a, b| a.1 == b.1);
    out
}
