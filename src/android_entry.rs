//! Android's entry point. `NativeActivity` loads the app's library (named in
//! `android/app/src/main/AndroidManifest.xml`) and calls `android_main` from its own thread;
//! from there the app runs exactly as it does on desktop.
//!
//! Android gets no accessibility here (eframe cannot build `accesskit` with a bare
//! `NativeActivity`), and nothing here has been run on a device: the APK is built but not started. See PLATFORMS.md
//! for what that leaves open — the app cannot keep playing with the screen off yet, because
//! there is no Foreground Service, and there is no session storage, because `keyring` has no
//! Android backend.

use winit::platform::android::activity::AndroidApp;

/// Android calls this instead of `main`. The name and the `no_mangle` are the contract:
/// `android-activity` looks the symbol up by exactly this name.
#[unsafe(no_mangle)]
pub extern "C" fn android_main(app: AndroidApp) {
    if let Err(error) = crate::start(Some(app)) {
        // No message box here yet; this line is what a device-side report would carry.
        log::error!("failed to start: {error}");
        log::logger().flush();
    }
}
