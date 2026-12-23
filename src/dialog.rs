//! The native file pickers and the one message box, so the rest of the app never
//! names `rfd` directly.
//!
//! Desktop hands every call to `rfd`. Android has no picker in `rfd` — its platform
//! module compiles without the async dialog traits, which is where the Android build
//! stopped — so there the same calls answer "nothing picked" and the message box does
//! nothing. Callers keep the shape they already have: `if let Some(path) = …pick_file()`.

#[cfg(not(target_os = "android"))]
pub(crate) use rfd::{FileDialog, MessageButtons, MessageDialog, MessageLevel};

#[cfg(target_os = "android")]
pub(crate) use android::{FileDialog, MessageButtons, MessageDialog, MessageLevel};

/// Same builder surface as `rfd::FileDialog` for the calls this app makes. Nothing
/// opens, so every `pick_*`/`save_file` is `None` — the caller's own cancel path.
#[cfg(target_os = "android")]
#[allow(dead_code)] // builder pieces the desktop call sites use, unused here
mod android {
    use std::path::PathBuf;

    #[derive(Default)]
    pub(crate) struct FileDialog {
        _private: (),
    }

    impl FileDialog {
        pub(crate) fn new() -> Self {
            Self::default()
        }

        pub(crate) fn set_title(self, _title: impl Into<String>) -> Self {
            self
        }

        pub(crate) fn set_directory(self, _directory: impl Into<PathBuf>) -> Self {
            self
        }

        pub(crate) fn set_file_name(self, _name: impl Into<String>) -> Self {
            self
        }

        pub(crate) fn add_filter(self, _name: impl Into<String>, _extensions: &[impl AsRef<str>]) -> Self {
            self
        }

        pub(crate) fn pick_file(self) -> Option<PathBuf> {
            None
        }

        pub(crate) fn pick_files(self) -> Option<Vec<PathBuf>> {
            None
        }

        pub(crate) fn pick_folder(self) -> Option<PathBuf> {
            None
        }

        pub(crate) fn save_file(self) -> Option<PathBuf> {
            None
        }
    }

    #[derive(Clone, Copy)]
    pub(crate) enum MessageLevel {
        Info,
        Warning,
        Error,
    }

    pub(crate) enum MessageButtons {
        Ok,
    }

    pub(crate) struct MessageDialog {
        _private: (),
    }

    impl MessageDialog {
        pub(crate) fn new() -> Self {
            Self { _private: () }
        }

        pub(crate) fn set_level(self, _level: MessageLevel) -> Self {
            self
        }

        pub(crate) fn set_title(self, _title: impl Into<String>) -> Self {
            self
        }

        pub(crate) fn set_description(self, _description: impl Into<String>) -> Self {
            self
        }

        pub(crate) fn set_buttons(self, _buttons: MessageButtons) -> Self {
            self
        }

        /// Nothing to show: the startup error is also written to the log file.
        pub(crate) fn show(self) {}
    }
}
