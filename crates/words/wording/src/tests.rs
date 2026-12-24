// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Document, Tree};
use stave_locale::Locale;

use crate::{ChoiceNames, Wording};

fn read(value: &str) -> Wording {
    let text = format!("name = {value}\n");
    let doc = Document::parse(&text);
    let tree = Tree::of(&doc);
    tree.get(tree.root(), "name").map(|at| Wording::read(&tree, at)).unwrap_or_default()
}

#[test]
fn a_reader_is_shown_their_language_else_english_else_the_first_listed_else_the_first_by_tag() {
    let cases = [
        (r#""Hat""#, "ko", Some("Hat")),
        (r#"{ ko = "K", en = "E", zh = "Z" }"#, "ko", Some("K")),
        (r#"{ ko = "K", en = "E", zh = "Z" }"#, "fr", Some("E")),
        (r#"{ ko = "K", zh = "Z", ru = "R" }"#, "fr", Some("Z")),
        (r#"{ ru = "R", ko = "K" }"#, "en", Some("K")),
        (r#"{ ru = "R", pl = "P" }"#, "en", Some("P")),
        (r#"{ cn = "Z", en = "E" }"#, "zh-CN", Some("Z")),
        (r#"{ zh-TW = "T", cn = "C", zh = "Z" }"#, "zh-CN", Some("Z")),
        (r#"{ zh-TW = "T", zh = "Z", zh-CN = "S" }"#, "zh-CN", Some("S")),
        (r#"{ zh-TW = "T", cn = "C" }"#, "zh-CN", Some("C")),
        (r#"{ ko = " ", en = "E" }"#, "ko", Some("E")),
        (r#"{ en = "" }"#, "en", None),
        (r#"{ en = 3 }"#, "en", None),
        (r#"" ""#, "en", None),
        ("3", "en", None),
    ];
    for (value, tag, wanted) in cases {
        assert_eq!(read(value).shown(Locale::of(tag)), wanted, "{value} to {tag}");
    }
}

#[test]
fn a_name_is_spelled_as_it_was_read_and_nothing_as_no_value() {
    for value in [r#""Bunny's \"ears\"""#, r#"{ en = "Hat", zh-Hant = "帽子" }"#] {
        assert_eq!(read(value).spelled().as_deref(), Some(value));
    }
    assert_eq!(read("{ }").spelled(), None);
}

#[test]
fn a_reader_s_own_text_is_their_language_s_or_the_one_text_never_a_fallback() {
    assert_eq!(read(r#"{ en = "Hat" }"#).own(Locale::of("ko")), None);
    assert_eq!(read(r#"{ en = "Hat", kr = "모자" }"#).own(Locale::of("ko")), Some("모자"));
    assert_eq!(read(r#""Hat""#).own(Locale::of("ko")), Some("Hat"));
    assert_eq!(read(r#"{ zh-TW = "帽" }"#).own(Locale::of("zh-CN")), None);
    assert_eq!(read(r#"{ zh_cn = "帽子" }"#).own(Locale::of("zh-CN")), Some("帽子"));
}

#[test]
fn a_rename_moves_its_reader_s_text_under_the_tag_it_has_and_taking_the_last_back_leaves_nothing() {
    let renamed = |value: &str, tag: &str, name: Option<&str>| read(value).renamed(Locale::of(tag), name).spelled();
    let cases = [
        (r#"{ en = "Hat", kr = "모자" }"#, "ko", Some("갓"), Some(r#"{ en = "Hat", kr = "갓" }"#)),
        (r#"{ en = "Hat" }"#, "zh-CN", Some("帽子"), Some(r#"{ en = "Hat", zh-CN = "帽子" }"#)),
        (r#"{ en = "Hat", zh = "帽子", zh-TW = "帽" }"#, "zh-CN", None, Some(r#"{ en = "Hat", zh-TW = "帽" }"#)),
        (r#"{ en = "Hat", zh-TW = "帽" }"#, "zh-CN", Some("帽子"), Some(r#"{ en = "Hat", zh-TW = "帽", zh-CN = "帽子" }"#)),
        (r#"{ en = "Hat" }"#, "ko", None, Some(r#"{ en = "Hat" }"#)),
        (r#"{ ko = "모자" }"#, "ko", None, None),
        (r#""Hat""#, "ko", Some("모자"), Some(r#""모자""#)),
        (r#""Hat""#, "ko", None, None),
        (r#""""#, "ko", Some("모자"), Some(r#""모자""#)),
    ];
    for (value, tag, name, wanted) in cases {
        assert_eq!(renamed(value, tag, name).as_deref(), wanted, "{value} to {tag}");
    }
}

#[test]
fn a_choice_is_shown_as_stated_else_by_its_key_the_first_stated_of_a_value_in_the_values_order() {
    let stated = [(2, "Plait"), (0, "Bob"), (2, "Braid"), (1, " ")].map(|(value, said)| (value, said.into()));
    let keys = [(0, "Short"), (1, "Mid"), (3, "")].map(|(value, key)| (value, key.to_string()));
    let keyed = ChoiceNames::keyed(keys);
    let names = keyed.clone().stating(stated, None);
    let at = |said: &[(i32, &str)]| said.iter().map(|(value, said)| (*value, said.to_string())).collect::<Vec<_>>();
    assert_eq!(names.listed(Locale::ENGLISH), at(&[(0, "Bob"), (1, "Mid"), (2, "Plait")]));
    assert_eq!((names.own_listed(Locale::ENGLISH), names.shown(3, Locale::ENGLISH)), (at(&[(0, "Bob"), (2, "Plait")]), None));
    assert_eq!((keyed.own_listed(Locale::ENGLISH), names.stated().iter().map(|(value, _)| *value).collect::<Vec<_>>()), (at(&[(0, "Short"), (1, "Mid")]), vec![0, 2]));
    let other = ChoiceNames::keyed([(5, String::from("Five"))]).stating([(5, Wording::from("V"))], Some(5));
    let (keys, stated) = (names.clone().keyed_as(&other), names.clone().stated_as(&other));
    assert_eq!((keys.keys(), keys.stated(), keys.on()), (other.keys(), names.stated(), None));
    assert_eq!((stated.keys(), stated.stated(), stated.on()), (names.keys(), other.stated(), None));
    let on = ChoiceNames::default().switched_on(1);
    assert_eq!((on.clone().stated_as(&other).on(), on.clone().keyed_as(&ChoiceNames::default()).on(), on.keyed_as(&other).on()), (Some(1), Some(1), None));
    assert!(!keyed.is_empty() && !other.is_empty() && ChoiceNames::default().stating([(1, Wording::default())], None).is_empty());
}
