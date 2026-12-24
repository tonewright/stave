// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A condition as a record holds it: the same language over a mod's variables with no names of choices, empty where it
//! always holds.

use tacet::Condition;

use crate::{read as read_named, spell, Choices, Fault, Named, Space};

/// `c` as a record writes it, within what `choices` step: empty where it holds at every state they reach. A figure of a
/// table has no name in a record, so one that tells it apart does not read back: take it out first
/// ([`of_looks_alone`](crate::figure::of_looks_alone)).
pub fn within(c: &Condition, choices: &Choices) -> String {
    spell(c, choices).unwrap_or_default()
}

/// `c` written over every integer, where no switches bound it, each of `declared` spelled as given: what a message says
/// a condition is.
pub fn exact<'a>(c: &Condition, declared: impl IntoIterator<Item = &'a str>) -> String {
    within(c, &Choices::default().declare(declared))
}

/// A record's condition read back: always where it is empty.
pub fn read(text: &str) -> Result<Condition, Fault> {
    match text.trim().is_empty() {
        true => Ok(Condition::always()),
        false => read_named(text, &Choices::default(), &Named::new()),
    }
}

/// `text`, a record's condition, written again within what `choices` step; as it is where it does not read.
pub fn respelled(text: &str, choices: &Choices) -> String {
    read(text).map_or_else(|_| text.to_string(), |c| within(&c, choices))
}

/// Whether two records' conditions mean the same at every state `space` reaches; one that does not read means only what
/// its text says.
pub fn same(a: &str, b: &str, space: &Space) -> bool {
    a == b || read(a).and_then(|a| Ok(space.same(a.meaning(), read(b)?.meaning()))).unwrap_or(false)
}

#[cfg(test)]
mod tests;
