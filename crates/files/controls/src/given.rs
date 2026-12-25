// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use stave_condition::figure::FormNames;
use stave_condition::Choices;
use stave_doc::Tree;

/// What a caller knows beside the description: the mod's export, and its game's figures.
#[derive(Debug, Clone, Default)]
pub struct Given {
    identities: BTreeMap<String, Identity>,
    figures: Option<Vec<String>>,
    forms: Vec<FormNames>,
}

/// What an export says of an option: the variable behind its key, and the value each named choice stands for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Identity {
    pub variable: Option<String>,
    pub values: Vec<(String, i32)>,
}

impl Given {
    /// With the `figures` of the mod's object, in its table's order, and the `forms` its game ships of it: every other name a
    /// condition compares `Figure` with is told, so all of them where the object has none.
    pub fn figured(self, figures: Vec<String>, forms: Vec<FormNames>) -> Given {
        Given { figures: Some(figures), forms, ..self }
    }

    /// With `identity` what the export says of the option `key`, whatever its case, unless it is told already.
    pub fn identified(mut self, key: &str, identity: Identity) -> Given {
        self.identities.entry(key.to_ascii_lowercase()).or_insert(identity);
        self
    }

    /// With what the export `tree` is read from says of each option. Fails on nothing: a value that is no whole number
    /// is passed over, and the choice it is of is told to have none.
    pub fn exported(mut self, tree: &Tree<'_>) -> Given {
        let options = tree.get(tree.root(), "option").into_iter().flat_map(|all| tree.entries(all));
        for (key, table) in options {
            let variable = tree.get(table, "variable").and_then(|at| tree.string(at)).map(|said| said.into_owned());
            let pairs = tree.get(table, "values").into_iter().flat_map(|at| tree.entries(at));
            let values = pairs.filter_map(|(name, at)| Some((name.to_string(), i32::try_from(tree.integer(at)?).ok()?))).collect();
            self = self.identified(key, Identity { variable, values });
        }
        self
    }

    pub(crate) fn identity(&self, key: &str) -> Option<&Identity> {
        self.identities.get(&key.to_ascii_lowercase())
    }

    pub(crate) fn tells_figures(&self) -> bool {
        self.figures.is_some()
    }

    pub(crate) fn told(&self, words: &mut Choices) {
        if let Some(figures) = self.figures.as_ref().filter(|figures| !figures.is_empty()) {
            words.figures(figures.iter().map(String::as_str));
        }
        if !self.forms.is_empty() {
            words.forms(self.forms.iter().cloned());
        }
    }
}
