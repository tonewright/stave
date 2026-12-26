// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::{read, read_doubted, spell, Named};

fn form_value(id: u32) -> i32 {
    Look::Form(id).value()
}

fn called(id: u32, names: Vec<String>) -> FormNames {
    FormNames { id, names, formerly: Vec::new() }
}

fn hiyuki() -> Choices {
    let mut out = Choices::default();
    out.insert("face", vec![("calm".into(), 0), ("evil".into(), 3)]);
    out.figures(["Normal", "Ice", "Storm"]);
    out
}

fn holds(text: &str, figure: i32, face: i32) -> bool {
    let state = BTreeMap::from([(VARIABLE.to_string(), figure), (String::from("face"), face)]);
    read(text, &hiyuki(), &Named::new()).unwrap().holds(&state)
}

#[test]
fn figure_reads_as_the_figures_the_table_names_and_a_body_in_none_holds_only_what_every_figure_does() {
    assert_eq!((0..=3).map(|f| holds("Figure is Ice", f, 0)).collect::<Vec<_>>(), [false, false, true, false]);
    assert_eq!((0..=3).map(|f| holds("Figure is not Ice", f, 0)).collect::<Vec<_>>(), [false, true, false, true]);
    assert_eq!((0..=3).map(|f| holds("figure in [Ice, \"Storm\"]", f, 0)).collect::<Vec<_>>(), [false, false, true, true]);
    assert_eq!((0..=3).map(|f| holds("not (Figure is Ice and face is evil)", f, 3)).collect::<Vec<_>>(), [false, true, false, true]);
    assert!(holds("face is evil or Figure is Ice", 0, 3) && !holds("face is evil or Figure is Ice", 0, 0));
    assert!(holds("Figure is Ice or Figure is not Ice", 0, 0));
    assert!(!holds("Figure is Glacier", 2, 0) && holds("Figure is not Glacier", 0, 0));
}

#[test]
fn figure_is_written_as_the_figures_it_holds_in_never_as_those_it_does_not() {
    let said = |text: &str| spell(&read(text, &hiyuki(), &Named::new()).unwrap(), &hiyuki());
    assert_eq!(said("Figure is not Ice").as_deref(), Some("Figure in [Normal, Storm]"));
    assert_eq!(said("not Figure in [Normal, Ice]").as_deref(), Some("Figure is Storm"));
    assert_eq!(said("Figure is Ice and face is evil").as_deref(), Some("face is evil and Figure is Ice"));
    assert_eq!(said("Figure in [Normal, Ice, Storm]"), None);
    let back = said("Figure is not Ice").unwrap();
    assert_eq!(read(&back, &hiyuki(), &Named::new()), read("Figure is not Ice", &hiyuki(), &Named::new()));
}

#[test]
fn figure_is_compared_only_with_a_figure_s_name() {
    for text in ["Figure is 1", "Figure in [Ice, 2]", "Figure < 2", "Figure", "Figure == Ice", "Figure in Ice"] {
        assert!(read(text, &hiyuki(), &Named::new()).is_err(), "{text}");
    }
}

#[test]
fn a_figure_the_table_lacks_and_one_held_at_the_figures_it_is_not_are_doubted() {
    let doubted = |text: &str| {
        let doubts = read_doubted(text, &hiyuki(), &Named::new()).unwrap().1;
        assert_eq!(crate::check(text, &hiyuki(), &Named::new()), Ok(doubts.clone()));
        doubts
    };
    assert_eq!(doubted("Figure in [Glacier, Ice] or Figure is Glacier"), Doubts { unknown: vec![String::from("Glacier")], negated: false });
    assert!(doubted("not (Figure is Ice and face is evil)").negated);
    assert_eq!(doubted("fIgUrE is Glacier"), doubted("Figure is Glacier"));
    assert_eq!(doubted("face is evil"), Doubts::default());
    assert_eq!(doubted("Figure in [Normal, Storm] or face is evil"), Doubts::default());
    assert_eq!(doubted("Figure in [Normal, Ice, Storm]"), Doubts::default());
}

#[test]
fn a_shipped_form_reads_by_each_of_its_names_at_its_id_past_every_figure_and_one_not_shipped_holds_nowhere() {
    let mut choices = hiyuki();
    choices.forms([FormNames { formerly: vec![NameKey::of("Frost")], ..called(0x3a_7f12, vec![String::from("Liberation"), String::from("Form3a7f12")]) }]);
    let state = |figure: i32| BTreeMap::from([(VARIABLE.to_string(), figure), (String::from("face"), 0)]);
    let at = |text: &str, figure: i32| read(text, &choices, &Named::new()).unwrap().holds(&state(figure));
    let form = FORM_BASE + 0x3a_7f12;
    assert!(at("Figure is Liberation", form) && at("Figure is Form3a7f12", form) && !at("Figure is Liberation", 2));
    assert!(at("Figure is Frost", form) && !at("Figure is frost", form), "a name it was called by reads by its key, letter for letter");
    assert_eq!(spell(&read("Figure is Frost", &choices, &Named::new()).unwrap(), &choices).as_deref(), Some("Figure is Liberation"));
    assert!(at("Figure is Ice", 2) && !at("Figure is Ice", form), "a figure keeps its number");
    assert!(!at("Figure is Form000001", FORM_BASE + 1), "a form no release ships is no value");
    assert!(at("Figure in [Normal, Ice, Storm]", 0), "a body in no figure holds what every figure does, whatever its forms");
    let (_, doubts) = read_doubted("Figure is Form000001", &choices, &Named::new()).unwrap();
    assert_eq!(doubts.unknown, [String::from("Form000001")]);
}

#[test]
fn a_record_spells_and_reads_a_form_by_its_id_and_the_usual_look_by_its_word_with_no_table() {
    let bare = Choices::default();
    let at = |text: &str, figure: i32| read(text, &bare, &Named::new()).unwrap().holds(&BTreeMap::from([(VARIABLE.to_string(), figure)]));
    let spelled = |text: &str| spell(&read(text, &bare, &Named::new()).unwrap(), &bare).unwrap();
    assert_eq!(spelled("Figure is Form00001a"), "Figure is Form00001a");
    assert_eq!(spelled("Figure is not Form00001a"), "Figure is not Form00001a");
    assert_eq!(spelled("Figure in [Form00001a, Form00002b]"), "Figure in [Form00001a, Form00002b]");
    assert_eq!(spelled("Figure is Usual"), "Figure is Usual");
    assert_eq!(spelled("Figure is not Usual"), "Figure is not Usual");
    assert_eq!(spelled("Figure in [Usual, Form00001a]"), "Figure in [Usual, Form00001a]");
    assert_eq!([0, form_value(0x1a), form_value(0x2b)].map(|f| at("Figure is FORM1A", f)), [false, true, false]);
    assert_eq!([0, form_value(0x1a), form_value(0x2b)].map(|f| at("Figure is not Usual", f)), [false, true, true]);
    let mut told = Choices::default();
    told.forms([called(0x1a, vec![String::from("Ice")]), called(0x2b, Vec::new())]);
    assert_eq!(read("Figure is Form00001a", &bare, &Named::new()), read("Figure is Ice", &told, &Named::new()));
    assert_eq!(spell(&read("Figure is Ice", &told, &Named::new()).unwrap(), &bare).as_deref(), Some("Figure is Form00001a"));
    for text in ["Figure is Form", "Figure is Formzz", "Figure is Form+1", "Figure is Form1000000", "Figure is Ice"] {
        assert!(read(text, &bare, &Named::new()).is_ok_and(|c| c.is_never()), "{text}");
    }
}

#[test]
fn a_condition_is_given_back_the_forms_its_answer_left_to_them_as_it_holds_in_the_usual_look_and_no_other_form() {
    let state = |figure: i32, face: i32| BTreeMap::from([(VARIABLE.to_string(), figure), (String::from("face"), face)]);
    let evil = read("face is evil", &hiyuki(), &Named::new()).unwrap();
    let left = evil.and(&in_forms([7, 8]).not());
    let plain = formless(&left, [7]);
    assert_eq!([0, 2, form_value(7), form_value(8)].map(|f| plain.holds(&state(f, 3))), [true, true, true, false]);
    assert!(!plain.holds(&state(form_value(7), 0)));
    assert_eq!(formless(&in_forms([7]), std::iter::empty()), in_forms([7]));
}

#[test]
fn a_condition_is_a_form_s_only_where_it_holds_nowhere_in_the_usual_look() {
    let evil = read("face is evil", &hiyuki(), &Named::new()).unwrap();
    assert!(only_in_forms(&in_forms([7])));
    assert!(only_in_forms(&evil.and(&in_forms([7, 8]))));
    assert!(!only_in_forms(&in_forms([7]).not()));
    assert!(!only_in_forms(&evil));
    assert!(!only_in_forms(&in_forms([7]).or(&evil)));
}

#[test]
fn a_condition_is_at_forms_alone_where_it_holds_neither_in_the_usual_look_nor_at_a_figure() {
    let evil = read("face is evil", &hiyuki(), &Named::new()).unwrap();
    assert!(at_forms_alone(&evil.and(&in_forms([7, 8]))));
    assert!(!at_forms_alone(&in_forms([7]).or(&in_figures([2]))));
    assert!(!at_forms_alone(&in_figures([2])));
}

#[test]
fn a_condition_tells_figures_where_it_answers_at_one_of_the_table_s_otherwise_than_in_the_usual_look() {
    let evil = read("face is evil", &hiyuki(), &Named::new()).unwrap();
    let mut shared = Choices::default();
    shared.figures(["A", "B", "C"]);
    shared.forms([called(7, vec![String::from("B")])]);
    let none = Choices::default();
    assert!(tells_figures(&in_figures([2]), [1, 2, 3], &none));
    assert!(tells_figures(&evil.and(&in_figures([3]).not()), [1, 2, 3], &none));
    assert!(!tells_figures(&in_forms([7]), [1, 2, 3], &none));
    assert!(!tells_figures(&in_figures([2]).or(&in_forms([7])), [1, 2, 3], &shared), "the figure answers as the forms of its name do");
    assert!(tells_figures(&in_figures([1]).or(&in_forms([7])), [1, 2, 3], &shared), "a form of another name excuses no figure");
    assert!(!tells_figures(&evil, [1, 2, 3], &none));
    assert!(!tells_figures(&in_figures([2]), [], &none));
}

#[test]
fn of_an_object_with_forms_and_no_figures_the_usual_look_holds_only_what_names_it() {
    let mut choices = Choices::default();
    choices.forms([called(1, vec![String::from("DownNew1")]), called(2, vec![String::from("DownNew2")])]);
    let at = |text: &str, figure: i32| read(text, &choices, &Named::new()).unwrap().holds(&BTreeMap::from([(VARIABLE.to_string(), figure)]));
    assert_eq!([0, form_value(1), form_value(2)].map(|f| at("Figure in [DownNew1, DownNew2]", f)), [false, true, true]);
    assert_eq!([0, form_value(1), form_value(2)].map(|f| at("Figure is not DownNew1", f)), [true, false, true]);
}

#[test]
fn of_an_object_with_forms_and_no_figures_a_condition_is_written_as_it_holds_in_the_usual_look() {
    let mut choices = Choices::default();
    choices.forms([called(1, vec![String::from("DownNew1")]), called(2, vec![String::from("DownNew2")]), called(3, vec![String::from("Up")])]);
    let said = |text: &str| spell(&read(text, &choices, &Named::new()).unwrap(), &choices);
    assert_eq!(said("Figure in [DownNew1, DownNew2]").as_deref(), Some("Figure in [DownNew1, DownNew2]"));
    assert_eq!(said("Figure is not DownNew1").as_deref(), Some("Figure is not DownNew1"));
    assert_eq!(said("not Figure in [DownNew1, Up]").as_deref(), Some("Figure not in [DownNew1, Up]"));
    assert_eq!(said("Figure in [DownNew1, DownNew2, Up]").as_deref(), Some("Figure in [DownNew1, DownNew2, Up]"));
    assert_eq!(said("Figure is DownNew1 or Figure is not DownNew1"), None);
    for text in ["Figure in [DownNew1, DownNew2]", "Figure is not DownNew1", "not Figure in [DownNew1, Up]"] {
        assert_eq!(read(&said(text).unwrap(), &choices, &Named::new()), read(text, &choices, &Named::new()));
    }
}

#[test]
fn a_state_is_figured_where_figure_is_a_figure_or_a_form_and_not_where_it_is_the_usual_look_or_unset() {
    let at = |value| BTreeMap::from([(VARIABLE.to_string(), value)]);
    assert!(figured(&at(1)) && figured(&at(FORM_BASE + 7)));
    assert!(!figured(&at(UNTOLD)) && !figured(&BTreeMap::new()));
    assert!(formed(&at(FORM_BASE + 7)) && !formed(&at(1)) && !formed(&at(UNTOLD)));
}

fn looks() -> Choices {
    let mut choices = Choices::default();
    choices.forms([
        called(1, vec![String::from("DownNew1"), String::from("Liberation")]),
        called(2, vec![String::from("DownNew2"), String::from("Liberation")]),
        called(3, vec![String::from("Eyes")]),
    ]);
    choices
}

#[test]
fn a_name_two_forms_share_is_the_look_of_either_and_is_written_once_where_a_condition_holds_in_all_of_them() {
    let choices = looks();
    let at = |text: &str, figure: i32| read(text, &choices, &Named::new()).unwrap().holds(&BTreeMap::from([(VARIABLE.to_string(), figure)]));
    let forms = [0, form_value(1), form_value(2), form_value(3)];
    assert_eq!(forms.map(|f| at("Figure is Liberation", f)), [false, true, true, false]);
    assert_eq!(forms.map(|f| at("Figure is not Liberation", f)), [true, false, false, true]);
    assert_eq!(forms.map(|f| at("Figure in [Liberation, Eyes]", f)), [false, true, true, true]);
    let said = |text: &str| spell(&read(text, &choices, &Named::new()).unwrap(), &choices);
    assert_eq!(said("Figure is Liberation").as_deref(), Some("Figure is Liberation"));
    assert_eq!(said("Figure in [Liberation, Eyes]").as_deref(), Some("Figure in [Liberation, Eyes]"));
    assert_eq!(said("Figure is DownNew1").as_deref(), Some("Figure is DownNew1"));
    assert_eq!(said("Figure in [DownNew1, Eyes]").as_deref(), Some("Figure in [DownNew1, Eyes]"));
    assert_eq!(said("Figure is not Liberation").as_deref(), Some("Figure is not Liberation"));
}

#[test]
fn a_figure_and_the_forms_sharing_its_name_and_two_groups_are_each_written_by_their_names_wherever_they_lie() {
    let mut choices = Choices::default();
    choices.figures(["Menu", "Overworld", "Liberation"]);
    choices.forms([
        called(1, vec![String::from("A"), String::from("Wet")]),
        called(2, vec![String::from("B"), String::from("Wet")]),
        called(3, vec![String::from("C"), String::from("Wet"), String::from("Worn")]),
        called(4, vec![String::from("D"), String::from("Worn")]),
    ]);
    let said = |text: &str| spell(&read(text, &choices, &Named::new()).unwrap(), &choices).unwrap();
    assert_eq!(said("Figure in [Liberation, Wet]"), "Figure in [Liberation, Wet]");
    assert_eq!(said("Figure in [A, B, C]"), "Figure is Wet");
    assert_eq!(said("Figure in [Worn, A, B]"), "Figure in [Wet, D]");
    assert_eq!(said("Figure in [A, B]"), "Figure in [A, B]");
    let not_wet = read("Figure is not Wet", &choices, &Named::new()).unwrap();
    assert_eq!(read(&said("Figure is not Wet"), &choices, &Named::new()).unwrap(), not_wet);
}

#[test]
fn a_name_a_figure_and_a_form_share_holds_at_both_and_either_alone_is_written_by_it() {
    let mut choices = Choices::default();
    choices.figures(["Menu", "Liberation"]);
    choices.forms([called(1, vec![String::from("Liberation"), form_name(1)])]);
    let at = |text: &str, figure: i32| read(text, &choices, &Named::new()).unwrap().holds(&BTreeMap::from([(VARIABLE.to_string(), figure)]));
    assert_eq!([at("Figure is Liberation", 1), at("Figure is Liberation", 2), at("Figure is Liberation", form_value(1))], [false, true, true]);
    assert_eq!([at("Figure is not Liberation", 2), at("Figure is not Liberation", form_value(1))], [false, false]);
    assert_eq!([at("Figure is not Liberation", UNTOLD), at("Figure is Liberation", UNTOLD)], [true, false], "the usual look is not asked of a figure that is a form's name");
    let said = |c: Condition| spell(&c, &choices).unwrap();
    assert_eq!(said(in_figures([2])), "Figure is Liberation");
    assert_eq!(said(in_forms([1])), "Figure is Liberation");
    assert_eq!(said(in_figures([1])), "Figure is Menu");
}

#[test]
fn a_list_takes_a_shared_name_whole_and_leaves_it_out_where_it_names_another_form() {
    let mut choices = Choices::default();
    choices.figures(["Menu", "Liberation"]);
    choices.forms([called(1, vec![String::from("Liberation")]), called(2, vec![String::from("Other")])]);
    let said = |c: Condition| spell(&c, &choices).unwrap();
    assert_eq!(said(in_figures([1, 2])), "Figure in [Menu, Liberation]");
    assert_eq!(said(in_figures([1]).or(&in_forms([1]))), "Figure in [Menu, Liberation]");
    assert_eq!(said(in_figures([1, 2]).or(&in_forms([2]))), "Figure in [Menu, Other]");
    assert_eq!(said(in_figures([2]).or(&in_forms([2]))), "Figure is Other");
}

#[test]
fn a_place_is_widened_to_the_figure_a_form_s_name_reads_too_and_cut_from_it_where_the_form_is_left_out() {
    let mut choices = Choices::default();
    choices.figures(["Menu", "Liberation"]);
    choices.forms([called(1, vec![String::from("Liberation")]), called(2, vec![String::from("Other")])]);
    let at = |c: &Condition, figure: i32| c.holds(&BTreeMap::from([(VARIABLE.to_string(), figure)]));
    let form = by_whole_names(&in_forms([1]), &choices);
    assert_eq!([at(&form, 2), at(&form, form_value(1)), at(&form, 1)], [true, true, false]);
    let left = by_whole_names(&Condition::term(VARIABLE, Compare::Ne, form_value(1)), &choices);
    assert_eq!([at(&left, 2), at(&left, form_value(1)), at(&left, 1), at(&left, UNTOLD), at(&left, form_value(2))], [false, false, true, true, true]);
}

#[test]
fn a_record_says_of_a_figure_sharing_a_form_s_name_what_it_says_of_the_usual_look() {
    let mut choices = Choices::default();
    choices.figures(["Menu", "Liberation"]);
    choices.forms([called(1, vec![String::from("Liberation")])]);
    let at = |c: &Condition| c.holds(&BTreeMap::from([(VARIABLE.to_string(), 2)]));
    assert!(!at(&of_looks_alone(&in_figures([2]).or(&in_forms([1])), &choices)));
    assert!(at(&of_looks_alone(&in_figures([2]).or(&in_forms([1])).not(), &choices)));
}

#[test]
fn a_figure_a_form_s_name_reads_too_is_shown_as_the_form_and_any_other_as_itself() {
    let mut choices = Choices::default();
    choices.figures(["Menu", "Liberation"]);
    choices.forms([called(1, vec![String::from("Liberation")])]);
    let shown = |figure: i32| shown_as_its_form(&BTreeMap::from([(VARIABLE.to_string(), figure), (String::from("$other"), 2)]), &choices);
    assert_eq!(shown(2), BTreeMap::from([(VARIABLE.to_string(), form_value(1)), (String::from("$other"), 2)]));
    assert_eq!(shown(1)[VARIABLE], 1);
}

#[test]
fn every_set_of_looks_is_written_to_read_back_as_itself() {
    let choices = looks();
    let all = ["DownNew1", "DownNew2", "Eyes"];
    for mask in 1u32..8 {
        let held: Vec<&str> = all.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).map(|(_, n)| *n).collect();
        let text = format!("Figure in [{}]", held.join(", "));
        let was = read(&text, &choices, &Named::new()).unwrap();
        let said = spell(&was, &choices).unwrap();
        assert_eq!(read(&said, &choices, &Named::new()).unwrap(), was, "{text} written as {said}");
    }
}

#[test]
fn a_value_of_figure_is_the_usual_look_a_figure_or_a_form_and_the_figure_axis_holds_no_form() {
    let looks = [UNTOLD, 1, 7, FORM_BASE, form_value(0x1a)].map(Look::of);
    assert_eq!(looks, [Look::Usual, Look::Figure(1), Look::Figure(7), Look::Form(0), Look::Form(0x1a)]);
    assert!(looks.iter().all(|look| Look::of(look.value()) == *look));
    let at = |c: &Condition, value: i32| c.holds(&BTreeMap::from([(VARIABLE.to_string(), value)]));
    let (liberation, rest) = (in_figures([3]), outside_figures(&[1, 2, 3], &[3]));
    assert_eq!([UNTOLD, 1, 2, 3, form_value(5)].map(|v| (at(&liberation, v), at(&rest, v))), [(false, true), (false, true), (false, true), (true, false), (false, false)]);
}

#[test]
fn a_condition_at_any_figure_is_none_where_nothing_else_is_asked() {
    let any = |text: &str| in_any_figure(read(text, &hiyuki(), &Named::new()).unwrap());
    assert!(any("Figure is Ice").is_none() && any("Figure is Ice or Figure is not Ice").is_none());
    assert_eq!(any("Figure is Ice and face is evil"), any("face is evil"));
}
