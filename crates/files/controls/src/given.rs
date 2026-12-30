// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::sync::Arc;

use stave_condition::figure::FormNames;
use stave_condition::Choices;
use stave_doc::Tree;

/// Optional facts from the mod's export and the game's figure and form tables.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Given {
    identities: Identities,
    export: Identities,
    figures: Option<Vec<String>>,
    forms: Vec<FormNames>,
}

pub use stave_records::Identity;

pub(crate) type Identities = Option<Arc<BTreeMap<String, Identity>>>;

impl Given {
    /// Supply figures in table order and the game's forms. Empty lists mean no names are valid.
    pub fn figured(self, figures: Vec<String>, forms: Vec<FormNames>) -> Given {
        Given { figures: Some(figures), forms, ..self }
    }

    /// Register the first identity supplied for a switch key, ignoring ASCII case.
    pub fn identified(self, key: &str, identity: Identity) -> Given {
        self.register(std::iter::once((key, identity)))
    }

    /// Add option identities from an export tree. Skip values that are not signed 32-bit integers.
    pub fn exported(self, tree: &Tree<'_>) -> Given {
        self.register(stave_records::options(tree))
    }

    fn register<'a>(mut self, rows: impl Iterator<Item = (&'a str, Identity)>) -> Self {
        let mut rows = rows.peekable();
        if rows.peek().is_some() {
            let map = Arc::make_mut(self.identities.get_or_insert_with(Default::default));
            for (key, identity) in rows {
                map.entry(key.to_ascii_lowercase()).or_insert(identity);
            }
        }
        self
    }

    pub(crate) fn identities(tree: &Tree<'_>) -> Identities {
        Self::default().exported(tree).identities
    }

    pub(crate) fn with_export(&self, export: Identities) -> Self {
        Self { export, ..self.clone() }
    }

    /// The first identity for a key ignoring ASCII case. A prepared export takes precedence
    /// over supplied facts. Returns `None` for an unknown key.
    pub fn identity(&self, key: &str) -> Option<&Identity> {
        if self.export.is_none() && self.identities.is_none() {
            return None;
        }
        let key = stave_condition::folded(key);
        self.export.as_ref().and_then(|map| map.get(key.as_ref())).or_else(|| self.identities.as_ref()?.get(key.as_ref()))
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

#[test]
fn bad_option_rows_cannot_hide_supplied_identities_and_the_first_spelling_wins() {
    let text = stave_records::Kind::Export.header() + "[option]\nbad=1\n[option.hat]\nvariable='first'\n[option.Hat]\nvariable='last'\n";
    let prepared = crate::PreparedExport::read(&text);
    assert!(!prepared.records().unread.is_empty());
    let host = Identity { variable: Some("host".into()), values: Vec::new() };
    let given = prepared.given(&Given::default().identified("bad", host.clone()));
    assert_eq!(given.identity("Bad"), Some(&host));
    assert_eq!(given.identity("HAT").unwrap().variable.as_deref(), Some("first"));
}
