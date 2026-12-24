// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn a_sum_is_spelt_as_the_first_32_characters_of_blake3s_hex() {
    assert_eq!(of(b"").to_string(), "af1349b9f5f9a1a6a0404dea36dcc949");
    assert_eq!(of(b"abc").to_string(), "6437b3ac38465133ffb63b75273a8db5");
}

#[test]
fn a_sum_reads_back_from_its_spelling_alone() {
    let sum = of(b"abc");
    assert_eq!(sum.to_string().parse::<Sum>(), Ok(sum));
    assert_eq!(Sum::from_bytes(sum.bytes()), sum);
    for wrong in ["6437B3AC38465133FFB63B75273A8DB5", "6437b3ac38465133ffb63b75273a8db", "6437b3ac38465133ffb63b75273a8dbg"] {
        assert_eq!(wrong.parse::<Sum>(), Err(()));
    }
}

#[test]
fn parts_fed_in_order_sum_as_their_bytes_together() {
    assert_eq!(Hasher::new().update(b"foo").update(b"bar").sum(), of(b"foobar"));
}

#[test]
fn a_stream_sums_as_its_bytes() {
    let bytes: Vec<u8> = (0..100_000u32).map(|n| (n % 251) as u8).collect();
    assert_eq!(read(bytes.as_slice()).unwrap(), of(&bytes));
}

#[test]
fn a_keyed_sum_is_blake3s_keyed_hash_cut_alike() {
    let key = [9u8; 32];
    assert_eq!(keyed(&key, b"said").to_string(), blake3::keyed_hash(&key, b"said").to_hex()[..32]);
}

#[test]
fn a_derived_key_is_made_of_its_material_for_one_purpose_and_no_other() {
    let key = crate::derived("purpose one", b"material");
    assert_eq!(key, crate::derived("purpose one", b"material"));
    assert_ne!(key, crate::derived("purpose two", b"material"));
    assert_ne!(key, crate::derived("purpose one", b"materials"));
    assert!(key != [0; 32] && key != [1; 32]);
    let deriving = Deriving::new("purpose one");
    assert_eq!(deriving.of(b"material"), key);
    assert_eq!(deriving.then(b"mate").of(b"rial"), key);
}

#[test]
fn two_secrets_are_the_same_only_byte_for_byte_and_length_for_length() {
    assert!(super::same(b"abc", b"abc"));
    assert!(!super::same(b"abc", b"abd") && !super::same(b"abc", b"xbc") && !super::same(b"abc", b"ab") && !super::same(b"ab", b"ba"));
}
