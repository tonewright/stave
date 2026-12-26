// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use stave_condition::figure::FormNames;
use stave_condition::Choices;
use stave_doc::Tree;

/// Optional facts from the mod's export and the game's figure and form tables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Given {
    identities: BTreeMap<String, Identity>,
    figures: Option<Vec<String>>,
    forms: Vec<FormNames>,
}

pub use stave_records::Identity;

impl Given {
    /// Supply figures in table order and the game's forms. Empty lists mean no names are valid.
    pub fn figured(self, figures: Vec<String>, forms: Vec<FormNames>) -> Given {
        Given { figures: Some(figures), forms, ..self }
    }

    /// Register the first identity supplied for a switch key, ignoring ASCII case.
    pub fn identified(mut self, key: &str, identity: Identity) -> Given {
        self.identities.entry(key.to_ascii_lowercase()).or_insert(identity);
        self
    }

    /// Add option identities from an export tree. Skip values that are not signed 32-bit integers.
    pub fn exported(mut self, tree: &Tree<'_>) -> Given {
        for (key, identity) in stave_records::options(tree) {
            self = self.identified(key, identity);
        }
        self
    }

    pub(crate) fn using_export(&self, tree: &Tree<'_>) -> Self {
        let mut given = self.clone();
        given.identities.extend(Self::default().exported(tree).identities);
        given
    }

    pub(crate) fn identity(&self, key: &str) -> Option<&Identity> {
        if self.identities.is_empty() {
            return None;
        }
        self.identities.get(stave_condition::folded(key).as_ref())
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
