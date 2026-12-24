// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::spell::{line_end, toml_key};
use crate::{Document, Id, Kind, Made, Shape, Span, Tree};

mod inline;
mod opened;

/// Changes to one document, each landing on the bytes that state its fact whichever spelling states it -- a header's
/// block, a dotted key, an inline table -- and applied at once. Every byte no change reaches renders as it was read.
pub struct Edits<'t, 'a> {
    doc: &'t Document<'a>,
    tree: &'t Tree<'a>,
    nl: &'static str,
    splices: Vec<(Span, String)>,
    cuts: Vec<(Id, u32)>,
    added: Vec<(Id, String)>,
    opened: Vec<opened::Opened>,
}

impl<'t, 'a> Edits<'t, 'a> {
    pub fn new(doc: &'t Document<'a>, tree: &'t Tree<'a>) -> Self {
        Self { doc, tree, nl: line_end(doc.source()), splices: Vec::new(), cuts: Vec::new(), added: Vec::new(), opened: Vec::new() }
    }

    /// The line ending the file's new lines take.
    pub fn nl(&self) -> &'static str {
        self.nl
    }

    pub fn is_empty(&self) -> bool {
        self.splices.is_empty() && self.cuts.is_empty() && self.added.is_empty()
    }

    /// A value written on the right of an `=` or in an array, spelled `text` instead.
    pub fn replace(&mut self, id: Id, text: impl Into<String>) {
        let text = text.into();
        if self.tree.text(id) != text {
            self.splices.push((self.tree.span(id), text));
        }
    }

    /// The key `id` is held under, spelled `key` instead, quoted where TOML needs it.
    pub fn rekey(&mut self, id: Id, key: &str) {
        if self.tree.key(id) != key {
            self.splices.push((self.tree.key_span(id), toml_key(key)));
        }
    }

    /// `value`, as TOML spells it, set at `keys` under `table`: over the value there, in place of the table there, or
    /// where `table` is written. False where a key on the way holds a value, or the table there is dotted inside an
    /// inline table.
    pub fn set(&mut self, table: Id, keys: &[&str], value: &str) -> bool {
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
                    self.remove(found);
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
    /// `order` lists before `key`, else first. False where `key` names a table.
    pub fn set_in_order(&mut self, key: &str, value: &str, order: &[&str]) -> bool {
        let root = self.tree.root();
        if self.tree.get(root, key).is_some() {
            return self.set(root, &[key], value);
        }
        let rank = |k: &str| order.iter().position(|o| *o == k).unwrap_or(order.len());
        let mine = rank(key);
        let after = self.doc.preamble().filter(|(_, e)| rank(e.key) < mine).map(|(at, _)| at).last();
        match after {
            Some(at) => {
                let line = self.line(at, &toml_key(key), value);
                self.after_node(at, line);
            }
            None => {
                let at = if self.doc.source().starts_with('\u{feff}') { '\u{feff}'.len_utf8() } else { 0 };
                let gap = if self.doc.kind(0) == Some(Kind::Header) { self.nl } else { "" };
                self.splices.push((Span::new(at, at), format!("{} = {value}{}{gap}", toml_key(key), self.nl)));
            }
        }
        true
    }

    /// A key and what it holds taken out, with every table and line that states nothing else. A table that ends the
    /// file takes the blank lines above it, as [`Edits::append`] would have written them.
    pub fn remove(&mut self, id: Id) {
        let tree = self.tree;
        match (tree.made(id), tree.shape(id)) {
            (Made::Root, _) => {}
            (Made::Header, Shape::Array) | (Made::Implicit | Made::Dotted, _) => {
                for c in tree.children(id) {
                    self.remove(c);
                }
            }
            (Made::Header, _) => {
                let range = self.doc.block(tree.node(id));
                let blank = |at: usize| self.doc.node_at(at).is_some_and(|n| n.kind == Kind::Trivia && n.span.of(self.doc.source()).trim().is_empty());
                let mut first = range.start;
                while range.end >= self.doc.len() && first > 0 && blank(first - 1) {
                    first -= 1;
                }
                let from = self.doc.node_at(first).map_or(0, |n| n.span.from);
                let to = self.doc.node_at(range.end.saturating_sub(1)).map_or(from, |n| n.span.to);
                self.splices.push((Span { from, to }, String::new()));
                self.remove_headed(id);
            }
            (Made::Inline, _) => {
                let Some(node) = self.doc.node_at(tree.node(id)) else { return };
                let anchor = tree.key_span(id).from;
                match node.kind == Kind::Entry && node.tail.from <= anchor && anchor < node.tail.to {
                    true => self.cut(id, anchor),
                    false => self.splices.push((node.span, String::new())),
                }
            }
        }
    }

    /// A table or key's name spelled `spelled` wherever the file writes it: each header and dotted key through it.
    pub fn rename(&mut self, id: Id, spelled: &str) {
        for span in Tree::mentions(self.doc, id) {
            if span.of(self.doc.source()) != spelled {
                self.splices.push((span, spelled.to_string()));
            }
        }
    }

    /// `value` added to the array holding `item`, right after it.
    pub fn add_after(&mut self, item: Id, value: &str) {
        let at = self.tree.span(item).to;
        self.splices.push((Span { from: at, to: at }, format!(", {value}")));
    }

    /// `value` added to the array holding `item`, right before it.
    pub fn add_before(&mut self, item: Id, value: &str) {
        let at = self.tree.span(item).from;
        self.splices.push((Span { from: at, to: at }, format!("{value}, ")));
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
        match inside && src[start..from].trim().is_empty() {
            true => self.splices.push((Span::new(start, start), format!("{}{value},{}{}", &src[start..from], noted(note), self.nl))),
            false => self.add_before(item, value),
        }
    }

    /// `value` added as the last item of `array`: on a line of its own where its last item stands on one, or where it
    /// is empty and spans lines.
    pub fn push(&mut self, array: Id, value: &str) {
        self.pushed(array, value, None);
    }

    /// [`Self::push`], its line ending in the comment `note` where it stands on one of its own.
    pub fn push_noted(&mut self, array: Id, value: &str, note: &str) {
        self.pushed(array, value, Some(note));
    }

    fn pushed(&mut self, array: Id, value: &str, note: Option<&str>) {
        let (src, nl, note) = (self.doc.source(), self.nl, noted(note));
        let span = self.tree.span(array);
        let (open, close) = (span.from as usize, (span.to as usize).saturating_sub(1));
        let Some(last) = self.tree.children(array).last() else {
            let bare = src[open + 1..close].trim().is_empty();
            let line = src[..close].rfind('\n').map_or(0, |p| p + 1);
            return match (bare, line > open && src[line..close].trim().is_empty()) {
                (true, _) => self.splices.push((span, format!("[{nl}  {value},{note}{nl}]"))),
                (false, true) => self.splices.push((Span::new(line, line), format!("  {value},{note}{nl}"))),
                (false, false) => self.splices.push((Span::new(close, close), format!("{nl}  {value},{note}{nl}"))),
            };
        };
        let item = self.tree.span(last);
        let (from, to) = (item.from as usize, item.to as usize);
        let start = src[..from].rfind('\n').map_or(0, |p| p + 1);
        let end = src[to..].find('\n').map(|p| to + p).filter(|end| *end < close);
        match (end, start > open && src[start..from].trim().is_empty()) {
            (Some(end), true) => {
                if !src[to..end].trim_start().starts_with(',') {
                    self.splices.push((Span::new(to, to), String::from(",")));
                }
                self.splices.push((Span::new(end + 1, end + 1), format!("{}{value},{note}{nl}", &src[start..from])));
            }
            _ => self.add_after(last, value),
        }
    }

    /// A table stated again beside itself under `key`: a header's block line by line, a dotted or inline table as an
    /// inline one, without its comments. False for a table no key
    /// holds, and for one with a table of its own written under a header of its own.
    pub fn duplicate(&mut self, table: Id, key: &str) -> bool {
        let tree = self.tree;
        let Some(parent) = tree.parent(table) else { return false };
        match tree.made(table) {
            Made::Header if tree.shape(table) == Shape::Table && !tree.key(table).is_empty() && !self.headed_below(table) => {
                let node = tree.node(table);
                let lines: Vec<usize> = self.doc.under(node).map(|(at, _)| at).collect();
                let path = match tree.dotted(parent) {
                    p if p.is_empty() => toml_key(key),
                    p => format!("{p}.{}", toml_key(key)),
                };
                let mut copy = format!("{}[{path}]{}", self.nl, self.nl);
                for at in &lines {
                    copy.push_str(self.doc.text(*at));
                    if !copy.ends_with('\n') {
                        copy.push_str(self.nl);
                    }
                }
                self.after_node(lines.last().copied().unwrap_or(node), copy);
                true
            }
            Made::Header | Made::Implicit | Made::Root => false,
            _ => {
                let spelled = tree.spelled(table);
                self.insert(parent, &[key], &spelled)
            }
        }
    }

    /// `text` at the end of the file, on a line of its own.
    pub fn append(&mut self, text: &str) {
        let src = self.doc.source();
        let at = src.len() as u32;
        let lead = match src.is_empty() || src.ends_with('\n') {
            true => "",
            false => self.nl,
        };
        self.splices.push((Span { from: at, to: at }, format!("{lead}{text}")));
    }

    /// `block`, its lines ended by `\n` as [`crate::Out`] writes them, at the end of the file in the file's own line
    /// ending.
    pub fn append_lines(&mut self, block: &str) {
        if !block.is_empty() {
            let block = block.replace("\r\n", "\n").replace('\n', self.nl);
            self.append(&block);
        }
    }

    /// The file with every change in it. `None` where two changes write over the same bytes.
    pub fn apply(mut self) -> Option<String> {
        self.place_opened();
        let src = self.doc.source();
        let mut cuts = self.cuts;
        let mut splices = self.splices;
        cuts.sort_unstable();
        cuts.dedup();
        let containers: std::collections::BTreeSet<Id> = cuts.iter().map(|(container, _)| *container).chain(self.added.iter().map(|(container, _)| *container)).collect();
        for container in containers {
            let gone: Vec<u32> = cuts.iter().filter(|(of, _)| *of == container).map(|(_, anchor)| *anchor).collect();
            let added: Vec<&str> = self.added.iter().filter(|(of, _)| *of == container).map(|(_, entry)| entry.as_str()).collect();
            inline::changed((src, self.nl), self.tree, container, (&gone, &added), &mut splices);
        }
        splices.sort_by(|a, b| a.0.from.cmp(&b.0.from).then(b.0.is_empty().cmp(&a.0.is_empty())).then(b.0.to.cmp(&a.0.to)));
        let mut kept: Vec<(Span, String)> = Vec::with_capacity(splices.len());
        let mut last: Option<usize> = None;
        for (span, text) in splices {
            if let Some(at) = last {
                let (outer, text_of) = &mut kept[at];
                let said = text_of.is_empty();
                let inside = span.from > outer.from || (span.from == outer.from && !span.is_empty());
                if inside && span.from < outer.to {
                    match (span.is_empty(), span.to <= outer.to, said, text.is_empty()) {
                        (true, ..) => return None,
                        (false, true, _, true) | (false, true, true, false) => continue,
                        (false, false, true, true) => {
                            outer.to = span.to;
                            continue;
                        }
                        _ => return None,
                    }
                }
            }
            if !span.is_empty() {
                last = Some(kept.len());
            }
            kept.push((span, text));
        }
        let mut out = String::with_capacity(src.len() + kept.iter().map(|(_, t)| t.len()).sum::<usize>());
        let mut at = 0usize;
        for (span, text) in &kept {
            out.push_str(&src[at..span.from as usize]);
            out.push_str(text);
            at = span.to as usize;
        }
        out.push_str(&src[at..]);
        Some(out)
    }

    fn insert(&mut self, table: Id, keys: &[&str], value: &str) -> bool {
        let tree = self.tree;
        let mut owner = table;
        let mut path: Vec<&str> = Vec::new();
        while tree.made(owner) == Made::Dotted {
            path.push(tree.key(owner));
            let Some(up) = tree.parent(owner) else { return false };
            owner = up;
        }
        path.reverse();
        path.extend_from_slice(keys);
        let key = path.iter().map(|k| toml_key(k)).collect::<Vec<_>>().join(".");
        let (tables, last) = path.split_at(path.len() - 1);
        let header = || std::iter::once(tree.dotted(owner)).filter(|d| !d.is_empty()).chain(tables.iter().map(|k| toml_key(k))).collect::<Vec<_>>().join(".");
        match tree.made(owner) {
            Made::Inline if tree.is_table(owner) => self.added.push((owner, format!("{key} = {value}"))),
            Made::Inline => return false,
            Made::Implicit => self.open(Some(self.doc.node_at(tree.node(owner)).map_or(0, |n| n.span.from)), header(), last[0], value),
            Made::Root if owner == table && !tables.is_empty() => self.open(None, header(), last[0], value),
            Made::Header | Made::Root | Made::Dotted => {
                let plain = path.len() == 1;
                let last = |entries: &mut dyn Iterator<Item = (usize, crate::Entry<'a>)>| {
                    let mut any = None;
                    let mut kept = None;
                    for (at, entry) in entries {
                        any = Some(at);
                        if !dotted(entry.key) {
                            kept = Some(at);
                        }
                    }
                    if plain { kept } else { any }
                };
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
                        self.after_node(after, line);
                    }
                    None => {
                        let gap = match self.doc.kind(0) {
                            Some(Kind::Header) => self.nl,
                            _ => "",
                        };
                        self.splices.push((Span::default(), format!("{key} = {value}{}{gap}", self.nl)));
                    }
                }
            }
        }
        true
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

    fn line(&self, after: usize, key: &str, value: &str) -> String {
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

    fn remove_headed(&mut self, id: Id) {
        let tree = self.tree;
        for c in tree.children(id) {
            match tree.made(c) {
                Made::Header | Made::Implicit => self.remove(c),
                Made::Dotted => self.remove_headed(c),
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

    fn after_node(&mut self, node: usize, text: String) {
        let Some(n) = self.doc.node_at(node) else { return };
        let text = match self.doc.text(node).ends_with('\n') {
            true => text,
            false => format!("{}{text}", self.nl),
        };
        self.splices.push((Span { from: n.span.to, to: n.span.to }, text));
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

fn noted(note: Option<&str>) -> String {
    note.map_or_else(String::new, |note| format!(" # {note}"))
}

#[cfg(test)]
mod tests;
