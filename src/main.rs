// Desktop entry point. On Windows, release builds do not open a console window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    softball::run();
}
