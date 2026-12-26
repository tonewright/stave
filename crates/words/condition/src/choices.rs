// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;
use std::sync::{Arc, OnceLock};

use fx_hash::FxMap;
use stave_table::NameKey;
use tacet::{Compare, Diagram};

use crate::look::{self, is_figure, is_reserved, FIGURE, VARIABLE};
use crate::words::{number, spelled_choice};
use crate::Space;

/// The words a mod's conditions are written in: the key each option is spelled by, the variable behind it, and the
/// names and values of its choices, in the order the options are told.
#[derive(Debug, Default, Clone)]
pub struct Choices {
    options: Vec<Known>,
    by_variable: FxMap<String, usize>,
    by_key: FxMap<String, String>,
    toggles: OnceLock<Vec<OnceLock<Diagram<bool>>>>,
    ranks: usize,
    space: OnceLock<Arc<Space>>,
    formerly: Vec<(NameKey, i32)>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Known {
    declared: Option<String>,
    key: Option<String>,
    names: Option<Vec<(String, i32)>>,
    values: Vec<i32>,
    rank: Option<usize>,
}

impl Choices {
    /// Whether both vocabularies resolve condition words and variable ranks identically.
    pub fn same_vocabulary(&self, other: &Self) -> bool {
        self.options == other.options && self.by_variable == other.by_variable && self.by_key == other.by_key
            && self.ranks == other.ranks && self.formerly == other.formerly
    }

    /// Choices that only step, with no names: how a record or a message spells a condition over a mod's variables
    /// within what its switches reach.
    pub fn stepping<'a>(steps: impl IntoIterator<Item = (&'a str, &'a [i32])>) -> Self {
        let mut out = Self::default();
        for (variable, values) in steps {
            out.steps(variable, values.iter().copied());
        }
        out
    }

    /// Each of `names` is a variable as the mod declares it, spelled so wherever a condition names it.
    pub fn declare<'a>(mut self, names: impl IntoIterator<Item = &'a str>) -> Self {
        for name in names {
            self.known(name).declared.get_or_insert_with(|| name.to_string());
        }
        self
    }

    /// The option whose variable is `variable` has the choices `named`, each a name and the value it stands for. One whose
    /// name reads as something else (another choice's, a number, one holding a quote) is spelled by its value.
    pub fn insert(&mut self, variable: &str, named: Vec<(String, i32)>) {
        let known = self.extend(variable, named.iter().map(|(_, value)| *value));
        known.names = Some(named);
    }

    /// An option, or a rider of one, steps `variable` among `values` too.
    pub fn steps(&mut self, variable: &str, values: impl IntoIterator<Item = i32>) {
        self.extend(variable, values);
    }

    fn extend(&mut self, variable: &str, values: impl IntoIterator<Item = i32>) -> &mut Known {
        self.space.take();
        let at = self.position(variable);
        let known = &mut self.options[at];
        known.declared.get_or_insert_with(|| variable.to_string());
        known.values.extend(values);
        if known.rank.is_none() {
            known.rank = Some(self.ranks);
            self.ranks += 1;
        }
        known
    }

    /// Replace all steps and names of one variable from `source`, preserving its rank and aliases.
    /// Returns false without changes if either vocabulary lacks steps for the variable.
    pub fn replace_steps(&mut self, variable: &str, source: &Self) -> bool {
        let Some(&at) = self.by_variable.get(folded(variable).as_ref()) else { return false };
        let Some(next) = source.find(variable) else { return false };
        let old = &mut self.options[at];
        if old.values.is_empty() || next.values.is_empty() {
            return false;
        }
        old.values.clone_from(&next.values);
        old.names.clone_from(&next.names);
        if let Some(test) = self.toggles.get_mut().and_then(|tests| tests.get_mut(at)) {
            test.take();
        }
        self.space.take();
        true
    }

    /// A condition spells the option whose variable is `variable` as `key`.
    pub fn alias(&mut self, key: &str, variable: &str) {
        if key != variable {
            self.by_key.insert(key.to_ascii_lowercase(), variable.to_string());
            self.known(variable).key = Some(key.to_string());
        }
    }

    /// What the options and their riders step, as one [`Space`].
    pub fn space(&self) -> &Space {
        self.space.get_or_init(|| {
            let steps = self.options.iter().filter_map(|known| Some((known.declared.as_deref()?, known.values.as_slice())));
            Arc::new(Space::new(steps))
        })
    }

    /// The values of the option whose variable is `variable`, in its order; `None` where none steps it.
    pub fn values(&self, variable: &str) -> Option<&[i32]> {
        self.space().values(variable)
    }

    /// The variable a condition's word stands for: an option's, or the word itself.
    pub fn variable<'s>(&'s self, word: &'s str) -> &'s str {
        match self.by_key.get(folded(word).as_ref()) {
            Some(variable) => variable,
            None if is_reserved(word) => VARIABLE,
            None => word,
        }
    }

    /// The option's key a condition spells `variable` with, else the variable as the mod declares it.
    pub fn key<'s>(&'s self, variable: &'s str) -> &'s str {
        let known = self.find(variable);
        match known.and_then(|known| known.key.as_deref().or(known.declared.as_deref())) {
            Some(key) if key != VARIABLE => key,
            _ if is_figure(variable) => FIGURE,
            _ => variable,
        }
    }

    /// The value a choice spelled `said` stands for on the option whose variable is `variable`, as [`choice_value`]
    /// reads it.
    pub fn value(&self, variable: &str, said: &str) -> Option<i32> {
        let named = self.names(variable).unwrap_or_default();
        choice_value(said, named.iter().map(|(name, value)| (name.as_str(), *value)))
    }

    /// The name of the choice `value` of the option whose variable is `variable`, where it has one.
    pub fn name(&self, variable: &str, value: i32) -> Option<&str> {
        self.names(variable)?.iter().find(|(_, held)| *held == value).map(|(name, _)| name.as_str())
    }

    /// Each choice's name and value of the option whose variable is `variable`; `None` for a numbered one.
    pub fn names(&self, variable: &str) -> Option<&[(String, i32)]> {
        self.find(variable)?.names.as_deref()
    }

    /// The values `on` and `off` stand for on the option whose variable is `variable`, where those are its two choices.
    pub fn toggle(&self, variable: &str) -> Option<(i32, i32)> {
        Self::pair(self.find(variable)?)
    }

    fn pair(option: &Known) -> Option<(i32, i32)> {
        let [(a, first), (b, second)] = option.names.as_deref()? else { return None };
        match (a.as_str(), b.as_str()) {
            ("on", "off") => Some((*first, *second)),
            ("off", "on") => Some((*second, *first)),
            _ => None,
        }
    }

    pub(crate) fn on(&self, variable: &str) -> Option<Diagram<bool>> {
        let at = *self.by_variable.get(folded(variable).as_ref())?;
        let (on, _) = Self::pair(&self.options[at])?;
        let cache = self.toggles.get_or_init(|| self.options.iter().map(|_| OnceLock::new()).collect());
        Some(cache[at].get_or_init(|| Diagram::compare(variable, Compare::Eq, on)).clone())
    }

    pub(crate) fn rank(&self, variable: &str) -> usize {
        self.find(variable).and_then(|known| known.rank).unwrap_or(usize::MAX)
    }

    pub(crate) fn spelled(&self, variable: &str, value: i32) -> String {
        let back = |name: &&str| is_figure(variable) || (self.value(variable, name) == Some(value) && !name.contains('"'));
        match self.name(variable, value).filter(back) {
            Some(name) => spelled_choice(name),
            None => is_figure(variable).then(|| look::spelled(value)).flatten().unwrap_or_else(|| value.to_string()),
        }
    }

    pub(crate) fn formerly(&self) -> &[(NameKey, i32)] {
        &self.formerly
    }

    pub(crate) fn called_before(&mut self, names: impl IntoIterator<Item = NameKey>, value: i32) {
        self.formerly.extend(names.into_iter().map(|key| (key, value)));
    }

    fn find(&self, variable: &str) -> Option<&Known> {
        self.by_variable.get(folded(variable).as_ref()).map(|at| &self.options[*at])
    }

    fn known(&mut self, variable: &str) -> &mut Known {
        let at = self.position(variable);
        &mut self.options[at]
    }

    fn position(&mut self, variable: &str) -> usize {
        let at = *self.by_variable.entry(variable.to_ascii_lowercase()).or_insert_with(|| {
            self.options.push(Known::default());
            if let Some(tests) = self.toggles.get_mut() {
                tests.push(OnceLock::new());
            }
            self.options.len() - 1
        });
        if let Some(tests) = self.toggles.get_mut() {
            tests[at].take();
        }
        at
    }
}

/// What a choice spelled `said` stands for among `named`, each choice's name with its value: the number it reads as,
/// else the value of the choice so named. No choice's name reads as a number, so the two never meet.
pub fn choice_value<'n>(said: &str, named: impl IntoIterator<Item = (&'n str, i32)>) -> Option<i32> {
    number(said).or_else(|| named.into_iter().find(|(name, _)| *name == said).map(|(_, value)| value))
}

/// Lowercase ASCII letters in a switch or variable name. Borrow names already in that form.
pub fn folded(name: &str) -> Cow<'_, str> {
    match name.bytes().any(|b| b.is_ascii_uppercase()) {
        true => Cow::Owned(name.to_ascii_lowercase()),
        false => Cow::Borrowed(name),
    }
}
