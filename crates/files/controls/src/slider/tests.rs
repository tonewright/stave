// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_intent::Intent;

use super::*;
use crate::Given;

fn read(text: &str) -> Controls {
    Controls::read(&Intent::read(text), &Given::default())
}

fn pull(pieces: &[&str], side: Option<Side>, from_end: bool) -> Drive {
    Drive::Pull(Pull { pieces: pieces.iter().map(|piece| piece.to_string()).collect(), side, from_end })
}

#[test]
fn a_slider_reads_back_as_it_was_written() {
    let slider = Slider {
        table: None,
        variable: String::from("my size"),
        range: Some((-0.2, 1.0)),
        default: 0.5,
        stops: vec![0.0, 0.25],
        drives: vec![Drive::ShapeKey("Belly".into()), Drive::ShapeKey("Waist".into()), Drive::MeshScale, pull(&["Glove"], None, false), pull(&["Sock", "Trim"], Some(Side::Left), true)],
        key: key_chord::read("RIGHT"),
        back: key_chord::read("LEFT"),
        rate: Some(1.2),
        name: Wording::from(String::from("Size")),
        hint: Wording::default(),
    };
    let mut text = String::new();
    slider.write(&mut text);
    assert_eq!(
        text,
        "\n[slider.'my size']\nrange   = [-0.2, 1.0]\ndefault = 0.5\nstops   = [0.0, 0.25]\ndrives  = [{ shapekey = \"Belly\" }, { shapekey = \"Waist\" }, { mesh_scale = true }, { pull = \"Glove\" }, { pull = [\"Sock\", \"Trim\"], side = \"left\", from = \"end\" }]\nkey     = \"Right\"\nback    = \"Left\"\nrate    = 1.2\nname    = \"Size\"\n"
    );
    let back = read(&text);
    assert!(back.faults.is_empty(), "{:?}", back.faults);
    assert_eq!(Slider { table: None, ..back.sliders[0].clone() }, slider);
}

#[test]
fn a_slider_that_states_no_default_rests_where_it_changes_nothing() {
    let rests = |rest: &str| read(&format!("[slider.a]\n{rest}\n")).sliders[0].default;
    assert_eq!([rests("drives = [{ mesh_scale = true }]"), rests("drives = [{ shapekey = \"B\" }, { mesh_scale = true }]"), rests("drives = [{ shapekey = \"B\" }]"), rests("default = 2")], [1.0, 1.0, 0.0, 2.0]);
}

#[test]
fn what_a_slider_cannot_take_is_told_and_moves_nothing() {
    let wrong = |rest: &str| {
        let read = read(&format!("[slider.a]\n{rest}\n"));
        let slider = Slider { table: None, variable: String::new(), ..read.sliders[0].clone() };
        assert_eq!(slider, Slider { key: slider.key, ..Slider::default() }, "{rest}");
        read.faults.iter().map(|fault| fault.wrong.clone()).collect::<Vec<Wrong>>()
    };
    assert_eq!(wrong("range = [0, 1, 2]"), [Wrong::NoRange]);
    assert_eq!(wrong("range = [0, inf]"), [Wrong::NoRange]);
    assert_eq!(wrong("range = 3"), [Wrong::NoRange]);
    assert_eq!(wrong("rate = nan\nstops = [inf]"), [Wrong::NotNumber, Wrong::NotNumber]);
    assert_eq!(read("[slider.a]\nstops = [0, \"half\", 1]\n").sliders[0].stops, [0.0, 1.0]);
    assert_eq!(wrong("drives = [{ pull = [\"Sock\", 3] }]"), [Wrong::NotText]);
    assert_eq!(wrong("default = \"big\""), [Wrong::NotNumber]);
    assert_eq!(wrong("key = [\"F6\", \"F7\"]"), [Wrong::SecondKey]);
    assert_eq!(wrong("drives = [{ pull = [] }, { mesh_scale = false }, 3]"), [Wrong::NoDrive, Wrong::NoDrive, Wrong::NoDrive]);
    assert_eq!(wrong("drives = [{ pull = \"Sock\", side = \"up\" }]"), [Wrong::NotAmong { said: String::from("up"), words: SIDES }]);
    assert_eq!(wrong("drives = [{ pull = \"Sock\", from = \"wrist\" }]"), [Wrong::NotAmong { said: String::from("wrist"), words: ENDS }]);
}

#[test]
fn a_slider_drives_each_thing_once_in_one_order_and_reads_no_key_beside_it() {
    let text = "[slider.\"@a\"]\n[slider.b]\ndrives = [{ mesh_scale = true, pull = \"Sock\" }, { shapekey = \"B\", side = \"left\" }, { mesh_scale = true }]\n";
    let read = read(text);
    assert_eq!(read.sliders.len(), 1);
    assert_eq!(read.sliders[0].drives, [Drive::ShapeKey("B".into()), Drive::MeshScale]);
    let intent = Intent::read(text);
    let first = intent.tree.path(intent.tree.root(), &["slider", "b", "drives"]).and_then(|all| intent.tree.children(all).next());
    assert_eq!(first.and_then(|at| Drive::read(&intent, at)), Some(Drive::MeshScale));
    assert_eq!(read.faults.iter().map(|fault| fault.wrong.clone()).collect::<Vec<_>>(), [Wrong::OwnName(String::from("@a")), Wrong::Unread, Wrong::Unread]);
}
