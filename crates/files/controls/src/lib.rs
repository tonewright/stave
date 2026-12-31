// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Read switches, sliders and looks from a mod description.
//! Use [`Controls::read`] for control data or [`Author::read`] for diagnostics, lookups and edits.
//! [`Given`] supplies optional export values and game facts.
//!
//! ```
//! use stave_controls::{Controls, Given};
//! use stave_intent::Intent;
//!
//! let intent = Intent::read("[option.hair]\nchoices = [\"Short\", \"Long\"]\nkey = \"F6\"\nwhen = \"hat\"\n\n[option.hat]\n");
//! let controls = Controls::read(&intent, &Given::default());
//! let hair = &controls.switches[0];
//! assert_eq!(hair.choices.iter().map(|one| one.spelled.as_str()).collect::<Vec<_>>(), ["Short", "Long"]);
//! assert_eq!(key_chord::printed(&hair.binding.forward[0]), "F6");
//! assert_eq!(stave_condition::spell(hair.when.as_ref().unwrap(), &controls.words).as_deref(), Some("hat"));
//! assert!(controls.faults.is_empty());
//! ```

mod author;
mod binding;
mod fault;
mod given;
mod look;
mod shape;
mod slider;
mod state;
mod switch;

use fx_hash::FxMap;
use stave_condition::{Choices, Named};
use stave_doc::Id;
use stave_intent::Intent;
use tacet::Condition;

pub use author::{Author, Changed, Finding, Issue, PreparedExport, Reference, Refusal, Symbol, Usage};
pub use binding::Binding;
pub use fault::{Fault, Wrong};
pub use given::{Given, Identity};
pub use look::{Look, Piece, Step};
pub use slider::{Drive, Pull, Side, Slider};
pub use state::{EditableState, ReadError, SelectionError};
pub use switch::{Choice, Kind, Rider, Switch};

/// Controls in declaration order, together with any faults found while reading them.
#[derive(Debug, Clone, Default)]
pub struct Controls {
    pub switches: Vec<Switch>,
    /// Switches with invalid choices. Conditions can still reference their defaults.
    pub stuck: Vec<Switch>,
    pub sliders: Vec<Slider>,
    pub looks: Vec<Look>,
    /// Names and values available to conditions, including any supplied figures.
    pub words: Choices,
    /// Successfully parsed definitions from `[when]`.
    pub named: Named,
    /// Control errors and warnings in discovery order. See [`Intent::unread`] for unsupported keys and blocks.
    pub faults: Vec<Fault>,
    by_key: FxMap<String, Option<usize>>,
}

impl Controls {
    /// Resolve the description's controls using the supplied facts. Invalid settings are reported in [`Self::faults`].
    pub fn read(intent: &Intent<'_>, given: &Given) -> Controls {
        Self::resolve(intent, given, |_| None)
    }

    fn resolve(intent: &Intent<'_>, given: &Given, mut reuse: impl FnMut(usize) -> Option<Switch>) -> Controls {
        let mut out = Controls { switches: Vec::with_capacity(intent.options.len()), ..Controls::default() };
        out.by_key.reserve(intent.options.len());
        for (i, option) in intent.options.iter().enumerate() {
            if let Some(switch) = reuse(i) {
                out.register(switch, false);
            } else {
                out.switch(intent, option, given);
            }
        }
        for rider in out.switches.iter().chain(&out.stuck).flat_map(|switch| &switch.also) {
            out.words.steps(&rider.variable, rider.values.iter().copied());
        }
        given.told(&mut out.words);
        out.finish(intent, given)
    }

    fn finish(mut self, intent: &Intent<'_>, given: &Given) -> Self {
        self.named.clear();
        self.sliders.clear();
        self.looks.clear();
        for &at in &intent.named {
            if let Some(when) = self.condition(intent, given, at, &Named::new()) {
                self.named.insert(intent.key(at).to_string(), when);
            }
        }
        let named = std::mem::take(&mut self.named);
        let mut at = 0;
        for option in &intent.options {
            if self.switches.get(at).is_some_and(|switch| switch.table == option.table) {
                self.switches[at].when = self.when(intent, given, option.when, &named);
                at += 1;
            }
        }
        intent.sliders.iter().for_each(|&table| self.slider(intent, table));
        intent.looks.iter().for_each(|look| self.look(intent, given, look, &named));
        Controls { named, ..self }
    }

    /// The switch whose key is `key`, whatever its case.
    pub fn switch_called(&self, key: &str) -> Option<&Switch> {
        self.switch_entry(key).flatten()
    }

    fn switch_entry(&self, key: &str) -> Option<Option<&Switch>> {
        let at = self.by_key.get(stave_condition::folded(key).as_ref())?;
        Some(at.map(|i| &self.switches[i]))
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
        checked(&text, &self.words, named, given, |why| self.faults.push(Fault { at, wrong: why }))
    }
}

fn checked(text: &str, words: &Choices, named: &Named, given: &Given, mut report: impl FnMut(Wrong)) -> Option<Condition> {
    let result = if given.tells_figures() {
        stave_condition::read_doubted(text, words, named).map(|(when, doubts)| {
            report_doubts(doubts, &mut report);
            when
        })
    } else {
        stave_condition::read(text, words, named)
    };
    match result {
        Ok(when) => Some(when),
        Err(fault) => {
            report(Wrong::Condition(fault));
            None
        }
    }
}

fn report_doubts(doubts: stave_condition::figure::Doubts, mut report: impl FnMut(Wrong)) {
    doubts.unknown.into_iter().for_each(|name| report(Wrong::NoFigure(name)));
    if doubts.negated {
        report(Wrong::NegatedFigure);
    }
}
