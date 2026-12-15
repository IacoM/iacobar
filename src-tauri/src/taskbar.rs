//! Hides the native Windows taskbar while we run and restores it on exit.
//! Nothing is deleted: we only set "auto-hide" + hide the window, and put
//! back the original state when the app closes (or panics).
//!
//! While the taskbar is hidden, a small state file remembers how it was
//! (the user's own auto-hide setting) and which of our windows reserve screen
//! space. A clean exit deletes it. If it is still there, we were killed: the
//! guard process (guard.rs) restores from it right away, and the next start
//! reads the user's real setting from it instead of our "auto-hide".

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::UI::Shell::{ABM_GETSTATE, ABM_REMOVE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowThreadProcessId, IsWindowVisible, SW_HIDE, SW_SHOW, ShowWindow,
};
use windows::core::BOOL;

static HIDDEN: AtomicBool = AtomicBool::new(false);
static ORIGINAL_STATE: Mutex<Option<u32>> = Mutex::new(None);

/// Returns true if the user asked to keep the Windows taskbar visible
/// (useful during development): set IACOBAR_KEEP_WINDOWS_TASKBAR=1.
pub fn keep_native() -> bool {
    std::env::var("IACOBAR_KEEP_WINDOWS_TASKBAR").map(|v| v == "1").unwrap_or(false)
}

/// Explorer's taskbar windows (never our own tray-host window, which uses
/// the same class name so that apps send their tray icons to us).
fn taskbar_windows() -> Vec<HWND> {
    let mut out: Vec<HWND> = Vec::new();
    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let mut buf = [0u16; 64];
        let n = unsafe { GetClassNameW(hwnd, &mut buf) } as usize;
        let class = String::from_utf16_lossy(&buf[..n]);
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
        }
        if pid != std::process::id() && (class == "Shell_TrayWnd" || class == "Shell_SecondaryTrayWnd") {
            let v = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
            v.push(hwnd);
        }
        BOOL(1)
    }
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut out as *mut _ as isize));
    }
    out
}

/// Explorer's main taskbar window.
pub fn explorer_tray() -> Option<HWND> {
    taskbar_windows().into_iter().find(|h| {
        let mut buf = [0u16; 64];
        let n = unsafe { GetClassNameW(*h, &mut buf) } as usize;
        String::from_utf16_lossy(&buf[..n]) == "Shell_TrayWnd"
    })
}

fn set_autohide(state: u32) {
    unsafe {
        if let Some(tray) = explorer_tray() {
            let mut abd = APPBARDATA {
                cbSize: std::mem::size_of::<APPBARDATA>() as u32,
                hWnd: tray,
                lParam: LPARAM(state as isize),
                rc: RECT::default(),
                ..Default::default()
            };
            SHAppBarMessage(ABM_SETSTATE, &mut abd);
        }
    }
}

fn get_state() -> u32 {
    unsafe {
        let mut abd = APPBARDATA {
            cbSize: std::mem::size_of::<APPBARDATA>() as u32,
            ..Default::default()
        };
        SHAppBarMessage(ABM_GETSTATE, &mut abd) as u32
    }
}

// ------------------------------------------------------------ state file --

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct SavedState {
    /// The user's own auto-hide setting (ABM_GETSTATE) before we hid it.
    pub autohide: u32,
    /// Our bars that reserve screen space (AppBars), to give it back.
    #[serde(default)]
    pub appbars: Vec<isize>,
}

/// %LOCALAPPDATA%\app.iacobar\taskbar-state.json
fn state_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(base).join("app.iacobar").join("taskbar-state.json"))
}

pub fn read_state() -> Option<SavedState> {
    let bytes = std::fs::read(state_path()?).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn write_state(s: &SavedState) {
    let Some(p) = state_path() else { return };
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_vec(s) {
        let _ = std::fs::write(p, json);
    }
}

fn clear_state() {
    if let Some(p) = state_path() {
        let _ = std::fs::remove_file(p);
    }
}

/// A bar started or stopped reserving screen space (see bars.rs).
pub fn note_appbar(hwnd: isize, on: bool) {
    if !HIDDEN.load(Ordering::SeqCst) {
        return;
    }
    let mut s = read_state().unwrap_or_else(|| SavedState { autohide: original(), appbars: vec![] });
    s.appbars.retain(|h| *h != hwnd);
    if on {
        s.appbars.push(hwnd);
    }
    write_state(&s);
}

fn original() -> u32 {
    ORIGINAL_STATE.lock().map(|g| *g).ok().flatten().unwrap_or(0)
}

/// Puts the taskbar back from a state file left by a process that is gone
/// (killed, crashed): space reserved by its bars, the user's auto-hide
/// setting, Explorer's taskbars, the notification-area icons.
pub fn restore_from(s: &SavedState) {
    for &hwnd in &s.appbars {
        let mut abd = APPBARDATA {
            cbSize: std::mem::size_of::<APPBARDATA>() as u32,
            hWnd: HWND(hwnd as *mut _),
            ..Default::default()
        };
        unsafe {
            SHAppBarMessage(ABM_REMOVE, &mut abd);
        }
    }
    set_autohide(s.autohide);
    for hwnd in taskbar_windows() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
    }
    clear_state();
}

/// Hide the native taskbar (auto-hide + SW_HIDE so it never pops up).
pub fn hide() {
    if keep_native() {
        return;
    }
    {
        let mut orig = ORIGINAL_STATE.lock().unwrap();
        if orig.is_none() {
            // a state file left by a killed run knows the user's real
            // setting: right now auto-hide may still be ours
            *orig = Some(read_state().map(|s| s.autohide).unwrap_or_else(get_state));
        }
        write_state(&SavedState { autohide: orig.unwrap_or(0), appbars: vec![] });
    }
    set_autohide(ABS_AUTOHIDE);
    for hwnd in taskbar_windows() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
    }
    HIDDEN.store(true, Ordering::SeqCst);
}

/// Called periodically: explorer.exe may restart or re-show its taskbar.
pub fn enforce() {
    if !HIDDEN.load(Ordering::SeqCst) {
        return;
    }
    for hwnd in taskbar_windows() {
        unsafe {
            if IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
}

/// `--restore` (uninstaller, by hand): the saved state if a run left one,
/// else auto-hide off; taskbars shown either way.
pub fn force_show() {
    match read_state() {
        Some(s) => restore_from(&s),
        None => {
            set_autohide(0);
            for hwnd in taskbar_windows() {
                unsafe {
                    let _ = ShowWindow(hwnd, SW_SHOW);
                }
            }
        }
    }
}

/// Put everything back the way it was.
pub fn restore() {
    if !HIDDEN.swap(false, Ordering::SeqCst) {
        return;
    }
    set_autohide(original());
    for hwnd in taskbar_windows() {
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
    }
    clear_state(); // a clean exit: nothing for the guard to do
}
