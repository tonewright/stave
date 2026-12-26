// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};

use stave_condition::figure::is_reserved;
use stave_condition::words::{is_own_name, number};
use stave_condition::{choice_value, Stepped};
use stave_doc::{Id, Shape};
use stave_intent::{Intent, Opt};
use stave_schema::{DOES, KINDS, RIDER};
use stave_wording::Wording;
use tacet::Condition;

use crate::shape::{integer, said};
use crate::{Binding, Controls, Given, Identity, Wrong};

/// An `[option.<key>]`: a variable of the mod a press steps through its choices.
#[derive(Debug, Clone, PartialEq)]
pub struct Switch {
    /// Its table in the description.
    pub table: Id,
    /// What the description calls it.
    pub key: String,
    /// The mod's variable behind it: its key, where the export says no other.
    pub variable: String,
    /// `name`: what a screen calls it.
    pub name: Wording,
    /// Its choices, in the order a press steps through them.
    pub choices: Vec<Choice>,
    /// The value it rests at, which need be none of its choices.
    pub default: i32,
    /// The value it is on at, where it states no choices and so is a switch of `on` and `off`.
    pub on: Option<i32>,
    /// `kind`: what moves it in the mod; where it states none, [`Kind::Cycle`] with a `key` and [`Kind::Menu`] without.
    pub kind: Kind,
    /// `when`: where a press of it is taken; none for everywhere.
    pub when: Option<Condition>,
    pub binding: Binding,
    /// `also`: the variables the same press moves beside its own; one whose `values` do not read stays at its default.
    pub also: Vec<Rider>,
    /// `follows`: the folders of other mods that move it too.
    pub follows: Vec<String>,
    /// `does`: what it decides that nothing else of the description says, `drives` or `hides`.
    pub does: Vec<String>,
}

/// One choice of a switch.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    /// The value of the variable it stands for.
    pub value: i32,
    /// How the description spells it: its name, or its number.
    pub spelled: String,
    /// `names.<choice>`: what a screen calls it.
    pub name: Wording,
    /// `picture` and `hint` of `[option.<key>.<choice>]`: the picture's file, and a line shown while it is chosen.
    pub picture: Option<String>,
    pub hint: Wording,
}

/// What moves a switch in the mod.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Kind {
    /// A key steps through its choices.
    #[default]
    Cycle,
    /// A key flips it between two.
    Toggle,
    /// The mod's own menu, or nothing but its saved state.
    Menu,
    /// What the game draws.
    Detected,
}

impl Kind {
    /// As a description spells it.
    pub fn word(self) -> &'static str {
        KINDS[self as usize]
    }

    /// The kind `word` spells.
    pub fn of_word(word: &str) -> Option<Self> {
        [Self::Cycle, Self::Toggle, Self::Menu, Self::Detected].into_iter().find(|kind| kind.word() == word)
    }
}

/// A variable a switch moves beside its own, at the same position. A list shorter than the switch's holds its last value
/// at every later one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rider {
    pub variable: String,
    pub values: Vec<i32>,
    pub default: i32,
}

impl Switch {
    /// The values its choices stand for, in their order.
    pub fn values(&self) -> impl Iterator<Item = i32> + '_ {
        self.choices.iter().map(|choice| choice.value)
    }

    /// Whether each of its choices has a name of its own, so is neither a number nor `on` and `off`.
    pub fn is_called(&self) -> bool {
        self.on.is_none() && !self.is_numbered()
    }

    fn is_numbered(&self) -> bool {
        self.choices.iter().all(|choice| number(&choice.spelled).is_some())
    }

    /// The choice a description spells `said`, by its name or its number.
    pub fn choice(&self, said: &str) -> Option<&Choice> {
        let value = choice_value(said, self.choices.iter().map(|choice| (choice.spelled.as_str(), choice.value)))?;
        self.choices.iter().find(|choice| choice.value == value)
    }

    /// The value of the choice each key of `names` is for: a choice as it is spelled, or by its number where it
    /// [has no name of its own](Self::is_called). Asked of all the keys at once, as the choices are gone through once.
    pub fn named(&self) -> impl Fn(&str) -> Option<i32> + '_ {
        let numbered = !self.is_called();
        let spelled: BTreeMap<&str, i32> = self.choices.iter().rev().map(|choice| (choice.spelled.as_str(), choice.value)).collect();
        let values: BTreeSet<i32> = self.values().filter(|_| numbered).collect();
        move |key| spelled.get(key).copied().or_else(|| number(key).filter(|value| values.contains(value)))
    }

    /// It as a [`stave_condition::Space`] reads it, `values` holding [`Self::values`].
    pub fn stepped<'a>(&'a self, values: &'a [i32]) -> Stepped<'a> {
        Stepped { variable: &self.variable, values, also: self.also.iter().map(|rider| (rider.variable.as_str(), rider.values.as_slice())).collect() }
    }
}

impl Controls {
    pub(crate) fn switch(&mut self, intent: &Intent<'_>, option: &Opt, given: &Given) {
        let key = intent.key(option.table).to_string();
        let identity = given.identity(&key);
        let variable = identity.and_then(|identity| identity.variable.clone()).unwrap_or_else(|| key.clone());
        if is_own_name(&variable) {
            self.by_key.insert(key.to_ascii_lowercase(), None);
            return self.fault(option.table, Wrong::OwnName(variable));
        }
        if is_reserved(&key) {
            self.fault(option.table, Wrong::Figure);
        }
        let read = valued(intent, option.choices, identity);
        let stuck = read.is_err();
        let choices = read.unwrap_or_else(|(at, wrong)| {
            self.fault(at.unwrap_or(option.table), wrong);
            placed(intent, option.choices, identity)
        });
        let told = self.faults.len();
        let on = choices.iter().find(|choice| option.choices.is_none() && choice.spelled == "on").map(|choice| choice.value);
        let first = choices.first().map_or(0, |choice| choice.value);
        let mut out = Switch {
            table: option.table,
            key,
            variable,
            name: Wording::default(),
            choices,
            default: on.unwrap_or(first),
            on,
            kind: Kind::default(),
            when: None,
            binding: Binding::default(),
            also: Vec::new(),
            follows: Vec::new(),
            does: Vec::new(),
        };
        if let Some(at) = option.default {
            let said = said(intent, at);
            match choice_value(&said, out.choices.iter().map(|choice| (choice.spelled.as_str(), choice.value))) {
                Some(value) => out.default = value,
                None => self.fault(at, Wrong::NoChoice { switch: out.key.clone(), said }),
            }
        }
        let mut kind = None;
        for &at in &option.stated {
            match intent.key(at) {
                "name" => out.name = self.wording(intent, at),
                "names" => self.names(intent, &mut out, at),
                "also" => out.also = self.list(intent, at).unwrap_or_default().into_iter().filter_map(|one| self.rider(intent, one)).collect(),
                "kind" => {
                    kind = intent.string(at).and_then(|word| Kind::of_word(&word));
                    if kind.is_none() {
                        self.fault(at, Wrong::NotAmong { said: said(intent, at), words: KINDS });
                    }
                }
                "follows" => out.follows = self.texts(intent, at),
                "does" => out.does = self.does(intent, at),
                _ => self.bound(intent, &mut out.binding, at),
            }
        }
        out.kind = kind.unwrap_or(if out.binding.forward.is_empty() { Kind::Menu } else { Kind::Cycle });
        if !option.content.is_empty() {
            self.shown(intent, &mut out, option);
        }
        if stuck {
            self.faults.truncate(told);
        }
        self.register(out, stuck);
    }

    pub(crate) fn register(&mut self, out: Switch, stuck: bool) {
        self.words.alias(&out.key, &out.variable);
        match out.is_numbered() {
            true => self.words.steps(&out.variable, out.values()),
            false => self.words.insert(&out.variable, out.choices.iter().map(|choice| (choice.spelled.clone(), choice.value)).collect()),
        }
        self.by_key.insert(out.key.to_ascii_lowercase(), (!stuck).then_some(self.switches.len()));
        if stuck {
            self.stuck.push(out);
        } else {
            self.switches.push(out);
        }
    }

    fn does(&mut self, intent: &Intent<'_>, at: Id) -> Vec<String> {
        let mut out = Vec::new();
        for one in self.list(intent, at).unwrap_or_default() {
            match intent.string(one).filter(|word| DOES.contains(&word.as_ref())) {
                Some(word) => out.push(word.into_owned()),
                None => self.fault(one, Wrong::NotAmong { said: said(intent, one), words: DOES }),
            }
        }
        out
    }

    fn names(&mut self, intent: &Intent<'_>, switch: &mut Switch, at: Id) {
        if !intent.tree.is_table(at) {
            return self.fault(at, Wrong::NotTable);
        }
        let mut said: BTreeMap<i32, Wording> = BTreeMap::new();
        let named = switch.named();
        for (key, one) in intent.tree.entries(at) {
            match named(key) {
                Some(value) => first(&mut said, value, self.wording(intent, one)),
                None => self.fault(one, Wrong::NoChoice { switch: switch.key.clone(), said: key.to_string() }),
            }
        }
        drop(named);
        switch.choices.iter_mut().for_each(|choice| choice.name = said.get(&choice.value).cloned().unwrap_or_default());
    }

    fn shown(&mut self, intent: &Intent<'_>, switch: &mut Switch, option: &Opt) {
        let (mut pictures, mut hints): (BTreeMap<i32, String>, BTreeMap<i32, Wording>) = Default::default();
        let spelled: BTreeMap<&str, i32> = switch.choices.iter().rev().map(|choice| (choice.spelled.as_str(), choice.value)).collect();
        let values: BTreeSet<i32> = switch.values().collect();
        for content in &option.content {
            let key = intent.key(content.table);
            let Some(value) = number(key).filter(|value| values.contains(value)).or_else(|| spelled.get(key).copied()) else {
                self.fault(content.table, Wrong::NoChoice { switch: switch.key.clone(), said: key.to_string() });
                continue;
            };
            if let Some(file) = content.picture.and_then(|at| self.text(intent, at)).filter(|file| !file.is_empty()) {
                pictures.entry(value).or_insert(file);
            }
            if let Some(at) = content.hint {
                first(&mut hints, value, self.wording(intent, at));
            }
        }
        for choice in &mut switch.choices {
            choice.picture = pictures.get(&choice.value).cloned();
            choice.hint = hints.get(&choice.value).cloned().unwrap_or_default();
        }
    }

    fn rider(&mut self, intent: &Intent<'_>, at: Id) -> Option<Rider> {
        let tree = &intent.tree;
        self.table(intent, at, RIDER)?;
        let Some(variable) = tree.get(at, "variable") else {
            self.fault(at, Wrong::Lacks("variable"));
            return None;
        };
        let name = self.text(intent, variable)?;
        if is_own_name(&name) {
            self.fault(variable, Wrong::OwnName(name));
            return None;
        }
        let default = tree.get(at, "default").and_then(|at| self.whole(intent, at)).unwrap_or(0);
        let stepped = match tree.get(at, "values") {
            Some(values) => self.every(intent, values, |out, one| out.whole(intent, one)).filter(|stepped| !stepped.is_empty() || {
                self.fault(values, Wrong::NoChoices);
                false
            }),
            None => {
                self.fault(at, Wrong::Lacks("values"));
                None
            }
        };
        Some(Rider { variable: name, values: stepped.unwrap_or_else(|| vec![default]), default })
    }
}

fn first(said: &mut BTreeMap<i32, Wording>, value: i32, one: Wording) {
    let held = said.entry(value).or_default();
    if held.is_empty() {
        *held = one;
    }
}

const ON_OFF: [(&str, i32); 2] = [("on", 1), ("off", 0)];

fn valued(intent: &Intent<'_>, listed: Option<Id>, identity: Option<&Identity>) -> Result<Vec<Choice>, (Option<Id>, Wrong)> {
    let exported = identity.map(|identity| identity.values.as_slice()).filter(|values| !values.is_empty());
    let one = |spelled: String, value: i32| Choice { value, spelled, name: Wording::default(), picture: None, hint: Wording::default() };
    let Some(listed) = listed else {
        let on_off = |values: &[(String, i32)]| values.len() == 2 && ON_OFF.iter().all(|(name, _)| values.iter().any(|(held, _)| held == name));
        return match exported {
            None => Ok(ON_OFF.iter().map(|(name, value)| one(name.to_string(), *value)).collect()),
            Some(values) if on_off(values) => Ok(values.iter().map(|(name, value)| one(name.clone(), *value)).collect()),
            Some(values) => Err((None, Wrong::NotOnOff(values.iter().map(|(name, _)| format!("`{name}`")).collect::<Vec<_>>().join(", ")))),
        };
    };
    if intent.tree.shape(listed) != Shape::Array {
        return Err((Some(listed), Wrong::NotList));
    }
    if intent.tree.is_empty(listed) {
        return Err((Some(listed), Wrong::NoChoices));
    }
    let mut numbers: Vec<i32> = Vec::new();
    let mut names: Vec<(Id, String)> = Vec::new();
    for at in intent.tree.children(listed) {
        let name = intent.string(at);
        match (integer(intent, at).or_else(|| number(name.as_deref()?)), name) {
            (Some(value), _) => numbers.push(value),
            (None, Some(name)) => names.push((at, name.into_owned())),
            (None, None) => return Err((Some(at), Wrong::NoName)),
        }
    }
    if names.is_empty() {
        return Ok(numbers.into_iter().map(|value| one(value.to_string(), value)).collect());
    }
    if !numbers.is_empty() {
        return Err((Some(listed), Wrong::Mixed));
    }
    if let Some(exported) = exported {
        let exported: BTreeMap<&str, i32> = exported.iter().rev().map(|(name, value)| (name.as_str(), *value)).collect();
        let valued = |(at, name): (Id, String)| match exported.get(name.as_str()) {
            Some(value) => Ok(one(name, *value)),
            None => Err((Some(at), Wrong::Unexported(name))),
        };
        return names.into_iter().map(valued).collect();
    }
    let on_off = names.len() == 2 && ON_OFF.iter().all(|(name, _)| names.iter().any(|(_, said)| said == name));
    let placed = |((_, name), place): ((Id, String), i32)| {
        let value = if on_off { i32::from(name == "on") } else { place };
        one(name, value)
    };
    Ok(names.into_iter().zip(0..).map(placed).collect())
}

fn placed(intent: &Intent<'_>, listed: Option<Id>, identity: Option<&Identity>) -> Vec<Choice> {
    let spelled: Vec<String> = match listed {
        None => ON_OFF.iter().map(|(name, _)| name.to_string()).collect(),
        Some(one) if intent.tree.shape(one) != Shape::Array => vec![said(intent, one)],
        Some(all) => intent.tree.children(all).map(|one| said(intent, one)).collect(),
    };
    let on_off = ON_OFF.iter().filter(|_| listed.is_none()).copied();
    let exported = identity.into_iter().flat_map(|identity| &identity.values).map(|(name, value)| (name.as_str(), *value));
    let known: Vec<(&str, i32)> = exported.chain(on_off).collect();
    let stands = |name: &str| known.iter().find(|(held, _)| *held == name).map(|(_, value)| *value).or_else(|| number(name));
    let taken: BTreeSet<i32> = known.iter().map(|(_, value)| *value).chain(spelled.iter().filter_map(|name| stands(name))).collect();
    let mut free = (0..).filter(|value| !taken.contains(value));
    let one = |spelled: String| Choice { value: stands(&spelled).or_else(|| free.next()).unwrap_or_default(), spelled, name: Wording::default(), picture: None, hint: Wording::default() };
    spelled.into_iter().map(one).collect()
}

#[cfg(test)]
mod tests;
