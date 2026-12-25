// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_condition::spell;
use stave_intent::Intent;

use super::*;
use crate::Given;

const SWITCHES: &str = "[option.hair]\nchoices = [\"Short\", \"Long\"]\n[option.hat]\n";

fn read(looks: &str) -> Controls {
    Controls::read(&Intent::read(&format!("{SWITCHES}{looks}")), &Given::default())
}

fn worn(wears: &[(&str, i32)]) -> Vec<(String, i32)> {
    wears.iter().map(|(variable, value)| (variable.to_string(), *value)).collect()
}

#[test]
fn a_look_of_no_steps_is_one_step_of_the_choices_beside_its_keys() {
    let read = read("[look.Summer]\nkey = \"F6\"\nhint = \"Light\"\nHair = \"Long\"\nhat = false\n");
    let summer = &read.looks[0];
    assert_eq!((summer.name.as_str(), summer.hint.one(), summer.binding.forward.len()), ("Summer", Some("Light"), 1));
    assert_eq!(summer.steps, [Step { wears: worn(&[("hair", 1), ("hat", 0)]), ..Step::default() }]);
    assert!(read.faults.is_empty());
}

#[test]
fn a_look_s_steps_wear_their_choices_or_the_first_piece_of_each_group() {
    let read = read("[look.Turn]\nwhen = \"hair is Long\"\nsteps = [{ hat = \"on\", when = \"hat\" }, [{ when = \"hat\", hair = 0 }, { hair = 1 }], [[{ hat = 0 }], [{ hair = 1 }]]]\n");
    let turn = &read.looks[0];
    let spelled = |when: &Option<Condition>| spell(when.as_ref().unwrap(), &read.words).unwrap();
    assert_eq!((spelled(&turn.when), spelled(&turn.steps[0].when)), (String::from("hair is Long"), String::from("hat")));
    assert_eq!(turn.steps[0].wears, worn(&[("hat", 1)]));
    assert_eq!(turn.steps[1].groups[0].iter().map(|piece| (piece.when.is_some(), piece.wears.clone())).collect::<Vec<_>>(), [(true, worn(&[("hair", 0)])), (false, worn(&[("hair", 1)]))]);
    assert_eq!(turn.steps[2].groups.len(), 2);
}

#[test]
fn a_look_wears_what_reads_and_tells_what_does_not() {
    let read = read("[look.Odd]\nhair = \"Blue\"\ncape = 1\nhat = 1\nsteps = 3\n");
    assert_eq!(read.looks[0].steps[0].wears, worn(&[("hat", 1)]));
    assert_eq!(read.faults.iter().map(|fault| fault.wrong.to_string()).collect::<Vec<_>>(), ["it is not a list", "hair has no choice called `Blue`", "no switch is called `cape`"]);
}

#[test]
fn a_look_s_steps_are_its_whole_answer_and_what_is_no_step_is_told() {
    let wrongs = |looks: &str| read(looks).faults.into_iter().map(|fault| fault.wrong).collect::<Vec<Wrong>>();
    assert_eq!(wrongs("[look.A]\nhat = 1\nsteps = [{ hair = 1 }]\n"), [Wrong::BesideSteps]);
    assert_eq!(wrongs("[look.A]\nsteps = [3, [4], [{ hat = 1 }, \"hat\"], [[5]]]\n"), [Wrong::NoStep, Wrong::NoStep, Wrong::NoStep, Wrong::NoStep]);
    assert_eq!(wrongs("[look.A]\nhat = 1\nsteps = []\nkey = []\n"), [Wrong::NoKey(String::from("[]"))]);
    let pictured = read("[look.A]\npicture = \"a.png\"\n[look.B]\npicture = \"\"\n");
    assert_eq!((pictured.looks[0].picture.as_deref(), pictured.looks[1].picture.as_deref()), (Some("a.png"), None));
}

#[test]
fn a_look_that_wears_a_switch_nothing_moves_says_so() {
    let read = read("[option.cape]\nchoices = [1, \"Long\"]\n[look.A]\nCape = 1\n");
    assert_eq!(read.faults.iter().map(|fault| fault.wrong.clone()).collect::<Vec<_>>(), [Wrong::Mixed, Wrong::Stuck(String::from("Cape"))]);
}
