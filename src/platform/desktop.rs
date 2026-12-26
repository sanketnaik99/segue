use super::OwnedHandle;
use std::{io, path::Path};
use windows::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError, WAIT_OBJECT_0},
        System::Threading::{CreateEventW, SetEvent, WaitForSingleObject},
    },
    core::HSTRING,
};
use winreg::{
    RegKey,
    enums::{HKEY_CURRENT_USER, KEY_SET_VALUE},
};

fn hwnd(
    window: &impl raw_window_handle::HasWindowHandle,
) -> Option<windows::Win32::Foundation::HWND> {
    let raw_window_handle::RawWindowHandle::Win32(handle) = window.window_handle().ok()?.as_raw()
    else {
        return None;
    };
    Some(windows::Win32::Foundation::HWND(handle.hwnd.get() as _))
}

pub fn is_minimized(window: &impl raw_window_handle::HasWindowHandle) -> bool {
    // SAFETY: The UI thread owns the window, and the borrowed window keeps its
    // HWND live through this synchronous query. No allocations are returned.
    hwnd(window).is_some_and(|hwnd| unsafe {
        windows::Win32::UI::WindowsAndMessaging::IsIconic(hwnd).as_bool()
    })
}

pub fn foreground_display() -> Option<u64> {
    use windows::Win32::{
        Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow},
        UI::WindowsAndMessaging::GetForegroundWindow,
    };
    // SAFETY: These synchronous queries return system-owned handles and
    // retain no pointers. The foreground window can disappear between calls.
    unsafe {
        let foreground = GetForegroundWindow();
        if foreground.0.is_null() {
            return None;
        }
        let display = MonitorFromWindow(foreground, MONITOR_DEFAULTTONEAREST);
        (!display.0.is_null()).then_some(display.0 as u64)
    }
}

pub fn position_overlay(
    window: &impl raw_window_handle::HasWindowHandle,
    display: u64,
    primary: bool,
    far_edges: [bool; 2],
    offsets: [u16; 2],
) {
    use windows::Win32::{
        Foundation::{HWND, RECT},
        Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITORINFO},
        UI::{
            HiDpi::GetDpiForWindow,
            Shell::{
                ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_TOP, ABM_GETAUTOHIDEBAREX, ABM_GETTASKBARPOS,
                APPBARDATA, SHAppBarMessage,
            },
            WindowsAndMessaging::{
                GWL_EXSTYLE, GetWindowLongW, GetWindowRect, LWA_ALPHA, SWP_NOACTIVATE, SWP_NOSIZE,
                SWP_NOZORDER, SetLayeredWindowAttributes, SetWindowLongW, SetWindowPos,
                WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TRANSPARENT,
            },
        },
    };
    if let Some(hwnd) = hwnd(window) {
        // SAFETY: Called on the owning UI thread with a live HWND and a
        // system-owned HMONITOR from GPUI. The initialized output structs live
        // through the synchronous calls. Windows retains no pointers or allocations.
        unsafe {
            let style = GetWindowLongW(hwnd, GWL_EXSTYLE);
            let passive = WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT;
            SetWindowLongW(hwnd, GWL_EXSTYLE, style | passive.0 as i32);
            if SetLayeredWindowAttributes(hwnd, Default::default(), 255, LWA_ALPHA).is_err() {
                SetWindowLongW(hwnd, GWL_EXSTYLE, style | WS_EX_NOACTIVATE.0 as i32);
            }

            let mut monitor = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let mut rect = RECT::default();
            if !GetMonitorInfoW(HMONITOR(display as _), &mut monitor).as_bool()
                || GetWindowRect(hwnd, &mut rect).is_err()
            {
                return;
            }
            let mut area = monitor.rcWork;
            let screen = monitor.rcMonitor;
            let mut bar = APPBARDATA {
                cbSize: std::mem::size_of::<APPBARDATA>() as u32,
                ..Default::default()
            };
            // Reserve auto-hidden bars even when the monitor's work area covers them.
            let primary_bar = primary && SHAppBarMessage(ABM_GETTASKBARPOS, &mut bar) != 0;
            for edge in [ABE_BOTTOM, ABE_RIGHT, ABE_TOP, ABE_LEFT] {
                if primary_bar {
                    if bar.uEdge != edge {
                        continue;
                    }
                } else {
                    bar.uEdge = edge;
                    bar.rc = screen;
                    let bar_window = HWND(SHAppBarMessage(ABM_GETAUTOHIDEBAREX, &mut bar) as _);
                    if bar_window.0.is_null() || GetWindowRect(bar_window, &mut bar.rc).is_err() {
                        continue;
                    }
                }
                let width = bar.rc.right - bar.rc.left;
                let height = bar.rc.bottom - bar.rc.top;
                match edge {
                    ABE_BOTTOM => area.bottom = area.bottom.min(screen.bottom - height),
                    ABE_RIGHT => area.right = area.right.min(screen.right - width),
                    ABE_TOP => area.top = area.top.max(screen.top + height),
                    ABE_LEFT => area.left = area.left.max(screen.left + width),
                    _ => {}
                }
            }
            let dpi = match GetDpiForWindow(hwnd) {
                0 => 96,
                dpi => dpi,
            };
            let _ = SetWindowPos(
                hwnd,
                None,
                overlay_axis(
                    area.left,
                    area.right,
                    rect.right - rect.left,
                    far_edges[0],
                    offsets[0],
                    dpi,
                ),
                overlay_axis(
                    area.top,
                    area.bottom,
                    rect.bottom - rect.top,
                    far_edges[1],
                    offsets[1],
                    dpi,
                ),
                0,
                0,
                SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
            );
        }
    }
}

fn overlay_axis(start: i32, end: i32, size: i32, far_edge: bool, offset: u16, dpi: u32) -> i32 {
    let last = (end - size).max(start);
    let gap = ((u32::from(offset) * dpi + 48) / 96) as i32;
    let origin = if far_edge { last - gap } else { start + gap };
    origin.clamp(start, last)
}

#[test]
fn overlay_position_scales_and_clamps_offsets_on_either_edge() {
    assert_eq!(overlay_axis(-1920, 0, 300, false, 12, 144), -1902);
    assert_eq!(overlay_axis(-1920, 0, 300, true, 12, 144), -318);
    assert_eq!(overlay_axis(40, 800, 300, false, 4096, 96), 500);
    assert_eq!(overlay_axis(40, 800, 300, true, 4096, 96), 40);
    assert_eq!(overlay_axis(40, 200, 300, true, 12, 96), 40);
}

/// Read the current user's Windows animation preference on window activation.
pub fn reduced_motion() -> windows::core::Result<bool> {
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };
    let mut enabled = windows::core::BOOL::default();
    // SAFETY: This synchronous, read-only query is valid on the UI thread.
    // The output BOOL lives through the call. Windows retains no pointer and
    // returns no allocation for the caller to release.
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(std::ptr::from_mut(&mut enabled).cast()),
            Default::default(),
        )?;
    }
    Ok(!enabled.as_bool())
}

/// A session-local auto-reset event both elects the owner and forwards Open.
/// The first process holds the handle until the GUI exits.
pub struct Instance(OwnedHandle);

impl Instance {
    pub fn acquire(quiet: bool) -> windows::core::Result<Option<Self>> {
        Self::acquire_named(quiet, r"Local\HeadsetSwitcher.Open.4F98D205")
    }

    fn acquire_named(quiet: bool, name: &str) -> windows::core::Result<Option<Self>> {
        let name = HSTRING::from(name);
        // SAFETY: terminated name lives through the call, default non-inheritable security.
        // Read last error immediately. OwnedHandle closes each successful handle.
        let (handle, existing) = unsafe {
            let handle = CreateEventW(None, false, false, &name)?;
            (OwnedHandle(handle), GetLastError() == ERROR_ALREADY_EXISTS)
        };
        if existing {
            if !quiet {
                // SAFETY: the local event handle is live until this branch returns.
                unsafe { SetEvent(handle.0)? }
            }
            Ok(None)
        } else {
            Ok(Some(Self(handle)))
        }
    }
    pub fn open_requested(&self) -> bool {
        // SAFETY: self retains the event. A zero timeout never blocks the GUI.
        unsafe { WaitForSingleObject(self.0.0, 0) == WAIT_OBJECT_0 }
    }
}

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "HeadsetSwitcher";
fn command(path: &Path) -> io::Result<String> {
    let path = path
        .to_str()
        .ok_or_else(|| io::Error::other("Invalid executable path"))?;
    let line = format!("\"{path}\" --startup");
    if line.encode_utf16().count() > 260 {
        return Err(io::Error::other("Executable path too long for sign-in"));
    }
    Ok(line)
}
pub fn startup_enabled() -> io::Result<bool> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let value: io::Result<String> = user.open_subkey(RUN).and_then(|key| key.get_value(NAME));
    match value {
        Ok(value) => Ok(value == command(&std::env::current_exe()?)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}
pub fn set_startup(enable: bool) -> io::Result<()> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    if enable {
        let value = command(&std::env::current_exe()?)?;
        user.create_subkey(RUN)?.0.set_value(NAME, &value)?;
    } else if startup_enabled()? {
        user.open_subkey_with_flags(RUN, KEY_SET_VALUE)?
            .delete_value(NAME)?;
    }
    if startup_enabled()? != enable {
        return Err(io::Error::other("Sign-in setting did not change"));
    }
    Ok(())
}

#[test]
fn startup_quotes_paths_and_requests_quiet_launch() {
    assert_eq!(
        command(Path::new(r"C:\Example Folder\app.exe")).unwrap(),
        r#""C:\Example Folder\app.exe" --startup"#
    );
}

#[test]
fn manual_launch_signals_once_and_quiet_launch_stays_hidden() {
    let name = format!(r"Local\HeadsetSwitcher.Test.Open.{}", std::process::id());
    let first = Instance::acquire_named(false, &name).unwrap().unwrap();
    assert!(Instance::acquire_named(true, &name).unwrap().is_none());
    assert!(!first.open_requested());
    assert!(Instance::acquire_named(false, &name).unwrap().is_none());
    assert!(first.open_requested());
    assert!(!first.open_requested());
    drop(first);
    assert!(Instance::acquire_named(true, &name).unwrap().is_some());
}

/// Convert a physical tray click to the monitor ID and logical position used by GPUI on Windows.
pub fn tray_position(x: i32, y: i32) -> Option<(u64, f32, f32)> {
    use windows::Win32::{
        Foundation::POINT,
        Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromPoint},
        UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
    };
    // SAFETY: Called on the DPI-aware UI thread. The system owns the monitor handle.
    // The DPI query writes only to these stack locals during the synchronous call.
    let mut dx = 0;
    let mut dy = 0;
    let monitor = unsafe {
        let handle = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut dx, &mut dy).ok()?;
        handle
    };
    // GPUI 0.3 uses the HMONITOR value as DisplayId. Never dereference or close it.
    (dx > 0 && dy > 0).then(|| {
        (
            monitor.0 as u64,
            x as f32 * 96. / dx as f32,
            y as f32 * 96. / dy as f32,
        )
    })
}

pub fn transparency_enabled() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|key| key.get_value::<u32, _>("EnableTransparency"))
        .is_ok_and(|enabled| enabled == 1)
}
