// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a description in names may say, declared once: its blocks, their keys, and whose each key is.
//!
//! **Provenance is the half that will outlast the ini.** A description is
//! derived today because a WWMI ini is what the community has; it is on its way
//! to being the thing an author keeps. So each key says whether Overtone wrote
//! it or a person did, and **what this table does not know is the person's** —
//! the alternative is a tool deleting somebody's line on the grounds of not
//! recognising it.
//!
//! Data and no behaviour: the tests hold the reader and an editor's JSON schema to it.

mod shapes;

use stave_doc::Header;

pub use shapes::{BONES, CARD, CONDITIONS, CONDITION_BLOCK, DRIFT, EXPRESSION, FINISH, LOOK, OPTION, PREAMBLE_NAMED, SECTION, SHAPES_NAMED, SLIDER, STEP, TEAR};

use Seg::{Lit, Name, Number};

/// The JSON schema an editor checks a description by as it is typed, as its file holds it.
pub const JSON_SCHEMA: &str = include_str!("../overtone.mod.schema.json");

/// A place a condition is written: the key, in the blocks whose header is `table`; `None` for any block or any key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stated {
    pub table: Option<&'static [Seg]>,
    pub key: Option<&'static str>,
}

/// Whether the value of `key` in the block whose header, dotted, is `header` is a condition.
pub fn holds_a_condition(header: &str, key: &str) -> bool {
    CONDITIONS.iter().any(|s| s.key.is_none_or(|k| k == key) && s.table.is_none_or(|t| fits(t, header.split('.'))))
}

/// One part of a header's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seg {
    Lit(&'static str),
    /// A number the file states — which component, which remap.
    Number,
    /// A name somebody chose: a variable, or a condition as it is spelled.
    Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arity {
    Unique,
    /// An array of tables: `[[mesh]]`, and a component's sheet sets, whose
    /// order is precedence.
    Repeated,
}

/// Who a value belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    /// Overtone wrote it from the mod's files and rewrites it.
    Derived,
    /// A person's, or a tool acting for one. Never rewritten from an ini and
    /// never dropped.
    Authored,
}

/// What keys a block may hold beyond the ones it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Free {
    /// Only the named ones.
    None,
    /// Any name at all — `[when]` is one name a line, and a look one switch a line.
    Any(Owner),
    /// `wear.<target>`: what a choice in names wears on a component, a piece or a material.
    Wear(Owner),
    /// Any key spelled as a texture's word: a sheet, kept where this build does not know its word.
    Words(Owner),
}

/// A block's keys: those it names, in groups a block may share, and what else it may hold.
#[derive(Debug, Clone, Copy)]
pub struct Keys {
    named: &'static [&'static [(&'static str, Owner)]],
    pub free: Free,
}

impl Keys {
    /// Every key it names, with whose it is, in its order.
    pub fn named(&self) -> impl Iterator<Item = (&'static str, Owner)> {
        self.named.iter().flat_map(|group| group.iter().copied())
    }

    /// Whether it names `key`.
    pub fn names(&self, key: &str) -> bool {
        self.named().any(|(named, _)| named == key)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Shape {
    pub path: &'static [Seg],
    /// `[[a]]` rather than `[a]`.
    pub double: bool,
    pub arity: Arity,
    pub keys: Keys,
}

/// Every key a description's preamble or any of its blocks names; such a key, misplaced, is never read as a texture's
/// word.
pub fn named_anywhere() -> impl Iterator<Item = &'static str> {
    const BLOCKS: [Keys; 7] = [PREAMBLE_NAMED, OPTION, SLIDER, EXPRESSION, DRIFT, STEP, LOOK];
    BLOCKS.iter().chain(SHAPES_NAMED.iter().map(|shape| &shape.keys)).flat_map(Keys::named).map(|(key, _)| key)
}

/// The longest name the table has, and room to see that a name is longer.
const DEEPEST: usize = 8;

/// The shape this header is in `shapes`, where it has one.
pub fn of_in(shapes: &'static [Shape], header: &Header<'_>) -> Option<&'static Shape> {
    let mut parts: [&str; DEEPEST] = [""; DEEPEST];
    let mut depth = 0usize;
    for seg in header.segments() {
        if depth == DEEPEST {
            // Deeper than anything the table has, so nothing can match it.
            return None;
        }
        parts[depth] = seg;
        depth += 1;
    }
    shapes
        .iter()
        .find(|shape| matches(shape, header.double, &parts[..depth]))
}

fn matches(shape: &Shape, double: bool, parts: &[&str]) -> bool {
    shape.double == double && fits(shape.path, parts.iter().copied())
}

fn fits<'h>(path: &[Seg], mut parts: impl Iterator<Item = &'h str>) -> bool {
    let each = path.iter().all(|want| match (want, parts.next()) {
        (_, None) => false,
        (Lit(lit), Some(seg)) => seg == *lit,
        (Number, Some(seg)) => !seg.is_empty() && seg.bytes().all(|b| b.is_ascii_digit()),
        (Name, Some(seg)) => !seg.is_empty(),
    });
    each && parts.next().is_none()
}

/// What a description says that the table does not know, for a host that checks one: nothing here reports it yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// A header no shape matches. Its keys are not checked — there is nothing
    /// to check them against.
    UnknownHeader { line: usize, name: String },
    UnknownKey {
        line: usize,
        header: String,
        key: String,
    },
}

#[cfg(test)]
mod languages_tests;
#[cfg(test)]
mod tests;
