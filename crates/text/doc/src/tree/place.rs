// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Id, Shape, Tree};

/// Where a node sits in its document, told by keys rather than by its [`Id`], so a node is found again after edits
/// that add keys or remove other nodes: an array of tables' item by its index, an array's value by its text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Place(Vec<Step>);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Step {
    Key(String),
    Nth(usize),
    Item(String),
}

impl Tree<'_> {
    /// Where `id` sits: its key in each table on the way, a table's or array's place in an array, a value's text in one.
    pub fn place_of(&self, id: Id) -> Place {
        let mut steps = Vec::new();
        let mut at = id;
        while let Some(parent) = self.parent(at) {
            steps.push(match (self.shape(parent), self.shape(at)) {
                (Shape::Array, Shape::Table | Shape::Array) => Step::Nth(self.children(parent).position(|c| c == at).unwrap_or_default()),
                (Shape::Array, _) => Step::Item(self.text(at).to_string()),
                _ => Step::Key(self.key(at).to_string()),
            });
            at = parent;
        }
        steps.reverse();
        Place(steps)
    }

    /// The node at `place`: the first, where an array holds its value twice.
    pub fn at_place(&self, place: &Place) -> Option<Id> {
        place.0.iter().try_fold(self.root(), |at, step| match step {
            Step::Key(key) => self.get(at, key),
            Step::Nth(n) => self.children(at).nth(*n),
            Step::Item(text) => self.children(at).find(|c| self.text(*c) == text),
        })
    }
}
