// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Shape};
use stave_intent::Intent;
use stave_wording::Wording;

use crate::{Controls, Wrong};

impl Controls {
    pub(crate) fn text(&mut self, intent: &Intent<'_>, at: Id) -> Option<String> {
        self.held(at, intent.string(at).map(|said| said.into_owned()), Wrong::NotText)
    }

    pub(crate) fn texts(&mut self, intent: &Intent<'_>, at: Id) -> Vec<String> {
        self.list(intent, at).unwrap_or_default().into_iter().filter_map(|one| self.text(intent, one)).collect()
    }

    pub(crate) fn boolean(&mut self, intent: &Intent<'_>, at: Id) -> Option<bool> {
        self.held(at, intent.tree.boolean(at), Wrong::NotBoolean)
    }

    pub(crate) fn number(&mut self, intent: &Intent<'_>, at: Id) -> Option<f64> {
        let said = intent.tree.float(at).or_else(|| intent.tree.integer(at).map(|whole| whole as f64));
        self.held(at, said.filter(|said| said.is_finite()), Wrong::NotNumber)
    }

    pub(crate) fn whole(&mut self, intent: &Intent<'_>, at: Id) -> Option<i32> {
        self.held(at, integer(intent, at), Wrong::NotNumber)
    }

    pub(crate) fn list(&mut self, intent: &Intent<'_>, at: Id) -> Option<Vec<Id>> {
        self.held(at, (intent.tree.shape(at) == Shape::Array).then(|| intent.tree.children(at).collect()), Wrong::NotList)
    }

    /// Every one of the list at `at` read by `one`: none where any is not, as each stands for its place.
    pub(crate) fn every<T>(&mut self, intent: &Intent<'_>, at: Id, mut one: impl FnMut(&mut Self, Id) -> Option<T>) -> Option<Vec<T>> {
        self.list(intent, at)?.into_iter().map(|at| one(self, at)).collect()
    }

    /// Whether `at` is a table, every key of it outside `keys` told.
    pub(crate) fn table(&mut self, intent: &Intent<'_>, at: Id, keys: &[&str]) -> Option<()> {
        self.held(at, intent.tree.is_table(at).then_some(()), Wrong::NotTable)?;
        let unread: Vec<Id> = intent.tree.entries(at).filter(|(key, _)| !keys.contains(key)).map(|(_, one)| one).collect();
        unread.into_iter().for_each(|one| self.fault(one, Wrong::Unread));
        Some(())
    }

    pub(crate) fn wording(&mut self, intent: &Intent<'_>, at: Id) -> Wording {
        let each: Vec<Id> = if intent.tree.is_table(at) { intent.tree.children(at).collect() } else { vec![at] };
        each.into_iter().for_each(|one| {
            self.text(intent, one);
        });
        Wording::read(&intent.tree, at)
    }

    fn held<T>(&mut self, at: Id, said: Option<T>, wrong: Wrong) -> Option<T> {
        if said.is_none() {
            self.fault(at, wrong);
        }
        said
    }
}

pub(crate) fn integer(intent: &Intent<'_>, at: Id) -> Option<i32> {
    intent.tree.integer(at).and_then(|whole| i32::try_from(whole).ok())
}

/// How a description spells the choice at `at`, `true` and `false` standing for `on` and `off`.
pub(crate) fn said(intent: &Intent<'_>, at: Id) -> String {
    let tree = &intent.tree;
    match (tree.integer(at), tree.string(at), tree.boolean(at)) {
        (Some(whole), _, _) => whole.to_string(),
        (_, Some(said), _) => said.into_owned(),
        (_, _, Some(on)) => String::from(if on { "on" } else { "off" }),
        _ => intent.text(at).to_string(),
    }
}
