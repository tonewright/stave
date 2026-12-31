// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use file_version::Standing;
use stave_doc::Parsed;
use stave_records::{Error, Export, File, Kind};

fn compare_state(source: &str, strict: Option<&File<'_>>, counts: &mut [usize; 4]) {
    let Ok(compatible) = File::read_legacy_state(source) else {
        counts[if strict.is_some() { 1 } else { 3 }] += 1;
        return;
    };
    assert!(compatible.edit_state(&[]).unwrap() == source);
    let changes = [stave_records::StateEdit::Switch("sample", 1)];
    let changed = compatible.edit_state(&changes);
    if let Ok(ref text) = changed {
        assert_eq!(File::read_legacy_state(text).unwrap().state().unwrap().chosen.get("sample"), Some(&1.0));
    }
    let Some(file) = strict else { counts[2] += 1; return };
    let t = file.tree();
    let mixed = t.entries(t.root()).any(|(name, _)| {
        ["chosen", "shape", "at"].iter().any(|key| name != *key && name.eq_ignore_ascii_case(key))
    });
    if mixed {
        counts[2] += 1;
        return;
    }
    counts[0] += 1;
    assert!(compatible.state().unwrap() == file.state().unwrap());
    assert!(changed == file.edit_state(&changes));
}

// Historical records remain inspectable as trees. No editable File may escape the version check.
fn historical(kind: Kind, source: &str, error: &Error) -> Option<usize> {
    let (Kind::Export, Error::Version(why)) = (kind, error) else { return None };
    let slot = match why.standing() {
        Standing::Behind(31) => 0,
        Standing::Behind(35) => 1,
        _ => return None,
    };
    let parsed = Parsed::read(source);
    assert!(parsed.tree().faults().is_empty());
    assert!(parsed.document().render() == source);
    let export = Export::from_tree(parsed.tree());
    assert!(export.unread.is_empty());
    for mesh in &export.meshes {
        mesh.checked_worn(parsed.tree()).unwrap();
    }
    Some(slot)
}

fn scan(dir: &Path, counts: &mut [usize; 6], states: &mut [usize; 4], older: &mut [usize; 2]) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            scan(&entry.path(), counts, states, older);
            continue;
        }
        let (kind, slot) = match entry.file_name().to_str() {
            Some("export.toml") => (Kind::Export, 0),
            Some("state.toml") => (Kind::State, 1),
            Some("import.toml") => (Kind::Import, 2),
            Some("overtone.profile.toml") => (Kind::Profile, 3),
            _ => continue,
        };
        let source = std::fs::read_to_string(entry.path()).unwrap();
        let strict = File::read(kind, &source);
        if kind == Kind::State {
            compare_state(&source, strict.as_ref().ok(), states);
        }
        let file = match strict {
            Ok(file) => file,
            Err(error) => {
                if let Some(slot) = historical(kind, &source, &error) {
                    older[slot] += 1;
                    continue;
                }
                eprintln!("{kind:?} {error:?}");
                counts[4] += 1;
                continue;
            }
        };
        counts[slot] += 1;
        assert!(file.edit(|_| {}).unwrap() == source);
        match kind {
            Kind::Export => {
                assert_eq!(file.version(), Kind::Export.versions().1.version());
                counts[5] += file.export().unwrap().unread.len();
            }
            Kind::State => { file.state().unwrap(); }
            Kind::Import => counts[5] += file.import().unwrap().unread.len(),
            Kind::Profile => { file.profile().unwrap(); }
        }
    }
}

#[test]
#[ignore = "needs OVERTONE_LIBRARY"]
fn companion_files_round_trip_and_project() {
    let Some(root) = std::env::var_os("OVERTONE_LIBRARY") else { return };
    let mut counts = [0; 6];
    let mut states = [0; 4];
    let mut older = [0; 2];
    scan(Path::new(&root), &mut counts, &mut states, &mut older);
    eprintln!("historical exports inspected only [31, 35] {older:?}");
    eprintln!("state comparison [canonical, strict only, legacy or mixed case, neither] {states:?}");
    eprintln!("exports, states, imports, profiles, refused files, unread rows {counts:?}");
    assert_eq!(&counts[4..], &[0, 0]);
}
