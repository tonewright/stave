// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_condition::{figure, read, words, Named};
use stave_doc::{escaped, literal, quote, Conflict, Edits, Id};
use stave_intent::{is_option_key, Intent, Site};

use super::{Author, Symbol, Usage};
use crate::{Controls, Given};

/// The description and any changed export. A caller lands both together.
#[derive(Debug, PartialEq, Eq)]
pub struct Changed {
    pub description: String,
    pub export: Option<String>,
}

/// Why a name could not be changed without losing meaning.
#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Missing,
    InvalidName,
    Taken,
    Ambiguous,
    NeedsExport,
    InvalidExport,
    InvalidVersion,
    InvalidCondition(Id),
    ChangedMeaning,
    Conflict(Conflict),
}

impl From<Conflict> for Refusal {
    fn from(why: Conflict) -> Self {
        Self::Conflict(why)
    }
}

fn string(raw: &str, value: &str) -> String {
    if raw.starts_with('\'') { literal(value) } else { quote(value) }
}

impl Author<'_, '_> {
    /// Give every exact use of the condition at `at` one name. Refuses invalid or dependent definitions,
    /// collisions and edits that change the meaning of a condition.
    pub fn extract(&self, at: Id, name: &str) -> Result<Changed, Refusal> {
        let it = self.intent;
        let text = it.conditions().find(|&(site, id)| site != Site::Definition && id == at)
            .and_then(|_| it.string(at)).ok_or(Refusal::Missing)?;
        let value = read(&text, &self.controls.words, &Named::new()).map_err(|_| Refusal::InvalidCondition(at))?;
        let current = read(&text, &self.controls.words, &self.controls.named).map_err(|_| Refusal::InvalidCondition(at))?;
        if value.meaning() != current.meaning() {
            return Err(Refusal::ChangedMeaning);
        }
        let mut edits = Edits::new(&it.doc, &it.tree);
        match self.controls.named.get(name) {
            Some(existing) if existing.meaning() == value.meaning() => self.available(name, true)?,
            _ => {
                self.available(name, false)?;
                edits.set(it.tree.root(), &["when", name], it.text(at));
            }
        }
        for &id in self.same(&text) {
            edits.replace(id, string(it.text(id), name));
        }
        self.verified(edits, None, None)
    }

    /// Rename a definition and its uses, including an exported choice's value key. Refuses ambiguous
    /// or reserved names, missing export text for known values, conflicts and changes in meaning.
    pub fn rename(&self, symbol: Symbol<'_>, to: &str) -> Result<Changed, Refusal> {
        let it = self.intent;
        let found = self.occurrences(symbol);
        if found.is_empty() {
            return Err(Refusal::Missing);
        }
        let (word, export) = match symbol {
            Symbol::Switch(name) => {
                self.available(to, false)?;
                if stave_intent::is_look_key(to) || it.controls(to).next().is_some() || self.given.identity(to).is_some() {
                    return Err(Refusal::Taken);
                }
                (to.to_string(), Some(self.switch_export(name, to)?))
            }
            Symbol::Piece(_) | Symbol::Mesh(_) | Symbol::Material(_) => {
                (to.to_string(), self.asset_export(symbol, to)?)
            }
            Symbol::Condition(name) => {
                if !self.controls.named.contains_key(name) {
                    return Err(Refusal::Ambiguous);
                }
                self.available(to, false)?;
                (to.to_string(), None)
            }
            Symbol::Choice { switch, choice } => {
                if !words::is_choice_name(to) || is_option_key(to) || words::is_number(choice) || to.chars().any(char::is_control) {
                    return Err(Refusal::InvalidName);
                }
                let s = self.controls.switch_called(switch).ok_or(Refusal::Missing)?;
                if s.choices.iter().any(|c| c.spelled == to) {
                    return Err(Refusal::Taken);
                }
                if self.controls.words.toggle(&s.variable).is_some() || self.controls.switches.iter()
                    .any(|other| other.table != s.table && other.variable.eq_ignore_ascii_case(&s.variable)) {
                    return Err(Refusal::Ambiguous);
                }
                (words::spelled_choice(to), self.exported_choice(switch, choice, to)?)
            }
        };
        let mut edits = Edits::new(&it.doc, &it.tree);
        for group in found.chunk_by(|a, b| a.at == b.at) {
            let at = group[0].at;
            let raw = it.text(at);
            match group[0].usage {
                Usage::Key => edits.rekey(at, to),
                Usage::Before => edits.replace(at, string(raw, &format!("before {to}"))),
                Usage::Value => edits.replace(at, string(raw, to)),
                Usage::Word => {
                    let replacement = if raw.starts_with('"') { escaped(&word) } else { word.clone() };
                    if raw.starts_with('\'') && replacement.contains('\'') {
                        return Err(Refusal::InvalidName);
                    }
                    let mut changed = raw.to_string();
                    let start = it.tree.span(at).from;
                    for r in group.iter().rev() {
                        changed.replace_range((r.span.from - start) as usize..(r.span.to - start) as usize, &replacement);
                    }
                    edits.replace(at, changed);
                }
            }
        }
        self.verified(edits, export, Some((symbol, to)))
    }

    fn available(&self, name: &str, reuse: bool) -> Result<(), Refusal> {
        if !words::is_name(name) || words::is_own_name(name) || figure::is_reserved(name) || name.eq_ignore_ascii_case(stave_condition::draw::DRAW)
            || name.chars().any(char::is_control) {
            return Err(Refusal::InvalidName);
        }
        let it = self.intent;
        if it.variables().any(|(key, _)| key.eq_ignore_ascii_case(name)) || self.controls.words.values(name).is_some()
            || (!reuse && it.tree.path(it.tree.root(), &["when", name]).is_some()) {
            return Err(Refusal::Taken);
        }
        Ok(())
    }

    fn exported_choice(&self, switch: &str, choice: &str, to: &str) -> Result<Option<(String, Given)>, Refusal> {
        let expected = self.given.identity(switch).map_or(0, |id| id.values.len());
        let absent = || if expected == 0 { Ok(None) } else { Err(Refusal::NeedsExport) };
        let Some((doc, tree)) = &self.export else { return absent() };
        if !Self::editable(tree) {
            return Err(Refusal::InvalidExport);
        }
        let Some(options) = tree.get(tree.root(), "option") else { return absent() };
        let mut matches = tree.entries(options).filter(|(key, _)| key.eq_ignore_ascii_case(switch));
        let Some((_, table)) = matches.next() else { return absent() };
        if matches.next().is_some() || !tree.is_table(table) {
            return Err(Refusal::Ambiguous);
        }
        let Some(values) = tree.get(table, "values") else { return absent() };
        if !tree.is_table(values) || tree.len(values) != expected {
            return Err(Refusal::InvalidExport);
        }
        if tree.get(values, to).is_some() {
            return Err(Refusal::Taken);
        }
        let Some(at) = tree.get(values, choice) else { return absent() };
        let mut edits = Edits::new(doc, tree);
        edits.rekey(at, to);
        self.changed_export(edits).map(Some)
    }

    fn verified(&self, edits: Edits<'_, '_>, export: Option<(String, Given)>, rename: Option<(Symbol<'_>, &str)>) -> Result<Changed, Refusal> {
        let it = self.intent;
        if it.format.is_some_and(|id| it.integer(id) != Some(stave_schema::FORMAT.into())) {
            return Err(Refusal::InvalidVersion);
        }
        if !it.tree.faults().is_empty() {
            return Err(Refusal::Ambiguous);
        }
        let given = export.as_ref().map_or(&self.given, |(_, given)| given);
        let (description, ()) = edits.try_apply_with(|parsed| {
            self.check_rewrite(Intent::from_parsed(parsed), given, rename)
        })?;
        Ok(Changed { description, export: export.map(|(text, _)| text) })
    }

    fn check_rewrite(&self, after: Intent<'_>, given: &Given, rename: Option<(Symbol<'_>, &str)>) -> Result<(), Refusal> {
        let it = self.intent;
        if !after.tree.faults().is_empty() {
            return Err(Refusal::ChangedMeaning);
        }
        let new = Controls::read(&after, given);
        let keys = match rename {
            Some((Symbol::Switch(key), to)) => Some((key, to)),
            Some((Symbol::Choice { switch, .. }, _)) => Some((switch, switch)),
            _ => None,
        };
        if let Some((key, to)) = keys {
            let old = self.controls.switch_called(key).ok_or(Refusal::Missing)?;
            let changed = new.switch_called(to).ok_or(Refusal::ChangedMeaning)?;
            if old.default != changed.default || !old.values().eq(changed.values()) || old.variable != changed.variable {
                return Err(Refusal::ChangedMeaning);
            }
        }
        for (name, value) in &self.controls.named {
            let name = match rename {
                Some((Symbol::Condition(from), to)) if from == name => to,
                _ => name.as_str(),
            };
            if new.named.get(name).is_none_or(|next| next.meaning() != value.meaning()) {
                return Err(Refusal::ChangedMeaning);
            }
        }
        if !self.controls.looks.iter().map(|l| &l.steps).eq(new.looks.iter().map(|l| &l.steps))
            || !self.controls.faults.iter().map(|f| &f.wrong).eq(new.faults.iter().map(|f| &f.wrong)) {
            return Err(Refusal::ChangedMeaning);
        }
        let mut compared = std::collections::BTreeSet::new();
        let mut current = after.conditions().filter(|(site, _)| *site != Site::Definition);
        for (site, at) in it.conditions() {
            let Some(text) = it.string(at) else { continue };
            if site == Site::Definition {
                continue;
            }
            let (_, id) = current.next().ok_or(Refusal::ChangedMeaning)?;
            let next = after.string(id).ok_or(Refusal::ChangedMeaning)?;
            let pair = (text, next);
            if compared.contains(&pair) {
                continue;
            }
            let old = read(&pair.0, &self.controls.words, &self.controls.named);
            let back = read(&pair.1, &new.words, &new.named);
            match (old, back) {
                (Ok(a), Ok(b)) if a.meaning() == b.meaning() => {}
                (Err(_), Err(_)) if pair.0 == pair.1 => {}
                (Err(_), _) => return Err(Refusal::InvalidCondition(at)),
                _ => return Err(Refusal::ChangedMeaning),
            }
            compared.insert(pair);
        }
        if current.next().is_some() {
            return Err(Refusal::ChangedMeaning);
        }
        Ok(())
    }
}
