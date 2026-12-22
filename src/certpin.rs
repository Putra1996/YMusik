//! The certificates Cast speakers present, remembered per address.
//!
//! A speaker's control channel is TLS, but its certificate is signed by Google's device CA
//! rather than a web one, so there's no name to check it against and the handshake can't be
//! verified the usual way. What can be done is trust on first use: the certificate a speaker
//! presents the first time is kept, and a different one for the same address afterwards is
//! refused, which stops anything else on the network from taking the speaker's place later.
//!
//! The file is one `address fingerprint` line per speaker, in the app's data folder.
//! `YTM_CAST_CERTS=off` turns the check off; deleting the file forgets every speaker, for one
//! that was reset and now has a certificate of its own.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const FILE: &str = "cast-certs.txt";

/// What a speaker's certificate is, against the one remembered for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    /// Nothing remembered for this address yet: remember this one.
    Trusted,
    /// The one remembered: the speaker is who it was.
    Remembered,
    /// A different certificate than the one remembered: not the speaker this was.
    Changed,
}

/// What to do with the certificate `seen` for a speaker whose remembered one is `stored`
/// (both lowercase hex SHA-256 fingerprints).
pub fn verdict(stored: Option<&str>, seen: &str) -> Check {
    match stored.map(str::trim).filter(|known| !known.is_empty()) {
        Some(known) if known.eq_ignore_ascii_case(seen.trim()) => Check::Remembered,
        Some(_) => Check::Changed,
        None => Check::Trusted,
    }
}

/// Where the fingerprints are kept.
pub fn file(data_dir: &Path) -> PathBuf {
    data_dir.join(FILE)
}

/// The fingerprints kept so far: `address fingerprint` per line. A line that doesn't parse
/// (a half-written file, someone's edit) is skipped rather than losing the rest.
pub fn load(path: &Path) -> BTreeMap<String, String> {
    let Ok(text) = std::fs::read_to_string(path) else { return BTreeMap::new() };
    text.lines()
        .filter_map(|line| {
            let (address, fingerprint) = line.trim().split_once(' ')?;
            let (address, fingerprint) = (address.trim(), fingerprint.trim());
            let address: std::net::IpAddr = address.parse().ok()?;
            is_fingerprint(fingerprint).then(|| (address.to_string(), fingerprint.to_ascii_lowercase()))
        })
        .collect()
}

/// A SHA-256 digest, lowercase hex (upper case accepted).
fn is_fingerprint(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())
}

/// Writes the fingerprints out, leaving the old file in place until the new one is whole.
pub fn save(path: &Path, pins: &BTreeMap<String, String>) -> std::io::Result<()> {
    let mut out = String::new();
    for (address, fingerprint) in pins {
        out.push_str(address);
        out.push(' ');
        out.push_str(fingerprint);
        out.push('\n');
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("new");
    std::fs::write(&tmp, out)?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FP_A: &str = "9f2c1a3b4d5e6f708192a3b4c5d6e7f8091a2b3c4d5e6f708192a3b4c5d6e7f8";
    const FP_B: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn the_first_certificate_is_remembered_and_the_same_one_accepted() {
        assert_eq!(verdict(None, FP_A), Check::Trusted);
        assert_eq!(verdict(Some(FP_A), FP_A), Check::Remembered);
        // Fingerprints are compared by value, not by spelling.
        assert_eq!(verdict(Some(&FP_A.to_ascii_uppercase()), FP_A), Check::Remembered);
    }

    #[test]
    fn another_certificate_is_refused() {
        assert_eq!(verdict(Some(FP_A), FP_B), Check::Changed);
        // An empty entry counts as nothing remembered, not as a mismatch.
        assert_eq!(verdict(Some(""), FP_B), Check::Trusted);
        assert_eq!(verdict(Some("   "), FP_B), Check::Trusted);
    }

    #[test]
    fn fingerprints_round_trip_through_the_file() {
        let dir = std::env::temp_dir().join(format!("ytm-cast-certs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = file(&dir);
        assert_eq!(load(&path), BTreeMap::new());

        let (aa11, bb22) = (FP_A, FP_B);
        let mut pins = BTreeMap::new();
        pins.insert("192.168.1.20".to_owned(), aa11.to_owned());
        pins.insert("192.168.1.21".to_owned(), bb22.to_owned());
        save(&path, &pins).unwrap();
        assert_eq!(load(&path), pins);

        // A speaker that was reset by hand-editing the file away is forgotten, not stuck.
        std::fs::remove_file(&path).unwrap();
        assert_eq!(load(&path), BTreeMap::new());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unreadable_lines_are_skipped() {
        let dir = std::env::temp_dir().join(format!("ytm-cast-certs-lines-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = file(&dir);
        let text = format!(
            "192.168.1.20 {FP_A}\n\nnot a pin\n  \n 192.168.1.22  {}\n192.168.1.23 short\n::1 {FP_B}\n",
            FP_A.to_ascii_uppercase()
        );
        std::fs::write(&path, text).unwrap();
        let pins = load(&path);
        assert_eq!(pins.len(), 3);
        assert_eq!(pins.get("192.168.1.20").map(String::as_str), Some(FP_A));
        // Upper case is as good as lower, and a fingerprint that isn't one is dropped.
        assert_eq!(pins.get("192.168.1.22").map(String::as_str), Some(FP_A));
        assert_eq!(pins.get("::1").map(String::as_str), Some(FP_B));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
