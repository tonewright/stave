// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::btree_map::Entry;

use super::{Edits, Rank};
use crate::spell::toml_key;
use crate::{Document, Made, Span, Tree};

pub(super) struct Opened {
    order: usize,
    lines: String,
    whole: bool,
}

impl Edits<'_, '_> {
    /// One key of a new table at the end. Calls for the same path share a header.
    /// Fails at application if the table cannot be added or a value is invalid.
    pub fn append_entry(&mut self, path: &[&str], key: &str, value: &str) {
        self.read(value);
        let header = path.iter().map(|k| toml_key(k)).collect::<Vec<_>>().join(".");
        self.open_lines(None, header, format!("{} = {value}{}", toml_key(key), self.nl), false);
    }

    /// Insert new keys into a top-level table in order, using literal keys and one space around the equals sign
    /// under a header. A missing table is appended. Invalid values or name collisions refuse the batch.
    pub fn insert_entries<'v>(&mut self, section: &str, entries: impl IntoIterator<Item = (&'v str, &'v str)>) {
        use std::fmt::Write;
        let table = self.tree.get(self.tree.root(), section);
        let mut lines = String::new();
        for (key, value) in entries {
            if let Some(id) = table {
                if !self.tree.is_table(id) {
                    self.refuse(true, super::Conflict::Blocked);
                    return;
                }
                self.taken.push((id, key.to_string()));
                if !matches!(self.tree.made(id), Made::Header | Made::Implicit) {
                    if !self.add(id, &[key], value) {
                        self.refuse(true, super::Conflict::Blocked);
                    }
                    continue;
                }
                self.filled.insert(id);
            }
            self.read(value);
            write!(lines, "{} = {value}{}", crate::key_of(key), self.nl).unwrap();
        }
        if !lines.is_empty() {
            if let Some(id) = table {
                let header = self.tree.node(id);
                if self.tree.made(id) == Made::Implicit {
                    self.sets.push(super::Set::Lines(id, lines));
                } else {
                    let after = self.doc.under(header).last().map_or(header, |(at, _)| at);
                    self.after_node(after, Rank::Line, lines);
                }
            } else {
                self.open_lines(None, toml_key(section), lines, false);
            }
        }
    }

    pub(super) fn open(&mut self, at: Option<u32>, header: String, key: &str, value: &str) {
        let source = format!("x = {value}");
        let doc = Document::parse(&source);
        let tree = Tree::of(&doc);
        let table = tree.get(tree.root(), "x").filter(|&t| tree.made(t) == Made::Inline && tree.is_table(t));
        let (header, lines) = match table {
            Some(t) => {
                let mut lines = String::new();
                tree.entries(t).for_each(|(k, held)| crate::out::entry(&mut lines, &tree, &toml_key(k), held));
                (format!("{header}.{key}"), lines.replace('\n', self.nl))
            }
            None => (header, format!("{key} = {value}{}", self.nl)),
        };
        self.open_lines(at, header, lines, table.is_some());
    }

    pub(super) fn open_lines(&mut self, at: Option<u32>, header: String, lines: String, whole: bool) {
        let order = self.opened.len();
        match self.opened.entry((at, header)) {
            Entry::Occupied(entry) => {
                let o = entry.into_mut();
                if whole || o.whole {
                    self.failure.get_or_insert(super::Conflict::Overlap);
                }
                o.lines.push_str(&lines);
            }
            Entry::Vacant(entry) => {
                entry.insert(Opened { order, lines, whole });
            }
        }
    }

    pub(super) fn place_opened(&mut self) {
        let nl = self.nl;
        let mut tail = String::new();
        let mut opened: Vec<_> = std::mem::take(&mut self.opened).into_iter().collect();
        opened.sort_unstable_by_key(|(_, o)| o.order);
        for ((at, header), o) in opened {
            match at {
                Some(at) => self.splice(Span { from: at, to: at }, Rank::Table, format!("[{header}]{nl}{}{nl}", o.lines)),
                None => {
                    tail.push_str(nl);
                    tail.push('[');
                    tail.push_str(&header);
                    tail.push(']');
                    tail.push_str(nl);
                    tail.push_str(&o.lines);
                }
            }
        }
        if !tail.is_empty() {
            let bare = self.doc.source().trim().is_empty();
            self.append(if bare { tail.trim_start() } else { &tail });
        }
    }
}

#[test]
fn inserted_entries_cannot_replace_existing_or_pending_names() {
    use super::Conflict;
    let doc = Document::parse("a={x=1}");
    let tree = Tree::of(&doc);
    for key in ["x", "y"] {
        let mut edits = Edits::new(&doc, &tree);
        edits.insert_entries("a", [("y", "2"), (key, "3")]);
        assert_eq!(edits.try_apply(), Err(Conflict::NameTaken));
    }
}

#[test]
fn opening_an_implicit_table_keeps_literal_values_and_empty_keys() {
    let doc = Document::parse("[''.b]\nx=1\n");
    let tree = Tree::of(&doc);
    let mut edits = Edits::new(&doc, &tree);
    let value = "{\n  x = 2, # keep here\n}";
    edits.insert_entries("", [("c", value), ("d", "4")]);
    let out = edits.try_apply().unwrap();
    assert!(out.contains(&format!("c = {value}\nd = 4\n")));
    assert!(out.ends_with(doc.source()));
    let mut edits = Edits::new(&doc, &tree);
    edits.insert_entries("", [("c", "3")]);
    edits.rekey(tree.get(tree.root(), "").unwrap(), "new");
    assert_eq!(edits.try_apply().unwrap(), "[new]\nc = 3\n\n[new.b]\nx=1\n");
}
