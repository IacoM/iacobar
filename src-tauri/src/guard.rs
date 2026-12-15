//! The guard: a tiny second process that waits for the bar to exit and, if
//! it did not clean up (killed from Task Manager, crashed hard), gives
//! Windows its taskbar back right away instead of leaving the PC without one.
//!
//! It is started twice removed (bar -> `--guard-launch` -> `--guard`): the
//! middle process exits at once, so the guard has no living parent and Task
//! Manager does not group it under the bar, where "End task" would kill both.
//! It runs no window and no webview: a few MB, waiting on a process handle.

use std::os::windows::process::CommandExt;
use std::process::Command;

use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};

const DETACHED_PROCESS: u32 = 0x0000_0008;
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn spawn_detached(arg: &str, pid: u32) {
    let Ok(exe) = std::env::current_exe() else { return };
    let flags = DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW;
    // out of our job if Windows allows it (else: same job, still works)
    let spawned = Command::new(&exe).args([arg, &pid.to_string()]).creation_flags(flags | CREATE_BREAKAWAY_FROM_JOB).spawn();
    if spawned.is_err() {
        let _ = Command::new(&exe).args([arg, &pid.to_string()]).creation_flags(flags).spawn();
    }
}

/// Called by the bar at startup (release builds, taskbar actually hidden).
pub fn start() {
    if cfg!(debug_assertions) || crate::taskbar::keep_native() {
        return; // `tauri dev` has the console handler; nothing hidden otherwise
    }
    spawn_detached("--guard-launch", std::process::id());
}

/// `--guard-launch <pid>`: start the guard and exit, orphaning it.
pub fn launch(pid: u32) {
    spawn_detached("--guard", pid);
}

/// `--guard <pid>`: wait for the bar, then restore if it left a mess.
pub fn run(pid: u32) {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return };
        let ended = WaitForSingleObject(h, INFINITE) == WAIT_OBJECT_0;
        let _ = CloseHandle(h);
        if !ended {
            return;
        }
    }
    // a clean exit deletes the state file before the process ends
    if let Some(state) = crate::taskbar::read_state() {
        crate::taskbar::restore_from(&state);
        crate::tray::broadcast_taskbar_created(); // tray icons back to Explorer
    }
}
