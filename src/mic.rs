//! The computer's recording devices, watched for the karaoke case: a microphone (the
//! karaoke mic-and-speaker) plugged in while the app plays means the singing comes from that
//! device, so the app should play the instrumental only — Sing all the way down — and give
//! the song back when it is unplugged.
//!
//! Only appearing and disappearing matters, so the names are read every couple of seconds by
//! a thread of its own. Nothing is ever opened, recorded or sent anywhere: `inputs()` asks the
//! system for names and stops there. On Linux this build links no input API (the app's own
//! capture goes through `parec`), so `Watcher::start` reports nothing there.

use std::time::Duration;

use crossbeam_channel::{Receiver, unbounded};

/// How often the device list is read. A device plugged in is seen within this.
const TICK: Duration = Duration::from_secs(2);

/// The system's recording devices, by name. Empty where this build cannot ask.
pub fn inputs() -> Vec<String> {
    #[cfg(any(windows, target_os = "macos"))]
    {
        // Through rodio's cpal, which `audio.rs` already uses for the output devices, and the
        // same `description()`: cpal 0.18 names a device that way, not with `name()`.
        use rodio::cpal::traits::{DeviceTrait, HostTrait};
        let Ok(devices) = rodio::cpal::default_host().input_devices() else { return Vec::new() };
        devices
            .filter_map(|device| {
                let desc = device.description().ok()?;
                Some(desc.extended().next().unwrap_or(desc.name()).to_owned())
            })
            .collect()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        Vec::new()
    }
}

/// Whether a device is here that was not here when the watch started: that is what "plugged
/// in" means, since most laptops already have a microphone built in and only a newcomer — the
/// karaoke mic-and-speaker — changes anything. Which device it is does not matter, only that
/// it arrived.
pub fn extra(now: &[String], base: &[String]) -> bool {
    now.iter().any(|name| !base.contains(name))
}

/// What to do about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Nothing,
    /// A microphone arrived and the model is here: the instrumental only.
    Karaoke,
    /// It left: what was playing before comes back.
    GiveBack,
    /// A microphone arrived but Sing's model was never downloaded: say so once, don't fetch
    /// 52 MB behind the listener's back.
    NeedsModel,
}

/// What a change in the device list means. `was`: a microphone was plugged in at the last look.
/// `auto`: the listener left this on (Settings › Sing).
pub fn decide(auto: bool, was: bool, mic: bool, installed: bool) -> Action {
    if !auto || was == mic {
        return Action::Nothing;
    }
    if !mic {
        return Action::GiveBack;
    }
    if installed { Action::Karaoke } else { Action::NeedsModel }
}

/// Watches the device list on a thread of its own, reporting changes.
pub struct Watcher {
    rx: Receiver<Vec<String>>,
    /// The devices that were here when the watch started: the ones that are not new.
    base: Vec<String>,
    /// A microphone is plugged in now (the `was` of the next [`decide`]).
    pub mic: bool,
}

impl Watcher {
    /// Starts watching, from the state the system is in now. `None` where there is nothing to
    /// watch: no input API in this build, or a desktop with no devices to ask.
    pub fn start() -> Option<Self> {
        if !cfg!(any(windows, target_os = "macos")) {
            return None;
        }
        let (tx, rx) = unbounded();
        let mut last = inputs();
        last.sort();
        let base = last.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(TICK);
                let mut now = inputs();
                now.sort();
                if now != last {
                    last = now.clone();
                    // A closed receiver means the app is gone: nothing left to tell.
                    if tx.send(now).is_err() {
                        return;
                    }
                }
            }
        });
        Some(Self { rx, base, mic: false })
    }

    /// The latest change, if the list changed since the last call: whether a device is now
    /// here that was not here at the start.
    pub fn poll(&mut self) -> Option<bool> {
        let mut latest = None;
        while let Ok(now) = self.rx.try_recv() {
            latest = Some(extra(&now, &self.base));
        }
        latest
    }
}

#[cfg(test)]
mod tests {
    use super::{Action, decide, extra};

    #[test]
    fn a_microphone_arriving_turns_the_song_into_an_instrumental() {
        assert_eq!(decide(true, false, true, true), Action::Karaoke);
        assert_eq!(decide(true, false, true, false), Action::NeedsModel);
    }

    #[test]
    fn unplugging_gives_the_song_back() {
        assert_eq!(decide(true, true, false, true), Action::GiveBack);
    }

    #[test]
    fn nothing_happens_without_a_change_or_with_the_setting_off() {
        assert_eq!(decide(true, false, false, true), Action::Nothing);
        assert_eq!(decide(true, true, true, true), Action::Nothing);
        assert_eq!(decide(false, false, true, true), Action::Nothing);
        assert_eq!(decide(false, true, false, true), Action::Nothing);
    }

    #[test]
    fn a_built_in_microphone_is_not_a_newcomer() {
        let base = vec!["Built-in microphone".to_owned()];
        assert!(!extra(&base, &base));
    }

    #[test]
    fn a_device_that_was_not_here_at_the_start_is_a_newcomer() {
        let base = vec!["Built-in microphone".to_owned()];
        let now = vec!["Built-in microphone".to_owned(), "Karaoke speaker".to_owned()];
        assert!(extra(&now, &base));
        // Unplugged: back to the devices the watch started with.
        assert!(!extra(&base, &base));
    }
}
