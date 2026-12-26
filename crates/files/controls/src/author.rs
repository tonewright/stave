// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checking and changing a description using the same switches, choices and conditions as its reader.

mod assets;
mod diagnostics;
mod references;
mod rewrite;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use stave_doc::{Document, Tree};
use stave_intent::Intent;

use crate::{Controls, Given};

pub use diagnostics::{Finding, Issue};
pub use references::{Reference, Symbol, Usage};
pub use rewrite::{Changed, Refusal};

/// An editor's view of a description. The caller keeps its intent and can inspect the controls it states.
///
/// ```
/// use stave_controls::{Author, Given};
/// use stave_intent::Intent;
/// let it = Intent::read("[option.hat]\nchoicse = [1, 2]\n");
/// let given = Given::default();
/// let view = Author::read(&it, &given, None);
/// assert_eq!(view.diagnostics()[0].suggestion.as_deref(), Some("choices"));
/// ```
pub struct Author<'t, 'a> {
    intent: &'t Intent<'a>,
    given: Given,
    export: Option<(Document<'a>, Tree<'a>)>,
    controls: Arc<Controls>,
    findings: std::sync::OnceLock<diagnostics::Checked<'t, 'a>>,
    index: std::sync::OnceLock<references::Index>,
}

impl<'t, 'a> Author<'t, 'a> {
    /// Read with optional game facts and export text. A fault leaves the rest available to inspect.
    pub fn read(intent: &'t Intent<'a>, given: &Given, export: Option<&'a str>) -> Self {
        Self::snapshot(intent, given, export, None)
    }

    fn snapshot(intent: &'t Intent<'a>, given: &Given, export: Option<&'a str>, previous: Option<&Author<'_, '_>>) -> Self {
        let export = export.map(|text| {
            let doc = Document::parse(text);
            let tree = Tree::of(&doc);
            (doc, tree)
        });
        let given = match &export {
            Some((_, tree)) if Self::editable(tree) => given.using_export(tree),
            _ => given.clone(),
        };
        let controls = match previous {
            Some(old) if old.given == given && same_controls(old.intent, intent) => Arc::clone(&old.controls),
            _ => Arc::new(Controls::read(intent, &given)),
        };
        Self { intent, given, export, controls, findings: Default::default(), index: Default::default() }
    }

    /// The controls read from this description with the supplied facts.
    pub fn controls(&self) -> &Controls {
        &self.controls
    }
}

fn same_controls(before: &Intent<'_>, after: &Intent<'_>) -> bool {
    let (a, b) = (&before.tree, &after.tree);
    if !a.faults().is_empty() || !b.faults().is_empty() || before.options != after.options ||
        before.named != after.named || before.sliders != after.sliders || before.looks != after.looks {
        return false;
    }
    let mut pending = Vec::new();
    for key in ["option", "when", "slider", "look"] {
        let root = a.get(a.root(), key);
        if root != b.get(b.root(), key) {
            return false;
        }
        pending.extend(root);
    }
    while let Some(at) = pending.pop() {
        if a.key(at) != b.key(at) || a.shape(at) != b.shape(at) || a.made(at) != b.made(at)
            || a.text(at) != b.text(at) || a.len(at) != b.len(at) {
            return false;
        }
        for (old, new) in a.children(at).zip(b.children(at)) {
            if old != new {
                return false;
            }
            pending.push(old);
        }
    }
    true
}
