// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};

use stave_condition::Stepped;
use stave_records::{Error, File};

use crate::{Controls, Switch};

/// Resolved editable values. Switches include linked variables by folded name. Sliders follow declaration order.
#[derive(Debug, PartialEq)]
pub struct EditableState {
    pub switches: BTreeMap<String, i32>,
    pub sliders: Vec<f64>,
    pub shape: Vec<(String, f64)>,
}

/// Why an editor cannot initialize its controls.
#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The description has control faults or a switch with unreadable choices.
    Controls,
    /// The record or its editable keys failed validation.
    Record(Error),
    /// A named variable has a value the control cannot use.
    Value(String),
}

impl Controls {
    /// Resolve saved values for editing. Refuses control faults, conflicting defaults, malformed records,
    /// invalid switch choices, fractional linked values and non-finite slider values.
    ///
    /// ```
    /// use stave_controls::{Controls, Given};
    /// use stave_intent::Intent;
    /// use stave_records::{File, Kind};
    /// let controls = Controls::read(&Intent::read("[option.hat]"), &Given::default());
    /// let file = File::read(Kind::State, "[chosen]\nHat=1").unwrap();
    /// assert_eq!(controls.editable_state(&file).unwrap().switches["hat"], 1);
    /// ```
    pub fn editable_state(&self, file: &File<'_>) -> Result<EditableState, ReadError> {
        if !self.faults.is_empty() || !self.stuck.is_empty() {
            return Err(ReadError::Controls);
        }
        let mut switches = BTreeMap::new();
        let mut primary = BTreeMap::new();
        for switch in &self.switches {
            let allowed = switch.values().chain([switch.default]).collect::<BTreeSet<_>>();
            if primary.insert(switch.variable.to_ascii_lowercase(), allowed).is_some() {
                return Err(ReadError::Controls);
            }
            let mut moved = BTreeSet::new();
            for (key, default) in switch.defaults() {
                if !moved.insert(key.clone()) || switches.insert(key, default).is_some_and(|prior| prior != default) {
                    return Err(ReadError::Controls);
                }
            }
        }
        // A linked press must leave every other switch readable on the next save.
        for rider in self.switches.iter().flat_map(|switch| &switch.also) {
            if primary.get(&rider.variable.to_ascii_lowercase())
                .is_some_and(|allowed| rider.values.iter().any(|value| !allowed.contains(value))) {
                return Err(ReadError::Controls);
            }
        }
        let names = switches.keys().map(String::as_str).chain(self.sliders.iter().map(|s| s.variable.as_str()));
        let state = file.editable_state(names).map_err(ReadError::Record)?;
        for (key, value) in &mut switches {
            if let Some(&saved) = state.chosen.get(key) {
                *value = saved as i32;
                if saved != f64::from(*value) {
                    return Err(ReadError::Value(key.clone()));
                }
            }
        }
        for (key, allowed) in primary {
            if !allowed.contains(&switches[&key]) {
                return Err(ReadError::Value(key));
            }
        }
        let mut sliders = Vec::with_capacity(self.sliders.len());
        for slider in &self.sliders {
            let key = slider.variable.to_ascii_lowercase();
            let value = state.chosen.get(&key).copied().unwrap_or(slider.default);
            if !value.is_finite() {
                return Err(ReadError::Value(key));
            }
            sliders.push(value);
        }
        Ok(EditableState { switches, sliders, shape: state.shape })
    }
}

/// Why a value does not identify a single switch position.
#[derive(Debug, PartialEq, Eq)]
pub enum SelectionError {
    /// No choice has the requested value.
    Unknown,
    /// Several choices have that value and can move linked variables differently.
    Ambiguous,
}

impl Switch {
    fn defaults(&self) -> impl Iterator<Item = (String, i32)> + '_ {
        std::iter::once((self.variable.to_ascii_lowercase(), self.default))
            .chain(self.also.iter().map(|r| (r.variable.to_ascii_lowercase(), r.default)))
    }

    /// The variables a press moves, with the switch itself first.
    pub fn variables(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.variable.as_str()).chain(self.also.iter().map(|r| r.variable.as_str()))
    }

    /// Resolve a choice into folded variables and their values, or reset each to its own default for `None`.
    /// Refuses a value that has no choice or would select more than one position.
    pub fn selection(&self, choice: Option<i32>) -> Result<impl Iterator<Item = (String, i32)> + '_, SelectionError> {
        let at = if let Some(value) = choice {
            let mut positions = self.values().enumerate().filter(|&(_, v)| v == value);
            let (index, _) = positions.next().ok_or(SelectionError::Unknown)?;
            let held = index + 1 == self.choices.len() && self.also.iter().any(|r| r.values.len() > index + 1);
            if held || positions.next().is_some() {
                return Err(SelectionError::Ambiguous);
            }
            Some(index)
        } else {
            None
        };
        let main = (self.variable.to_ascii_lowercase(), choice.unwrap_or(self.default));
        Ok(std::iter::once(main).chain(self.also.iter().map(move |rider| {
            let value = at.and_then(|i| Stepped::held(&rider.values, i)).unwrap_or(rider.default);
            (rider.variable.to_ascii_lowercase(), value)
        })))
    }
}
