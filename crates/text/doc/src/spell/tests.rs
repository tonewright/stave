// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{Document, Tree};

#[test]
fn a_float_reads_back_as_the_number_it_spells() {
    for n in [0.0, 1.0, -2.5, 0.1, 1e21, 1e-7, f64::INFINITY, f64::NEG_INFINITY] {
        let text = format!("x = {}\n", super::float(n));
        let doc = Document::parse(&text);
        let tree = Tree::of(&doc);
        let read = tree.get(tree.root(), "x").and_then(|at| tree.float(at));
        assert_eq!(read, Some(n), "{text}");
    }
    assert_eq!(super::float(f64::NAN), "nan");
}

#[test]
fn a_name_reads_back_from_either_spelling_of_a_key_and_one_of_backslashes_stays_as_written() {
    for name in ["plain", "", "a b", r"\chixia\master", "it's", r"it's \ here", "a\nb", "a\r\nb", "a\tb", "a\u{1}b", "\u{7f}", "\"'", "é"] {
        for key in [super::key_of(name), super::toml_key(name)] {
            let text = format!("[{key}]\n{key} = {}\n", super::literal(name));
            let doc = Document::parse(&text);
            let tree = Tree::of(&doc);
            let held = tree.path(tree.root(), &[name, name]).and_then(|at| tree.string(at));
            assert_eq!(held.as_deref(), Some(name), "{text}");
            let theirs: toml::Value = toml::from_str(&text).unwrap();
            assert_eq!(theirs[name][name].as_str(), Some(name));
        }
    }
    assert_eq!(super::key_of(r"\chixia\master"), r"'\chixia\master'");
}

#[test]
fn a_key_of_one_text_or_a_list_reads_back_as_the_texts_it_was_written_of() {
    let spelled = |texts: &[&str]| crate::quoted(texts);
    assert_eq!((spelled(&["a \"b\""]), spelled(&["Up", "Ctrl+F6"]), spelled(&[])), (String::from(r#""a \"b\"""#), String::from(r#"["Up", "Ctrl+F6"]"#), String::from("[]")));
    for texts in [&["a \"b\""][..], &["Up", "Ctrl+F6"], &[]] {
        let text = format!("key = {}\n", spelled(texts));
        let doc = crate::Document::parse(&text);
        let tree = crate::Tree::of(&doc);
        assert_eq!(tree.texts(tree.get(tree.root(), "key").unwrap()), texts);
    }
}
