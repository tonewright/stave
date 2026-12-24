// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn roles(text: &str) -> Vec<(&str, Role, Option<&str>)> {
    words(text).into_iter().map(|w| (w.text, w.role, w.of)).collect()
}

#[test]
fn each_word_says_its_part_and_a_value_its_variable() {
    use Role::*;
    assert_eq!(
        roles("not (hair == Long or top is not \"Long Hair\") and \\月灯ユーノ\\chest in [0, 2] or hat != -1 or 3"),
        vec![
            ("not", Keyword, None),
            ("(", Operator, None),
            ("hair", Variable, None),
            ("==", Operator, None),
            ("Long", Value, Some("hair")),
            ("or", Keyword, None),
            ("top", Variable, None),
            ("is", Keyword, None),
            ("not", Keyword, None),
            ("Long Hair", Value, Some("top")),
            (")", Operator, None),
            ("and", Keyword, None),
            ("\\月灯ユーノ\\chest", Variable, None),
            ("in", Keyword, None),
            ("[", Operator, None),
            ("0", Value, Some("\\月灯ユーノ\\chest")),
            (",", Operator, None),
            ("2", Value, Some("\\月灯ユーノ\\chest")),
            ("]", Operator, None),
            ("or", Keyword, None),
            ("hat", Variable, None),
            ("!=", Operator, None),
            ("-1", Value, Some("hat")),
            ("or", Keyword, None),
            ("3", Value, None),
        ]
    );
}

#[test]
fn a_condition_that_does_not_read_still_has_its_words() {
    let open = words("top is \"Long H");
    assert_eq!((open[2].text, open[2].role, open[2].of, open[2].at.clone()), ("Long H", Role::Value, Some("top"), 7..14));
    assert_eq!(words("hair = 1")[1].kind, Kind::Compare(None));
}

#[test]
fn the_word_at_a_place_is_the_one_there_or_the_part_a_word_there_would_play() {
    let text = "hair == Lo";
    assert_eq!(word_at(text, 9).text, "Lo");
    assert_eq!(word_at(text, 10).of, Some("hair"));
    assert_eq!(word_at(text, 2).role, Role::Variable);
    let ahead = word_at("hair in [Short, ", 16);
    assert_eq!((ahead.text, ahead.role, ahead.of, ahead.at), ("", Role::Value, Some("hair"), 16..16));
    assert_eq!(word_at("hair is Long and ", 17).role, Role::Variable);
    let quoted = "top is \"Long Hair\"";
    assert_eq!((word_at(quoted, 7).text, word_at(quoted, 7).at), ("", 7..7));
    assert_eq!(word_at(quoted, 8).text, "Long Hair");
    assert_eq!((word_at(quoted, 18).text, word_at(quoted, 18).role), ("", Role::Variable));
    assert_eq!((word_at("hair is \u{3000}Long", 9).at, word_at("hair is Long", 99).text), (8..8, "Long"));
}

#[test]
fn a_name_is_one_bare_word_that_is_neither_a_keyword_nor_a_number() {
    for name in ["hair", "\\mods\\suisui-yemei\\jiao", "Hair_2"] {
        assert!(is_name(name), "{name}");
    }
    for not in ["", "long hair", "(hair", "x==1", "and", "1", "-2", "'hat'", "it's"] {
        assert!(!is_name(not), "{not}");
    }
}

#[test]
fn a_name_starting_at_is_the_format_s_own() {
    assert!(is_own_name("@opacity"));
    assert!(!is_own_name("op@city"));
}
