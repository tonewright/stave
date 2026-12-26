// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolve piece selectors and determine which statement applies to a piece.
//! [`Reference`] distinguishes an individual piece, all pieces of a part and the entire mod.

use std::cell::RefCell;
use std::collections::HashMap;

/// What a description's name for pieces says: all of the mod's, all of one part's, or one piece by name. A name is
/// split at its first `/`, as a part's key holds none and a piece's name may.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reference<'a> {
    /// `*`: every piece of the mod.
    Mod,
    /// `<part>/*`: every piece of the part.
    Part(&'a str),
    /// `<part>/<piece>`, or a bare `<piece>` in any part; `said` is the whole name, which a piece's own `/` may hold.
    Piece { said: &'a str, part: Option<&'a str>, name: &'a str },
}

/// A part as a description can name it: by its key where it has one, else by its number where the caller reads one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartRef<'a> {
    pub key: Option<&'a str>,
    pub number: Option<u32>,
}

impl<'a> PartRef<'a> {
    /// A part known by its key alone, or by nothing.
    pub fn keyed(key: Option<&'a str>) -> Self {
        PartRef { key, number: None }
    }

    /// A part known by its key, else by its number.
    pub fn numbered(key: Option<&'a str>, number: u32) -> Self {
        PartRef { key, number: Some(number) }
    }

    /// Whether `said` names this part: its key, or, where it has none, its number as written plainly.
    pub fn is(&self, said: &str) -> bool {
        match (self.key, self.number) {
            (Some(key), _) => key == said,
            (None, Some(number)) => said.parse::<u32>().is_ok_and(|n| n == number && n.to_string() == said),
            (None, None) => false,
        }
    }

    /// The name a description writes a part by: its key, else its number.
    pub fn spelled(key: Option<&str>, number: u32) -> String {
        key.map_or_else(|| number.to_string(), str::to_string)
    }
}

impl<'a> Reference<'a> {
    /// The reference a name states.
    pub fn of(said: &'a str) -> Self {
        if said == "*" {
            return Reference::Mod;
        }
        if let Some(part) = said.strip_suffix("/*") {
            return Reference::Part(part);
        }
        let (part, name) = Self::split(said);
        Reference::Piece { said, part, name }
    }

    /// A name split at its first `/` into a part and a piece's name, which may hold a `/` itself.
    pub fn split(said: &str) -> (Option<&str>, &str) {
        said.split_once('/').map_or((None, said), |(part, name)| (Some(part), name))
    }

    /// The name of `piece` in `part`, as a description writes it.
    pub fn qualified(part: &str, piece: &str) -> String {
        format!("{part}/{piece}")
    }

    /// The name of every piece of `part`, as a description writes it.
    pub fn all_of(part: &str) -> String {
        [part, "/*"].concat()
    }

    /// The part this names, where it names one.
    pub fn part(&self) -> Option<&'a str> {
        match *self {
            Reference::Mod => None,
            Reference::Part(part) => Some(part),
            Reference::Piece { part, .. } => part,
        }
    }

    /// Whether the piece called `piece` in `part` is one this names.
    pub fn selects(&self, part: PartRef<'_>, piece: &str) -> bool {
        match *self {
            Reference::Mod => true,
            Reference::Part(of) => part.is(of),
            Reference::Piece { said, part: of, name } => said == piece || (name == piece && of.is_some_and(|of| part.is(of))),
        }
    }

    /// Whether this names the whole of `part`, as `<part>/*` and `*` do.
    pub fn whole(&self, part: PartRef<'_>) -> bool {
        match *self {
            Reference::Mod => true,
            Reference::Part(of) => part.is(of),
            Reference::Piece { .. } => false,
        }
    }
}

/// Statements a description makes about pieces, each under the name it makes it by, found for a piece in the order
/// the most particular wins: `<part>/<piece>`, `<piece>`, `<part>/*`, `*`.
pub struct Statements<'a, V> {
    named: HashMap<&'a str, V>,
    by_part: HashMap<&'a str, V>,
    every: Option<V>,
    joined: RefCell<String>,
}

impl<'a, V> Statements<'a, V> {
    /// The statements of `stated`, a name and what it states; a name stated twice keeps the last.
    pub fn of(stated: impl IntoIterator<Item = (&'a str, V)>) -> Self {
        let mut out = Self { named: HashMap::new(), by_part: HashMap::new(), every: None, joined: RefCell::new(String::new()) };
        for (said, v) in stated {
            match Reference::of(said) {
                Reference::Mod => out.every = Some(v),
                Reference::Part(part) => _ = out.by_part.insert(part, v),
                Reference::Piece { .. } => _ = out.named.insert(said, v),
            }
        }
        out
    }

    /// The statements that name `piece` of the part with key `part`, the most particular first; a part with no key
    /// has no qualified name.
    pub fn for_piece(&self, part: Option<&str>, piece: &str) -> [Option<&V>; 4] {
        let mut joined = self.joined.borrow_mut();
        let qualified = part.and_then(|part| {
            joined.clear();
            joined.extend([part, "/", piece]);
            self.named.get(joined.as_str())
        });
        [qualified, self.named.get(piece), part.and_then(|part| self.by_part.get(part)), self.every.as_ref()]
    }

    /// Every statement.
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.named.values().chain(self.by_part.values()).chain(self.every.as_ref())
    }

    /// Whether nothing is stated.
    pub fn is_empty(&self) -> bool {
        self.named.is_empty() && self.by_part.is_empty() && self.every.is_none()
    }
}

#[cfg(test)]
mod tests;
