// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Figure`, the figure a body is in: read like a switch the game sets, its values the figures the object's table
//! names and the forms its game ships. Which those are, a caller supplies ([`Choices::figures`], [`Choices::forms`]).

use std::collections::BTreeMap;

use stave_table::NameKey;
use tacet::{Compare, Condition, Diagram, Values};

pub use crate::look::{form_name, is_figure, is_reserved, Look, FIGURE, FORM_BASE, UNTOLD, USUAL, VARIABLE};

use crate::held::{joined, Held, TooLarge};
use crate::look::tableless;
use crate::words::{is_number, spelled_choice, words, Role};
use crate::Choices;

/// A shipped form as `Figure` reads it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FormNames {
    /// Its id.
    pub id: u32,
    /// Every name it is called by.
    pub names: Vec<String>,
    /// The keys of the names it was called by before.
    pub formerly: Vec<NameKey>,
}

/// What a condition says of `Figure` that its author likely did not mean.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Doubts {
    /// Each figure name the table lacks, once, in the order written: it holds nowhere.
    pub unknown: Vec<String>,
    /// Whether it holds `Figure` at the figures it is not, so a figure the table gains later would hold too until the
    /// condition is written again as the figures it holds in.
    pub negated: bool,
}

impl Choices {
    /// `Figure` reads among `names`, the object's figures in its table's order.
    pub fn figures<'n>(&mut self, names: impl IntoIterator<Item = &'n str>) {
        self.alias(FIGURE, VARIABLE);
        let named: Vec<(String, i32)> = names.into_iter().zip(1..).map(|(name, value)| (name.to_string(), value)).collect();
        if !named.is_empty() {
            self.insert(VARIABLE, named);
        }
    }

    /// `Figure` reads among `forms` too, beside the figures [`Choices::figures`] gave; a name a figure holds too reads as
    /// both, and a name no form or figure holds as the form whose `formerly` holds its key. Where there are no figures,
    /// the usual look ([`UNTOLD`]) is a value of its own, as a condition holds there only what it says.
    pub fn forms(&mut self, forms: impl IntoIterator<Item = FormNames>) {
        self.alias(FIGURE, VARIABLE);
        let mut named: Vec<(String, i32)> = self.names(VARIABLE).map(<[_]>::to_vec).unwrap_or_default();
        for FormNames { id, names, formerly } in forms {
            let value = Look::Form(id).value();
            self.called_before(formerly, value);
            for name in names {
                if !named.iter().any(|(held, at)| *held == name && *at == value) {
                    named.push((name, value));
                }
            }
        }
        if !named.is_empty() {
            let usual = named.iter().all(|(_, value)| matches!(Look::of(*value), Look::Form(_)));
            self.insert(VARIABLE, named);
            if usual {
                self.steps(VARIABLE, [UNTOLD]);
            }
        }
    }
}

/// Where `Figure` is one of the table's figures `values`.
pub fn in_figures(values: impl IntoIterator<Item = i32>) -> Condition {
    Condition::of(&among(values))
}

/// Where `Figure` is the usual look or a figure of `table` that is not among `values`: the rest of the figure axis, which
/// holds no form.
pub fn outside_figures(table: &[i32], values: &[i32]) -> Condition {
    Condition::of(&among(table.iter().copied().filter(|value| !values.contains(value)).chain([UNTOLD])))
}

/// Where `Figure` is one of the forms `ids` names.
pub fn in_forms(ids: impl IntoIterator<Item = u32>) -> Condition {
    Condition::of(&among(ids.into_iter().map(|id| Look::Form(id).value())))
}

/// `when` in the forms `ids` names as in the usual look: a plain sheet's states given back where its answer left them
/// to a form's.
pub fn formless(when: &Condition, ids: impl IntoIterator<Item = u32>) -> Condition {
    let carved = in_forms(ids);
    if carved.is_never() || !tests_figure(when) {
        return when.clone();
    }
    Condition::of(&carved.meaning().select(&when.meaning().fixed(VARIABLE, UNTOLD), when.meaning()))
}

/// `when` at any figure, a press being told none: `None` where it then holds whatever else is so.
pub fn in_any_figure(when: Condition) -> Option<Condition> {
    let any = if tests_figure(&when) { Condition::of(&when.meaning().exists(is_figure)) } else { when };
    Some(any).filter(|any| !any.is_always())
}

/// Whether `when` holds nowhere in the usual look: a form's answer, never the ordinary one's.
pub fn only_in_forms(when: &Condition) -> bool {
    when.meaning().fixed(VARIABLE, UNTOLD).is_never()
}

/// Whether `when` holds only where `Figure` is a form: never in the usual look nor at a figure of the object's table.
pub fn at_forms_alone(when: &Condition) -> bool {
    !when.meaning().meets(&Diagram::compare(VARIABLE, Compare::Lt, FORM_BASE))
}

/// Whether `when` holds otherwise at one of the table's `figures` (their values) than in the usual look: an answer a
/// figure has of its own, which a record spells by no word. A figure answering as the forms of its name do gives their
/// answer, not one of its own.
pub fn tells_figures(when: &Condition, figures: impl IntoIterator<Item = i32>, choices: &Choices) -> bool {
    let usual = when.meaning().fixed(VARIABLE, UNTOLD);
    let sharing = sharing(choices);
    figures.into_iter().any(|figure| {
        let at = when.meaning().fixed(VARIABLE, figure);
        at != usual && !sharing.iter().any(|(held, forms)| *held == figure && forms.iter().all(|form| when.meaning().fixed(VARIABLE, *form) == at))
    })
}

/// `when` with each figure a form's name reads too answering as those forms all do, so a place holds the whole of a
/// name or none of it, as a description can say no less.
pub fn by_whole_names(when: &Condition, choices: &Choices) -> Condition {
    sharing(choices).into_iter().fold(when.clone(), |when, (figure, forms)| {
        let answer = forms.iter().fold(Diagram::always(), |all, form| all.and(&when.meaning().fixed(VARIABLE, *form)));
        answering(&when, figure, &answer)
    })
}

/// `when` with each figure a form's name reads too answering as the usual look does: what a record, which names no
/// figure, says of it.
pub fn of_looks_alone(when: &Condition, choices: &Choices) -> Condition {
    sharing(choices).into_iter().fold(when.clone(), |when, (figure, _)| {
        let answer = when.meaning().fixed(VARIABLE, UNTOLD);
        answering(&when, figure, &answer)
    })
}

/// `state` with a figure a form's name reads too shown as that form: what a description says of the one it says of the
/// other.
pub fn shown_as_its_form(state: &BTreeMap<String, i32>, choices: &Choices) -> BTreeMap<String, i32> {
    let sharing = sharing(choices);
    let form = |value: i32| sharing.iter().find(|(figure, _)| *figure == value).map_or(value, |(_, forms)| forms[0]);
    state.iter().map(|(variable, value)| (variable.clone(), if is_figure(variable) { form(*value) } else { *value })).collect()
}

/// Each figure of `choices` a form shares its name with, and those forms, by their values.
pub fn sharing(choices: &Choices) -> Vec<(i32, Vec<i32>)> {
    let named = choices.names(VARIABLE).unwrap_or_default();
    let forms = |name: &str| named.iter().filter(|(held, value)| held == name && matches!(Look::of(*value), Look::Form(_))).map(|(_, value)| *value).collect::<Vec<i32>>();
    named.iter().filter(|(_, value)| matches!(Look::of(*value), Look::Figure(_))).map(|(name, value)| (*value, forms(name))).filter(|(_, forms)| !forms.is_empty()).collect()
}

/// Whether `state` puts `Figure` anywhere but the usual look: at a figure of the table or at a form.
pub fn figured(state: &BTreeMap<String, i32>) -> bool {
    state.iter().any(|(variable, value)| is_figure(variable) && Look::of(*value) != Look::Usual)
}

/// Whether `state` puts `Figure` at a form.
pub fn formed(state: &BTreeMap<String, i32>) -> bool {
    state.iter().any(|(variable, value)| is_figure(variable) && matches!(Look::of(*value), Look::Form(_)))
}

/// Whether the condition `text` names `Figure` among `choices`, whatever figure or form it names with it.
pub fn mentions(text: &str, choices: &Choices) -> bool {
    text.as_bytes().windows(FIGURE.len()).any(|s| s.eq_ignore_ascii_case(FIGURE.as_bytes())) &&
        words(text).iter().any(|w| w.role == Role::Variable && is_figure(choices.variable(w.text)))
}

pub(crate) fn among(values: impl IntoIterator<Item = i32>) -> Diagram<bool> {
    Diagram::within(VARIABLE, &Values::of(values))
}

pub(crate) fn named(choices: &Choices, said: &str) -> Result<Vec<i32>, String> {
    if is_number(said) {
        return Err(format!("{FIGURE} is compared with a figure's name, never a number: `{said}`"));
    }
    let Some(named) = choices.names(VARIABLE).filter(|named| !named.is_empty()) else {
        return Ok(tableless(said).into_iter().collect());
    };
    let held: Vec<i32> = named.iter().filter(|(name, _)| name == said).map(|(_, value)| *value).collect();
    if !held.is_empty() || choices.formerly().is_empty() {
        return Ok(held);
    }
    let key = NameKey::of(said);
    Ok(choices.formerly().iter().filter(|(had, _)| *had == key).map(|(_, value)| *value).collect())
}

pub(crate) fn told(held: Held, choices: &Choices) -> Result<Held, TooLarge> {
    if !held.meaning().tests(is_figure) {
        return Ok(held);
    }
    let every = told_values(choices);
    if every.is_empty() {
        return Ok(held);
    }
    let table = Held::of(among(every), false);
    let untold = asked(choices).into_iter().map(|figure| held.fixed(VARIABLE, figure)).collect::<Vec<Held>>();
    let untold = if untold.is_empty() { held.clone() } else { joined(untold, Held::and)? };
    table.and(&held).or(&table.not().and(&untold)).bounded()
}

pub(crate) fn doubts(text: &str, raw: &Diagram<bool>, choices: &Choices) -> Doubts {
    let mut out = Doubts::default();
    for w in words(text).iter().filter(|w| w.role == Role::Value && w.of.is_some_and(|of| is_figure(choices.variable(of)))) {
        if named(choices, w.text).is_ok_and(|values| values.is_empty()) && !out.unknown.iter().any(|unknown| unknown == w.text) {
            out.unknown.push(w.text.to_string());
        }
    }
    let usual = raw.fixed(VARIABLE, UNTOLD);
    let past = |held: &Diagram<bool>| !usual.and(&held.not()).is_never();
    let asked = asked(choices);
    out.negated = !told_values(choices).is_empty() && if asked.is_empty() { past(raw) } else { asked.into_iter().any(|figure| past(&raw.fixed(VARIABLE, figure))) };
    out
}

pub(crate) fn whole_names(choices: &Choices, mut held: Vec<i32>) -> Vec<i32> {
    for (figure, forms) in sharing(choices) {
        let another = held.iter().any(|value| matches!(Look::of(*value), Look::Form(_)));
        if another && !forms.iter().all(|form| held.contains(form)) {
            held.retain(|value| *value != figure);
        }
    }
    held
}

pub(crate) fn spelled_set(choices: &Choices, values: &[i32]) -> Vec<String> {
    let mut carried: BTreeMap<&str, Vec<i32>> = BTreeMap::new();
    for (name, value) in choices.names(VARIABLE).unwrap_or_default() {
        carried.entry(name).or_default().push(*value);
    }
    let mut shared: Vec<(&str, Vec<i32>)> = carried.into_iter().filter(|(_, carried)| carried.len() > 1).collect();
    shared.iter_mut().for_each(|(_, carried)| carried.sort_unstable());
    shared.sort_by_key(|(_, carried)| std::cmp::Reverse(carried.len()));
    let mut left: Vec<i32> = values.to_vec();
    let mut out: Vec<(i32, String)> = Vec::new();
    for (name, carried) in shared {
        if carried.iter().all(|value| left.contains(value)) {
            left.retain(|value| !carried.contains(value));
            out.push((carried[0], spelled_choice(name)));
        }
    }
    out.extend(left.into_iter().map(|value| (value, choices.spelled(VARIABLE, value))));
    out.sort_by_key(|(first, _)| *first);
    out.into_iter().map(|(_, word)| word).collect()
}

fn tests_figure(when: &Condition) -> bool {
    when.variables().iter().any(|variable| is_figure(variable))
}

fn answering(when: &Condition, figure: i32, answer: &Diagram<bool>) -> Condition {
    Condition::of(&Diagram::compare(VARIABLE, Compare::Eq, figure).select(answer, when.meaning()))
}

fn told_values(choices: &Choices) -> Vec<i32> {
    let mut values: Vec<i32> = choices.names(VARIABLE).unwrap_or_default().iter().map(|(_, value)| *value).collect();
    values.sort_unstable();
    values.dedup();
    values
}

fn asked(choices: &Choices) -> Vec<i32> {
    let shared = sharing(choices);
    told_values(choices).into_iter().filter(|value| matches!(Look::of(*value), Look::Figure(_)) && !shared.iter().any(|(figure, _)| figure == value)).collect()
}

#[cfg(test)]
mod tests;
