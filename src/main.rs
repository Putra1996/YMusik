//! Desktop entry point. The app itself is the library (`src/app.rs`), so the same code can be
//! built as Android's `cdylib` too (`src/android_entry.rs`, `android/`).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    ytm_rs::run()
}
