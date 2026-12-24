// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::Fault;

/// A fault for each key a table refers to that the table it names holds no row for: `refs` each key and the line it is
/// stated at, `holds` whether the other table has it, `what` the other table's rows (`an object of objects.toml`).
pub fn refers<'k>(refs: impl IntoIterator<Item = (&'k str, u32)>, holds: impl Fn(&str) -> bool, what: &str) -> Vec<Fault> {
    refs.into_iter().filter(|(key, _)| !holds(key)).map(|(key, line)| Fault::at(line, format!("names `{key}`, which is no {what}"))).collect()
}
