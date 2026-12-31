// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_condition::figure::FormNames;
use stave_condition::spell;
use stave_doc::{Document, Tree};
use stave_intent::Intent;

use crate::{Controls, Given, Kind, Rider, Wrong};

fn read(text: &str) -> Controls {
    Controls::read(&Intent::read(text), &Given::default())
}

#[test]
fn shared_links_have_one_default_and_repeated_choices_need_a_position() {
    use stave_records::{File, Kind};
    let file = File::read(Kind::State, "[chosen]\nb=1").unwrap();
    let mut controls = read("[option.a]\nalso=[{variable='B', values=[0,1], default=1}]\n[option.b]");
    assert_eq!(controls.editable_state(&file).unwrap().switches["b"], 1);
    controls.switches[0].also[0].values[1] = 2;
    assert_eq!(controls.editable_state(&file), Err(crate::ReadError::Controls));
    controls.switches[0].also[0].values[1] = 1;
    controls.switches[0].also[0].default = 2;
    assert!(controls.editable_state(&file).is_err());
    let switch = &mut controls.switches[0];
    switch.choices[1].value = switch.choices[0].value;
    assert_eq!(switch.selection(Some(switch.choices[0].value)).err(), Some(crate::SelectionError::Ambiguous));
}

#[test]
fn a_longer_link_holds_the_last_choice_for_more_than_one_position() {
    let controls = read("[option.Hat]\nchoices=[3,6]\nalso=[{variable='B', values=[5,7,9], default=2}]");
    let hat = &controls.switches[0];
    assert_eq!(hat.selection(Some(3)).unwrap().last().unwrap().1, 5);
    assert_eq!(hat.selection(Some(6)).err(), Some(crate::SelectionError::Ambiguous));
    assert_eq!(hat.selection(None).unwrap().last().unwrap().1, 2);
}

#[test]
fn choices_repeat_the_last_linked_value_but_reset_each_default() {
    use stave_records::{File, Kind};
    let controls = read("[option.Hat]\nchoices=[3,6,9]\nalso=[{variable='B', values=[5,7], default=2}]");
    let file = File::read(Kind::State, "[chosen]\nhat=6\nB=5").unwrap();
    let mut state = controls.editable_state(&file).unwrap();
    assert_eq!(state.switches["b"], 5);
    let hat = &controls.switches[0];
    assert_eq!(hat.selection(Some(1)).err(), Some(crate::SelectionError::Unknown));
    state.switches.extend(hat.selection(Some(9)).unwrap());
    assert_eq!((state.switches["hat"], state.switches["b"]), (9, 7));
    state.switches.extend(hat.selection(None).unwrap());
    assert_eq!((state.switches["hat"], state.switches["b"]), (hat.default, 2));
    for bad in ["hat=1", "hat=3.5", "B=7.5", "B=2147483648", "b=2\nB=3"] {
        let text = format!("[chosen]\n{bad}");
        assert!(controls.editable_state(&File::read(Kind::State, &text).unwrap()).is_err());
    }
}

fn exported(text: &str, export: &str) -> Controls {
    let export = Document::parse(export);
    Controls::read(&Intent::read(text), &Given::default().exported(&Tree::of(&export)))
}

fn values(controls: &Controls) -> Vec<(&str, i32)> {
    controls.switches[0].choices.iter().map(|choice| (choice.spelled.as_str(), choice.value)).collect()
}

fn wrongs(controls: &Controls) -> Vec<&Wrong> {
    controls.faults.iter().map(|fault| &fault.wrong).collect()
}

#[test]
fn a_choice_stands_for_its_export_s_value_else_its_number_else_its_place() {
    assert_eq!(values(&read("[option.hair]\nchoices = [\"Short\", \"Long\"]\n")), [("Short", 0), ("Long", 1)]);
    assert_eq!(values(&read("[option.hair]\nchoices = [2, \"0\"]\n")), [("2", 2), ("0", 0)]);
    assert_eq!(values(&read("[option.hair]\nchoices = [0x10, 1_000]\n")), [("16", 16), ("1000", 1000)]);
    assert_eq!(values(&read("[option.hat]\n")), [("on", 1), ("off", 0)]);
    assert_eq!(values(&read("[option.hat]\nchoices = [\"on\", \"off\"]\n")), [("on", 1), ("off", 0)]);
    assert_eq!(values(&exported("[option.hair]\nchoices = [\"Short\"]\n", "[option.hair]\nvalues = {}\n")), [("Short", 0)]);
    assert_eq!(values(&read("[option.hat]\nchoices = [\"off\", \"on\"]\n")), [("off", 0), ("on", 1)]);
    let named = exported("[option.hair]\nchoices = [\"Short\", \"Long\"]\n", "[option.Hair]\nvariable = \"$swap\"\nvalues = { Long = 7, Short = 3 }\n");
    assert_eq!((values(&named), named.switches[0].variable.as_str()), (vec![("Short", 3), ("Long", 7)], "$swap"));
    let flipped = exported("[option.hat]\n", "[option.hat]\nvalues = { off = 1, on = 0 }\n");
    assert_eq!((values(&flipped), flipped.switches[0].on, flipped.switches[0].default), (vec![("off", 1), ("on", 0)], Some(0), 0));
}

#[test]
fn a_switch_whose_choices_stand_for_nothing_is_told_once_and_stands_at_its_default_for_every_condition() {
    let mixed = read("[option.hair]\nchoices = [0, \"Long\", 1]\ndefault = \"Long\"\nkey = \"F6\"\nnames = 3\nalso = [{ variable = \"b\", values = [5, 6] }]\n[option.hat]\nwhen = \"hair is Long or b is 6\"\n[option.wig]\nchoices = []\n");
    assert_eq!((mixed.switches.len(), wrongs(&mixed)), (1, vec![&Wrong::Mixed, &Wrong::NoChoices]));
    let [hair, _] = mixed.stuck.as_slice() else { panic!("{:?}", mixed.stuck) };
    assert_eq!((hair.values().collect::<Vec<_>>(), hair.default), (vec![0, 2, 1], 2));
    let when = mixed.switches[0].when.as_ref().unwrap();
    assert!(when.holds(&[(String::from("hair"), 2)].into()) && !when.holds(&[(String::from("hair"), 1)].into()));
    assert_eq!(wrongs(&read("[option.hair]\nchoices = []\n")), [&Wrong::NoChoices]);
    assert_eq!(wrongs(&read("[option.\"@opacity\"]\n")), [&Wrong::OwnName(String::from("@opacity"))]);
    let lacking = exported("[option.hair]\nchoices = [\"Short\", \"Long\"]\n", "[option.hair]\nvalues = { Short = 3 }\n");
    assert_eq!(wrongs(&lacking), [&Wrong::Unexported(String::from("Long"))]);
    assert_eq!((lacking.stuck[0].default, lacking.stuck[0].choice("Long").map(|one| one.value)), (3, Some(0)));
    assert_eq!(wrongs(&exported("[option.hat]\n", "[option.hat]\nvalues = { up = 1 }\n")), [&Wrong::NotOnOff(String::from("`up`"))]);
    let unlisted = read("[option.hair]\nchoices = \"Short\"\n");
    assert_eq!((wrongs(&unlisted), unlisted.stuck[0].choice("Short").map(|one| one.value)), (vec![&Wrong::NotList], Some(0)));
    assert_eq!(wrongs(&read("[option.hair]\nchoices = [\"Short\", true]\n")), [&Wrong::NoName]);
}

#[test]
fn a_switch_rests_at_its_default_whether_or_not_a_press_reaches_it() {
    let rests = |said: &str| read(&format!("[option.hat]\ndefault = {said}\n"));
    assert_eq!(["\"off\"", "false", "1", "5"].map(|said| rests(said).switches[0].default), [0, 0, 1, 5]);
    let lost = rests("\"away\"");
    assert_eq!((lost.switches[0].default, wrongs(&lost)), (1, vec![&Wrong::NoChoice { switch: String::from("hat"), said: String::from("away") }]));
    assert_eq!(read("[option.hair]\nchoices = [4, 2]\n").switches[0].default, 4);
}

#[test]
fn what_moves_a_switch_is_its_kind_or_whether_a_key_does() {
    let kind = |rest: &str| read(&format!("[option.hat]\n{rest}\n")).switches[0].kind;
    assert_eq!([kind("key = \"F6\""), kind(""), kind("back = \"F6\""), kind("kind = \"detected\"\nkey = \"F6\"")], [Kind::Cycle, Kind::Menu, Kind::Menu, Kind::Detected]);
    assert_eq!(wrongs(&read("[option.hat]\nkind = \"slide\"\n"))[0].to_string(), "`slide` is none of `cycle`, `toggle`, `menu`, `detected`");
}

#[test]
fn a_key_list_keeps_display_keys_distinct_from_loader_aliases() {
    let controls = read("[option.hat]\nkey = ['-', 'Subtract', 'CTRL VK_F6']\n");
    assert!(controls.faults.is_empty());
    let keys = &controls.switches[0].binding.forward;
    assert_eq!(keys.iter().map(key_chord::printed).collect::<Vec<_>>(), ["-", "Subtract", "Ctrl+F6"]);
}

#[test]
fn a_switch_s_keys_steps_and_riders_are_read_and_what_is_none_is_told() {
    let read = read("[option.hat]\nkey = [\"Ctrl+F6\", \"Banana\", 3]\nback = \"up\"\nwrap = false\nsmart = 1\ndrawn = [\"Cape\"]\nalso = [{ variable = \"$b\", values = [1, 2], default = 2 }, { variable = \"$c\" }]\nfollows = [\"Other\"]\ndoes = [\"hides\", \"sings\"]\n");
    let hat = &read.switches[0];
    assert_eq!(key_chord::printed(&hat.binding.forward[0]), "Ctrl+F6");
    assert_eq!((hat.binding.wrap, hat.binding.smart, &hat.binding.drawn, &hat.follows, &hat.does), (false, true, &vec![String::from("Cape")], &vec![String::from("Other")], &vec![String::from("hides")]));
    assert_eq!(hat.also, [Rider { variable: String::from("$b"), values: vec![1, 2], default: 2 }, Rider { variable: String::from("$c"), values: vec![0], default: 0 }]);
    assert_eq!(wrongs(&read), [&Wrong::NoKey(String::from("Banana")), &Wrong::NoKey(String::from("3")), &Wrong::NotBoolean, &Wrong::Lacks("values"), &Wrong::NotAmong { said: String::from("sings"), words: &["drives", "hides"] }]);
}

#[test]
fn a_choice_is_named_and_pictured_by_its_spelling_or_its_number() {
    let read = read("[option.hat]\nnames = { on = \"Worn\", 0 = { en = \"Off\", de = \"Ab\" }, up = \"Up\" }\n[option.hat.on]\npicture = \"hat.png\"\nhint = \"Mind the wind\"\n[option.hat.up]\nhint = \"No\"\n");
    let said: Vec<(Option<String>, Option<&str>)> = read.switches[0].choices.iter().map(|choice| (choice.name.spelled(), choice.picture.as_deref())).collect();
    assert_eq!(said, [(Some(String::from("\"Worn\"")), Some("hat.png")), (Some(String::from("{ en = \"Off\", de = \"Ab\" }")), None)]);
    assert_eq!(read.switches[0].choices[0].hint.one(), Some("Mind the wind"));
    assert_eq!(read.faults.len(), 2);
}

#[test]
fn a_switch_s_when_reads_every_switch_and_name_wherever_they_stand() {
    let read = read("[option.hair]\nwhen = \"bare and tie is Long\"\n[option.tie]\nchoices = [\"Short\", \"Long\"]\nalso = [{ variable = \"$b\", values = [3] }]\n[option.hat]\nwhen = \"tie in [Short, Long]\"\n[when]\nbare = \"not hat\"\nlost = \"nothing\"\n");
    assert_eq!(spell(read.switches[0].when.as_ref().unwrap(), &read.words).as_deref(), Some("tie is Long and not hat"));
    assert!(read.words.space().always(read.switches[2].when.as_ref().unwrap().meaning()));
    assert!(self::read("[option.hat]\nwhen = \"hat or not hat\"\n").switches[0].when.is_none());
    assert_eq!((read.words.values("$B"), read.named.len()), (Some(&[3][..]), 1));
    assert_eq!(wrongs(&read)[0].to_string(), "`nothing` is neither a name under [when] nor an option with a choice named `on`");
    let drawn = self::read("[option.hair]\nwhen = \"Draw has star\"\n");
    assert_eq!((drawn.switches[0].when.is_none(), wrongs(&drawn)), (true, vec![&Wrong::TestsDraw]));
}

#[test]
fn a_named_choice_is_named_by_its_spelling_alone_and_its_table_by_its_number_too() {
    let read = read("[option.hair]\nchoices = [\"Short\", \"Long\"]\nnames = { 0 = \"Zero\", Short = \"S\" }\n[option.hair.1]\nhint = \"One\"\n[option.hair.Long]\nhint = \"Two\"\npicture = \"\"\n[option.hair.Short]\npicture = \"a.png\"\n[option.hair.0]\npicture = \"b.png\"\n");
    let choices = &read.switches[0].choices;
    assert_eq!(choices[0].picture.as_deref(), Some("a.png"));
    assert_eq!((choices[0].name.one(), choices[1].name.one(), choices[1].hint.one(), &choices[1].picture), (Some("S"), None, Some("One"), &None));
    assert_eq!(wrongs(&read), [&Wrong::NoChoice { switch: String::from("hair"), said: String::from("0") }]);
}

#[test]
fn a_name_that_is_no_text_or_no_table_is_told_where_it_stands() {
    let read = read("[option.hat]\nname = { en = 3, de = \"Hut\" }\nnames = \"Worn\"\n");
    assert_eq!((read.switches[0].name.spelled().as_deref(), wrongs(&read)), (Some("{ de = \"Hut\" }"), vec![&Wrong::NotText, &Wrong::NotTable]));
}

#[test]
fn a_rider_steps_with_its_switch_and_one_with_a_place_missing_stays_at_its_default() {
    let read = read("[option.hair]\nchoices = [0, 1, 2]\nalso = [{ variable = \"b\", values = [5, 6] }, { variable = \"@c\", values = [1] }, { variable = \"d\", values = [1, \"a\"], default = 4 }, { variable = \"e\", values = [1], defualt = 3 }, 4]\n");
    let hair = &read.switches[0];
    let values: Vec<i32> = hair.values().collect();
    let stepped = hair.stepped(&values);
    assert_eq!((stepped.variable, stepped.values, stepped.also), ("hair", &[0, 1, 2][..], vec![("b", &[5, 6][..]), ("d", &[4][..]), ("e", &[1][..])]));
    assert_eq!(read.words.values("hair"), Some(&[0, 1, 2][..]));
    assert_eq!(wrongs(&read), [&Wrong::OwnName(String::from("@c")), &Wrong::NotNumber, &Wrong::Unread, &Wrong::NotTable]);
}

#[test]
fn a_condition_names_a_switch_by_its_key_and_a_figure_the_caller_gives() {
    let text = "[option.hat]\nwhen = \"hair is Long and Figure is Ice\"\n[option.hair]\nchoices = [\"Short\", \"Long\"]\nwhen = \"Figure is Nonsense\"\n[option.Figure]\nwhen = \"Figure is not Ice\"\n[option.wet]\nwhen = \"Figure is Wet\"\n";
    let form = FormNames { id: 7, names: vec![String::from("Wet")], formerly: Vec::new() };
    let export = Document::parse("[option.HAIR]\nvariable = \"$swap\"\n");
    let given = Given::default().figured(vec![String::from("Ice"), String::from("Storm")], vec![form]).exported(&Tree::of(&export));
    let read = Controls::read(&Intent::read(text), &given);
    let hat = read.switches[0].when.as_ref().unwrap();
    assert_eq!((hat.variables(), spell(hat, &read.words).as_deref()), (vec!["$swap", "@figure"], Some("hair is Long and Figure is Ice")));
    assert_eq!(wrongs(&read), [&Wrong::Figure, &Wrong::NoFigure(String::from("Nonsense")), &Wrong::NegatedFigure]);
    let unknown = |given: Given| Controls::read(&Intent::read("[option.hat]\nwhen = \"Figure is Ice\"\n"), &given).faults.len();
    assert_eq!((unknown(Given::default()), unknown(Given::default().figured(Vec::new(), Vec::new()))), (0, 1));
}

#[test]
fn a_name_under_when_may_test_the_draw_for_a_layer_and_reads_no_other_name() {
    let read = read("[option.hat]\nwhen = \"glow\"\n[when]\nglow = \"Draw has glowmask\"\nboth = \"glow and hat\"\n");
    assert!(read.named.contains_key("glow") && !read.named.contains_key("both") && read.switches[0].when.is_none());
    assert!(matches!(wrongs(&read)[..], [Wrong::Condition(_), Wrong::TestsDraw]));
}
