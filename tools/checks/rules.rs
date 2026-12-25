// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use metronome::{House, Order};

const LAYERS: [&str; 4] = ["base", "text", "words", "files"];
const UNSAID: [&str; 5] = ["runtime/overtone", "overtone_", "overtone-", "fnv-hash", "Timbre"];

#[test]
fn the_repository_holds_its_rules() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    House { root, checks: "tools/checks", order: Order::Layers(&LAYERS), prefix: Some("stave-"), unsaid: &UNSAID }.hold();
}
