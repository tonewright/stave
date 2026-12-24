// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_intent::Intent;

#[test]
#[ignore = "needs OVERTONE_LIBRARY"]
fn every_description_in_a_real_library_reads_with_nothing_left_unread() {
    let Ok(root) = std::env::var("OVERTONE_LIBRARY") else {
        return;
    };
    let (mut read, mut wrong) = (0usize, Vec::new());
    let mut stack = vec![std::path::PathBuf::from(root)];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let path = e.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.file_name().is_none_or(|n| n != "overtone.mod.toml") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let intent = Intent::read(&text);
            read += 1;
            let unread: Vec<String> = intent.unread.iter().map(|u| intent.key(*u).to_string()).collect();
            if !unread.is_empty() || !intent.tree.faults().is_empty() {
                wrong.push(format!("{}: unread {unread:?}, faults {:?}", path.display(), intent.tree.faults()));
            }
        }
    }
    for one in wrong.iter().take(10) {
        println!("  {one}");
    }
    println!("  {read} descriptions read, {} with something unread", wrong.len());
    assert!(read > 100);
    assert!(wrong.is_empty());
}
