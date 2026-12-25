// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The dialect of TOML every file of an Overtone mod is written in.
//!
//! Headers and entries, and nothing above them: this knows what `[a.b.c]` and
//! `key = value` are, and has never heard of a mesh, a component or a sheet.
//! What the words mean is the crates' above it; see `docs/DIALECT.md`.
//!
//! **Lossless.** The nodes tile the source exactly, and rendering writes each
//! node's own bytes back, so `render(parse(s)) == s` for any input at all and
//! an edit reaches its own bytes and no others. That is not a property to be
//! maintained; it is the only thing the renderer can do.
//!
//! **Lazy.** A node carries spans. A value is parsed when somebody asks for it
//! and never otherwise, because almost no reader of one of these files wants
//! more than a handful of the values in it.

mod document;
mod edit;
mod escape;
mod header;
mod lines;
mod out;
mod scan;
mod skip;
mod spell;
mod tree;
mod uncommented;
mod value;
mod version;

pub use document::{head, opens_table, stated, Document, Entry};
pub use scan::Node;
pub use lines::Lines;
pub use edit::Edits;
pub use escape::unescaped;
pub use header::{Header, Segments};
pub use out::{entry, table, Line, Out};
pub use spell::{escaped, float, key_into, key_of, line_end, literal, quote, quote_into, quoted, toml_key};
pub use uncommented::{said, uncommented, Said};
pub use tree::{Children, Fault, FaultKind, Id, Made, Place, Shape, Tree};
pub use value::Value;
pub use version::{stated_version, stated_version_in};

/// A byte range of the source, as `u32` because a node is counted in millions
/// and a file in kilobytes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub from: u32,
    pub to: u32,
}

impl Span {
    pub(crate) fn new(from: usize, to: usize) -> Self {
        Self {
            from: from as u32,
            to: to as u32,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.to <= self.from
    }

    pub fn len(&self) -> usize {
        (self.to - self.from) as usize
    }

    /// The bytes this names. Empty where the span is out of the string, which
    /// only a span from another source can be.
    pub fn of<'a>(&self, src: &'a str) -> &'a str {
        src.get(self.from as usize..self.to as usize).unwrap_or("")
    }
}

/// What one node of a document is.
///
/// `Trivia` is everything the dialect does not read: comments, blank lines, and
/// any line that is neither a header nor `key = value`. It is a kind rather
/// than a gap because the nodes have to tile the source for the render to be
/// lossless.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Header,
    Entry,
    Trivia,
}
