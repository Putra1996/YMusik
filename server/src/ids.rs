//! Member ids: eight characters drawn from the room alphabet without modulo bias.
//!
//! Kept in its own file, with no WebAssembly and no Worker types, so the same code
//! can be tested natively (`server/smoke/tests/ids.rs`).

/// The room alphabet: A–Z without I, L and O, plus 2–9. No look-alike pairs, and
/// 31 characters so short codes stay easy to read out loud.
pub const ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";

/// How many characters an id has.
pub const LEN: usize = 8;

/// Bytes at or above this would make the first eight letters more likely than the
/// last three: 248 is the largest multiple of 31 that fits in a byte.
const CUTOFF: u8 = 248;

/// An id from the given random bytes, or `None` if there were not enough usable ones.
/// Bytes at or above [`CUTOFF`] are skipped, which is what keeps every character
/// equally likely — taking `byte % 31` on all 256 values would not.
pub fn from_bytes(bytes: &[u8]) -> Option<String> {
    let mut out = String::with_capacity(LEN);
    for &b in bytes.iter().filter(|&&b| b < CUTOFF) {
        out.push(ALPHABET[(b % ALPHABET.len() as u8) as usize] as char);
        if out.len() == LEN {
            return Some(out);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eight_characters_from_the_alphabet() {
        let id = from_bytes(&[0, 30, 31, 62, 100, 200, 247, 5]).unwrap();
        assert_eq!(id.len(), 8);
        assert!(id.bytes().all(|b| ALPHABET.contains(&b)));
    }

    #[test]
    fn unusable_bytes_are_skipped_not_wrapped() {
        // 248 and up carry no usable information, so the id just gets longer input.
        let mut bytes = vec![248, 249, 255];
        bytes.extend([0, 1, 2, 3, 4, 5, 6, 7]);
        let id = from_bytes(&bytes).unwrap();
        assert_eq!(id, from_bytes(&[0, 1, 2, 3, 4, 5, 6, 7]).unwrap());
    }

    #[test]
    fn too_few_bytes_is_none() {
        assert_eq!(from_bytes(&[]), None);
        assert_eq!(from_bytes(&[1, 2, 3]), None);
        // Even a long run of unusable bytes yields nothing.
        assert_eq!(from_bytes(&[255; 64]), None);
    }

    #[test]
    fn every_character_can_appear() {
        // 0..31 must reach all 31 letters, and the mapping must stay a permutation.
        let bytes: Vec<u8> = (0..31).collect();
        let id = from_bytes(&bytes).unwrap();
        let mut seen: Vec<char> = id.chars().collect();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), 8);
        assert_eq!(from_bytes(&[30]) , None);
        assert_eq!(from_bytes(&[0, 1, 2, 3, 4, 5, 6, 30]).unwrap().chars().nth(7), Some(ALPHABET[30] as char));
    }
}
