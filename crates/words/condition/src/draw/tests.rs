// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::words::{words, Role};
use crate::{read, spell, Choices, Named};

fn choices() -> Choices {
    let mut out = Choices::default();
    out.insert("hat", vec![("on".into(), 1), ("off".into(), 0)]);
    out
}

fn said(text: &str) -> Condition {
    read(text, &choices(), &Named::new()).unwrap()
}

#[test]
fn a_draw_test_reads_and_spells_back_beside_a_switch() {
    for text in ["Draw has glowmask", "hat and Draw has glowmask", "Draw has \"lily 1\"", "not Draw has star"] {
        let c = said(text);
        assert!(tests_draw(&c), "{text}");
        assert_eq!(spell(&c, &choices()).as_deref(), Some(text));
    }
    assert!(!tests_draw(&said("hat")));
    assert!(read("Draw has", &choices(), &Named::new()).is_err());
}

#[test]
fn the_name_after_has_is_a_value_of_draw_never_a_variable_a_rename_reaches() {
    let roles: Vec<(&str, Role)> = words("Draw has glowmask").iter().map(|w| (w.text, w.role)).collect();
    assert_eq!(roles, [("Draw", Role::Variable), ("has", Role::Keyword), ("glowmask", Role::Value)]);
    assert_eq!(words("Draw has glowmask")[2].of, Some("Draw"));
}

fn hat() -> Condition {
    Condition::term("hat", Compare::Eq, 1)
}

#[test]
fn a_draw_test_parts_from_the_rest_only_where_anded() {
    let (rest, names) = parted(&hat().and(&has("star")).and(&has("glowmask"))).unwrap();
    assert_eq!(names, ["glowmask", "star"]);
    assert!(rest.holds(&std::collections::BTreeMap::from([(String::from("hat"), 1)])) && !rest.holds(&std::collections::BTreeMap::new()));
    assert!(parted(&hat().or(&has("glowmask"))).is_none());
    assert!(parted(&has("glowmask").not()).is_none());
    let (rest, names) = parted(&hat()).unwrap();
    assert!(names.is_empty() && !rest.is_always());
}
