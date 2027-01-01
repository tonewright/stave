// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Validate an Overtone description and identify which fields a tool can regenerate.
//!
//! [`validate`] checks an existing [`stave_doc::Tree`] against [`JSON_SCHEMA`].
//! Check [`stave_doc::Tree::faults`] separately for syntax errors. Each [`Violation`] identifies
//! the offending node, or its parent when a required key is missing.
//!
//! [`Owner`] distinguishes fields derived by tools from fields edited by authors.
//! Preserve unknown keys when regenerating derived fields.

mod shapes;
mod check;
mod values;

pub use check::{validate, Expected, Validation, Violation};

pub use values::{correction, DOES, ENDS, KINDS, RIDER, SIDES};

use stave_doc::Header;

pub use shapes::{BONES, CARD, CONDITIONS, CONDITION_BLOCK, DRIFT, EXPRESSION, FINISH, LOOK, OPTION, PREAMBLE_NAMED, SECTION, SHAPES_NAMED, SLIDER, STEP, TEAR};

use Seg::{Lit, Name, Number};

/// The bundled JSON schema for validating a complete description in an editor.
pub const JSON_SCHEMA: &str = include_str!("../overtone.mod.schema.json");

/// The description format supported by the bundled schema, and the one place it is stated: a host reads its own from here.
pub const FORMAT: u32 = 98;

/// Versions readable by the description schema. A host may impose additional constraints.
pub const FORMATS: file_version::Versions = file_version::Versions::new(FORMAT, FORMAT);

/// A condition site. A missing table or key matches any table or key respectively.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stated {
    pub table: Option<&'static [Seg]>,
    pub key: Option<&'static str>,
}

/// Whether a dotted table header and key identify a condition site.
pub fn holds_a_condition(header: &str, key: &str) -> bool {
    CONDITIONS.iter().any(|s| s.key.is_none_or(|k| k == key) && s.table.is_none_or(|t| fits(t, Header { name: header, double: false }.segments())))
}

/// One part of a header's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seg {
    Lit(&'static str),
    /// A component or remap number.
    Number,
    /// A user-defined name, such as a variable or a named condition.
    Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arity {
    Unique,
    /// An array of tables, such as `[[rule]]`. Declaration order can determine precedence.
    Repeated,
}

/// Who can update a field when a mod is imported again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    /// A tool can regenerate this field from the mod's files.
    Derived,
    /// Preserve this field during imports, including when a tool edited it on the author’s behalf.
    Authored,
}

/// Rules for keys beyond the explicitly listed ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Free {
    /// Only the named ones.
    None,
    /// Arbitrary names, such as the conditions in `[when]`.
    Any(Owner),
    /// A `wear.<target>` assignment for a component, piece or material.
    Wear(Owner),
    /// A texture key, including a well-formed name newer than this build.
    Words(Owner),
}

/// The declared keys of a block and the rules for additional keys.
#[derive(Debug, Clone, Copy)]
pub struct Keys {
    named: &'static [&'static [(&'static str, Owner)]],
    pub free: Free,
}

impl Keys {
    /// Iterate over names and owners in declaration order.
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
    const BLOCKS: [Keys; 3] = [PREAMBLE_NAMED, DRIFT, STEP];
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

/// An unrecognized header or key. Use [`validate`] for schema violations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// A header that matches no known table shape.
    UnknownHeader { line: usize, name: String },
    /// An unrecognized key in a known table.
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
