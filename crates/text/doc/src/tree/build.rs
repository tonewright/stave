// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;

use fx_hash::FxMap;

use super::parse;
use super::{FaultKind, Id, Made, Shape, Tree, NONE};
use crate::scan::Node;
use crate::{Document, Kind, Span};

// Every slot past a node is opened by one of these bytes, so their count sizes the slots once. Counted a word at a
// time: byte by byte it was 40% of building a description's tree at the release profile's opt-level (14.6 µs against
// 1.4 µs on a 12.6 KB description).
fn structural(b: &[u8]) -> usize {
    const LOW: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    const ONES: u64 = 0x0101_0101_0101_0101;
    let zero = |x: u64| !(((x & LOW) + LOW) | x | LOW) >> 7;
    let (words, rest) = b.as_chunks::<8>();
    let mut n = 0usize;
    for word in words {
        let w = u64::from_le_bytes(*word);
        let hits = b",{[.".iter().map(|c| zero(w ^ (ONES * u64::from(*c)))).sum::<u64>();
        n += (hits.wrapping_mul(ONES) >> 56) as usize;
    }
    n + rest.iter().filter(|c| matches!(c, b',' | b'{' | b'[' | b'.')).count()
}

// Past this many keys a table is found through its index: walking a table and indexing it cross near 44 keys, measured.
const WALKED: u32 = 32;

pub(super) fn build<'a>(doc: &Document<'a>, watch: Option<FxMap<Id, Vec<Span>>>) -> Tree<'a> {
    let src = doc.source();
    let values = structural(src.as_bytes());
    let mut tree = Tree {
        src,
        slots: Vec::with_capacity(doc.len() + values + 1),
        faults: Vec::new(),
        watch,
        previous: FxMap::default(),
        index: FxMap::default(),
    };
    tree.push(Shape::Table, Made::Root, Span::default(), 0);
    let mut keys: parse::Keys<'a> = Vec::with_capacity(8);
    let mut table = Some(0u32);
    for (at, node) in doc.nodes() {
        let at = at as u32;
        match node.kind {
            Kind::Header => {
                table = header(&mut tree, &mut keys, node, at);
                trailing(&mut tree, node);
            }
            Kind::Entry => {
                if let Some(t) = table {
                    entry(&mut tree, &mut keys, t, node, at);
                }
            }
            Kind::Trivia => {
                let text = node.span.of(src).trim_start_matches('\u{feff}').trim();
                if !text.is_empty() && !text.starts_with('#') {
                    tree.fault(node.span, FaultKind::Stray);
                }
            }
        }
    }
    tree.index = FxMap::default();
    tree
}

fn trailing(tree: &mut Tree<'_>, node: &Node) {
    let (head, line) = (node.head.to as usize, node.span.to as usize);
    if !node.double && matches!(&tree.src[head..line], "]\n" | "]\r\n" | "]") {
        return;
    }
    let Some(close) = tree.src[head..line].find(']') else { return };
    let after = head + close + if node.double { 2 } else { 1 };
    let rest = tree.src[after..line].trim();
    if !rest.is_empty() && !rest.starts_with('#') {
        tree.fault(Span::new(after, line), FaultKind::Stray);
    }
}

fn header<'a>(tree: &mut Tree<'a>, keys: &mut parse::Keys<'a>, node: &Node, at: u32) -> Option<u32> {
    if !parse::keys(tree.src, node.head, keys) {
        tree.fault(node.head, FaultKind::BadKey);
        return None;
    }
    let ((last, last_span), parents) = keys.split_last()?;
    let mut table = 0u32;
    for (key, span) in parents {
        table = descend(tree, table, key, *span, at)?;
    }
    let (last, last_span) = (last.clone(), *last_span);
    let found = tree.find(table, &last);
    if node.double {
        let array = match found {
            None => {
                let a = tree.push(Shape::Array, Made::Header, node.head, at);
                tree.named(a, last, last_span);
                tree.enter(table, a);
                a
            }
            Some(a) if tree.slots[a as usize].shape == Shape::Array && tree.slots[a as usize].made == Made::Header => a,
            Some(_) => {
                tree.fault(last_span, FaultKind::NotATable);
                return None;
            }
        };
        tree.mention(array, last_span);
        let item = tree.push(Shape::Table, Made::Header, node.head, at);
        tree.named(item, Cow::Borrowed(""), last_span);
        tree.link(array, item);
        return Some(item);
    }
    if let Some(t) = found {
        tree.mention(t, last_span);
    }
    match found {
        None => {
            let t = tree.push(Shape::Table, Made::Header, node.head, at);
            tree.named(t, last, last_span);
            tree.enter(table, t);
            tree.mention(t, last_span);
            Some(t)
        }
        Some(t) => {
            let slot = &mut tree.slots[t as usize];
            match (slot.shape, slot.made) {
                (Shape::Table, Made::Implicit) => {
                    slot.made = Made::Header;
                    slot.span = node.head;
                    slot.node = at;
                    slot.key_span = last_span;
                    Some(t)
                }
                (Shape::Table, Made::Header | Made::Dotted) => {
                    tree.previous.insert(node.head.from, slot.key_span);
                    tree.fault(node.head, FaultKind::TableTwice);
                    Some(t)
                }
                _ => {
                    tree.fault(last_span, FaultKind::NotATable);
                    None
                }
            }
        }
    }
}

#[allow(clippy::ptr_arg)]
fn descend<'a>(tree: &mut Tree<'a>, table: u32, key: &Cow<'a, str>, span: Span, at: u32) -> Option<u32> {
    let Some(found) = tree.find(table, key) else {
        let t = tree.push(Shape::Table, Made::Implicit, span, at);
        tree.named(t, key.clone(), span);
        tree.enter(table, t);
        tree.mention(t, span);
        return Some(t);
    };
    let slot = &tree.slots[found as usize];
    match (slot.shape, slot.made) {
        (Shape::Table, Made::Inline) => {}
        (Shape::Table, _) => {
            tree.mention(found, span);
            return Some(found);
        }
        (Shape::Array, Made::Header) if slot.last != NONE => {
            let last = slot.last;
            tree.mention(found, span);
            return Some(last);
        }
        _ => {}
    }
    tree.fault(span, FaultKind::NotATable);
    None
}

fn entry<'a>(tree: &mut Tree<'a>, keys: &mut parse::Keys<'a>, table: u32, node: &Node, at: u32) {
    let value = parse::value(tree, keys, node.tail, at);
    let name = node.head.of(tree.src);
    if !name.is_empty() && name.bytes().all(parse::bare) {
        return tree.place(table, &[(Cow::Borrowed(name), node.head)], value, at);
    }
    if !parse::keys(tree.src, node.head, keys) {
        tree.fault(node.head, FaultKind::BadKey);
        return;
    }
    tree.place(table, keys, value, at);
}

impl<'a> Tree<'a> {
    #[inline]
    fn enter(&mut self, table: u32, child: u32) {
        self.append(table, child);
        if self.slots[table as usize].count > WALKED {
            self.index_from(table, child);
        }
    }

    fn index_from(&mut self, table: u32, child: u32) {
        let t = &self.slots[table as usize];
        let mut at = if t.count == WALKED + 1 {
            if self.index.is_empty() {
                self.index.reserve((self.slots.capacity() / 4).clamp(t.count as usize, 4096));
            } else {
                self.index.reserve(t.count as usize);
            }
            t.first
        } else {
            child
        };
        while at != NONE {
            let slot = &self.slots[at as usize];
            self.index.entry((table, slot.key.clone())).or_insert(at);
            at = slot.next;
        }
    }

    #[inline]
    fn find(&self, table: u32, key: &str) -> Option<u32> {
        let t = &self.slots[table as usize];
        if t.count > WALKED {
            let index: &FxMap<(u32, Cow<'_, str>), u32> = &self.index;
            return index.get(&(table, Cow::Borrowed(key))).copied();
        }
        let mut at = t.first;
        while at != NONE {
            let slot = &self.slots[at as usize];
            if slot.key == key {
                return Some(at);
            }
            at = slot.next;
        }
        None
    }

    pub(super) fn place(&mut self, table: u32, keys: &[(Cow<'a, str>, Span)], value: u32, node: u32) {
        let Some(((last, last_span), parents)) = keys.split_last() else { return };
        let mut at = table;
        for (key, span) in parents {
            at = match self.find(at, key) {
                None => {
                    let t = self.push(Shape::Table, Made::Dotted, *span, node);
                    self.named(t, key.clone(), *span);
                    self.enter(at, t);
                    t
                }
                Some(t) if self.slots[t as usize].shape == Shape::Table && self.slots[t as usize].made == Made::Header => {
                    self.previous.insert(span.from, self.slots[t as usize].key_span);
                    return self.fault(*span, FaultKind::TableTwice)
                }
                Some(t) if self.slots[t as usize].shape == Shape::Table && self.slots[t as usize].made != Made::Inline => t,
                Some(_) => return self.fault(*span, FaultKind::NotATable),
            };
            self.mention(at, *span);
        }
        if let Some(first) = self.find(at, last) {
            self.previous.insert(last_span.from, self.slots[first as usize].key_span);
            return self.fault(*last_span, FaultKind::KeyTwice);
        }
        self.named(value, last.clone(), *last_span);
        self.enter(at, value);
        self.mention(value, *last_span);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_structural_bytes_are_counted_exactly_at_any_length_and_beside_any_byte() {
        let text = "a.b = [1, { x = \"é.ü\" }]\u{0}\u{1},-{[.\u{7f}\u{ff}\u{2c}";
        for end in (0..=text.len()).filter(|at| text.is_char_boundary(*at)) {
            let b = &text.as_bytes()[..end];
            assert_eq!(super::structural(b), b.iter().filter(|c| matches!(c, b',' | b'{' | b'[' | b'.')).count(), "{end}");
        }
    }
}
