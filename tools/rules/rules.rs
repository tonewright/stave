// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use metronome::{crates, sources, tonewright, Check};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const ORDER: [&str; 6] = ["crates/base", "crates/text", "crates/words", "crates/files", "crates/files/controls", "tools"];
const UNSAID: [&str; 5] = ["runtime/overtone", "overtone_", "overtone-", "fnv-hash", "Timbre"];

#[test]
fn the_repository_holds_its_rules() {
    Check::new(ROOT, "tools/rules")
        .rules(tonewright::rules("GPL-3.0-or-later"))
        .rule(crates::order(&ORDER))
        .rule(crates::alone("crates/base"))
        .rule(crates::apart(&["crates/files/intent", "crates/files/records"]))
        .rule(crates::named("", &["crates/base"]))
        .rule(crates::named("stave-", &["crates/text", "crates/words", "crates/files"]))
        .rule(sources::banned("unsaid", UNSAID))
        .hold();
}

#[test]
fn companion_files_build_without_description_or_control_dependencies() {
    let graph = std::process::Command::new(env!("CARGO")).current_dir(ROOT)
        .args(["tree", "--locked", "-p", "stave-records", "--edges", "normal,build", "--prefix", "none",
               "--target", "all", "--all-features", "--format", "{p}"])
        .output().unwrap();
    assert!(graph.status.success(), "{}", String::from_utf8_lossy(&graph.stderr));
    for line in std::str::from_utf8(&graph.stdout).unwrap().lines() {
        let name = line.split_whitespace().next().unwrap();
        assert!(!matches!(name, "stave-intent" | "stave-controls" | "stave-schema" | "stave-condition"
            | "stave-locale" | "stave-piece-names" | "stave-wording"
            | "key-chord" | "texture-words" | "tacet"), "stave-records pulls in {name}");
    }
}
