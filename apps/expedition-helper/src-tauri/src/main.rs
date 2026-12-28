//! `Expedition Helper.exe`: the window's entry point. Cargo builds it as
//! `expedition-helper.exe`; `tauri build` renames it from `mainBinaryName`.

// No console window behind the app in a release build.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    expedition_helper_lib::run()
}
