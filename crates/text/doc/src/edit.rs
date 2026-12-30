// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};

use crate::spell::{line_end, toml_key};
use crate::{Document, Id, Kind, Made, Shape, Span, Tree};

mod inline;
mod joined;
mod opened;
mod placed;

/// Why a set of edits could not be made together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conflict {
    InvalidValue,
    InvalidName,
    Blocked,
    Overlap,
    NameTaken,
    InvalidOutput,
}

/// Changes to one document, applied at once, each on the bytes that state its fact in whichever spelling. Each speaks of
/// the document as it was read, whatever the others do.
pub struct Edits<'t, 'a> {
    doc: &'t Document<'a>,
    tree: &'t Tree<'a>,
    nl: &'static str,
    splices: Vec<Splice>,
    cuts: Vec<(Id, u32)>,
    added: Vec<(Id, String)>,
    opened: BTreeMap<(Option<u32>, String), opened::Opened>,
    sets: Vec<Set>,
    copies: Vec<(Id, String)>,
    pushes: Vec<(Id, String, String)>,
    removed: BTreeSet<Id>,
    replaced: BTreeSet<Id>,
    filled: BTreeSet<Id>,
    renamed: BTreeMap<Id, String>,
    pending: Vec<Id>,
    new: Vec<(Id, String)>,
    taken: Vec<(Id, String)>,
    failure: Option<Conflict>,
}

enum Set {
    Value(Id, Vec<String>, String),
    Lines(Id, String),
}

struct Splice {
    span: Span,
    above: u32,
    rank: Rank,
    text: String,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Line,
    Table,
    End,
}

impl<'t, 'a> Edits<'t, 'a> {
    pub fn new(doc: &'t Document<'a>, tree: &'t Tree<'a>) -> Self {
        Self {
            doc,
            tree,
            nl: line_end(doc.source()),
            splices: Vec::new(),
            cuts: Vec::new(),
            added: Vec::new(),
            opened: BTreeMap::new(),
            sets: Vec::new(),
            copies: Vec::new(),
            pushes: Vec::new(),
            removed: BTreeSet::new(),
            replaced: BTreeSet::new(),
            filled: BTreeSet::new(),
            renamed: BTreeMap::new(),
            pending: Vec::new(),
            new: Vec::new(),
            taken: Vec::new(),
            failure: None,
        }
    }

    /// The line ending the file's new lines take.
    pub fn nl(&self) -> &'static str {
        self.nl
    }

    /// The first refusal already known. Further conflicts can be found when applying the edits.
    pub fn failure(&self) -> Option<Conflict> {
        self.failure
    }

    fn refuse(&mut self, when: bool, why: Conflict) {
        if when {
            self.failure.get_or_insert(why);
        }
    }

    /// Whether nothing was asked for, a change that could not be made counted as asked.
    pub fn is_empty(&self) -> bool {
        self.failure.is_none() && self.pending.is_empty() && self.opened.is_empty() && self.splices.is_empty() && self.cuts.is_empty() && self.sets.is_empty() && self.copies.is_empty() && self.pushes.is_empty()
    }

    /// A value written on the right of an `=` spelled `text` instead, or an array's item, which `text` may spell several of.
    pub fn replace(&mut self, id: Id, text: impl Into<String>) {
        let text = text.into();
        if self.tree.text(id) != text {
            match self.tree.parent(id).is_some_and(|parent| self.tree.shape(parent) == Shape::Array) {
                true => self.read_items(&text),
                false => self.read(&text),
            }
            self.overwrite(id);
            self.splice(self.tree.span(id), Rank::Line, text);
        }
    }

    /// The key `id` is held under, spelled `key` instead, quoted where TOML needs it: as [`Edits::rename`] does.
    pub fn rekey(&mut self, id: Id, key: &str) {
        if self.tree.key(id) != key {
            self.rename(id, &toml_key(key));
        }
    }

    /// `value`, as TOML spells it, set at `keys` under `table`, over what is there or where `table` is written. False
    /// where a key on the way holds a value, or the table there is dotted inside an inline table, and then
    /// [`Edits::apply`] refuses the rest with it.
    pub fn set(&mut self, table: Id, keys: &[&str], value: &str) -> bool {
        let set = self.set_at(table, keys, value);
        self.refuse(!set, Conflict::Blocked);
        set
    }

    fn set_at(&mut self, table: Id, keys: &[&str], value: &str) -> bool {
        let tree = self.tree;
        let mut at = table;
        for (n, key) in keys.iter().enumerate() {
            match tree.get(at, key) {
                Some(found) if n + 1 == keys.len() => {
                    if tree.made(found) == Made::Inline {
                        self.replace(found, value);
                        return true;
                    }
                    if tree.made(found) == Made::Dotted && self.inline_around(found) {
                        return false;
                    }
                    self.overwrite(found);
                    self.take_out(found, true);
                    return self.insert(at, &keys[n..], value);
                }
                Some(found) if tree.is_table(found) => at = found,
                Some(_) => return false,
                None => return self.insert(at, &keys[n..], value),
            }
        }
        false
    }

    /// `value` set at the root key `key`: over the value there, else on a line after the last key of the head that
    /// `order` lists before `key`, else first. False where [`Edits::set`] is.
    pub fn set_in_order(&mut self, key: &str, value: &str, order: &[&str]) -> bool {
        let root = self.tree.root();
        if self.tree.get(root, key).is_some() {
            return self.set(root, &[key], value);
        }
        self.read(value);
        self.new.push((root, key.to_string()));
        let rank = |k: &str| order.iter().position(|o| *o == k).unwrap_or(order.len());
        let mine = rank(key);
        let after = self.doc.preamble().filter(|(_, e)| rank(e.key) < mine).map(|(at, _)| at).last();
        match after {
            Some(at) => {
                let line = self.line(at, &toml_key(key), value);
                self.after_node(at, Rank::Line, line);
            }
            None => {
                let gap = if self.doc.kind(0) == Some(Kind::Header) { self.nl } else { "" };
                self.splice(Span::default(), Rank::Line, format!("{} = {value}{}{gap}", toml_key(key), self.nl));
            }
        }
        true
    }

    /// A key and what it holds taken out, with every table and line that states nothing else. A table that ends the
    /// file takes the blank lines above it, as [`Edits::append`] would have written them.
    pub fn remove(&mut self, id: Id) {
        self.removed.insert(id);
        self.take_out(id, true);
    }

    /// Like `remove`, keeping the blank lines above a final table.
    pub fn remove_in_place(&mut self, id: Id) {
        self.removed.insert(id);
        self.take_out(id, false);
    }

    /// A table or key's name spelled `spelled` wherever the file writes it: each header and dotted key through it.
    pub fn rename(&mut self, id: Id, spelled: &str) {
        let name = key_in(spelled);
        let pending = self.tree.made(id) != Made::Inline && name.as_deref() != Some(self.tree.key(id))
            && self.tree.parent(id).is_some_and(|p| self.tree.is_table(p));
        if pending {
            self.pending.push(id);
        } else {
            let mut spans = match self.tree.made(id) {
                Made::Inline => vec![self.tree.key_span(id)],
                _ => Tree::mentions(self.doc, id),
            };
            spans.retain(|span| span.of(self.doc.source()) != spelled);
            if spans.is_empty() {
                return;
            }
            spans.into_iter().for_each(|span| self.splice(span, Rank::Line, spelled.to_string()));
        }
        self.refuse(name.is_none(), Conflict::InvalidName);
        let twice = self.renamed.insert(id, spelled.to_string()).is_some();
        self.refuse(twice, Conflict::Overlap);
        self.taken.extend(self.tree.parent(id).zip(name));
    }

    /// `value`, one item or several, added to the array holding `item`, right after it.
    pub fn add_after(&mut self, item: Id, value: &str) {
        self.insert_items(self.tree.parent(item), value);
        let at = self.tree.span(item).to;
        self.splice(Span { from: at, to: at }, Rank::Line, format!(", {value}"));
    }

    /// `value`, one item or several, added to the array holding `item`, right before it.
    pub fn add_before(&mut self, item: Id, value: &str) {
        self.insert_items(self.tree.parent(item), value);
        let at = self.tree.span(item).from;
        self.splice(Span { from: at, to: at }, Rank::Line, format!("{value}, "));
    }

    /// `value` added to the array holding `item`, before it: on a line of its own where `item` stands on one.
    pub fn add_line_before(&mut self, item: Id, value: &str) {
        self.line_before(item, value, None);
    }

    /// [`Self::add_line_before`], its line ending in the comment `note` where it stands on one of its own.
    pub fn add_noted_line_before(&mut self, item: Id, value: &str, note: &str) {
        self.line_before(item, value, Some(note));
    }

    fn line_before(&mut self, item: Id, value: &str, note: Option<&str>) {
        let (src, from) = (self.doc.source(), self.tree.span(item).from as usize);
        let start = src[..from].rfind('\n').map_or(0, |p| p + 1);
        let inside = self.tree.parent(item).is_some_and(|array| start > self.tree.span(array).from as usize);
        if !inside || !src[start..from].trim().is_empty() {
            return self.add_before(item, value);
        }
        self.insert_items(self.tree.parent(item), value);
        let note = self.noted(note);
        self.splice(Span::new(start, start), Rank::Line, format!("{}{value},{note}{}", &src[start..from], self.nl));
    }

    /// Append to a bracketed array, matching its line breaks. Other targets refuse the batch with `Conflict::Blocked`.
    pub fn push(&mut self, array: Id, value: &str) {
        self.pushed(array, value, None);
    }

    /// [`Self::push`], its line ending in the comment `note` where it stands on one of its own.
    pub fn push_noted(&mut self, array: Id, value: &str, note: &str) {
        self.pushed(array, value, Some(note));
    }

    fn pushed(&mut self, array: Id, value: &str, note: Option<&str>) {
        self.insert_items(Some(array), value);
        self.filled.insert(array);
        let note = self.noted(note);
        self.pushes.push((array, value.to_string(), note));
    }

    /// A table stated again beside itself under `key`: a header's block line by line, a dotted or inline table as an
    /// inline one, without its comments. False for a table no key holds, and for one with a table of its own written
    /// under a header of its own, and then [`Edits::apply`] refuses the rest with it.
    pub fn duplicate(&mut self, table: Id, key: &str) -> bool {
        let copied = self.copied(table, key);
        self.refuse(!copied, Conflict::Blocked);
        copied
    }

    fn copied(&mut self, table: Id, key: &str) -> bool {
        let tree = self.tree;
        let Some(parent) = tree.parent(table) else { return false };
        let copied = match tree.made(table) {
            Made::Header if tree.shape(table) == Shape::Table && !tree.key(table).is_empty() && !self.headed_below(table) => {
                self.filled.insert(parent);
                self.copies.push((table, toml_key(key)));
                true
            }
            Made::Header | Made::Implicit | Made::Root => false,
            _ => self.add(parent, &[key], &tree.spelled(table)),
        };
        if copied {
            self.taken.push((parent, key.to_string()));
        }
        copied
    }

    /// `text` at the end of the file, on a line of its own.
    pub fn append(&mut self, text: &str) {
        let src = self.doc.source();
        let at = src.len() as u32;
        let lead = match src.is_empty() || src.ends_with('\n') {
            true => "",
            false => self.nl,
        };
        self.splice(Span { from: at, to: at }, Rank::End, format!("{lead}{text}"));
    }

    /// `block`, its lines ended by `\n` as [`crate::Out`] writes them, at the end of the file in the file's own line
    /// ending.
    pub fn append_lines(&mut self, block: &str) {
        if !block.is_empty() {
            let block = block.replace("\r\n", "\n").replace('\n', self.nl);
            self.append(&block);
        }
    }

    fn insert(&mut self, table: Id, keys: &[&str], value: &str) -> bool {
        let added = self.add(table, keys, value);
        self.new.extend(keys.first().filter(|_| added).map(|key| (table, key.to_string())));
        added
    }

    fn add(&mut self, table: Id, keys: &[&str], value: &str) -> bool {
        let owner = self.owner(table);
        if self.tree.made(owner) == Made::Inline && !self.tree.is_table(owner) {
            return false;
        }
        self.read(value);
        self.filled.insert(table);
        self.sets.push(Set::Value(table, keys.iter().map(|key| key.to_string()).collect(), value.to_string()));
        true
    }

    fn overwrite(&mut self, id: Id) {
        let repeated = !self.replaced.insert(id);
        self.refuse(repeated, Conflict::Overlap);
    }

    fn read(&mut self, value: &str) {
        self.refuse(!reads(value), Conflict::InvalidValue);
    }

    fn insert_items(&mut self, array: Option<Id>, value: &str) {
        let valid = array.is_some_and(|id| self.tree.shape(id) == Shape::Array && self.tree.made(id) == Made::Inline);
        self.refuse(!valid, Conflict::Blocked);
        self.read_items(value);
    }

    fn read_items(&mut self, items: &str) {
        self.refuse(items.trim().is_empty() || !reads(&format!("[\n{items}\n]")), Conflict::InvalidValue);
    }

    fn noted(&mut self, note: Option<&str>) -> String {
        self.refuse(note.is_some_and(|note| note.contains(['\n', '\r'])), Conflict::InvalidValue);
        note.map_or_else(String::new, |note| format!(" # {note}"))
    }

    fn splice(&mut self, span: Span, rank: Rank, text: String) {
        self.splices.push(Splice { span, above: span.from, rank, text });
    }

    fn take_out(&mut self, id: Id, trim_above: bool) {
        let tree = self.tree;
        match (tree.made(id), tree.shape(id)) {
            (Made::Root, _) => {}
            (Made::Header, Shape::Array) | (Made::Implicit | Made::Dotted, _) => {
                for c in tree.children(id) {
                    self.take_out(c, trim_above);
                }
            }
            (Made::Header, _) => {
                let range = self.doc.block(tree.node(id));
                let blank = |at: usize| self.doc.node_at(at).is_some_and(|n| n.kind == Kind::Trivia && n.span.of(self.doc.source()).trim().is_empty());
                if range.clone().any(|at| self.doc.kind(at) == Some(Kind::Trivia) && !blank(at)) {
                    for at in range {
                        if let Some(node) = self.doc.node_at(at).filter(|n| n.kind != Kind::Trivia) {
                            self.splice(node.span, Rank::Line, String::new());
                        }
                    }
                    return self.take_out_headed(id, trim_above);
                }
                let mut first = range.start;
                while trim_above && range.end >= self.doc.len() && first > 0 && blank(first - 1) {
                    first -= 1;
                }
                let from = |node: usize| self.doc.node_at(node).map_or(0, |n| n.span.from);
                let (above, from) = (from(first), from(range.start));
                let to = self.doc.node_at(range.end.saturating_sub(1)).map_or(from, |n| n.span.to);
                self.splices.push(Splice { span: Span { from, to }, above, rank: Rank::Line, text: String::new() });
                self.take_out_headed(id, trim_above);
            }
            (Made::Inline, _) => {
                let Some(node) = self.doc.node_at(tree.node(id)) else { return };
                let anchor = tree.key_span(id).from;
                match node.kind == Kind::Entry && node.tail.from <= anchor && anchor < node.tail.to {
                    true => self.cut(id, anchor),
                    false => self.splice(node.span, Rank::Line, String::new()),
                }
            }
        }
    }

    fn take_out_headed(&mut self, id: Id, trim_above: bool) {
        let tree = self.tree;
        for c in tree.children(id) {
            match tree.made(c) {
                Made::Header | Made::Implicit => self.take_out(c, trim_above),
                Made::Dotted => self.take_out_headed(c, trim_above),
                _ => {}
            }
        }
    }

    fn headed_below(&self, id: Id) -> bool {
        let tree = self.tree;
        tree.children(id).any(|c| matches!(tree.made(c), Made::Header | Made::Implicit) || (tree.is_table(c) && self.headed_below(c)))
    }

    fn inline_around(&self, id: Id) -> bool {
        let tree = self.tree;
        let mut up = tree.parent(id);
        while let Some(p) = up.filter(|p| tree.made(*p) == Made::Dotted) {
            up = tree.parent(p);
        }
        up.is_some_and(|p| tree.made(p) == Made::Inline)
    }

    fn cut(&mut self, id: Id, anchor: u32) {
        let tree = self.tree;
        let mut container = tree.parent(id);
        while let Some(c) = container.filter(|c| tree.made(*c) != Made::Inline) {
            container = tree.parent(c);
        }
        if let Some(container) = container {
            self.cuts.push((container, anchor));
        }
    }
}

fn reads(value: &str) -> bool {
    if matches!(value.as_bytes().first(), Some(b'0'..=b'9' | b'+' | b'-')) && crate::tree::number(value).is_some() {
        return true;
    }
    let line = format!("x = {value}");
    let doc = Document::parse(&line);
    doc.len() == 1 && doc.entry(0).is_some_and(|entry| entry.value == value.trim()) && Tree::of(&doc).faults().is_empty()
}

fn key_in(spelled: &str) -> Option<String> {
    let line = format!("{spelled} = 0");
    let doc = Document::parse(&line);
    let tree = Tree::of(&doc);
    let key = tree.children(tree.root()).next().filter(|key| doc.len() == 1 && tree.text(*key) == "0" && tree.faults().is_empty())?;
    Some(tree.key(key).to_string())
}

fn up<'t>(tree: &'t Tree<'_>, id: Id) -> impl Iterator<Item = Id> + 't {
    std::iter::successors(Some(id), |&at| tree.parent(at))
}

fn dotted(key: &str) -> bool {
    let mut quote: Option<char> = None;
    for c in key.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '.') => return true,
            _ => {}
        }
    }
    false
}

#[cfg(test)]
mod tests;
