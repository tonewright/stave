// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use tacet::{Compare, Diagram};

use super::{Space, Stepped};

fn is(variable: &str, compare: Compare, value: i32) -> Diagram<bool> {
    Diagram::compare(variable, compare, value)
}

fn switch<'a>(variable: &'a str, values: &'a [i32], also: &[(&'a str, &'a [i32])]) -> Stepped<'a> {
    Stepped { variable, values, also: also.to_vec() }
}

#[test]
fn two_spellings_are_the_same_where_the_values_stepped_cannot_tell_them_apart() {
    let two = Space::new([("hair", &[0, 1][..])]);
    let three = Space::new([("Hair", &[0, 1, 2][..])]);
    assert!(two.same(&is("hair", Compare::Eq, 1), &is("HAIR", Compare::Ne, 0)));
    assert!(!three.same(&is("hair", Compare::Eq, 1), &is("hair", Compare::Ne, 0)));
}

#[test]
fn a_variable_no_switch_steps_holds_every_integer() {
    let space = Space::new([("hair", &[0, 1][..])]);
    assert!(!space.same(&is("color", Compare::Eq, 1), &is("color", Compare::Ge, 1)));
    assert!(space.same(&is("color", Compare::Gt, 0), &is("color", Compare::Ge, 1)));
    assert!(!space.never(&is("color", Compare::Eq, 7)));
}

#[test]
fn a_rider_steps_its_variable_as_its_switch_does() {
    let space = Space::of(&[switch("look", &[0, 1], &[("credit", &[0, 0])])]);
    assert_eq!(space.values("CREDIT"), Some(&[0][..]));
    assert!(space.never(&is("credit", Compare::Eq, 1)));
    assert!(space.always(&is("look", Compare::Lt, 2)));
}

#[test]
fn a_witness_is_a_reached_state_where_it_holds() {
    let space = Space::new([("hair", &[2, 5][..]), ("hat", &[0, 1][..])]);
    let wanted = is("hair", Compare::Gt, 3).and(&is("color", Compare::Lt, -4));
    let state = space.witness(&wanted).unwrap();
    assert_eq!(state, BTreeMap::from([(String::from("color"), -5), (String::from("hair"), 5)]));
    assert!(*wanted.at_state(&state));
    assert_eq!(space.witness(&is("hair", Compare::Eq, 3)), None);
}

#[test]
fn the_nearest_witness_moves_only_what_the_condition_needs_and_only_to_a_position_a_press_reaches() {
    let space = Space::of(&[switch("look", &[0, 1, 3], &[("credit", &[5, 7, 9])]), switch("hair", &[0, 1], &[])]);
    let from = BTreeMap::from([(String::from("look"), 1), (String::from("credit"), 7), (String::from("hair"), 0)]);
    let moved = |a: &Diagram<bool>| space.nearest(a, &from);
    assert_eq!(moved(&is("look", Compare::Ne, 0)), Some(BTreeMap::new()));
    let third = BTreeMap::from([(String::from("credit"), 9), (String::from("look"), 3)]);
    assert_eq!(moved(&is("look", Compare::Gt, 1).or(&is("hair", Compare::Eq, 5))), Some(third.clone()));
    assert_eq!(moved(&is("CREDIT", Compare::Eq, 9).and(&is("hair", Compare::Lt, 1))), Some(third));
    assert_eq!(moved(&is("look", Compare::Eq, 3).and(&is("credit", Compare::Eq, 5))), None);
    assert_eq!(moved(&is("look", Compare::Eq, 2)), None);
    assert_eq!(moved(&is("free", Compare::Eq, 4)), Some(BTreeMap::from([(String::from("free"), 4)])));
    assert_eq!(space.nearest(&is("free", Compare::Eq, 4), &BTreeMap::from([(String::from("Free"), 4)])), Some(BTreeMap::new()));
}

#[test]
fn a_rider_another_switch_or_a_look_writes_is_held_to_no_position() {
    let from = BTreeMap::from([(String::from("look"), 0), (String::from("credit"), 5)]);
    let alone = Some(BTreeMap::from([(String::from("credit"), 7)]));
    let shared = Space::of(&[switch("look", &[0, 1], &[("credit", &[5, 7])]), switch("credit", &[5, 7], &[])]);
    assert_eq!(shared.nearest(&is("credit", Compare::Eq, 7), &from), alone);
    let looked = Space::of(&[switch("look", &[0, 1], &[("credit", &[5, 7])])]).written(["Credit"]);
    assert_eq!(looked.nearest(&is("credit", Compare::Eq, 7), &from), alone);
}

#[test]
fn the_state_a_mod_starts_in_is_reached_whatever_its_switches_positions_say() {
    let space = Space::of(&[switch("look", &[0, 1], &[("credit", &[5, 7])])]);
    let from = BTreeMap::from([(String::from("look"), 0), (String::from("credit"), 7)]);
    assert_eq!(space.nearest(&is("look", Compare::Eq, 0).and(&is("credit", Compare::Eq, 7)), &from), Some(BTreeMap::new()));
    assert_eq!(space.nearest(&is("credit", Compare::Eq, 5), &from), Some(BTreeMap::from([(String::from("credit"), 5)])));
}

#[test]
fn a_cover_names_only_what_the_states_reached_need() {
    let space = Space::new([("hair", &[0, 1, 2][..]), ("hat", &[0, 1][..])]);
    let cubes = space.cover(&is("hair", Compare::Eq, 1).and(&is("hat", Compare::Lt, 2)));
    assert!(cubes.len() == 1 && cubes[0].iter().all(|(variable, _)| variable == "hair"), "{cubes:?}");
    assert!(space.same(&Diagram::any_of(&cubes), &is("hair", Compare::Eq, 1)));
    let free = space.cover(&is("hair", Compare::Le, 2).and(&is("color", Compare::Ge, 0)));
    assert!(free.len() == 1 && free[0].len() == 1 && free[0][0].0 == "color", "{free:?}");
    assert_eq!(space.cover(&is("hair", Compare::Le, 2)), vec![Vec::new()]);
    assert!(space.cover(&is("hair", Compare::Gt, 2)).is_empty());
    let one = space.covered(&is("hair", Compare::Eq, 1).and(&is("hat", Compare::Ge, 0))).unwrap();
    assert!(one.clauses().len() == 1 && one.clauses()[0].iter().all(|t| t.variable == "hair") && space.same(one.meaning(), &is("hair", Compare::Eq, 1)), "{one:?}");
}
