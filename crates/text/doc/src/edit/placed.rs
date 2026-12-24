// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{dotted, inline, up, Edits, Rank};
use crate::spell::toml_key;
use crate::{Id, Kind, Made, Span};

impl Edits<'_, '_> {
    pub(super) fn owner(&self, table: Id) -> Id {
        up(self.tree, table).find(|&at| self.tree.made(at) != Made::Dotted).unwrap_or(table)
    }

    pub(super) fn place(&mut self) {
        for (table, keys, value) in std::mem::take(&mut self.sets) {
            self.place_set(table, &keys, &value);
        }
        for (table, key) in std::mem::take(&mut self.copies) {
            self.place_copy(table, &key);
        }
        let pushes = std::mem::take(&mut self.pushes);
        let arrays: std::collections::BTreeSet<Id> = pushes.iter().map(|(array, ..)| *array).collect();
        for array in arrays {
            let items: Vec<(&str, &str)> = pushes.iter().filter(|(of, ..)| *of == array).map(|(_, value, note)| (value.as_str(), note.as_str())).collect();
            self.place_pushed(array, &items);
        }
        self.place_opened();
    }

    fn key(&self, id: Id) -> String {
        self.renamed.get(&id).cloned().unwrap_or_else(|| toml_key(self.tree.key(id)))
    }

    fn named(&self, table: Id) -> Vec<String> {
        let mut keys: Vec<String> = up(self.tree, table).filter(|&at| !self.tree.key(at).is_empty()).map(|at| self.key(at)).collect();
        keys.reverse();
        keys
    }

    fn place_set(&mut self, table: Id, keys: &[String], value: &str) {
        let tree = self.tree;
        let owner = self.owner(table);
        let mut path: Vec<String> = up(tree, table).take_while(|&at| at != owner).map(|at| self.key(at)).collect();
        path.reverse();
        path.extend(keys.iter().map(|key| toml_key(key)));
        let key = path.join(".");
        let Some((last, tables)) = path.split_last() else { return };
        let header = || self.named(owner).iter().chain(tables).map(String::as_str).collect::<Vec<_>>().join(".");
        match tree.made(owner) {
            Made::Inline => self.added.push((owner, format!("{key} = {value}"))),
            Made::Implicit => self.open(Some(self.doc.node_at(tree.node(owner)).map_or(0, |n| n.span.from)), header(), last, value),
            Made::Root if owner == table && !tables.is_empty() => self.open(None, header(), last, value),
            Made::Header | Made::Root | Made::Dotted => {
                let plain = path.len() == 1;
                let last = |entries: &mut dyn Iterator<Item = (usize, crate::Entry<'_>)>| entries.filter(|(_, entry)| !plain || !dotted(entry.key)).last().map(|(at, _)| at);
                let block = || match tree.made(owner) {
                    Made::Root => last(&mut self.doc.preamble()),
                    _ => Some(last(&mut self.doc.under(tree.node(owner))).unwrap_or(tree.node(owner))),
                };
                let after = match owner == table {
                    true => block(),
                    false => self.last_line(table).or_else(block),
                };
                match after {
                    Some(after) => {
                        let line = self.line(after, &key, value);
                        self.after_node(after, Rank::Line, line);
                    }
                    None => {
                        let gap = if self.doc.kind(0) == Some(Kind::Header) { self.nl } else { "" };
                        self.splice(Span::default(), Rank::Line, format!("{key} = {value}{}{gap}", self.nl));
                    }
                }
            }
        }
    }

    fn place_copy(&mut self, table: Id, key: &str) {
        let node = self.tree.node(table);
        let lines: Vec<usize> = self.doc.under(node).map(|(at, _)| at).collect();
        let mut path = self.tree.parent(table).map_or_else(Vec::new, |parent| self.named(parent));
        path.push(key.to_string());
        let mut copy = format!("{}[{}]{}", self.nl, path.join("."), self.nl);
        for at in &lines {
            copy.push_str(self.doc.text(*at));
            if !copy.ends_with('\n') {
                copy.push_str(self.nl);
            }
        }
        self.after_node(lines.last().copied().unwrap_or(node), Rank::Table, copy);
    }

    fn place_pushed(&mut self, array: Id, items: &[(&str, &str)]) {
        let (src, nl) = (self.doc.source(), self.nl);
        let span = self.tree.span(array);
        let (open, close) = (span.from as usize, (span.to as usize).saturating_sub(1));
        let lines = |indent: &str| items.iter().map(|(value, note)| format!("{indent}{value},{note}{nl}")).collect::<String>();
        let Some(last) = self.tree.children(array).filter(|item| !self.removed.contains(item)).last() else {
            if !inline::commented(src, span) {
                self.cuts.retain(|(container, _)| *container != array);
                return self.splice(span, Rank::Line, format!("[{nl}{}]", lines("  ")));
            }
            let (at, lead) = inline::before_close(src, span);
            return self.splice(Span::new(at, at), Rank::Line, format!("{}{}", if lead { nl } else { "" }, lines("  ")));
        };
        let lined = self.tree.children(array).last().is_some_and(|end| src[self.tree.span(end).to as usize..close].contains('\n'));
        let item = self.tree.span(last);
        let (from, to) = (item.from as usize, item.to as usize);
        let start = src[..from].rfind('\n').map_or(0, |p| p + 1);
        let end = src[to..].find('\n').map(|p| to + p).filter(|end| *end < close);
        match (end.filter(|_| lined), start > open && src[start..from].trim().is_empty()) {
            (Some(end), true) => {
                if !src[to..end].trim_start().starts_with(',') {
                    self.splice(Span::new(to, to), Rank::Line, String::from(","));
                }
                self.splice(Span::new(end + 1, end + 1), Rank::Line, lines(&src[start..from]));
            }
            _ => self.splice(Span::new(to, to), Rank::Line, items.iter().map(|(value, _)| format!(", {value}")).collect()),
        }
    }

    fn last_line(&self, table: Id) -> Option<usize> {
        let tree = self.tree;
        tree.children(table)
            .filter_map(|c| match tree.made(c) {
                Made::Dotted => self.last_line(c),
                Made::Inline => Some(tree.node(c)),
                _ => None,
            })
            .max()
    }

    pub(super) fn line(&self, after: usize, key: &str, value: &str) -> String {
        let text = self.doc.text(after);
        let (indent, column) = match self.doc.node_at(after) {
            Some(n) if n.kind == Kind::Entry => {
                let (key, head) = ((n.head.from - n.span.from) as usize, (n.head.to - n.span.from) as usize);
                let indent = text[..key].trim_start_matches('\u{feff}');
                (indent, text[head..].find('=').map_or(0, |eq| indent.len() + head - key + eq))
            }
            _ => ("", 0),
        };
        let gap = column.saturating_sub(indent.len() + key.len()).max(1);
        format!("{indent}{key}{:gap$}= {value}{}", "", self.nl)
    }

    pub(super) fn after_node(&mut self, node: usize, rank: Rank, text: String) {
        let Some(n) = self.doc.node_at(node) else { return };
        let text = match self.doc.text(node).ends_with('\n') {
            true => text,
            false => format!("{}{text}", self.nl),
        };
        self.splice(Span { from: n.span.to, to: n.span.to }, rank, text);
    }
}
