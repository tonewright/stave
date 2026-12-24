// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Shape, Tree};

/// One `[[rule]]`: a condition no single choice spells, and what it sets while it holds.
#[derive(Debug, Clone)]
pub struct Rule {
    /// The rule's table.
    pub table: Id,
    pub when: Option<Id>,
    /// Each target it dresses, `wear.<target>`, as a choice's `wear` names them.
    pub wear: Vec<Id>,
    /// `still`: the face's keys held at nought while it holds, as a choice's `still` names them.
    pub still: Option<Id>,
}

pub(crate) fn rules(tree: &Tree<'_>, all: Id, out: &mut Vec<Rule>, unread: &mut Vec<Id>) {
    if tree.shape(all) != Shape::Array {
        unread.push(all);
        return;
    }
    for table in tree.children(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut rule = Rule { table, when: None, wear: Vec::new(), still: None };
        for (key, one) in tree.entries(table) {
            match key {
                "when" if rule.when.is_none() => rule.when = Some(one),
                "wear" if tree.is_table(one) => rule.wear.extend(tree.children(one)),
                "still" if rule.still.is_none() => rule.still = Some(one),
                _ => unread.push(one),
            }
        }
        out.push(rule);
    }
}
