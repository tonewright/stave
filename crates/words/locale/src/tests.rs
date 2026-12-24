// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{Han, Locale, Script, LOCALE_COUNT};

#[test]
fn a_tag_names_its_locale_else_one_of_its_language_else_english() {
    assert_eq!(Locale::of("zh-CN").tag(), "zh-CN");
    assert_eq!(Locale::of("ZH-tw").tag(), "zh-CN");
    assert_eq!(Locale::of("ja_JP").tag(), "ja");
    assert_eq!(Locale::of("pt-BR"), Locale::ENGLISH);
    assert_eq!(Locale::of(""), Locale::ENGLISH);
    assert_eq!(Locale::of("zh-CN").language(), "zh");
    assert_eq!(Locale::of("ja").han(), Han::Japanese);
}

#[test]
fn a_locale_says_its_names_the_codes_read_as_it_and_the_scripts_its_reader_keeps() {
    let (zh, ko, ja) = (Locale::of("zh-CN"), Locale::of("ko"), Locale::of("ja"));
    assert_eq!((zh.name(), zh.english(), zh.countries()), ("简体中文", "Chinese", &["cn"][..]));
    let keeps = |locale: Locale| [Script::Han, Script::Hangul].map(|script| locale.keeps(script));
    assert_eq!([zh, ko, ja, Locale::ENGLISH].map(keeps), [[true, true], [false, true], [true, false], [false, false]]);
}

#[test]
fn a_tag_of_no_listed_language_names_no_locale_and_a_country_s_names_its_language_s() {
    let named = |tag| Locale::named(tag).map(Locale::tag);
    assert_eq!(["ru", "", "e"].map(named), [None; 3]);
    assert_eq!(["cn", "JP", "kr", "ua", "zh_TW", "en-GB", "uk-UA"].map(named), ["zh-CN", "ja", "ko", "uk", "zh-CN", "en", "uk"].map(Some));
}

#[test]
fn a_locale_is_found_again_by_its_number_and_a_number_past_the_last_is_english() {
    assert!(Locale::all().all(|locale| Locale::at(locale.index()) == locale));
    assert_eq!(Locale::all().count(), LOCALE_COUNT);
    assert_eq!(Locale::at(LOCALE_COUNT as u32), Locale::ENGLISH);
}

#[test]
fn every_locale_counts_each_count_in_the_form_its_language_counts_it_in() {
    let said: serde_json::Value = serde_json::from_str(include_str!("../plurals.json")).unwrap();
    let counts: Vec<u64> = said["counts"].as_array().unwrap().iter().map(|count| count.as_u64().unwrap()).collect();
    for locale in Locale::all() {
        let forms = said["forms"][locale.tag()].as_array().unwrap_or_else(|| panic!("{} has no forms", locale.tag()));
        assert_eq!(forms.len(), counts.len(), "{}", locale.tag());
        for (count, wanted) in counts.iter().zip(forms) {
            assert_eq!(locale.form(*count), wanted.as_str().unwrap(), "{} {count}", locale.tag());
        }
    }
}
