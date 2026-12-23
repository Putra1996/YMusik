//! The tray icon on Android: there isn't one.
//!
//! Everything the rest of the app asks of `crate::tray` keeps its shape, so the UI needs no
//! `cfg` of its own: there are never any clicks to hand out, and making a tray says plainly
//! that the system has none, which is exactly what the setting does with `Unsupported` on a
//! Linux desktop without a tray.

/// Clicks and menu items the tray would report. Nothing produces one here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmd {
    Click,
    Toggle,
    PlayPause,
    Next,
    Prev,
    Recognize,
    Quit,
}

/// Kept for the setting that turns "Close to tray" off and shows why.
#[derive(Debug)]
pub struct Unsupported(pub String);

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unsupported {}

/// Never made: `new` always says the system has no tray.
pub struct Tray {
    _private: (),
}

impl Tray {
    pub fn new(_icon: &crate::appicon::Variant, _wait: bool, _wake: impl Fn() + Send + Sync + Clone + 'static) -> anyhow::Result<Self> {
        Err(Unsupported("Android has no tray icon".into()).into())
    }

    pub fn visible(&self) -> bool {
        false
    }

    pub fn set_shown(&mut self, _shown: bool) {}

    pub fn set_now(&mut self, _song: Option<(&str, &str)>, _playing: bool) {}
}

/// How soon a second click makes a double-click. Android's own tap timeout is 500 ms.
pub fn double_click_time() -> std::time::Duration {
    std::time::Duration::from_millis(500)
}

/// Clicks since the last call: never any.
pub fn take() -> Vec<Cmd> {
    Vec::new()
}

/// The UI may be losing focus because a tray icon or menu is being used: never.
pub fn interacting() -> bool {
    false
}

pub fn finish_interaction() {}
