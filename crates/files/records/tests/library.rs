// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use stave_records::{File, Kind};

fn scan(dir: &Path, counts: &mut [usize; 6]) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            scan(&entry.path(), counts);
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
        let file = match File::read(kind, &source) {
            Ok(file) => file,
            Err(error) => {
                eprintln!("{kind:?} {error:?}");
                counts[4] += 1;
                continue;
            }
        };
        counts[slot] += 1;
        assert!(file.edit(|_| {}).unwrap() == source);
        match kind {
            Kind::Export => counts[5] += file.export().unwrap().unread.len(),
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
    scan(Path::new(&root), &mut counts);
    eprintln!("exports, states, imports, profiles, refused files, unread rows {counts:?}");
    assert_eq!(&counts[4..], &[0, 0]);
}
