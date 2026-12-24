// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::TextureWord;

#[test]
fn every_word_is_listed_in_its_place_and_found_by_its_one_lower_case_key_and_no_other_key_finds_one() {
    for (at, word) in TextureWord::ALL.into_iter().enumerate() {
        assert_eq!((word as usize, TextureWord::of_key(word.key())), (at, Some(word)));
        assert!(word.key().bytes().all(|b| b.is_ascii_lowercase()), "{}", word.key());
    }
    assert_eq!([TextureWord::of_key("Diffuse"), TextureWord::of_key("texture.Fur_Tex"), TextureWord::of_key("")], [None, None, None]);
}

#[test]
fn a_key_one_slip_from_a_word_of_four_letters_is_its_typo_and_a_word_a_short_word_or_a_key_two_slips_away_is_none() {
    assert_eq!([TextureWord::nearest("sparkel"), TextureWord::nearest("glowmsk"), TextureWord::nearest("diffuze"), TextureWord::nearest("glowmaskk")], [Some(TextureWord::Sparkle), Some(TextureWord::Glowmask), Some(TextureWord::Diffuse), Some(TextureWord::Glowmask)]);
    assert_eq!([TextureWord::nearest("sparkle"), TextureWord::nearest("fir"), TextureWord::nearest("sprakel"), TextureWord::nearest("f")], [None, None, None, None]);
}

#[test]
fn a_word_is_spelled_lower_case_led_by_a_letter_and_never_a_register() {
    let spelled = ["matcap", "t5a", "tile2", "t", "t5", "MatCap", "5ramp", "", "wet_noise"].map(TextureWord::spelled);
    assert_eq!(spelled, [true, true, true, false, false, false, false, false, false]);
}

#[test]
fn no_key_is_one_slip_from_two_words_of_four_letters() {
    let telling: Vec<&str> = TextureWord::ALL.iter().map(|word| word.key()).filter(|key| key.len() >= 4).collect();
    let near: Vec<(&str, &str)> = telling.iter().flat_map(|a| telling.iter().map(move |b| (*a, *b))).filter(|(a, b)| a < b && super::slips(a, b) <= 2).collect();
    assert_eq!(near, []);
}
