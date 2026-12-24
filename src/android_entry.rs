//! Android's entry point. `NativeActivity` loads the app's library (named in
//! `android/app/src/main/AndroidManifest.xml`) and calls `android_main` from its own thread;
//! from there the app runs exactly as it does on desktop.
//!
//! Android gets no accessibility here (eframe cannot build `accesskit` with a bare
//! `NativeActivity`). See PLATFORMS.md for what else is missing: no Foreground Service, so
//! playback stops with the screen off, and no `keyring`, so a sign-in is lost when the app
//! closes.

use std::panic::{AssertUnwindSafe, catch_unwind};

use winit::platform::android::activity::AndroidApp;

/// Android calls this instead of `main`. The name and the `no_mangle` are the contract:
/// `android-activity` looks the symbol up by exactly this name.
#[unsafe(no_mangle)]
pub extern "C" fn android_main(app: AndroidApp) {
    // Android calls this again when the activity is recreated, in the same process. The count
    // says which run a log line belongs to.
    static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    eprintln!("android: android_main call #{call}");
    // Android has no `HOME` and `data_dir()` used to panic without one (the first run on a
    // phone died there): the activity's own storage is where everything goes instead.
    match app.internal_data_path() {
        Some(dir) => {
            crate::paths::set_android_base(dir.clone());
            // Written before the logger exists, so straight to stderr — which logcat shows
            // as RustStdoutStderr.
            eprintln!("android: storage at {}", dir.display());
        }
        None => eprintln!("android: the activity reported no internal storage"),
    }
    // A panic that reaches this `extern "C"` boundary aborts the process with "panic in a
    // function that cannot unwind" and nothing about what went wrong; catching it keeps the
    // reason in logcat and lets the activity end in an orderly way.
    match catch_unwind(AssertUnwindSafe(|| crate::start(Some(app)))) {
        Ok(Ok(())) => eprintln!("android: the app returned"),
        Ok(Err(error)) => eprintln!("android: failed to start: {error}"),
        Err(_) => eprintln!("android: the app panicked while starting; the lines above say where"),
    }
}
