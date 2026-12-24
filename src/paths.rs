//! Where the app keeps its files, and the folder songs go in by default.
//!
//! These are the same places `directories` gave — `ProjectDirs::from("", "", "ytm-rs")
//! .data_dir()` and `UserDirs::audio_dir()` — so an upgrade finds its settings, history,
//! cache and sign-ins exactly where they were. The crate itself is gone: it is
//! unmaintained (RUSTSEC-2020-0054), and its successor `dirs` is too (RUSTSEC-2020-0053),
//! so the few rules the app needs live here instead, with tests.
//!
//! What each platform gets, as `directories` 6.0.0 computed it:
//!
//! - Linux and the other Unixes: `$XDG_DATA_HOME/ytm-rs`, else `~/.local/share/ytm-rs`
//!   (a relative `XDG_*` is ignored, as the spec says).
//! - macOS: `~/Library/Application Support/ytm-rs`.
//! - Windows: `%APPDATA%\ytm-rs\data` (the roaming folder, as `ProjectDirs::data_dir`).
//! - Songs: `$XDG_MUSIC_DIR` from `~/.config/user-dirs.dirs` where there is one, else
//!   `~/Music` — on Windows `%USERPROFILE%\Music`, where `FOLDERID_Music` points on a
//!   normal install.
//! - Android: no `HOME` exists there, so the activity's own storage
//!   (`AndroidApp::internal_data_path()`, handed over by `android_main`) takes its place:
//!   `<storage>/data` for the app's files and `<storage>/Music` for songs.

use std::path::{Path, PathBuf};

/// The folder the app's own files live in, or `None` when there's no home directory.
pub fn data_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let roaming = env_dir("APPDATA").or_else(|| home().map(|home| home.join(r"AppData\Roaming")))?;
        Some(roaming.join(APP).join("data"))
    }
    #[cfg(target_os = "macos")]
    {
        Some(home()?.join("Library/Application Support").join(APP))
    }
    #[cfg(target_os = "android")]
    {
        Some(android_base().join("data"))
    }
    #[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
    {
        let home = home()?;
        Some(data_in(&home, env_dir("XDG_DATA_HOME").as_deref()))
    }
}

/// Where Android keeps this app's own storage, set once by `android_main` before anything
/// reads a path. Android has no `HOME`, so this is what stands in for it.
#[cfg(target_os = "android")]
static ANDROID_BASE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Point the app's folders at Android's internal storage. Called once, first thing.
#[cfg(target_os = "android")]
pub fn set_android_base(dir: PathBuf) {
    let _ = ANDROID_BASE.set(dir);
}

/// The storage path Android reported. The fallback is for a device that reports none at all:
/// writing somewhere private beats crashing, and the log line says it happened.
#[cfg(target_os = "android")]
fn android_base() -> PathBuf {
    ANDROID_BASE.get().cloned().unwrap_or_else(|| {
        log::warn!("android: no internal storage path from the activity; using /data/local/tmp");
        PathBuf::from("/data/local/tmp/ytm-rs")
    })
}

/// The signed-in user's home directory.
pub fn home() -> Option<PathBuf> {
    #[cfg(windows)]
    let name = "USERPROFILE";
    #[cfg(not(windows))]
    let name = "HOME";
    std::env::var_os(name).filter(|dir| !dir.is_empty()).map(PathBuf::from)
}

/// Where downloaded songs go unless the listener picked another folder. `None` when the
/// system names no music folder, which leaves the choice to the caller (`~/Music`).
pub fn audio_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        Some(home()?.join("Music"))
    }
    #[cfg(target_os = "macos")]
    {
        Some(home()?.join("Music"))
    }
    #[cfg(target_os = "android")]
    {
        // App-private, so no storage permission is needed; downloads are not supported here
        // anyway (see PLATFORMS.md), this only keeps the default folder sane.
        Some(android_base().join("Music"))
    }
    #[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
    {
        let home = home()?;
        let config = env_dir("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
        let text = std::fs::read_to_string(config.join("user-dirs.dirs")).unwrap_or_default();
        music_from_user_dirs(&text, &home)
    }
}

/// The name of this app's folder: what the `directories` call passed as the application
/// (lowercased there, which leaves it as it is here).
const APP: &str = "ytm-rs";

/// A directory named by the environment (`XDG_DATA_HOME`, `%APPDATA%`, …), if it's
/// absolute: the XDG spec says a relative one is to be ignored.
#[cfg(not(target_os = "macos"))]
fn env_dir(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from).filter(|dir| dir.is_absolute())
}

/// `$XDG_DATA_HOME/ytm-rs`, else `~/.local/share/ytm-rs`.
#[cfg(all(unix, not(target_os = "macos")))]
fn data_in(home: &Path, data_home: Option<&Path>) -> PathBuf {
    data_home.unwrap_or(&home.join(".local/share")).join(APP)
}

/// `XDG_MUSIC_DIR` from a `user-dirs.dirs`, as `xdg-user-dirs` writes it: a quoted,
/// shell-escaped path, either absolute or under `$HOME/`. Pointing at `$HOME/` itself is
/// how the file says there's no such folder, and so is leaving it out.
#[cfg(all(unix, not(target_os = "macos")))]
fn music_from_user_dirs(text: &str, home: &Path) -> Option<PathBuf> {
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        if key.trim_matches([' ', '\t']) != "XDG_MUSIC_DIR" {
            continue;
        }
        // xdg-user-dirs-update writes double quotes and nothing else.
        let value = value.trim_matches([' ', '\t']);
        let Some(value) = value.strip_prefix('"').and_then(|value| value.strip_suffix('"')) else { continue };
        if value == "$HOME/" {
            continue;
        }
        if let Some(rest) = value.strip_prefix("$HOME/") {
            return Some(home.join(unescape(rest)));
        }
        if value.starts_with('/') {
            return Some(PathBuf::from(unescape(value)));
        }
    }
    None
}

/// The path a `user-dirs.dirs` value names, without the backslashes shell double quotes
/// put in front of `$`, `` ` ``, `"`, `\` and a newline.
#[cfg(all(unix, not(target_os = "macos")))]
fn unescape(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut out = String::with_capacity(value.len());
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '\\' if i + 1 < chars.len() => {
                out.push(chars[i + 1]);
                i += 2;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn a_music_folder_under_the_home_directory() {
        let home = Path::new("/home/listener");
        let file = "# Written by xdg-user-dirs-update\nXDG_DESKTOP_DIR=\"$HOME/Desktop\"\nXDG_MUSIC_DIR=\"$HOME/Musik\"\nXDG_DOWNLOAD_DIR=\"$HOME/Downloads\"\n";
        assert_eq!(music_from_user_dirs(file, home), Some(home.join("Musik")));
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn an_absolute_music_folder() {
        let home = Path::new("/home/listener");
        assert_eq!(music_from_user_dirs("XDG_MUSIC_DIR=\"/srv/music\"\n", home), Some(PathBuf::from("/srv/music")));
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn no_music_folder_when_the_file_says_so() {
        let home = Path::new("/home/listener");
        // Pointed at the home directory itself: disabled.
        assert_eq!(music_from_user_dirs("XDG_MUSIC_DIR=\"$HOME/\"\n", home), None);
        // A relative one is ignored, as is a line without quotes.
        assert_eq!(music_from_user_dirs("XDG_MUSIC_DIR=\"music\"\n", home), None);
        assert_eq!(music_from_user_dirs("XDG_MUSIC_DIR=$HOME/Music\n", home), None);
        // Other directories, or no file at all.
        assert_eq!(music_from_user_dirs("XDG_VIDEOS_DIR=\"$HOME/Videos\"\n", home), None);
        assert_eq!(music_from_user_dirs("", home), None);
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn spaces_and_escapes_in_the_music_folder() {
        let home = Path::new("/home/listener");
        let file = "XDG_MUSIC_DIR=\"$HOME/My\\ Music\\ \\$loud\"\n";
        assert_eq!(music_from_user_dirs(file, home), Some(home.join("My Music $loud")));
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn escapes_lose_their_backslash() {
        assert_eq!(unescape("plain"), "plain");
        assert_eq!(unescape(r#"a\ b\$c\`d\"e\\f"#), "a b$c`d\"e\\f");
        // A trailing backslash has nothing to escape, so it stays.
        assert_eq!(unescape(r"odd\"), r"odd\");
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn data_dir_matches_what_directories_gave() {
        let home = Path::new("/home/listener");
        assert_eq!(data_in(home, None), PathBuf::from("/home/listener/.local/share/ytm-rs"));
        assert_eq!(data_in(home, Some(Path::new("/data"))), PathBuf::from("/data/ytm-rs"));
    }
}
