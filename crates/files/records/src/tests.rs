// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{Error, File, Kind, Keeps};

#[test]
fn the_version_is_checked_before_and_after_a_batch() {
    for kind in [Kind::State, Kind::Profile, Kind::Import, Kind::Export] {
        let (key, versions) = kind.versions();
        let source = format!("{key} = {}\n", versions.version() + 1);
        assert!(matches!(File::read(kind, &source), Err(Error::Version(_))));
        let source = format!("{}derive = 1\n", kind.header());
        let file = File::from_parsed(kind, stave_doc::Parsed::read(&source)).unwrap();
        assert_eq!(file.version(), versions.version());
        assert_eq!(file.edit(|_| {}).unwrap(), source);
        assert!(file.edit(|e| { e.set(file.tree().root(), &[key], "100"); }).is_err());
    }
    let import = File::read(Kind::Import, "version=23\nderive=7\n").unwrap();
    let root = import.tree().root();
    assert_eq!(import.edit(|e| { e.set(root, &["version"], "24"); }), Err(Error::ChangedVersion));
    assert!(matches!(import.edit(|e| e.remove(import.tree().get(root, "derive").unwrap())), Err(Error::Field(_))));
    assert!(matches!(File::read(Kind::Import, "version=24"), Err(Error::Field(_))));
    assert!(File::read(Kind::Profile, "[drawn]\nselected=[{id='a'},").is_err());
}

#[test]
fn chosen_values_keep_precision_and_clear_the_previous_position() {
    let s = "[chosen]\r\nHat=0 # keep\r\n[at]\r\nhat=2\r\n[shape]\r\nX=0.25\r\n";
    let out = File::read(Kind::State, s).unwrap().choose("HAT", 0.125, None).unwrap();
    assert_eq!(out, s.replace("Hat=0", "Hat=0.125").replace("hat=2\r\n", ""));
    let st = File::read(Kind::State, &out).unwrap().state().unwrap();
    assert_eq!(st.chosen["hat"], 0.125);
    assert_eq!(st.shape, [("X".into(), 0.25)]);
    assert!(st.at.is_empty());
    for text in ["[chosen.Hat]\nextra=1", "[at.Hat]\nextra=1", "[chosen]\nhat=[1]"] {
        assert!(File::read(Kind::State, text).unwrap().choose("hat", 1.0, None).is_err());
    }
}

#[test]
fn selections_keep_the_first_mod_and_its_look() {
    let s = "serial='8'\nhide=[' A ','A']\nface_wheel=['Smile']\n[drawn]\nselected=[{id='m',pieces=['p','p']},{id='m'}]\n\
             [preset.Sky]\nslot=8\nselected=[{id='m',look='Day',state={x=1}}]\n[[group]]\nmods=[{id='m',rests=true}]\n\
             [mix.A]\ngame=[[0,42]]\n";
    let p = File::read(Kind::Profile, s).unwrap().profile().unwrap();
    assert_eq!(p.serial, 8);
    assert_eq!(p.drawn.len(), 1);
    assert_eq!(p.drawn[0].pieces.as_ref().unwrap(), &["p"]);
    assert_eq!(p.presets[0].selected[0].keeps, Keeps::Look("Day".into()));
    assert_eq!(p.presets[0].slot, Some(8));
    assert!(p.groups[0].rests.contains("m"));
    assert_eq!(p.mixes[0].game, [[0, 42]]);
    assert_eq!(p.slots.unwrap()[0], "Smile");
    assert_eq!(p.hidden.len(), 1);
}

#[test]
fn older_imports_keep_their_evidence_when_a_conflict_changes() {
    let s = "version=10\nderive=7\n[picks]\nslots=[{mesh='a',place='b',replaces=[1,2]}]\n\
             [[conflict]]\nat='k'\nkind='word'\nours='x' # keep\ntheirs='y'\n";
    let file = File::read(Kind::Import, s).unwrap();
    let import = file.import().unwrap();
    assert_eq!(import.picks[0].replaces, [1, 2]);
    let out = file.edit(|e| { e.set(import.conflicts[0].table, &["ours"], "'z'"); }).unwrap();
    assert_eq!(out, s.replace("'x'", "'z'"));
}

#[test]
fn an_export_edit_reaches_a_run_through_a_quoted_mesh() {
    let s = "export=35\n[mesh.'a.b'.component.4]\nreplaces={first=1,count=2}\nruns=[{piece='Hat',at=[3,6]}] # keep\n\
             [[mesh.'a.b'.pass]]\nwhen='x'\n[shader.'a.hlsl']\nunknown=true\n";
    let file = File::read(Kind::Export, s).unwrap();
    let export = file.export().unwrap();
    let mesh = export.only().unwrap();
    assert_eq!(mesh.passes.len(), 1);
    assert_eq!(mesh.components[0].replaces, Some([1, 2]));
    let run = &mesh.components[0].runs[0];
    assert_eq!(run.range, Some([3, 6]));
    let out = file.edit(|e| e.replace(run.piece.unwrap(), "'Cap'")).unwrap();
    assert_eq!(out, s.replace("'Hat'", "'Cap'"));
}

#[test]
fn a_new_state_can_start_with_a_position_and_an_exact_value() {
    let source = Kind::State.header();
    let out = File::read(Kind::State, &source).unwrap().choose("Hair", 2.5, Some(4)).unwrap();
    let state = File::read(Kind::State, &out).unwrap().state().unwrap();
    assert_eq!(state.chosen["hair"], 2.5);
    assert_eq!(state.at["hair"], 4);
}

#[test]
fn malformed_export_blocks_are_reported_at_their_keys_and_remain_editable() {
    let s = "export=35\n[mesh.a.component.wrong]\n[mesh.a.component.7]\nreplaces={count=3}\n";
    let file = File::read(Kind::Export, s).unwrap();
    let export = file.export().unwrap();
    let t = file.tree();
    assert_eq!(export.unread.iter().map(|&id| t.key(id)).collect::<Vec<_>>(), ["wrong", "replaces"]);
    let out = file.edit(|edits| {
        edits.rekey(export.unread[0], "1");
        edits.set(export.unread[1], &["first"], "0");
    }).unwrap();
    assert!(File::read(Kind::Export, &out).unwrap().export().unwrap().unread.is_empty());
}
