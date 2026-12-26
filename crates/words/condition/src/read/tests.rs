// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{read, spell, Choices, Named, VARIABLES};

fn choices() -> Choices {
    let mut out = Choices::default();
    out.insert("hair", vec![("Suisui".into(), 0), ("Zankou".into(), 1)]);
    out.insert("hat", vec![("on".into(), 1), ("off".into(), 0)]);
    out.insert("color", vec![("Deep red".into(), 0), ("blue".into(), 1), ("black".into(), 2)]);
    out
}

fn refused(text: &str) -> String {
    let fault = read(text, &choices(), &Named::new()).unwrap_err();
    assert_eq!(crate::check(text, &choices(), &Named::new()).unwrap_err(), fault);
    fault.why
}

fn joined(count: usize, by: &str, one: impl Fn(usize) -> String) -> String {
    (0..count).map(one).collect::<Vec<_>>().join(by)
}

#[test]
fn a_mistake_is_refused_at_the_words_that_make_it() {
    for (text, at) in [
        ("hat and hair is Nobody", "Nobody"),
        ("cape or hat", "cape"),
        ("hair === 1", "="),
        ("hair is 'Suisui", "'Suisui"),
        ("hair in [Zankou)", ")"),
        ("hat hat", "hat"),
        ("(hat ]", "]"),
        ("hair is", ""),
        ("(hair is Zankou", ""),
        ("hair in [Zankou", ""),
    ] {
        let fault = read(text, &choices(), &Named::new()).unwrap_err();
        assert_eq!(crate::check(text, &choices(), &Named::new()).unwrap_err(), fault);
        assert_eq!((&text[fault.at.clone()], fault.at.end), (at, text.rfind(at).unwrap() + at.len()), "{text}: {fault}");
    }
}

#[test]
fn a_name_under_when_stands_for_its_condition_alone_and_is_a_variable_before_a_comparison() {
    let named = Named::from([(String::from("bare_legs"), read("hair is Zankou", &choices(), &Named::new()).unwrap())]);
    let said = |text: &str| spell(&read(text, &choices(), &named).unwrap(), &choices()).unwrap();
    assert_eq!(said("not bare_legs and hat"), "hair is Suisui and hat");
    assert_eq!(said("bare_legs is 1"), "bare_legs is 1");
}

#[test]
fn a_condition_reads_whatever_its_depth_its_lists_and_the_length_of_its_run() {
    let deep = format!("{}hat{}", "not (".repeat(20_001), ")".repeat(20_001));
    assert_eq!(spell(&read(&deep, &choices(), &Named::new()).unwrap(), &choices()).as_deref(), Some("not hat"));
    let lists = joined(13, " and ", |n| format!("v{n:02} in [0, 1]"));
    assert_eq!(spell(&read(&lists, &Choices::default(), &Named::new()).unwrap(), &Choices::default()), Some(lists));
    let run = joined(3_001, " or ", |n| format!("v is {n}"));
    assert_eq!(spell(&read(&run, &Choices::default(), &Named::new()).unwrap(), &Choices::default()).as_deref(), Some("v >= 0 and v < 3001"));
}

#[test]
fn the_largest_condition_that_reads_is_read_and_spelled_on_a_small_stack_and_a_larger_one_is_refused() {
    let all = |count: usize| joined(count, " and ", |n| format!("v{n:03} is 1"));
    let small = std::thread::Builder::new().stack_size(512 << 10);
    let text = all(VARIABLES);
    let spelled = small.spawn(move || spell(&read(&text, &Choices::default(), &Named::new()).unwrap(), &Choices::default()));
    assert_eq!(spelled.unwrap().join().unwrap(), Some(all(VARIABLES)));
    assert_eq!(refused(&all(VARIABLES + 1)), "the condition tests more than 128 variables");
}

#[test]
fn a_condition_that_would_grow_past_holding_or_past_writing_is_refused_however_short() {
    let apart = |count: usize| joined(count, " or ", |n| format!("a{n:02} is 1 and b{n:02} is 1"));
    assert!(read(&apart(8), &Choices::default(), &Named::new()).is_ok());
    assert_eq!(refused(&apart(40)), "the condition is too tangled to hold: split it, or put its terms in another order");
    let either = |count: usize| joined(count, " and ", |n| format!("(v{n:02}a is 1 or v{n:02}b is 1)"));
    assert!(read(&either(12), &Choices::default(), &Named::new()).is_ok());
    assert_eq!(refused(&either(13)), "the condition comes to more than 4096 alternatives");
    assert!(read(&format!("not ({})", either(13)), &Choices::default(), &Named::new()).is_ok());
    let both = joined(13, " or ", |n| format!("v{n:02}a is 1 and v{n:02}b is 1"));
    assert!(read(&both, &Choices::default(), &Named::new()).is_ok());
    assert_eq!(refused(&format!("not ({both})")), "the condition comes to more than 4096 alternatives");
    let bare = Named::from([(String::from("bare"), read(&either(12), &Choices::default(), &Named::new()).unwrap())]);
    let expanded = "bare and (x is 1 or y is 1)";
    let fault = read(expanded, &Choices::default(), &bare).unwrap_err();
    assert_eq!(crate::check(expanded, &Choices::default(), &bare).unwrap_err(), fault);
    assert!(read("bare and x is 1 and (x is 1 or y is 1)", &Choices::default(), &bare).is_ok());
}

#[test]
fn checking_matches_reading_at_the_boundary_for_short_expressions() {
    let choices = choices();
    let named = Named::new();
    for text in [
        "not (hat and never) or (hair is Zankou and color in ['Deep red', blue])",
        "hat or hat or hat or hat or hat", "Draw has mask and hat", "hat or (never and )",
        "not never and (hat or", "hair is not Zankou or unknown != 1", "hair not in [Missing]",
        "hat and not hat or hair is 1 or color == 2", "not hat and hair is 0 or hat and missing",
    ] {
        let expected = crate::read_doubted(text, &choices, &named).map(|(_, doubts)| doubts);
        assert_eq!(crate::check(text, &choices, &named), expected, "{text}");
    }
}

#[test]
fn changing_choices_replaces_the_cached_toggle_test() {
    let mut choices = choices();
    let named = Named::new();
    let original = choices.clone();
    let before = read("Hat", &choices, &named).unwrap();
    assert_eq!(read("hat", &choices, &named), Ok(before.clone()));
    assert!(choices.same_vocabulary(&original));
    choices.insert("hat", vec![("off".into(), 1), ("on".into(), 7)]);
    assert_ne!(read("hat", &choices, &named), Ok(before));
    assert_eq!(read("hat", &choices, &named), read("hat is 7", &choices, &named));
    choices.steps("length", [0, 1]);
    let mut source = Choices::default();
    source.insert("length", vec![("on".into(), 6), ("off".into(), 7)]);
    assert!(choices.replace_steps("length", &source));
    assert_eq!(read("length", &choices, &named), read("length is 6", &choices, &named));
    choices.insert("coat", vec![("on".into(), 9), ("off".into(), 0)]);
    assert_eq!(read("coat", &choices, &named), read("coat is 9", &choices, &named));
}

#[test]
fn replacing_steps_keeps_aliases_and_ranks_and_discards_obsolete_tests() {
    let mut words = choices();
    words.alias("Cap", "hat");
    let named = Named::new();
    let rank = words.rank("hat");
    let _ = read("Cap", &words, &named).unwrap();
    let _ = words.space();
    let mut source = Choices::default();
    source.insert("HAT", vec![("off".into(), 2), ("on".into(), 9)]);
    assert!(!words.replace_steps("missing", &source));
    source.steps("hair", []);
    assert!(!words.replace_steps("hair", &source));
    assert!(!source.replace_steps("hair", &words));
    assert!(words.replace_steps("Hat", &source));
    assert_eq!(words.rank("hat"), rank);
    assert_eq!(words.variable("Cap"), "hat");
    assert_eq!(words.values("hat").unwrap(), &[2, 9]);
    assert_eq!(read("Cap", &words, &named), read("hat is 9", &words, &named));
    let mut numbers = Choices::default();
    numbers.steps("hat", [3, 5]);
    assert!(words.replace_steps("hat", &numbers));
    assert_eq!(words.names("hat"), None);
    assert!(read("Cap", &words, &named).is_err());
    assert_eq!(words.values("hat").unwrap(), &[3, 5]);
}
