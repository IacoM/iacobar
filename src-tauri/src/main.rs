// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // `--restore`: used by the uninstaller (and usable by hand) to give
    // Windows its taskbar back and remove the autostart entry.
    if std::env::args().any(|a| a == "--restore") {
        iacobar_lib::restore_windows();
        return;
    }
    // the guard process (see guard.rs): `--guard-launch <pid>`, `--guard <pid>`
    let args: Vec<String> = std::env::args().collect();
    if let [_, mode, pid] = args.as_slice() {
        if let Ok(pid) = pid.parse::<u32>() {
            match mode.as_str() {
                "--guard-launch" => return iacobar_lib::guard_launch(pid),
                "--guard" => return iacobar_lib::guard_run(pid),
                _ => {}
            }
        }
    }
    iacobar_lib::run()
}
