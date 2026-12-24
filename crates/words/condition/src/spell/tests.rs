// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{choices_respelled, read, renamed, spell, Choices, Named};

fn choices() -> Choices {
    let mut out = Choices::default();
    out.insert("hair", vec![("Suisui".into(), 0), ("Zankou".into(), 1)]);
    out.insert("hat", vec![("on".into(), 1), ("off".into(), 0)]);
    out.insert("color", vec![("Deep red".into(), 0), ("blue".into(), 1), ("black".into(), 2)]);
    out
}

#[test]
fn a_set_is_written_the_shortest_way_its_choices_allow() {
    let mut four = choices();
    four.insert("length", vec![("short".into(), 0), ("knee".into(), 1), ("long".into(), 2), ("floor".into(), 3)]);
    let said = |text: &str| spell(&read(text, &four, &Named::new()).unwrap(), &four);
    assert_eq!(said("color == 1 or color == 2").as_deref(), Some("color is not \"Deep red\""));
    assert_eq!(said("length == 2 or length == 3").as_deref(), Some("length >= 2"));
    assert_eq!(said("length == 0 or length == 2").as_deref(), Some("length in [short, long]"));
    assert_eq!(said("color == 0 or color == 2").as_deref(), Some("color is not blue"));
    assert_eq!(said("hat == 0").as_deref(), Some("not hat"));
    assert_eq!(said("hair == 0 or hair == 1"), None);
    assert_eq!(said("hat and hair is Zankou or hair is Zankou and not hat").as_deref(), Some("hair is Zankou"));
    assert_eq!(said("size < 3 or size > 5").as_deref(), Some("size is not 3 and size is not 4 and size is not 5"));
    let mut ridden = choices();
    ridden.steps("hat", [2]);
    let off = spell(&read("hat == 0", &ridden, &Named::new()).unwrap(), &ridden).unwrap();
    assert_eq!(off, "hat is off");
    assert!(!read(&off, &ridden, &Named::new()).unwrap().holds(&std::collections::BTreeMap::from([(String::from("hat"), 2)])));
}

#[test]
fn a_term_its_alternatives_share_is_written_once_before_them() {
    let mut four = choices();
    four.insert("length", vec![("short".into(), 0), ("knee".into(), 1), ("long".into(), 2), ("floor".into(), 3)]);
    let said = |text: &str| {
        let c = read(text, &four, &Named::new()).unwrap();
        let said = spell(&c, &four).unwrap();
        let back = read(&said, &four, &Named::new()).unwrap();
        assert!(four.space().same(back.meaning(), c.meaning()), "{text} -> {said}");
        assert_eq!(spell(&back, &four).unwrap(), said);
        said
    };
    assert_eq!(
        said("hair is Zankou and color is blue or hair is Zankou and length is knee or hat and color is blue or hat and length is knee"),
        "hair is Zankou and (color is blue or length is knee) or hat and (color is blue or length is knee)"
    );
    assert_eq!(said("size >= 3 and size < 20 and hat or size >= 3 and size < 30 and hair is Zankou"), "hair is Zankou and size >= 3 and size < 30 or hat and size >= 3 and size < 20");
    assert_eq!(said("hat and color is blue and length is knee or hat and color is black and length is floor"), "hat and (color is blue and length is knee or color is black and length is floor)");
    assert_eq!(
        said("hat and hair is Zankou and color is blue or hat and hair is Zankou and length is knee or hat and color is black and length is floor or not hat and length is short"),
        "hat and (hair is Zankou and (color is blue or length is knee) or color is black and length is floor) or not hat and length is short"
    );
}

#[test]
fn never_is_a_condition_and_is_spelled_as_itself() {
    let c = read("never", &choices(), &Named::new()).unwrap();
    assert!(c.is_never());
    assert_eq!(spell(&c, &choices()).unwrap(), "never");
    assert!(read("not never", &choices(), &Named::new()).unwrap().is_always());
    let impossible = read("hair is Zankou and hair is Suisui", &choices(), &Named::new()).unwrap();
    assert_eq!(spell(&impossible, &choices()).unwrap(), "never");
}

#[test]
fn a_rename_reaches_every_variable_and_no_value() {
    let mut ask = |name: &str| (name == "hat").then(|| String::from("cap"));
    let said = renamed("hat is hat and hair in [hat, 2] or not hat or (hat > 1) or hat == hat or hair != hat", &mut ask).unwrap();
    assert_eq!(said, "cap is hat and hair in [hat, 2] or not cap or (cap > 1) or cap == hat or hair != hat");
    assert!(renamed("hair is Zankou", &mut ask).is_none());
}

#[test]
fn a_cube_of_sets_with_a_few_holes_is_one_clause() {
    let text = ('a'..='l').map(|v| format!("{v} is not -1 and {v} is not 1 and {v} is not 2")).collect::<Vec<_>>().join(" and ");
    let c = read(&text, &Choices::default(), &Named::new()).unwrap();
    assert_eq!(spell(&c, &Choices::default()).as_deref(), Some(text.as_str()));
}

#[test]
fn a_choice_is_respelled_where_its_option_is_compared_with_it_and_nowhere_else() {
    let to = |said: &str| match said {
        "on" => Some(String::from("off")),
        "off" => Some(String::from("Half on")),
        _ => None,
    };
    let said = choices_respelled("Hat is on and hair in [on] or hat in ['off', on, 1] and on", "hat", &to);
    assert_eq!(said.as_deref(), Some("Hat is off and hair in [on] or hat in [\"Half on\", off, 1] and on"));
    assert!(choices_respelled("hat is 1 and hair is on", "hat", &to).is_none());
}

#[test]
fn a_choice_whose_name_reads_as_something_else_is_spelled_by_its_value() {
    let mut out = Choices::default();
    out.insert("v", vec![("Red".into(), 0), ("Red".into(), 1), ("a\"b".into(), 2), ("7".into(), 3), ("and".into(), 4)]);
    let said = |value: i32| spell(&read(&format!("v is {value}"), &out, &Named::new()).unwrap(), &out).unwrap();
    assert_eq!([0, 1, 2, 3, 4].map(said), ["v is Red", "v is 1", "v is 2", "v is 3", "v is \"and\""]);
}

#[test]
fn a_variable_is_spelled_as_it_was_first_declared() {
    let mut out = Choices::default().declare(["Hair", "HAIR"]);
    out.steps("hair", [0, 1, 2]);
    assert_eq!(spell(&read("haIr is 1", &out, &Named::new()).unwrap(), &out).as_deref(), Some("Hair is 1"));
    out.steps("@figure", [0, 1]);
    assert_eq!(out.key("@figure"), "Figure");
}

#[test]
fn many_ranges_at_once_are_written_in_brackets_and_never_multiplied_out() {
    let text = (0..18).map(|n| format!("(v{n:02} < 0 or v{n:02} >= 101)")).collect::<Vec<_>>().join(" and ");
    let none = Choices::default();
    assert_eq!(spell(&read(&text, &none, &Named::new()).unwrap(), &none), Some(text));
}
