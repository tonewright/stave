// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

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
        let t = self.require(Kind::State)?;
        if !value.is_finite() || position.is_some_and(|p| i64::try_from(p).is_err()) {
            return Err(Error::InvalidNumber);
        }
        let find = |table| {
            let mut ids = rows(t, t.root(), table).filter(|&v| t.key(v).eq_ignore_ascii_case(name));
            let first = ids.next();
            if let Some(id) = ids.next() {
                return Err(Error::Field(id));
            }
            if let Some(id) = first {
                let valid = if table == "chosen" { t.float(id).is_some() } else { t.integer(id).is_some_and(|n| n >= 0) };
                if !valid {
                    return Err(Error::Field(id));
                }
            }
            Ok(first)
        };
        let chosen = find("chosen")?;
        let at = find("at")?;
        let spelled = if value == f64::from(value as i32) { (value as i32).to_string() } else { stave_doc::float(value) };
        self.edit(|e| {
            e.set(t.root(), &["chosen", chosen.map_or(name, |v| t.key(v))], &spelled);
            if let Some(n) = position {
                e.set(t.root(), &["at", at.map_or(name, |v| t.key(v))], &n.to_string());
            } else if let Some(v) = at {
                e.remove(v);
            }
        })
    }
}
