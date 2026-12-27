// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use metronome::{crates, sources, tonewright, Check};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const ORDER: [&str; 5] = ["crates/base", "crates/text", "crates/words", "crates/files", "tools"];
const UNSAID: [&str; 5] = ["runtime/overtone", "overtone_", "overtone-", "fnv-hash", "Timbre"];

#[test]
fn the_repository_holds_its_rules() {
    Check::new(ROOT, "tools/rules")
        .rules(tonewright::rules("GPL-3.0-or-later"))
        .rule(crates::order(&ORDER))
        .rule(crates::alone("crates/base"))
        .rule(crates::named("", &["crates/base"]))
        .rule(crates::named("stave-", &["crates/text", "crates/words", "crates/files"]))
        .rule(sources::banned("unsaid", UNSAID))
        .hold();
}
