// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};

use stave_doc::{Id, Parsed, Tree};

mod legacy;
#[cfg(test)]
mod tests;
pub(super) use legacy::check_legacy;

use crate::{rows, Error, File, Kind, Reader};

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

/// How an explicit value edit treats case variants already present in `chosen`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChoiceKeys {
    /// Refuse an ambiguous choice.
    Unique,
    /// Update every numeric spelling. Other tables still require unique keys.
    All,
}

/// What to do if the destination of a rename already exists.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Taken {
    /// Refuse the rename.
    Refuse,
    /// Remove a valid destination only where the original key is present.
    Replace,
}

impl<'a> File<'a> {
    /// Read a hand-edited state with semicolon comments, opaque `[*]` blocks and case-insensitive
    /// headers. Refuses unsupported versions, ambiguous sections and dotted or inline state tables.
    ///
    /// ```
    /// use stave_records::{File, StateEdit};
    /// let state = File::read_legacy_state("; note\n[Chosen]\nHat=0").unwrap();
    /// assert_eq!(state.edit_state(&[StateEdit::Switch("hat", 1)]).unwrap(), "; note\n[Chosen]\nHat=1");
    /// ```
    pub fn read_legacy_state(source: &'a str) -> Result<Self, Error> {
        Self::checked(Reader::LegacyState, Parsed::read(source))
    }

    /// Like [`Self::read_legacy_state`], retaining a location on a rejected state.
    pub fn read_legacy_state_located(source: &'a str) -> Result<Self, crate::ReadFailure> {
        Self::located(Reader::LegacyState, Parsed::read(source))
    }

    fn spelling(&self, key: &'static str) -> &str {
        if self.reader == Reader::LegacyState {
            let t = self.tree();
            if let Some((name, _)) = t.entries(t.root()).find(|(name, _)| name.eq_ignore_ascii_case(key)) {
                return name;
            }
        }
        key
    }

    /// Read a state, skipping non-numbers and taking the last value of a variable. Refuses other kinds.
    pub fn state(&self) -> Result<State, Error> {
        let t = self.require(Kind::State)?;
        let root = t.root();
        Ok(State {
            chosen: t.get(root, self.spelling("chosen")).map(|at| values(t, at)).unwrap_or_default(),
            at: rows(t, root, self.spelling("at")).filter_map(|v| Some((t.key(v).to_ascii_lowercase(), t.integer(v)?.try_into().ok()?))).collect(),
            shape: rows(t, root, self.spelling("shape")).filter_map(|v| Some((t.key(v).to_string(), t.float(v)?))).collect(),
        })
    }

    /// Read a state for editing the named variables. Refuses other kinds, repeated names and ambiguous or
    /// malformed choices and positions for these variables. Unrelated entries keep [inspection](Self::state) semantics.
    ///
    /// ```
    /// use stave_records::{File, Kind};
    /// let file = File::read(Kind::State, "[chosen]\nHat=2\nhat=1").unwrap();
    /// assert!(file.editable_state(["Hat"]).is_err());
    /// assert!(file.editable_state(["Shoes"]).is_ok());
    /// ```
    pub fn editable_state<'n>(&self, names: impl IntoIterator<Item = &'n str>) -> Result<State, Error> {
        let t = self.require(Kind::State)?;
        let mut requests: Vec<_> = names.into_iter().enumerate().map(|(index, name)| {
            Request { index, name, value: None, target: None }
        }).collect();
        locate(t, self.spelling("chosen"), &mut requests, Style::Plain, None).map_err(|why| why.reason)?;
        for request in &mut requests {
            if let Some(id) = request.target.take() {
                if !t.float(id).is_some_and(f64::is_finite) {
                    return Err(Error::Field(id));
                }
            }
        }
        locate(t, self.spelling("at"), &mut requests, Style::Plain, None).map_err(|why| why.reason)?;
        self.state()
    }

    /// Set a variable and its position, clearing stale positions when absent. Refuses duplicate
    /// spellings, non-finite numbers, positions beyond TOML integers and conflicting edits.
    pub fn choose(&self, name: &str, value: f64, position: Option<usize>) -> Result<String, Error> {
        let change = if value == f64::from(value as i32) {
            StateEdit::Switch(name, value as i32)
        } else {
            StateEdit::Slider(name, value)
        };
        self.write_state(&[change, StateEdit::Position(name, position)], Style::Aligned, ChoiceKeys::Unique).map_err(|why| why.reason)
    }

    /// Rename a variable in `chosen` and `at` together. Refuses malformed or ambiguous
    /// matches and a different existing destination unless `Taken::Replace` is requested.
    pub fn rename_state(&self, from: &str, to: &str, taken: Taken) -> Result<String, Error> {
        let t = self.require(Kind::State)?;
        let mut moves = [None; 2];
        for (slot, key) in moves.iter_mut().zip([self.spelling("chosen"), self.spelling("at")]) {
            let find = |name| {
                let mut request = [Request { index: 0, name, value: None, target: None }];
                locate(t, key, &mut request, Style::Plain, None).map_err(|why| why.reason)?;
                Ok::<_, Error>(request[0].target)
            };
            let Some(id) = find(from)? else { continue };
            let other = if from.eq_ignore_ascii_case(to) { None } else { find(to)? };
            if other.is_some() && taken == Taken::Refuse {
                return Err(Error::Conflict(stave_doc::Conflict::NameTaken));
            }
            *slot = Some((id, other));
        }
        self.edit(|e| {
            for (id, other) in moves.into_iter().flatten() {
                if let Some(other) = other {
                    e.remove(other);
                }
                e.rekey(id, to);
            }
        })
    }

    /// Apply changes in one batch. Refuses ambiguous keys, invalid numbers and overlapping requests.
    /// Use lowercase table headers for strict files. Omit position changes to preserve all positions.
    ///
    /// ```
    /// use stave_records::{File, Kind, StateEdit::*};
    /// let state = File::read(Kind::State, "[chosen]\nx=0 # keep\n[at]\nx=1\n").unwrap();
    /// let out = state.edit_state(&[Switch("X", 1), ClearPositions]).unwrap();
    /// assert_eq!(out, "[chosen]\nx=1 # keep\n");
    /// ```
    pub fn edit_state(&self, changes: &[StateEdit<'_>]) -> Result<String, StateError> {
        self.edit_state_with(changes, ChoiceKeys::Unique)
    }

    /// Like [`Self::edit_state`] with an explicit rule for existing choice spellings.
    /// Refuses duplicate requests and malformed targets even when editing all spellings.
    pub fn edit_state_with(&self, changes: &[StateEdit<'_>], keys: ChoiceKeys) -> Result<String, StateError> {
        self.write_state(changes, Style::Plain, keys)
    }

    fn write_state(&self, changes: &[StateEdit<'_>], style: Style, keys: ChoiceKeys) -> Result<String, StateError> {
        let t = self.require(Kind::State).map_err(StateError::file)?;
        let mut chosen = Vec::new();
        let mut positions = Vec::new();
        let mut shapes = Vec::new();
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
                StateEdit::Shape(name, n) => {
                    if n.is_some_and(|x| !x.is_finite()) {
                        return Err(invalid());
                    }
                    (&mut shapes, name, n.map(stave_doc::float))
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
        let (values, at, shape) = (self.spelling("chosen"), self.spelling("at"), self.spelling("shape"));
        let mut extra = Vec::new();
        locate(t, values, &mut chosen, style, (keys == ChoiceKeys::All).then_some(&mut extra))?;
        locate(t, at, &mut positions, style, None)?;
        locate(t, shape, &mut shapes, style, None)?;
        let remove = if let Some(index) = clear {
            let table = section(t, at, index)?;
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
            for (id, index) in extra {
                e.replace(id, chosen[index].value.as_ref().unwrap());
            }
            apply(e, t.root(), values, chosen, style);
            apply(e, t.root(), at, positions, style);
            apply(e, t.root(), shape, shapes, style);
            if let Some(table) = remove {
                if self.reader == Reader::LegacyState { e.remove_in_place(table); } else { e.remove(table); }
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
    /// Write a finite number in `shape` or delete that key with `None`. Zero is a value.
    Shape(&'a str, Option<f64>),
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

fn valid_value(t: &Tree<'_>, key: &str, id: Id) -> bool {
    if key.eq_ignore_ascii_case("at") { position(t, id) } else { t.float(id).is_some() }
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

fn locate(t: &Tree<'_>, key: &str, requests: &mut [Request<'_>], style: Style, mut extra: Option<&mut Vec<(Id, usize)>>) -> Result<(), StateError> {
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
            if let Some(previous) = request.target.replace(id) {
                let Some(extra) = &mut extra else { return Err(StateError::at(request.index, Error::Field(id))) };
                if t.float(previous).is_none() {
                    return Err(StateError::at(request.index, Error::Field(previous)));
                }
                extra.push((previous, i));
            }
        }
    }
    for request in requests {
        if let Some(id) = request.target {
            if !valid_value(t, key, id) {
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
