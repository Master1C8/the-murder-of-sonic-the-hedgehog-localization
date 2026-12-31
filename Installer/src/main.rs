#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod desktop;
#[cfg(any(windows, test))]
#[path = "desktop/layout.rs"]
mod layout;
#[cfg(windows)]
fn main() {
    desktop::run();
}
#[cfg(not(windows))]
fn main() {
    eprintln!("Use Sonic.swift on macOS.");
}
