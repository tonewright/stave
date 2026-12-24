// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Shape, Tree};

/// One `[[mask]]`: a mask of the game's effects the mod replaces.
#[derive(Debug, Clone)]
pub struct Mask {
    /// The statement's table.
    pub table: Id,
    pub name: Option<Id>,
    pub file: Option<Id>,
    pub when: Option<Id>,
}

pub(crate) fn masks(tree: &Tree<'_>, all: Id, out: &mut Vec<Mask>, unread: &mut Vec<Id>) {
    if tree.shape(all) != Shape::Array {
        unread.push(all);
        return;
    }
    for table in tree.children(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut mask = Mask { table, name: None, file: None, when: None };
        for (key, one) in tree.entries(table) {
            match key {
                "name" => mask.name = Some(one),
                "file" => mask.file = Some(one),
                "when" => mask.when = Some(one),
                _ => unread.push(one),
            }
        }
        out.push(mask);
    }
}
