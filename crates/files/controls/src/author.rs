// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checking and changing a description using the same switches, choices and conditions as its reader.

mod assets;
mod diagnostics;
mod prepared;
mod references;
mod rewrite;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use stave_doc::{Id, Tree};
use stave_intent::Intent;

use crate::{Controls, Given};

pub use diagnostics::{Finding, Issue};
pub use prepared::PreparedExport;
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
    export: Option<PreparedExport<'a>>,
    controls: Arc<Controls>,
    findings: std::sync::OnceLock<diagnostics::Checked<'t, 'a>>,
    index: std::sync::OnceLock<references::Index>,
}

impl<'t, 'a> Author<'t, 'a> {
    /// Read with optional game facts and export text. A fault leaves the rest available to inspect.
    pub fn read(intent: &'t Intent<'a>, given: &Given, export: Option<&'a str>) -> Self {
        Self::snapshot(intent, given, export.map(PreparedExport::read), |facts| Arc::new(Controls::read(intent, facts)))
    }

    /// Read beside a prepared export. Syntax or version faults suppress identities and edits.
    pub fn with_export(intent: &'t Intent<'a>, given: &Given, export: &PreparedExport<'a>) -> Self {
        Self::snapshot(intent, given, Some(export.clone()), |facts| Arc::new(Controls::read(intent, facts)))
    }

    fn snapshot(intent: &'t Intent<'a>, given: &Given, export: Option<PreparedExport<'a>>, resolve: impl FnOnce(&Given) -> Arc<Controls>) -> Self {
        let given = match &export {
            Some(prepared) => given.with_export(prepared.identities()),
            _ => given.clone(),
        };
        let controls = resolve(&given);
        Self { intent, given, export, controls, findings: Default::default(), index: Default::default() }
    }

    /// The controls read from this description with the supplied facts.
    pub fn controls(&self) -> &Controls {
        &self.controls
    }
}

fn updated_controls(before: &Intent<'_>, after: &Intent<'_>, given: &Given, old: &mut Arc<Controls>) -> Arc<Controls> {
    let (a, b) = (&before.tree, &after.tree);
    let read = || Arc::new(Controls::read(after, given));
    if !a.faults().is_empty() || !b.faults().is_empty() {
        return read();
    }

    // Case variants can contribute to one switch. Only compare individual tables for a one-to-one projection.
    let separate = |it: &Intent<'_>| it.tree.get(it.tree.root(), "option")
        .is_some_and(|at| it.tree.len(at) == it.options.len());
    let partial = old.faults.is_empty() && old.stuck.is_empty() && separate(before) && separate(after);
    let mut pending = Vec::new();
    let mut changed = Vec::new();
    if partial {
        for (i, option) in after.options.iter().enumerate() {
            pending.clear();
            pending.push(option.table);
            if before.options.get(i) != Some(option) || !same_nodes(a, b, &mut pending) {
                changed.push(i);
            }
        }
        pending.clear();
    }
    if before.options.len() == after.options.len() && before.named == after.named
        && before.sliders == after.sliders && before.looks == after.looks
        && (partial || before.options == after.options) {
        let keys = if partial { &["when", "slider", "look"][..] } else { &["option", "when", "slider", "look"][..] };
        let matching = keys.iter().all(|key| {
            let root = a.get(a.root(), key);
            pending.extend(root);
            root == b.get(b.root(), key)
        });
        if matching && same_nodes(a, b, &mut pending) {
            if changed.is_empty() {
                return Arc::clone(old);
            }
            if let [i] = changed.as_slice() {
                if let Some(updated) = replace_switch(old, *i, before, after, given) {
                    return updated;
                }
            }
        }
    }
    if !partial || changed.len() == after.options.len() {
        return read();
    }

    let mut moved = Arc::get_mut(old).map(|controls| std::mem::take(&mut controls.switches).into_iter());
    let mut changed = changed.into_iter().peekable();
    Arc::new(Controls::resolve(after, given, |i| {
        let switch = moved.as_mut().and_then(Iterator::next);
        if changed.next_if_eq(&i).is_some() {
            return None;
        }
        switch.or_else(|| old.switches.get(i).cloned())
    }))
}

fn replace_switch(
    controls: &mut Arc<Controls>, i: usize, before: &Intent<'_>, after: &Intent<'_>, given: &Given,
) -> Option<Arc<Controls>> {
    let (a, b) = (&before.options[i], &after.options[i]);
    let mut one = Controls::default();
    one.switch(after, b, given);
    let mut next = one.switches.pop()?;
    let old = &controls.switches[i];
    if !one.faults.is_empty() || old.key != next.key || old.variable != next.variable || old.also != next.also {
        return None;
    }
    let same_choices = old.choices.iter().map(|c| (&c.spelled, c.value)).eq(next.choices.iter().map(|c| (&c.spelled, c.value)));
    if same_choices {
        let current = Arc::make_mut(controls);
        next.when = if a.when.map(|at| (before.tree.shape(at), before.text(at))) ==
            b.when.map(|at| (after.tree.shape(at), after.text(at))) {
            current.switches[i].when.take()
        } else {
            let named = std::mem::take(&mut current.named);
            let when = current.when(after, given, b.when, &named);
            current.named = named;
            when
        };
        current.switches[i] = next;
        return Some(Arc::clone(controls));
    }

    // One variable may receive steps from several exported switches or riders.
    if controls.switches.iter().enumerate().any(|(at, switch)| {
        (i != at && switch.variable.eq_ignore_ascii_case(&next.variable)) ||
            switch.also.iter().any(|rider| rider.variable.eq_ignore_ascii_case(&next.variable))
    }) {
        return None;
    }
    let mut updated = match Arc::get_mut(controls) {
        Some(owned) => std::mem::take(owned),
        None => (**controls).clone(),
    };
    if !updated.words.replace_steps(&next.variable, &one.words) {
        return Some(Arc::new(Controls::read(after, given)));
    }
    updated.switches[i] = next;
    Some(Arc::new(updated.finish(after, given)))
}

fn same_nodes(a: &Tree<'_>, b: &Tree<'_>, pending: &mut Vec<Id>) -> bool {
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
