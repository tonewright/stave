// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{PartRef, Reference, Statements};

const COAT: PartRef<'static> = PartRef { key: Some("coat"), number: Some(0) };
const NUMBERED: PartRef<'static> = PartRef { key: None, number: Some(3) };
const KEYLESS: PartRef<'static> = PartRef { key: None, number: None };

#[test]
fn a_name_states_the_mod_a_part_or_a_piece_split_at_its_first_slash() {
    assert_eq!(Reference::of("*"), Reference::Mod);
    assert_eq!(Reference::of("coat/*"), Reference::Part("coat"));
    assert_eq!(Reference::of("coat/Belt"), Reference::Piece { said: "coat/Belt", part: Some("coat"), name: "Belt" });
    assert_eq!(Reference::of("Belt"), Reference::Piece { said: "Belt", part: None, name: "Belt" });
    assert_eq!(Reference::of("coat/top/Belt"), Reference::Piece { said: "coat/top/Belt", part: Some("coat"), name: "top/Belt" });
    let parts = ["*", "coat/*", "coat/Belt", "Belt"].map(|said| Reference::of(said).part());
    assert_eq!(parts, [None, Some("coat"), Some("coat"), None]);
    assert_eq!((Reference::qualified("coat", "top/Belt"), Reference::all_of("coat")), (String::from("coat/top/Belt"), String::from("coat/*")));
}

#[test]
fn a_part_is_named_by_its_key_and_only_without_one_by_its_number_written_plainly() {
    assert!(COAT.is("coat") && !COAT.is("0") && !COAT.is("skirt"));
    assert!(!Reference::of("0/*").whole(COAT) && !Reference::of("0/Belt").selects(COAT, "Belt"));
    assert!(NUMBERED.is("3") && !NUMBERED.is("03") && !NUMBERED.is("coat") && !KEYLESS.is("3"));
    assert_eq!((PartRef::spelled(Some("coat"), 0), PartRef::spelled(None, 3)), (String::from("coat"), String::from("3")));
    assert_eq!(PartRef::numbered(Some("coat"), 0), COAT);
    assert_eq!(PartRef::keyed(Some("coat")), PartRef { key: Some("coat"), number: None });
}

#[test]
fn a_reference_selects_the_pieces_it_names_and_no_other() {
    let belt = |said: &str, part: PartRef<'_>, piece: &str| Reference::of(said).selects(part, piece);
    assert!(belt("*", COAT, "Belt") && belt("*", NUMBERED, "Hem"));
    assert!(belt("coat/*", COAT, "Belt") && !belt("coat/*", NUMBERED, "Belt"));
    assert!(belt("Belt", COAT, "Belt") && belt("Belt", NUMBERED, "Belt") && !belt("Belt", COAT, "Hem"));
    assert!(belt("coat/Belt", COAT, "Belt") && belt("3/Belt", NUMBERED, "Belt"));
    assert!(!belt("coat/Belt", NUMBERED, "Belt") && !belt("coat/Belt", COAT, "Hem") && !belt("1/Belt", COAT, "Belt"));
}

#[test]
fn a_piece_named_with_a_slash_is_selected_bare_or_in_its_part_and_never_as_another_part_s() {
    let top = |said: &str, part: PartRef<'_>| Reference::of(said).selects(part, "top/Belt");
    assert!(top("top/Belt", COAT) && top("top/Belt", NUMBERED) && top("coat/top/Belt", COAT));
    assert!(!top("coat/top/Belt", NUMBERED) && !top("top/Hem", COAT) && !top("Belt", COAT));
    assert!(Reference::of("top/Belt").selects(PartRef::keyed(Some("top")), "Belt"));
}

#[test]
fn only_the_mod_and_a_part_s_own_star_name_the_whole_of_a_part() {
    assert!(Reference::of("*").whole(COAT) && Reference::of("coat/*").whole(COAT) && Reference::of("3/*").whole(NUMBERED));
    assert!(!Reference::of("skirt/*").whole(COAT) && !Reference::of("Belt").whole(COAT) && !Reference::of("coat/Belt").whole(COAT));
}

#[test]
fn the_most_particular_statement_about_a_piece_comes_first_and_a_part_with_no_key_has_no_qualified_one() {
    let said = Statements::of([("*", 1), ("coat/*", 2), ("Belt", 3), ("coat/Belt", 4), ("coat/top/Hem", 5)]);
    let found = |part: Option<&str>, piece: &str| said.for_piece(part, piece).map(|v| v.copied());
    assert_eq!(found(Some("coat"), "Belt"), [Some(4), Some(3), Some(2), Some(1)]);
    assert_eq!(found(Some("coat"), "Cuff"), [None, None, Some(2), Some(1)]);
    assert_eq!(found(Some("coat"), "top/Hem"), [Some(5), None, Some(2), Some(1)]);
    assert_eq!(found(None, "Belt"), [None, Some(3), None, Some(1)]);
    assert_eq!(found(Some("skirt"), "Belt"), [None, Some(3), None, Some(1)]);
}

#[test]
fn every_statement_is_listed_a_name_stated_twice_keeps_the_last_and_none_is_empty() {
    let said = Statements::of([("*", 1), ("coat/*", 2), ("coat/Belt", 4)]);
    let mut all: Vec<i32> = said.values().copied().collect();
    all.sort();
    assert_eq!((all, said.is_empty(), Statements::<i32>::of([]).is_empty()), (vec![1, 2, 4], false, true));
    assert_eq!(Statements::of([("Belt", 1), ("Belt", 2)]).for_piece(None, "Belt")[1], Some(&2));
}
