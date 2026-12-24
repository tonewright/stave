// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{Document, Tree};

#[test]
fn a_float_reads_back_as_the_number_it_spells() {
    for n in [0.0, 1.0, -2.5, 0.1, 1e21, 1e-7, f64::INFINITY, f64::NEG_INFINITY] {
        let text = format!("x = {}\n", super::float(n));
        let doc = Document::parse(&text);
        let tree = Tree::of(&doc);
        let read = tree.get(tree.root(), "x").and_then(|at| tree.float(at));
        assert_eq!(read, Some(n), "{text}");
    }
    assert_eq!(super::float(f64::NAN), "nan");
}
