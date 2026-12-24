// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_locale::Locale;

use crate::Wording;

/// What a switch's choices are called: the keys they are spelled by, and what its `names` states they are shown as. Two
/// are equal where their choices are called alike, whether they are spelled on and off or by numbers.
#[derive(Debug, Clone, Default)]
pub struct ChoiceNames {
    keys: Vec<(i32, String)>,
    stated: Vec<(i32, Wording)>,
    on: Option<i32>,
}

impl PartialEq for ChoiceNames {
    fn eq(&self, other: &Self) -> bool {
        (&self.keys, &self.stated) == (&other.keys, &other.stated)
    }
}

impl ChoiceNames {
    /// Those of a switch whose choices are spelled by `keys`, by the value each stands for; a blank one spells none.
    pub fn keyed(keys: impl IntoIterator<Item = (i32, String)>) -> ChoiceNames {
        ChoiceNames { keys: keys.into_iter().filter(|(_, key)| !key.is_empty()).collect(), ..ChoiceNames::default() }
    }

    /// Them with what `names` states each value is shown as, the first of each value, in the values' order; `on`
    /// is the value an on-off switch is on at, none for any other switch.
    pub fn stating(mut self, stated: impl IntoIterator<Item = (i32, Wording)>, on: Option<i32>) -> ChoiceNames {
        self.stated = stated.into_iter().filter(|(_, said)| !said.is_empty()).collect();
        self.stated.sort_by_key(|(value, _)| *value);
        self.stated.dedup_by_key(|(value, _)| *value);
        self.on = on;
        self
    }

    /// Them spelled by the keys of `other`, on and off no longer where it has any.
    pub fn keyed_as(self, other: &ChoiceNames) -> ChoiceNames {
        ChoiceNames { keys: other.keys.clone(), on: self.on.filter(|_| other.keys.is_empty()), ..self }
    }

    /// Them spelled on and off, on at `on`.
    pub fn switched_on(self, on: i32) -> ChoiceNames {
        ChoiceNames { on: Some(on), ..self }
    }

    /// Them shown as `other` states.
    pub fn stated_as(self, other: &ChoiceNames) -> ChoiceNames {
        ChoiceNames { stated: other.stated.clone(), ..self }
    }

    /// The keys the choices are spelled by, by value; none for an on-off switch's or numbers.
    pub fn keys(&self) -> &[(i32, String)] {
        &self.keys
    }

    /// What `names` states they are shown as, by value, each once, in the values' order.
    pub fn stated(&self) -> &[(i32, Wording)] {
        &self.stated
    }

    /// The value an on-off switch is on at, as its description states it; none for any other switch.
    pub fn on(&self) -> Option<i32> {
        self.on
    }

    /// Whether no choice is called anything.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty() && self.stated.is_empty()
    }

    /// What the choice at `value` is stated to be shown as, nothing where it is not.
    pub fn of(&self, value: i32) -> Option<&Wording> {
        self.stated.iter().find(|(other, _)| *other == value).map(|(_, said)| said)
    }

    /// The key the choice at `value` is spelled by.
    pub fn key(&self, value: i32) -> Option<&str> {
        self.keys.iter().find(|(other, _)| *other == value).map(|(_, key)| key.as_str())
    }

    /// What a reader of `locale` is shown the choice at `value` as: what is stated, else its key.
    pub fn shown(&self, value: i32, locale: Locale) -> Option<&str> {
        self.of(value).and_then(|said| said.shown(locale)).or_else(|| self.key(value))
    }

    /// What a rename by a reader of `locale` moves of the choice at `value`: its own stated text, or its key where no
    /// choice is stated to be shown as anything.
    pub fn own(&self, value: i32, locale: Locale) -> Option<&str> {
        if self.stated.is_empty() {
            self.key(value)
        } else {
            self.of(value)?.own(locale)
        }
    }

    /// What a reader of `locale` is shown each choice as, in the values' order.
    pub fn listed(&self, locale: Locale) -> Vec<(i32, String)> {
        let keys = self.keys.iter().map(|(value, _)| *value);
        let values: std::collections::BTreeSet<i32> = self.stated.iter().map(|(value, _)| *value).chain(keys).collect();
        values.into_iter().filter_map(|value| Some((value, self.shown(value, locale)?.to_string()))).collect()
    }

    /// What a rename by a reader of `locale` moves of each choice, as [`Self::own`], in the values' order.
    pub fn own_listed(&self, locale: Locale) -> Vec<(i32, String)> {
        let named = self.listed(locale).into_iter();
        named.filter_map(|(value, _)| Some((value, self.own(value, locale)?.to_string()))).collect()
    }
}
