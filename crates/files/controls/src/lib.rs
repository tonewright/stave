// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a player changes in a mod: its switches, sliders and looks, read from its description (`docs/CONTROLS.md`).
//!
//! ```
//! use stave_controls::{Controls, Given};
//! use stave_intent::Intent;
//!
//! let intent = Intent::read("[option.hair]\nchoices = [\"Short\", \"Long\"]\nkey = \"F6\"\nwhen = \"hat\"\n\n[option.hat]\n");
//! let controls = Controls::read(&intent, &Given::default());
//! let hair = &controls.switches[0];
//! assert_eq!(hair.choices.iter().map(|one| one.spelled.as_str()).collect::<Vec<_>>(), ["Short", "Long"]);
//! assert_eq!(xxmi_key::printed(&hair.binding.forward[0]), "F6");
//! assert_eq!(stave_condition::spell(hair.when.as_ref().unwrap(), &controls.words).as_deref(), Some("hat"));
//! assert!(controls.faults.is_empty());
//! ```

mod binding;
mod fault;
mod given;
mod look;
mod shape;
mod slider;
mod switch;

use std::collections::BTreeMap;

use stave_condition::{Choices, Named};
use stave_doc::Id;
use stave_intent::Intent;
use tacet::Condition;

pub use binding::Binding;
pub use fault::{Fault, Wrong};
pub use given::{Given, Identity};
pub use look::{Look, Piece, Step};
pub use slider::{Drive, Pull, Side, Slider};
pub use switch::{Choice, Kind, Rider, Switch};

/// A description's controls, each in the order the file states it, and what is wrong with what it states of them.
#[derive(Debug, Clone, Default)]
pub struct Controls {
    pub switches: Vec<Switch>,
    /// The switches whose choices stand for no values, each told of: a condition that names one reads, and its `when` is not
    /// read. A host holds one at its `default`, where no press, screen or saved value moves it.
    pub stuck: Vec<Switch>,
    pub sliders: Vec<Slider>,
    pub looks: Vec<Look>,
    /// The words the description's conditions are written in: its switches and their choices, and the figures given.
    pub words: Choices,
    /// Each condition named under `[when]` that reads.
    pub named: Named,
    /// Everything stated of a control that is not read as it is written, in the order it was met. A key its block does not
    /// take, and a block that is no table, are in [`Intent::unread`].
    pub faults: Vec<Fault>,
    by_key: BTreeMap<String, Option<usize>>,
}

impl Controls {
    /// The controls `intent` states, with what its caller has `given`. What does not read is left out and told in
    /// [`Self::faults`]; the rest reads as if it were not written.
    pub fn read(intent: &Intent<'_>, given: &Given) -> Controls {
        let mut out = Controls::default();
        for option in &intent.options {
            out.switch(intent, option, given);
        }
        for rider in out.switches.iter().chain(&out.stuck).flat_map(|switch| &switch.also) {
            out.words.steps(&rider.variable, rider.values.iter().copied());
        }
        given.told(&mut out.words);
        for &at in &intent.named {
            if let Some(when) = out.condition(intent, given, at, &Named::new()) {
                out.named.insert(intent.key(at).to_string(), when);
            }
        }
        let named = std::mem::take(&mut out.named);
        let mut at = 0;
        for option in &intent.options {
            if out.switches.get(at).is_some_and(|switch| switch.table == option.table) {
                out.switches[at].when = out.when(intent, given, option.when, &named);
                at += 1;
            }
        }
        intent.sliders.iter().for_each(|&table| out.slider(intent, table));
        intent.looks.iter().for_each(|look| out.look(intent, given, look, &named));
        Controls { named, ..out }
    }

    /// The switch whose key is `key`, whatever its case.
    pub fn switch_called(&self, key: &str) -> Option<&Switch> {
        self.by_key.get(&key.to_ascii_lowercase()).copied().flatten().map(|at| &self.switches[at])
    }

    fn fault(&mut self, at: Id, wrong: Wrong) {
        self.faults.push(Fault { at, wrong });
    }

    fn when(&mut self, intent: &Intent<'_>, given: &Given, at: Option<Id>, named: &Named) -> Option<Condition> {
        let at = at?;
        let when = self.condition(intent, given, at, named)?;
        if stave_condition::draw::tests_draw(&when) {
            self.fault(at, Wrong::TestsDraw);
            return None;
        }
        Some(when).filter(|when| !when.is_always())
    }

    fn condition(&mut self, intent: &Intent<'_>, given: &Given, at: Id, named: &Named) -> Option<Condition> {
        let text = self.text(intent, at)?;
        match stave_condition::read_doubted(&text, &self.words, named) {
            Ok((when, doubts)) => {
                if given.tells_figures() {
                    doubts.unknown.into_iter().for_each(|name| self.fault(at, Wrong::NoFigure(name)));
                    if doubts.negated {
                        self.fault(at, Wrong::NegatedFigure);
                    }
                }
                Some(when)
            }
            Err(fault) => {
                self.fault(at, Wrong::Condition(fault));
                None
            }
        }
    }
}
