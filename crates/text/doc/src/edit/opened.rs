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

    fn open_lines(&mut self, at: Option<u32>, header: String, lines: String, whole: bool) {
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
