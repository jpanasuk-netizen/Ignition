#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]
//! Opens the Ignition window. It does not publish.
//! The Termy X app and its shortcut are a different program.
//!
//! ```sh
//! cargo run -p termy --bin ignition
//! ```
//!
//! A live run uses `opencli` on PATH. The packaged CLI name is `termy-xcli`,
//! never `x.exe`.

fn main() {
    termy::trends_desk::run_standalone();
}
