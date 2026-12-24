// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn a_record_an_older_build_wrote_reads_as_it_was_meant() {
    let old = read(r"a == 1 and b in [3, -2] or \c\master\swapvar != 0").unwrap();
    let new = read(r"a is 1 and b in [-2, 3] or \c\master\swapvar is not 0").unwrap();
    assert_eq!(old, new);
    assert_eq!(read(""), Ok(Condition::always()));
}

#[test]
fn a_record_condition_on_a_look_is_written_again_as_it_was_whatever_the_switches_the_writer_knows() {
    for text in ["Figure is Form00001a", "Figure is not Form00001a", "Figure not in [Form00001a, Form00002b]", "Figure is Usual"] {
        assert_eq!(respelled(text, &Choices::stepping([("hair", &[0, 1][..])])), text);
        assert_eq!(respelled(text, &Choices::default()), text);
    }
    let stepped = Choices::stepping([("hair", &[0, 1][..])]);
    assert_eq!(respelled("hair is 1 and Figure is not Usual", &stepped), "hair is 1 and Figure is not Usual");
}

#[test]
fn two_records_are_the_same_where_the_switches_reach_and_one_that_does_not_read_is_its_text() {
    let space = Choices::stepping([("hair", &[0, 1][..])]);
    let same = |a: &str, b: &str| same(a, b, space.space());
    assert!(same("hair is 1", "hair is not 0") && same("", "hair in [0, 1]"));
    assert!(!same("size is 1", "size is not 0"));
    assert!(same("hair is", "hair is") && !same("hair is", "hair  is"));
}

#[test]
fn a_message_writes_a_condition_over_every_integer_in_the_names_declared() {
    let c = read("HAIR is not 0 and size < 3").unwrap();
    assert_eq!(exact(&c, ["Hair", "size"]), "Hair is not 0 and size < 3");
    assert_eq!(exact(&Condition::always(), []), "");
}
