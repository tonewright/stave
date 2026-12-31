// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{ChoiceKeys, Error, File, Kind, StateEdit::*, Taken};

#[test]
fn editable_keys_must_be_unambiguous_in_both_tables() {
    for bad in ["[chosen]\nx=1\nX=2", "[chosen]\nx='a'", "[at]\nx=0\nX=1", "[at]\nx=-1", "[Chosen]\nx=1"] {
        let file = File::read(Kind::State, bad).unwrap();
        assert!(file.state().is_ok());
        assert!(matches!(file.editable_state(["X"]), Err(Error::Field(_))));
    }
    let text = "[chosen]\nX=1 # keep\nother='text'\n[at]\nOther=3\n[extra]\ny=true";
    let file = File::read(Kind::State, text).unwrap();
    assert!(matches!(file.editable_state(["X", "x"]), Err(Error::Conflict(_))));
    assert_eq!(file.editable_state(["x"]).unwrap().chosen["x"], 1.);
    assert_eq!(file.edit_state(&[Switch("x", 2)]).unwrap(), text.replace("X=1", "X=2"));
}

#[test]
fn legacy_edits_use_original_offsets_and_leave_opaque_sections_in_place() {
    let source = "; note\r\n[*]\r\n\\x\\v=1\r\n['Chosen']\r\n'a;#'=2 # keep\r\n[AT]\r\nx=1\r\n[*]\r\nz=9\r\n[extra]\r\ns=';'";
    assert!(File::read(Kind::State, source).is_err());
    let f = File::read_legacy_state(source).unwrap();
    let t = f.tree();
    let id = t.get(t.get(t.root(), "Chosen").unwrap(), "a;#").unwrap();
    assert_eq!(t.span(id).of(source), "2");
    assert_eq!(f.state().unwrap().at["x"], 1);
    assert_eq!(f.edit_state(&[]).unwrap(), source);
    let out = f.edit_state(&[Switch("A;#", 3), ClearPositions]).unwrap();
    assert_eq!(out, source.replace("=2", "=3").replace("[AT]\r\nx=1\r\n", ""));
    let added = f.edit_state(&[Switch("new", 1)]).unwrap();
    assert_eq!(added, source.replace("[AT]", "new = 1\r\n[AT]"));
}

#[test]
fn a_batch_can_cross_a_wildcard_without_moving_or_rewriting_its_entries() {
    let source = "[Chosen]\n\"\\\\path\\\\x\"=0\n[*]\n\\a\\b=4\n\n[At]\n; old position\ny=0x10\n";
    let f = File::read_legacy_state(source).unwrap();
    let name = r"\path\x";
    let out = f.edit_state(&[Switch(name, 2), Position(name, Some(3))]).unwrap();
    assert!(out.starts_with(&source.replacen("=0", "=2", 1)));
    let updated = File::read_legacy_state(&out).unwrap().state().unwrap();
    assert_eq!(updated.chosen[name], 2.0);
    assert_eq!((updated.at[name], updated.at["y"]), (3, 16));
}

#[test]
fn wildcard_sections_cannot_hide_active_tables_or_lose_their_trailing_space() {
    for s in ["[*]\nx=[", "[*]\nx={\n[chosen]\na=1", "[chosen.a.b]\n[chosen]\na.x=1"] {
        assert!(File::read_legacy_state(s).is_err());
    }
    let old = "[*]\r\nlabel='hat [2]'\r\nnames=[1,2]\r\nopaque prose\r\n\\old\\choice=3\r\n# keep\r\n\r\n";
    let text = format!("{old}[AT]\r\nx=0");
    let file = File::read_legacy_state(&text).unwrap();
    assert_eq!(file.edit_state(&[ClearPositions]).unwrap(), old);
}

#[test]
fn compatibility_is_limited_to_known_trivia_and_unambiguous_sections() {
    for s in ["version=999", "chosen.x=1", "[at.x]", "shape={}", "[chosen]\na.x=1",
        "[chosen]\n[Chosen]", "[[At]]", "[*]\nx=1\n[chosen]\nbad", "[?]", "[[*]]", "x=1 ; comment"] {
        assert!(File::read_legacy_state(s).is_err(), "{s}");
    }
}

#[test]
fn all_spellings_is_explicit_and_checks_every_target() {
    let f = File::read_legacy_state("[CHOSEN]\na=1\nA=2 # keep\n[At]\nA=2\na=3").unwrap();
    let edit = |changes: &[_]| f.edit_state_with(changes, ChoiceKeys::All);
    assert!(f.edit_state(&[Switch("a", 3)]).is_err());
    assert_eq!(edit(&[Switch("a", 3)]).unwrap(), "[CHOSEN]\na=3\nA=3 # keep\n[At]\nA=2\na=3");
    assert!(edit(&[Switch("a", 3), Switch("A", 4)]).is_err());
    assert!(edit(&[Position("a", Some(0))]).is_err());
    for text in ["[chosen]\na='x'\nA=1", "[chosen]\na=1\nA=false"] {
        assert!(File::read_legacy_state(text).unwrap().edit_state_with(&[Switch("a", 2)], ChoiceKeys::All).is_err());
    }
}

#[test]
fn shape_removal_is_distinct_from_writing_zero() {
    let f = File::read_legacy_state("[Shape]\nSize=3 # keep\nb=2\n").unwrap();
    assert_eq!(f.edit_state(&[Shape("size", Some(0.0)), Shape("b", None)]).unwrap(), "[Shape]\nSize=0.0 # keep\n");
    assert!(f.edit_state(&[Shape("size", Some(f64::NAN))]).is_err());
    assert!(f.edit_state(&[Shape("b", None), Shape("B", Some(2.0))]).is_err());
}

#[test]
fn rename_checks_both_tables_and_replaces_only_where_the_source_exists() {
    let text = "[Chosen]\nX=1 # keep\ny=2\n[at]\ny=3";
    let f = File::read_legacy_state(text).unwrap();
    assert!(f.rename_state("x", "Y", Taken::Refuse).is_err());
    assert_eq!(f.rename_state("x", "Y", Taken::Replace).unwrap(), "[Chosen]\nY=1 # keep\n[at]\ny=3");
    assert_eq!(f.rename_state("x", "x", Taken::Refuse).unwrap(), text.replace("X=", "x="));
    assert_eq!(f.rename_state("z", "x", Taken::Replace).unwrap(), text);
    let f = File::read_legacy_state("[chosen]\nX=1\n[At]\nx=0").unwrap();
    assert_eq!(f.rename_state("x", "a.b", Taken::Refuse).unwrap(), "[chosen]\n\"a.b\"=1\n[At]\n\"a.b\"=0");
    for s in ["[at]\nx=-1", "[at]\nx=1\ny=1.5", "[chosen]\nx=1\nX=2", "[chosen]\nx=1\ny=false"] {
        let f = File::read_legacy_state(s).unwrap();
        assert!(matches!(f.rename_state("x", "y", Taken::Replace), Err(Error::Field(_))));
    }
}
