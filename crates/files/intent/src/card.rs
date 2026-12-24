// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Shape, Tree};

/// `[card]`: how a mod's controls are laid out.
#[derive(Debug, Clone)]
pub struct Card {
    pub table: Id,
    pub picture: Option<Id>,
    pub colour: Option<Id>,
    /// `[[card.section]]`, in file order.
    pub sections: Vec<Section>,
}

/// Whether `key` is one a look keeps for what its author says of it, spelled exactly: no switch is worn by it.
pub fn is_told_key(key: &str) -> bool {
    matches!(key, "picture" | "hint")
}

/// The table a card's key names: one of the description's looks, options or sliders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Named {
    Look(Id),
    Option(Id),
    Slider(Id),
}

impl crate::Intent<'_> {
    /// Every table `key` names in a card, in any case, its looks before its options before its sliders.
    pub fn controls<'i>(&'i self, key: &'i str) -> impl Iterator<Item = Named> + 'i {
        let looks = self.looks.iter().map(|l| Named::Look(l.table));
        let all = looks.chain(self.options.iter().map(|o| Named::Option(o.table))).chain(self.sliders.iter().map(|s| Named::Slider(*s)));
        all.filter(move |one| {
            let (Named::Look(at) | Named::Option(at) | Named::Slider(at)) = one;
            self.key(*at).eq_ignore_ascii_case(key)
        })
    }
}

/// One `[[card.section]]`.
#[derive(Debug, Clone)]
pub struct Section {
    pub table: Id,
    pub title: Option<Id>,
    /// `controls`: the keys of the tables it lists.
    pub controls: Option<Id>,
    /// `as`.
    pub shown: Option<Id>,
}

pub(crate) fn card(tree: &Tree<'_>, table: Id, unread: &mut Vec<Id>) -> Card {
    let mut out = Card { table, picture: None, colour: None, sections: Vec::new() };
    for (key, one) in tree.entries(table) {
        match key {
            "picture" => out.picture = Some(one),
            "colour" => out.colour = Some(one),
            "section" if tree.shape(one) == Shape::Array => {
                for at in tree.children(one) {
                    match tree.is_table(at) {
                        true => out.sections.push(section(tree, at, unread)),
                        false => unread.push(at),
                    }
                }
            }
            _ => unread.push(one),
        }
    }
    out
}

fn section(tree: &Tree<'_>, table: Id, unread: &mut Vec<Id>) -> Section {
    let mut out = Section { table, title: None, controls: None, shown: None };
    for (key, one) in tree.entries(table) {
        match key {
            "title" => out.title = Some(one),
            "controls" => out.controls = Some(one),
            "as" => out.shown = Some(one),
            _ => unread.push(one),
        }
    }
    out
}
