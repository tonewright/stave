// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

mod build;
mod date;
mod parse;
mod place;

use std::borrow::Cow;

use fx_hash::FxMap;

use crate::{Document, Span};

pub use place::Place;

/// One node of a [`Tree`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(u32);

impl Id {
    /// Its place among its tree's nodes, below [`Tree::count`]: what a reader keeps a mark of each node by.
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// What a node holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Table,
    Array,
    String,
    Integer,
    Float,
    Boolean,
    /// A value TOML has and nothing here reads, a date among them, or one that did not parse.
    Other,
}

/// How a table or array came to be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Made {
    Root,
    /// `[a.b]`, or `[[a.b]]` for the array and each table in it.
    Header,
    /// Named only on the way to a deeper header: `a` of `[a.b]`.
    Implicit,
    /// Named on the way to a deeper key: `a` of `a.b = 1`.
    Dotted,
    /// Written as a value, on the right of an `=`: a scalar, `{ ... }` or `[ ... ]`.
    Inline,
}

/// Something the file says that TOML does not allow, at the span it says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault {
    pub span: Span,
    pub kind: FaultKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultKind {
    /// A key stated twice in one table. The first is read.
    KeyTwice,
    /// A table named by two headers, by a header after a dotted key made it, or by a dotted key after a header made it.
    TableTwice,
    /// A key used as a table where it holds a value, or as a value where it names a table.
    NotATable,
    /// A value nothing here can read.
    BadValue,
    /// A key that is not TOML's: empty, or spelled with a character a bare key cannot hold.
    BadKey,
    /// A line that is neither a header, an entry, a comment nor blank.
    Stray,
}

pub(crate) const NONE: u32 = u32::MAX;

#[derive(Debug, Clone)]
pub(crate) struct Slot<'a> {
    pub(crate) shape: Shape,
    pub(crate) made: Made,
    pub(crate) key: Cow<'a, str>,
    pub(crate) key_span: Span,
    pub(crate) span: Span,
    pub(crate) node: u32,
    pub(crate) first: u32,
    pub(crate) last: u32,
    pub(crate) next: u32,
    pub(crate) count: u32,
    pub(crate) parent: u32,
}

/// Tables, arrays and values with their source locations and syntax faults.
pub struct Tree<'a> {
    pub(crate) src: &'a str,
    pub(crate) slots: Vec<Slot<'a>>,
    pub(crate) faults: Vec<Fault>,
    watch: Option<FxMap<Id, Vec<Span>>>,
    previous: FxMap<u32, Span>,
    index: FxMap<(u32, Cow<'a, str>), u32>,
}

impl<'a> Tree<'a> {
    /// Resolve headers, dotted keys and inline values into a single tree. See [`Self::faults`] for errors.
    pub fn of(doc: &Document<'a>) -> Self {
        build::build(doc, None)
    }

    /// Every span a node's key is written at: each header and dotted key that passes through it, and its own.
    pub fn mentions(doc: &Document<'a>, id: Id) -> Vec<Span> {
        Self::mentions_of(doc, [id]).remove(&id).unwrap_or_default()
    }

    /// All header and dotted key mentions of the requested nodes in source order, from one walk.
    pub fn key_spans(doc: &Document<'_>, ids: &[Id]) -> Vec<(Id, Span)> {
        let mut found: Vec<_> = Self::mentions_of(doc, ids.iter().copied()).into_iter()
            .flat_map(|(id, spans)| spans.into_iter().map(move |span| (id, span))).collect();
        found.sort_unstable_by_key(|(id, span)| (span.from, *id));
        found
    }

    pub(crate) fn mentions_of(doc: &Document<'_>, ids: impl IntoIterator<Item = Id>) -> FxMap<Id, Vec<Span>> {
        let watch = ids.into_iter().map(|id| (id, Vec::new())).collect();
        build::build(doc, Some(watch)).watch.unwrap_or_default()
    }

    /// The earlier spelling of the key or table repeated at `span`, if any.
    pub fn first_statement(&self, span: Span) -> Option<Span> {
        self.previous.get(&span.from).copied()
    }

    /// How many nodes it holds, the root included.
    pub fn count(&self) -> usize {
        self.slots.len()
    }

    /// The top-level table.
    pub fn root(&self) -> Id {
        Id(0)
    }

    pub fn source(&self) -> &'a str {
        self.src
    }

    pub fn faults(&self) -> &[Fault] {
        &self.faults
    }

    pub fn shape(&self, id: Id) -> Shape {
        self.slot(id).shape
    }

    pub fn made(&self, id: Id) -> Made {
        self.slot(id).made
    }

    pub fn is_table(&self, id: Id) -> bool {
        self.slot(id).shape == Shape::Table
    }

    /// The key a node is held under in its table, unquoted. Empty for the root and an array's items.
    pub fn key(&self, id: Id) -> &str {
        &self.slot(id).key
    }

    /// Where that key is written: the last segment of a dotted key or header.
    pub fn key_span(&self, id: Id) -> Span {
        self.slot(id).key_span
    }

    /// Where the node is written: a value's own text, or the name inside a table's header.
    pub fn span(&self, id: Id) -> Span {
        self.slot(id).span
    }

    /// The text of [`Self::span`].
    pub fn text(&self, id: Id) -> &'a str {
        self.slot(id).span.of(self.src)
    }

    /// The document node the node is written in: its header for a table a header makes, the entry otherwise.
    pub fn node(&self, id: Id) -> usize {
        self.slot(id).node as usize
    }

    /// The node under `key` in `table`. `None` where `table` holds no such key or is no table.
    pub fn get(&self, table: Id, key: &str) -> Option<Id> {
        self.children(table).find(|c| self.slot(*c).key == key)
    }

    /// The table or array a node is held in. `None` for the root.
    pub fn parent(&self, id: Id) -> Option<Id> {
        let parent = self.slot(id).parent;
        (parent != NONE).then_some(Id(parent))
    }

    /// The keys from the root to a node, joined by dots: `option.hair.0`. An item of an array of tables is its array's.
    pub fn dotted(&self, id: Id) -> String {
        let mut keys = Vec::new();
        let mut at = Some(id);
        while let Some(one) = at.filter(|a| a.0 != 0) {
            if !self.key(one).is_empty() {
                keys.push(crate::spell::toml_key(self.key(one)));
            }
            at = self.parent(one);
        }
        keys.reverse();
        keys.join(".")
    }

    /// The node at a path of keys from `from`.
    pub fn path(&self, from: Id, keys: &[&str]) -> Option<Id> {
        keys.iter().try_fold(from, |at, key| self.get(at, key))
    }

    /// A table's entries or an array's items, in the order the file states them.
    pub fn children(&self, id: Id) -> Children<'_, 'a> {
        Children { tree: self, at: self.slot(id).first }
    }

    /// Every node below `id`, at any depth, in the order the file states them.
    pub fn descendants(&self, id: Id) -> Vec<Id> {
        let mut out = Vec::new();
        let mut open = vec![id];
        while let Some(at) = open.pop() {
            let children: Vec<Id> = self.children(at).collect();
            out.extend(&children);
            open.extend(children.into_iter().filter(|c| matches!(self.shape(*c), Shape::Table | Shape::Array)));
        }
        out.sort_by_key(|at| self.span(*at).from);
        out
    }

    /// A table's keys with the node under each.
    pub fn entries(&self, table: Id) -> impl Iterator<Item = (&str, Id)> + '_ {
        self.children(table).map(|c| (self.key(c), c))
    }

    /// How many entries or items a table or array holds.
    pub fn len(&self, id: Id) -> usize {
        self.slot(id).count as usize
    }

    pub fn is_empty(&self, id: Id) -> bool {
        self.slot(id).count == 0
    }

    /// A string's value, quotes removed and escapes read. Borrowed unless it carries an escape.
    pub fn string(&self, id: Id) -> Option<Cow<'a, str>> {
        let slot = self.slot(id);
        (slot.shape == Shape::String).then(|| parse::string(slot.span.of(self.src))).flatten()
    }

    /// Map decoded byte ranges to source spans, reading the escapes once. None for a non-string
    /// or malformed value. The returned function rejects ranges that split a character.
    pub fn string_offsets(&self, id: Id) -> Option<impl Fn(std::ops::Range<usize>) -> Option<Span> + 'a> {
        let text = self.text(id);
        let start = self.span(id).from as usize + 1;
        if self.shape(id) != Shape::String || text.len() < 2 {
            return None;
        }
        let inner = text.get(1..text.len() - 1)?;
        let mapped = if text.starts_with('"') && inner.contains('\\') { Some(crate::unescaped(inner)?) } else { None };
        Some(move |range: std::ops::Range<usize>| {
            let at = |i: usize| start + mapped.as_ref().map_or(i, |(_, offsets)| offsets[i]);
            let decoded = mapped.as_ref().map_or(inner, |(s, _)| s.as_str());
            decoded.get(range.clone())?;
            Some(Span::new(at(range.start), at(range.end)))
        })
    }

    /// Every text of a key that takes one text or a list of them, in order; what is no text is left out.
    pub fn texts(&self, id: Id) -> Vec<String> {
        let one = self.string(id).into_iter();
        one.chain(self.children(id).filter_map(|at| self.string(at))).map(Cow::into_owned).collect()
    }

    pub fn integer(&self, id: Id) -> Option<i64> {
        let slot = self.slot(id);
        (slot.shape == Shape::Integer).then(|| parse::integer(slot.span.of(self.src))).flatten()
    }

    /// A float's value, or an integer's as one.
    pub fn float(&self, id: Id) -> Option<f64> {
        let slot = self.slot(id);
        matches!(slot.shape, Shape::Float | Shape::Integer).then(|| number(slot.span.of(self.src))).flatten()
    }

    /// A node as TOML spells it on one line: the file's own text where it is written as a value, rebuilt inline
    /// where a header or dotted keys made it.
    pub fn spelled(&self, id: Id) -> Cow<'a, str> {
        let slot = self.slot(id);
        if slot.made == Made::Inline {
            return Cow::Borrowed(slot.span.of(self.src));
        }
        let mut out = String::new();
        self.inline(id, &mut out);
        Cow::Owned(out)
    }

    fn inline(&self, id: Id, out: &mut String) {
        let slot = self.slot(id);
        if slot.made == Made::Inline {
            out.push_str(slot.span.of(self.src));
            return;
        }
        let (open, close) = match slot.shape {
            Shape::Table => ("{ ", " }"),
            _ => ("[", "]"),
        };
        if slot.count == 0 {
            out.push_str(if slot.shape == Shape::Table { "{}" } else { "[]" });
            return;
        }
        out.push_str(open);
        for (n, child) in self.children(id).enumerate() {
            if n > 0 {
                out.push_str(", ");
            }
            if slot.shape == Shape::Table {
                crate::spell::key_into(out, self.key(child));
                out.push_str(" = ");
            }
            self.inline(child, out);
        }
        out.push_str(close);
    }

    pub fn boolean(&self, id: Id) -> Option<bool> {
        match (self.slot(id).shape, self.text(id)) {
            (Shape::Boolean, "true") => Some(true),
            (Shape::Boolean, "false") => Some(false),
            _ => None,
        }
    }

    fn slot(&self, id: Id) -> &Slot<'a> {
        &self.slots[id.0 as usize]
    }

    pub(crate) fn push(&mut self, shape: Shape, made: Made, span: Span, node: u32) -> u32 {
        let at = self.slots.len() as u32;
        self.slots.push(Slot { shape, made, key: Cow::Borrowed(""), key_span: span, span, node, first: NONE, last: NONE, next: NONE, count: 0, parent: NONE });
        at
    }

    #[inline]
    pub(crate) fn link(&mut self, array: u32, item: u32) {
        debug_assert_eq!(self.slots[array as usize].shape, Shape::Array);
        self.append(array, item);
    }

    #[inline]
    fn append(&mut self, parent: u32, child: u32) {
        match self.slots[parent as usize].last {
            NONE => self.slots[parent as usize].first = child,
            last => self.slots[last as usize].next = child,
        }
        let p = &mut self.slots[parent as usize];
        p.last = child;
        p.count += 1;
        self.slots[child as usize].parent = parent;
    }

    pub(crate) fn mention(&mut self, slot: u32, span: Span) {
        if let Some(spans) = self.watch.as_mut().and_then(|map| map.get_mut(&Id(slot))) {
            spans.push(span);
        }
    }

    pub(crate) fn fault(&mut self, span: Span, kind: FaultKind) {
        self.faults.push(Fault { span, kind });
    }

    pub(crate) fn named(&mut self, at: u32, key: Cow<'a, str>, key_span: Span) {
        let slot = &mut self.slots[at as usize];
        slot.key = key;
        slot.key_span = key_span;
    }
}

/// The entries or items of one table or array.
pub struct Children<'t, 'a> {
    tree: &'t Tree<'a>,
    at: u32,
}

impl Iterator for Children<'_, '_> {
    type Item = Id;

    fn next(&mut self) -> Option<Id> {
        if self.at == NONE {
            return None;
        }
        let id = Id(self.at);
        self.at = self.tree.slots[self.at as usize].next;
        Some(id)
    }
}

#[cfg(test)]
mod tests;

pub(crate) fn number(text: &str) -> Option<f64> {
    parse::integer(text).map(|v| v as f64).or_else(|| parse::float(text))
}
