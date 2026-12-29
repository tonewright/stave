// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Parse and edit the TOML dialect used by Overtone files.
//!
//! [`Document::parse`] records the source spans of headers, entries and intervening text.
//! [`Document::render`] preserves every byte until the document changes.
//!
//! [`Tree::of`] resolves paths and records syntax faults. Use [`Edits`] to apply changes
//! at the original source locations. The caller provides the text and handles file I/O.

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
pub use edit::{Conflict, Edits};
pub use escape::unescaped;
pub use header::{Header, Segments};
pub use out::{entry, table, Line, Out};
pub use spell::{escaped, float, key_into, key_of, line_end, literal, quote, quote_into, quoted, toml_key};
pub use uncommented::{said, uncommented, Said};
pub use tree::{Children, Fault, FaultKind, Id, Made, Place, Shape, Tree};
pub use value::Value;
pub use version::{stated_version, stated_version_in};

/// A document and the tree resolved from that same document.
pub struct Parsed<'a> {
    doc: Document<'a>,
    tree: Tree<'a>,
}

impl<'a> Parsed<'a> {
    /// Parse once, retaining syntax faults on the tree.
    pub fn read(source: &'a str) -> Self {
        let doc = Document::parse(source);
        let tree = Tree::of(&doc);
        Self { doc, tree }
    }

    /// The original statements and trivia, using the same source offsets as the tree.
    pub fn document(&self) -> &Document<'a> {
        &self.doc
    }

    /// The resolved tree, including any syntax faults.
    pub fn tree(&self) -> &Tree<'a> {
        &self.tree
    }

    /// Start a batch against the document that supplied this tree's node IDs.
    pub fn edits(&self) -> Edits<'_, 'a> {
        Edits::new(&self.doc, &self.tree)
    }

    /// Take both views without copying their nodes.
    pub fn into_parts(self) -> (Document<'a>, Tree<'a>) {
        (self.doc, self.tree)
    }
}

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
