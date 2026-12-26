// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Tree};

/// One `[look.<name>]`: a named set of choices worn together by a press, or the steps a press goes through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Look {
    /// The look's table: its key is the look's name.
    pub table: Id,
    /// `when`: where a press of it is taken.
    pub when: Option<Id>,
    /// A picture of it, and a line shown under it.
    pub picture: Option<Id>,
    pub hint: Option<Id>,
    /// Its keys from `key` to `drawn`, as an option states them.
    pub stated: Vec<Id>,
    /// Each choice it wears, in its steps or beside them: the node's key is the option, and its value the choice.
    pub wears: Vec<Id>,
    /// `steps`, where it states them; a look stating none is one step of the choices beside its keys.
    pub steps: Vec<Step>,
}

/// One step of a look's `steps`: a table of choices, an array of pieces, each such a table, the first whose `when`
/// holds worn, or an array of such arrays, each group worn so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub table: Id,
    /// `when`: where landing on it applies it; of a piece, where it is the one worn.
    pub when: Option<Id>,
    /// Its choices, as [`Look::wears`].
    pub wears: Vec<Id>,
    /// Its pieces, a list a group: the tables an array step holds itself one group, each array in it another.
    pub groups: Vec<Vec<Step>>,
}

/// Whether a `[look.*]` table states `key` of itself, so that no option it wears can be named it.
pub fn is_look_key(key: &str) -> bool {
    stave_schema::LOOK.names(key)
}

pub(crate) fn looks(tree: &Tree<'_>, all: Id, out: &mut Vec<Look>, unread: &mut Vec<Id>) {
    for (_, table) in tree.entries(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut look = Look { table, when: None, picture: None, hint: None, stated: Vec::new(), wears: Vec::new(), steps: Vec::new() };
        for (key, one) in tree.entries(table) {
            match key {
                "when" => look.when = Some(one),
                "picture" => look.picture = Some(one),
                "hint" => look.hint = Some(one),
                "steps" => {
                    for at in tree.children(one) {
                        let step = match tree.is_table(at) {
                            true => stepped(tree, at),
                            false => {
                                let pieces = |at: Id| -> Vec<Step> { tree.children(at).filter(|p| tree.is_table(*p)).map(|p| stepped(tree, p)).collect() };
                                let apart = tree.children(at).filter(|g| !tree.is_table(*g)).map(pieces);
                                let groups = std::iter::once(pieces(at)).filter(|own| !own.is_empty()).chain(apart).collect();
                                Step { table: at, when: None, wears: Vec::new(), groups }
                            }
                        };
                        look.wears.extend(step.wears.iter().chain(step.groups.iter().flatten().flat_map(|p| &p.wears)));
                        look.steps.push(step);
                    }
                }
                _ if is_look_key(key) => look.stated.push(one),
                _ => look.wears.push(one),
            }
        }
        out.push(look);
    }
}

fn stepped(tree: &Tree<'_>, at: Id) -> Step {
    let mut step = Step { table: at, when: None, wears: Vec::new(), groups: Vec::new() };
    for (said, value) in tree.entries(at) {
        match said {
            "when" => step.when = Some(value),
            _ => step.wears.push(value),
        }
    }
    step
}
