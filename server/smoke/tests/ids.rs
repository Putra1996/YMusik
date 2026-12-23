//! Runs the relay's id code natively. The worker crate only builds for WebAssembly,
//! so its own `cargo test` never runs; this is where `server/src/ids.rs` gets tested.

#[path = "../../src/ids.rs"]
mod ids;

#[test]
fn ids_are_eight_letters_of_the_alphabet() {
    let id = ids::from_bytes(b"the quick brown fox jumps over 13 lazy dogs").expect("enough bytes");
    assert_eq!(id.len(), ids::LEN);
    assert!(id.bytes().all(|b| ids::ALPHABET.contains(&b)), "{id}");
}

#[test]
fn unusable_bytes_are_skipped() {
    let only_junk = ids::from_bytes(&[248, 255, 255, 250]);
    assert_eq!(only_junk, None);
    let mixed = ids::from_bytes(&[255, 0, 255, 1, 2, 3, 4, 5, 6, 7]).unwrap();
    assert_eq!(mixed, ids::from_bytes(&[0, 1, 2, 3, 4, 5, 6, 7]).unwrap());
}

#[test]
fn the_same_bytes_give_the_same_id() {
    let bytes: Vec<u8> = (0..64).collect();
    assert_eq!(ids::from_bytes(&bytes), ids::from_bytes(&bytes));
}

#[test]
fn every_alphabet_character_is_reachable() {
    // Each of the 31 usable values must map to its own character.
    for v in 0..ids::ALPHABET.len() as u8 {
        let mut bytes = vec![v];
        bytes.extend([0u8; 7]);
        let id = ids::from_bytes(&bytes).unwrap();
        assert_eq!(id.chars().next(), Some(ids::ALPHABET[v as usize] as char));
    }
}
