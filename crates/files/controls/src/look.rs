// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_condition::Named;
use stave_doc::{Id, Shape};
use stave_intent::{Intent, LookStep};
use stave_wording::Wording;
use tacet::Condition;

use crate::shape::said;
use crate::{Binding, Controls, Given, Wrong};

/// A `[look.<name>]`: choices worn together by a press, or the steps its presses go through.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    /// Its table in the description.
    pub table: Id,
    pub name: String,
    pub picture: Option<String>,
    pub hint: Wording,
    /// `when`: where a press of it is taken; none for everywhere.
    pub when: Option<Condition>,
    pub binding: Binding,
    /// What each press wears in turn; a look stating no steps is one.
    pub steps: Vec<Step>,
}

/// One step of a look.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Step {
    /// Where landing on it wears it; none for everywhere.
    pub when: Option<Condition>,
    /// The value it sets each switch to, by the switch's variable, in the order written.
    pub wears: Vec<(String, i32)>,
    /// Of each group, the first piece whose `when` holds is worn beside `wears`, the groups in order.
    pub groups: Vec<Vec<Piece>>,
}

/// One piece of a step: the values it sets where its `when` holds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Piece {
    pub when: Option<Condition>,
    pub wears: Vec<(String, i32)>,
}

impl Controls {
    pub(crate) fn look(&mut self, intent: &Intent<'_>, given: &Given, look: &stave_intent::Look, named: &Named) {
        let mut binding = Binding::default();
        look.stated.iter().for_each(|&at| self.bound(intent, &mut binding, at));
        if let Some(at) = intent.tree.get(look.table, "steps") {
            self.stepped(intent, look, at);
        }
        let steps = match look.steps.is_empty() {
            true => vec![Step { wears: self.wears(intent, &look.wears), ..Step::default() }],
            false => look.steps.iter().map(|step| self.step(intent, given, step, named)).collect(),
        };
        let out = Look {
            table: look.table,
            name: intent.key(look.table).to_string(),
            picture: look.picture.and_then(|at| self.text(intent, at)).filter(|file| !file.is_empty()),
            hint: look.hint.map(|at| self.wording(intent, at)).unwrap_or_default(),
            when: self.when(intent, given, look.when, named),
            binding,
            steps,
        };
        self.looks.push(out);
    }

    fn step(&mut self, intent: &Intent<'_>, given: &Given, step: &LookStep, named: &Named) -> Step {
        let groups = step.groups.iter().map(|group| group.iter().map(|piece| Piece { when: self.when(intent, given, piece.when, named), wears: self.wears(intent, &piece.wears) }).collect()).collect();
        Step { when: self.when(intent, given, step.when, named), wears: self.wears(intent, &step.wears), groups }
    }

    fn stepped(&mut self, intent: &Intent<'_>, look: &stave_intent::Look, at: Id) {
        let tree = &intent.tree;
        let Some(steps) = self.list(intent, at) else { return };
        if !steps.is_empty() {
            look.wears.iter().filter(|at| tree.parent(**at) == Some(look.table)).for_each(|at| self.fault(*at, Wrong::BesideSteps));
        }
        let listed = |at: &Id| tree.shape(*at) == Shape::Array;
        for step in steps.into_iter().filter(|step| !tree.is_table(*step)) {
            let pieces: Vec<Id> = if listed(&step) { tree.children(step).collect() } else { vec![step] };
            let grouped = pieces.into_iter().flat_map(|piece| if listed(&piece) { tree.children(piece).collect() } else { vec![piece] });
            grouped.filter(|piece| !tree.is_table(*piece)).for_each(|piece| self.fault(piece, Wrong::NoStep));
        }
    }

    fn wears(&mut self, intent: &Intent<'_>, stated: &[Id]) -> Vec<(String, i32)> {
        let mut out = Vec::with_capacity(stated.len());
        for &at in stated {
            let key = intent.key(at);
            let said = said(intent, at);
            let worn = match (self.switch_called(key), self.by_key.contains_key(&key.to_ascii_lowercase())) {
                (None, true) => Err(Wrong::LeftOut(key.to_string())),
                (None, false) => Err(Wrong::NoSwitch(key.to_string())),
                (Some(switch), _) => match switch.choice(&said) {
                    Some(choice) => Ok((switch.variable.clone(), choice.value)),
                    None => Err(Wrong::NoChoice { switch: switch.key.clone(), said }),
                },
            };
            match worn {
                Ok(worn) => out.push(worn),
                Err(wrong) => self.fault(at, wrong),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
