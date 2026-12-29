// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};

use stave_doc::{Id, Tree};

use crate::{rows, Error, File, Kind};

/// Exact values and list positions by folded variable, and the shape values as stated.
#[derive(Debug, Default, PartialEq)]
pub struct State {
    pub chosen: BTreeMap<String, f64>,
    pub at: BTreeMap<String, usize>,
    pub shape: Vec<(String, f64)>,
}

pub(crate) fn values(t: &Tree<'_>, at: Id) -> BTreeMap<String, f64> {
    t.entries(at).filter_map(|(name, v)| Some((name.to_ascii_lowercase(), t.float(v)?))).collect()
}

impl File<'_> {
    /// Read a state, skipping non-numbers and taking the last value of a variable. Refuses other kinds.
    pub fn state(&self) -> Result<State, Error> {
        let t = self.require(Kind::State)?;
        let root = t.root();
        Ok(State {
            chosen: t.get(root, "chosen").map(|at| values(t, at)).unwrap_or_default(),
            at: rows(t, root, "at").filter_map(|v| Some((t.key(v).to_ascii_lowercase(), t.integer(v)?.try_into().ok()?))).collect(),
            shape: rows(t, root, "shape").filter_map(|v| Some((t.key(v).to_string(), t.float(v)?))).collect(),
        })
    }

    /// Set a variable and its position, clearing stale positions when absent. Refuses duplicate
    /// spellings, non-finite numbers, positions beyond TOML integers and conflicting edits.
    pub fn choose(&self, name: &str, value: f64, position: Option<usize>) -> Result<String, Error> {
        let change = if value == f64::from(value as i32) {
            StateEdit::Switch(name, value as i32)
        } else {
            StateEdit::Slider(name, value)
        };
        self.write_state(&[change, StateEdit::Position(name, position)], Style::Aligned).map_err(|why| why.reason)
    }

    /// Apply changes in one batch. Refuses ambiguous keys, invalid numbers and overlapping requests.
    /// Use lowercase table headers. Omit position changes to preserve all positions.
    ///
    /// ```
    /// use stave_records::{File, Kind, StateEdit::*};
    /// let state = File::read(Kind::State, "[chosen]\nx=0 # keep\n[at]\nx=1\n").unwrap();
    /// let out = state.edit_state(&[Switch("X", 1), ClearPositions]).unwrap();
    /// assert_eq!(out, "[chosen]\nx=1 # keep\n");
    /// ```
    pub fn edit_state(&self, changes: &[StateEdit<'_>]) -> Result<String, StateError> {
        self.write_state(changes, Style::Plain)
    }

    fn write_state(&self, changes: &[StateEdit<'_>], style: Style) -> Result<String, StateError> {
        let t = self.require(Kind::State).map_err(StateError::file)?;
        let mut chosen = Vec::new();
        let mut positions = Vec::new();
        let mut clear = None;
        for (index, &change) in changes.iter().enumerate() {
            let invalid = || StateError::at(index, Error::InvalidNumber);
            let (batch, name, value) = match change {
                StateEdit::Switch(name, n) => (&mut chosen, name, Some(n.to_string())),
                StateEdit::Slider(name, n) if n.is_finite() => (&mut chosen, name, Some(stave_doc::float(n))),
                StateEdit::Slider(..) => return Err(invalid()),
                StateEdit::Position(_, _) if clear.is_some() => return Err(StateError::overlap(index)),
                StateEdit::Position(name, n) => {
                    let value = n.map(i64::try_from).transpose().map_err(|_| invalid())?;
                    (&mut positions, name, value.map(|v| v.to_string()))
                }
                StateEdit::ClearPositions => {
                    if clear.is_some() || !positions.is_empty() {
                        return Err(StateError::overlap(index));
                    }
                    clear = Some(index);
                    continue;
                }
            };
            batch.push(Request { index, name, value, target: None });
        }
        locate(t, "chosen", &mut chosen, style)?;
        locate(t, "at", &mut positions, style)?;
        let remove = if let Some(index) = clear {
            let table = section(t, "at", index)?;
            if let Some(id) = table {
                let mut names = BTreeSet::new();
                for (key, at) in t.entries(id) {
                    if !position(t, at) || !names.insert(key.to_ascii_lowercase()) {
                        return Err(StateError::at(index, Error::Field(at)));
                    }
                }
            }
            table
        } else {
            None
        };
        self.edit(|e| {
            apply(e, t.root(), "chosen", chosen, style);
            apply(e, t.root(), "at", positions, style);
            if let Some(table) = remove {
                e.remove(table);
            }
        }).map_err(StateError::file)
    }
}

/// One explicit state operation. Names ignore ASCII case.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StateEdit<'a> {
    /// Write an integer without changing positions.
    Switch(&'a str, i32),
    /// Write a finite float, including a decimal point on whole numbers.
    Slider(&'a str, f64),
    /// Set a position, or remove just this entry with `None`.
    Position(&'a str, Option<usize>),
    /// Remove the whole position table. Refuses malformed rows and any other position operation.
    ClearPositions,
}

/// Why the batch was refused. The zero-based operation is absent for a file or output error.
#[derive(Debug, PartialEq, Eq)]
pub struct StateError {
    pub operation: Option<usize>,
    pub reason: Error,
}

impl StateError {
    fn file(reason: Error) -> Self {
        Self { operation: None, reason }
    }

    fn at(index: usize, reason: Error) -> Self {
        Self { operation: Some(index), reason }
    }

    fn overlap(index: usize) -> Self {
        Self::at(index, Error::Conflict(stave_doc::Conflict::Overlap))
    }
}

#[derive(Clone, Copy)]
enum Style { Aligned, Plain }

struct Request<'a> {
    index: usize,
    name: &'a str,
    value: Option<String>,
    target: Option<Id>,
}

fn position(t: &Tree<'_>, id: Id) -> bool {
    t.integer(id).is_some_and(|n| n >= 0)
}

fn section(t: &Tree<'_>, key: &str, index: usize) -> Result<Option<Id>, StateError> {
    let mut table = None;
    for (name, id) in t.entries(t.root()).filter(|(name, _)| name.eq_ignore_ascii_case(key)) {
        if name != key || !t.is_table(id) || table.replace(id).is_some() {
            return Err(StateError::at(index, Error::Field(id)));
        }
    }
    Ok(table)
}

fn locate(t: &Tree<'_>, key: &str, requests: &mut [Request<'_>], style: Style) -> Result<(), StateError> {
    let Some(first) = requests.first() else { return Ok(()) };
    let table = match style {
        Style::Plain => section(t, key, first.index)?,
        Style::Aligned => t.get(t.root(), key).filter(|&id| t.is_table(id)),
    };
    let mut names = BTreeMap::new();
    if requests.len() > 1 {
        for (i, request) in requests.iter().enumerate() {
            if names.insert(request.name.to_ascii_lowercase(), i).is_some() {
                return Err(StateError::overlap(request.index));
            }
        }
    }
    if let Some(parent) = table {
        let mut folded = String::new();
        for (name, id) in t.entries(parent) {
            let found = if names.is_empty() {
                requests[0].name.eq_ignore_ascii_case(name).then_some(0)
            } else if name.bytes().any(|b| b.is_ascii_uppercase()) {
                folded.clear();
                folded.push_str(name);
                folded.make_ascii_lowercase();
                names.get(folded.as_str()).copied()
            } else {
                names.get(name).copied()
            };
            let Some(i) = found else { continue };
            let request = &mut requests[i];
            if request.target.replace(id).is_some() {
                return Err(StateError::at(request.index, Error::Field(id)));
            }
        }
    }
    for request in requests {
        if let Some(id) = request.target {
            let valid = if key == "chosen" { t.float(id).is_some() } else { position(t, id) };
            if !valid {
                return Err(StateError::at(request.index, Error::Field(id)));
            }
        }
    }
    Ok(())
}

fn apply(e: &mut stave_doc::Edits<'_, '_>, root: Id, key: &str, mut requests: Vec<Request<'_>>, style: Style) {
    requests.retain_mut(|request| {
        if let Some(id) = request.target {
            match request.value.take() {
                Some(value) => e.replace(id, value),
                None => e.remove(id),
            }
            false
        } else {
            request.value.is_some()
        }
    });
    if requests.is_empty() {
        return;
    }
    let entries = requests.iter().map(|r| (r.name, r.value.as_deref().unwrap()));
    match style {
        Style::Plain => e.insert_entries(key, entries),
        Style::Aligned => for (name, value) in entries {
            e.set(root, &[key, name], value);
        },
    }
}
