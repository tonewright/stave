// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a description names its meshes' shape keys.

use stave_doc::Id;

use crate::Intent;

impl Intent<'_> {
    /// Each weight a choice's `shapekeys` gives a shape key: the node's key is the shape key's name.
    pub fn weighed_keys(&self) -> impl Iterator<Item = Id> + '_ {
        self.options.iter().flat_map(|option| option.content.iter().filter_map(|choice| choice.shapekeys)).flat_map(|keys| self.tree.children(keys))
    }

    /// Each shape key a slider's `drives` names: the node is the name.
    pub fn driven_keys(&self) -> impl Iterator<Item = Id> + '_ {
        self.sliders.iter().filter_map(|&slider| self.tree.get(slider, "drives")).flat_map(|drives| self.tree.children(drives)).filter_map(|drive| self.tree.get(drive, "shapekey"))
    }

    /// Each weight an `[expression.<name>]`'s `keys` gives a shape key, its steps' too: the node's key is the shape
    /// key's name.
    pub fn expressed_keys(&self) -> impl Iterator<Item = Id> + '_ {
        let steps = |table: Id| self.tree.get(table, "steps").into_iter().flat_map(|steps| self.tree.children(steps));
        let tables = self.expressions.iter().flat_map(move |&table| std::iter::once(table).chain(steps(table)));
        tables.filter_map(|table| self.tree.get(table, "keys")).flat_map(|keys| self.tree.children(keys))
    }

    /// Each shape key a `still` of a choice or a rule names: the node is the name.
    pub fn still_keys(&self) -> impl Iterator<Item = Id> + '_ {
        let choices = self.options.iter().flat_map(|option| option.content.iter().filter_map(|choice| choice.still));
        choices.chain(self.rules.iter().filter_map(|rule| rule.still)).flat_map(|still| self.tree.children(still))
    }
}
