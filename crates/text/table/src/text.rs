// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;
use std::cell::{OnceCell, RefCell};

use stave_doc::{Document, FaultKind, Id, Kind, Made, Shape, Tree};

use file_version::{Standing, Versions};

use crate::{Cell, Declared, Fault, Read};

const ENTERED: u8 = 1;
const CONSUMED: u8 = 2;

struct TreeFault {
    node: usize,
    fault: Fault,
    claimed: bool,
}

/// A table's text opened for its reader: its tree, its `version` and `game` checked, and every node a reader took
/// marked, so that one no reader took is a fault.
pub struct Text<'a> {
    tree: Tree<'a>,
    file: &'static str,
    starts: OnceCell<stave_doc::Lines>,
    nodes: Vec<(u32, bool)>,
    marks: RefCell<Vec<u8>>,
    tree_faults: RefCell<Vec<TreeFault>>,
    faults: RefCell<Vec<Fault>>,
    key: &'static str,
    game: bool,
    version: u32,
    stated: Standing,
    reads: bool,
}

impl<'a> Text<'a> {
    /// `text` as a table `declared` reads it, its version stated as `version`, of the game `game` where it is a game's
    /// and the caller names it.
    pub fn open(text: &'a str, declared: &Declared, game: Option<&str>) -> Text<'a> {
        Text::opened(text, declared, "version", game)
    }

    /// `text` opened for a reader of some of its rows alone, where the file is another reader's: its version, its game
    /// and every other key are judged there, and a row read here is left out with its faults as any table's is.
    pub fn part(text: &'a str) -> Text<'a> {
        Text::parsed(text, "", "", false)
    }

    fn parsed(text: &'a str, file: &'static str, key: &'static str, game: bool) -> Text<'a> {
        let doc = Document::parse(text);
        let tree = Tree::of(&doc);
        let nodes = doc.nodes().map(|(_, n)| (n.span.from, n.kind == Kind::Header)).collect();
        let marks = RefCell::new(vec![0; tree.count()]);
        let mut opened = Text { tree, file, starts: OnceCell::new(), nodes, marks, tree_faults: RefCell::default(), faults: RefCell::default(), key, game, version: 0, stated: Standing::Unstated, reads: false };
        let found: Vec<TreeFault> = opened.tree.faults().iter().map(|f| TreeFault { node: opened.node_at(f.span.from), fault: Fault::at(opened.line_at(f.span.from), said(f.kind)), claimed: false }).collect();
        *opened.tree_faults.get_mut() = found;
        opened
    }

    pub(crate) fn opened(text: &'a str, declared: &Declared, key: &'static str, game: Option<&str>) -> Text<'a> {
        let mut opened = Text::parsed(text, declared.file, key, declared.game);
        opened.stated = opened.version_of(declared.versions);
        if declared.game {
            let root = opened.root();
            let unreadable = match (root.get::<String>("game"), game) {
                (Ok(Some(stated)), Some(want)) if stated != want => Some(Fault::at(root.line_of("game"), format!("is a table of {stated}, not of {want}"))),
                (Ok(None), _) => Some(Fault::at(1, "states no `game`")),
                (Err(fault), _) => Some(fault),
                _ => None,
            };
            if let Some(fault) = unreadable {
                opened.fault(fault);
                opened.reads = false;
            }
        }
        opened
    }

    fn version_of(&mut self, versions: Versions) -> Standing {
        let stated = self.root().get::<u32>(self.key).map_or(Standing::Garbled, |said| versions.judge(said));
        match versions.read(self.key, stated) {
            Ok(version) => (self.version, self.reads) = (version, true),
            Err(unread) => self.fault(Fault::at(self.root().line_of(self.key), unread.to_string())),
        }
        stated
    }

    /// The version the table states, 0 where it states none it can.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// What its version says to the reader.
    pub fn stated(&self) -> Standing {
        self.stated
    }

    pub(crate) fn reads(&self) -> bool {
        self.reads
    }

    /// The top-level table.
    pub fn root(&self) -> Fields<'_, 'a> {
        Fields::opened(self, self.tree.root())
    }

    /// Every top-level key but its version's and a game's table's `game`, which the text reads itself, each with its
    /// node.
    pub fn entries(&self) -> impl Iterator<Item = (&str, Node<'_, 'a>)> {
        self.root().entries().filter(|(key, _)| *key != self.key && !(self.game && *key == "game"))
    }

    /// The rows under `path` from the root, read as [`crate::Node::rows`] reads them; none under a missing path.
    pub fn rows<T>(&self, path: &[&str], row: impl FnMut(&str, Fields<'_, 'a>) -> Result<T, Fault>) -> Vec<T> {
        let mut at = self.root();
        for key in path {
            match at.node(key).map(|node| node.fields()) {
                Some(Ok(next)) => at = next,
                Some(Err(fault)) => {
                    self.fault(fault);
                    return Vec::new();
                }
                None => return Vec::new(),
            }
        }
        at.rows(row)
    }

    /// Keep `fault` beside those the read found.
    pub fn fault(&self, fault: Fault) {
        self.faults.borrow_mut().push(fault);
    }

    /// The value `read` gave, its fault kept beside those the read found where it gave none.
    pub fn kept<T>(&self, read: Result<T, Fault>) -> Option<T> {
        read.map_err(|fault| self.fault(fault)).ok()
    }

    /// What the table read as: `value`, and every fault, a key no reader took among them where its rows were read.
    pub fn finish<T>(self, value: T) -> Read<T> {
        let mut faults = match self.reads {
            true => self.unread(self.tree.root()),
            false => Vec::new(),
        };
        let tree_faults: Vec<Fault> = self.tree_faults.into_inner().into_iter().filter(|f| !f.claimed).map(|f| f.fault).collect();
        let lines: Vec<u32> = tree_faults.iter().map(|f| f.line).collect();
        faults.extend(self.faults.into_inner().into_iter().filter(|f| !lines.contains(&f.line)));
        faults.extend(tree_faults);
        faults.sort_by_key(|f| f.line);
        Read { value, file: self.file, stated: self.stated, faults }
    }

    /// The digest of what the table means: moved by no comment, spacing, quoting or order
    /// of keys.
    pub fn digest(&self) -> blake3_digest::Sum {
        crate::digest::of(&self.tree)
    }

    fn mark(&self, id: Id, mark: u8) {
        let mut marks = self.marks.borrow_mut();
        marks[id.index()] = marks[id.index()].max(mark);
    }

    fn unread(&self, from: Id) -> Vec<Fault> {
        let marks = self.marks.borrow();
        let mut out = Vec::new();
        let mut stack = vec![from];
        while let Some(at) = stack.pop() {
            match marks[at.index()] {
                CONSUMED => {}
                ENTERED => stack.extend(self.tree.children(at)),
                _ => out.push(Fault::at(self.line(at), format!("states `{}`, which nothing reads", self.tree.dotted(at)))),
            }
        }
        out
    }

    fn row_faults(&self, row: Id) -> Vec<Fault> {
        if self.tree_faults.borrow().iter().all(|f| f.claimed) {
            return Vec::new();
        }
        let (mut first, mut last, mut headed) = (usize::MAX, 0, false);
        let mut stack = vec![row];
        while let Some(at) = stack.pop() {
            first = first.min(self.tree.node(at));
            last = last.max(self.tree.node(at));
            headed |= self.tree.made(at) == Made::Header;
            stack.extend(self.tree.children(at));
        }
        while headed && self.nodes.get(last + 1).is_some_and(|n| !n.1) {
            last += 1;
        }
        let mut found = self.tree_faults.borrow_mut();
        found.iter_mut().filter(|f| !f.claimed && (first..=last).contains(&f.node)).map(|f| {
            f.claimed = true;
            f.fault.clone()
        }).collect()
    }

    fn line(&self, id: Id) -> u32 {
        let span = match self.tree.shape(id) {
            Shape::Table | Shape::Array if !self.tree.key_span(id).is_empty() => self.tree.key_span(id),
            _ => self.tree.span(id),
        };
        self.line_at(span.from)
    }

    fn node_at(&self, at: u32) -> usize {
        self.nodes.partition_point(|n| n.0 <= at).saturating_sub(1)
    }

    fn line_at(&self, at: u32) -> u32 {
        let src = self.tree.source();
        self.starts.get_or_init(|| stave_doc::Lines::of(src)).at(at as usize) + 1
    }
}

/// A table of a row, its values handed by key and typed; each value read is marked, and one left unread is a fault.
#[derive(Clone, Copy)]
pub struct Fields<'t, 'a> {
    text: &'t Text<'a>,
    table: Id,
}

/// One value of a table, read as the type its reader asks for.
#[derive(Clone, Copy)]
pub struct Node<'t, 'a> {
    text: &'t Text<'a>,
    id: Id,
}

impl<'t, 'a> Fields<'t, 'a> {
    pub(crate) fn opened(text: &'t Text<'a>, table: Id) -> Fields<'t, 'a> {
        text.mark(table, ENTERED);
        Fields { text, table }
    }

    /// The value under `key`, `None` where the table states none.
    pub fn get<T: Cell>(&self, key: &str) -> Result<Option<T>, Fault> {
        self.node(key).map(|node| node.read()).transpose()
    }

    /// The value under `key` where the table states one that reads as a `T`, as [`Node::lenient`] reads it.
    pub fn lenient<T: Cell>(&self, key: &str) -> Option<T> {
        self.node(key)?.lenient()
    }

    /// The value under `key`, a fault where the table states none.
    pub fn need<T: Cell>(&self, key: &str) -> Result<T, Fault> {
        self.get(key)?.ok_or_else(|| self.fault(format!("states no `{key}`")))
    }

    /// The node under `key`, still to be read.
    pub fn node(&self, key: &str) -> Option<Node<'t, 'a>> {
        let id = self.text.tree.get(self.table, key)?;
        Some(Node { text: self.text, id })
    }

    /// The table under `key` read whole by `read`, as [`Node::section`] reads it; `None` where the table states none.
    pub fn section<T>(&self, key: &str, read: impl FnOnce(Fields<'t, 'a>) -> Result<T, Fault>) -> Result<Option<T>, Fault> {
        self.node(key).map(|node| node.section(read)).transpose()
    }

    /// Every key of the table with its node, each still to be read, in the order the text states them.
    pub fn entries(&self) -> impl Iterator<Item = (&'t str, Node<'t, 'a>)> + 't {
        let text = self.text;
        text.tree.children(self.table).map(move |id| (text.tree.key(id), Node { text, id }))
    }

    /// Each entry of the table read as one row, as [`Node::rows`] reads them.
    pub fn rows<T>(&self, row: impl FnMut(&str, Fields<'t, 'a>) -> Result<T, Fault>) -> Vec<T> {
        Node { text: self.text, id: self.table }.rows(row)
    }

    /// The value under `key` passed over as read: a section another reader of the same text reads.
    pub fn passed(&self, key: &str) {
        if let Some(id) = self.text.tree.get(self.table, key) {
            self.text.mark(id, CONSUMED);
        }
    }

    /// The line the table starts at.
    pub fn line(&self) -> u32 {
        self.text.line(self.table)
    }

    /// The line `key` is stated at, the table's where it is not.
    pub fn line_of(&self, key: &str) -> u32 {
        self.text.tree.get(self.table, key).map_or_else(|| self.line(), |id| self.text.line(id))
    }

    /// A fault at the table's line.
    pub fn fault(&self, what: impl Into<String>) -> Fault {
        Fault::at(self.line(), what)
    }
}

impl<'t, 'a> Node<'t, 'a> {
    /// The value as a `T`, a fault where it is none.
    pub fn read<T: Cell>(&self) -> Result<T, Fault> {
        self.text.mark(self.id, CONSUMED);
        T::cell(&self.text.tree, self.id).ok_or_else(|| self.not(T::WHAT))
    }

    /// The value as a `T` where it reads as one, for a record's lenient reader, to
    /// which a value that does not read is as absent; a table's reader faults it by [`Node::read`].
    pub fn lenient<T: Cell>(&self) -> Option<T> {
        self.text.mark(self.id, CONSUMED);
        T::cell(&self.text.tree, self.id)
    }

    /// The value as text, borrowed from the table's where it holds no escape: a fault where it is none.
    pub fn text(&self) -> Result<Cow<'a, str>, Fault> {
        self.text.mark(self.id, CONSUMED);
        self.text.tree.string(self.id).ok_or_else(|| self.not(<String as Cell>::WHAT))
    }

    /// The value passed over as read, nothing of it taken: for a reader that takes what a newer build may write.
    pub fn pass(&self) {
        self.text.mark(self.id, CONSUMED);
    }

    /// An array's items, in order.
    pub fn items(&self) -> Result<impl Iterator<Item = Node<'t, 'a>> + 't, Fault> {
        if self.text.tree.shape(self.id) != Shape::Array {
            return Err(self.fault(format!("`{}` is not a list", self.text.tree.dotted(self.id))));
        }
        let text = self.text;
        text.mark(self.id, ENTERED);
        Ok(text.tree.children(self.id).map(move |id| Node { text, id }))
    }

    /// The tables of an array, in order, for a record's lenient reader: an item that is no table is passed over, and
    /// none are where this is no array.
    pub fn lenient_tables(&self) -> Vec<Fields<'t, 'a>> {
        self.text.mark(self.id, CONSUMED);
        match self.text.tree.shape(self.id) {
            Shape::Array => self.text.tree.children(self.id).filter(|id| self.text.tree.is_table(*id)).map(|id| Fields::opened(self.text, id)).collect(),
            _ => Vec::new(),
        }
    }

    /// Each table under this one, by its key, or each table of this array, keyed empty, read as one row by `row`: a row
    /// its reader refuses, whose text does not read, or that leaves a value of its own unread is left out and its faults
    /// kept.
    pub fn rows<T>(&self, row: impl FnMut(&str, Fields<'t, 'a>) -> Result<T, Fault>) -> Vec<T> {
        let mut out = Vec::new();
        self.walk(row, |_, read| match read {
            Ok(value) => out.push(value),
            Err(faults) => faults.into_iter().for_each(|fault| self.text.fault(fault)),
        });
        out
    }

    /// The rows [`Node::rows`] reads, each by its key with what it read, or the faults that leave it out in place of
    /// keeping them: for a reader that says them of the row itself.
    pub fn each<T>(&self, row: impl FnMut(&str, Fields<'t, 'a>) -> Result<T, Fault>) -> Vec<(&'t str, Result<T, Vec<Fault>>)> {
        let mut out = Vec::new();
        self.walk(row, |key, read| out.push((key, read)));
        out
    }

    fn walk<T>(&self, mut row: impl FnMut(&str, Fields<'t, 'a>) -> Result<T, Fault>, mut take: impl FnMut(&'t str, Result<T, Vec<Fault>>)) {
        let text = self.text;
        if !matches!(text.tree.shape(self.id), Shape::Table | Shape::Array) {
            text.mark(self.id, CONSUMED);
            text.fault(self.fault(format!("`{}` is not a table of rows", text.tree.dotted(self.id))));
            return;
        }
        text.mark(self.id, ENTERED);
        for id in text.tree.children(self.id) {
            let value = match text.tree.is_table(id) {
                true => row(text.tree.key(id), Fields::opened(text, id)),
                false => Err(Fault::at(text.line(id), format!("`{}` is not a table", text.tree.dotted(id)))),
            };
            let broken = text.row_faults(id);
            let unread = text.unread(id);
            text.mark(id, CONSUMED);
            take(text.tree.key(id), match (value, broken.is_empty(), unread.is_empty()) {
                (_, false, _) => Err(broken),
                (Err(fault), ..) => Err(vec![fault]),
                (Ok(_), _, false) => Err(unread),
                (Ok(value), ..) => Ok(value),
            });
        }
    }

    /// The table read whole by `read`: where it faults, that fault is its only one, none of its keys said unread.
    pub fn section<T>(&self, read: impl FnOnce(Fields<'t, 'a>) -> Result<T, Fault>) -> Result<T, Fault> {
        let value = self.fields().and_then(read);
        if value.is_err() {
            self.text.mark(self.id, CONSUMED);
        }
        value
    }

    /// A table's fields, whose values a row must each read.
    pub fn fields(&self) -> Result<Fields<'t, 'a>, Fault> {
        match self.text.tree.is_table(self.id) {
            true => Ok(Fields::opened(self.text, self.id)),
            false => Err(self.fault(format!("`{}` is not a table", self.text.tree.dotted(self.id)))),
        }
    }

    /// The key it is held under, empty for an array's item.
    pub fn key(&self) -> &'t str {
        self.text.tree.key(self.id)
    }

    pub fn line(&self) -> u32 {
        self.text.line(self.id)
    }

    pub fn fault(&self, what: impl Into<String>) -> Fault {
        Fault::at(self.line(), what)
    }

    fn not(&self, what: &str) -> Fault {
        self.fault(format!("`{}` is not {what}", self.text.tree.dotted(self.id)))
    }
}

fn said(kind: FaultKind) -> &'static str {
    match kind {
        FaultKind::KeyTwice => "states a key twice",
        FaultKind::TableTwice => "states a table twice",
        FaultKind::NotATable => "names a value as a table, or a table as a value",
        FaultKind::BadValue => "states a value that does not read",
        FaultKind::BadKey => "spells a key TOML does not take",
        FaultKind::Stray => "holds a line that is neither a header, an entry nor a comment",
    }
}
