// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The parsed file, and the one thing that makes it worth having: what comes
//! out is what went in, unless somebody said otherwise.

use std::borrow::Cow;
use std::collections::BTreeMap;

use crate::header::Header;
use crate::scan::Node;
use crate::{Kind, Span};

/// One entry, as spans into the source. The value is unparsed — see
/// [`crate::Value`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<'a> {
    pub key: &'a str,
    pub value: &'a str,
}

#[derive(Debug, Default, Clone)]
struct Edit {
    replace: Option<String>,
    after: Option<String>,
}

pub struct Document<'a> {
    src: &'a str,
    nodes: Vec<Node>,
    /// Empty for every document nobody has written to, which is almost all of
    /// them — and what lets [`Self::render`] hand back the original string
    /// rather than rebuild it.
    edits: BTreeMap<usize, Edit>,
}

/// What `key` is set to above the first header of `text`, reading nothing below it: the scalars every one of these
/// files opens with, asked of a file nobody means to read whole.
pub fn stated<'a>(text: &'a str, key: &str) -> Option<crate::Value<'a>> {
    Document::parse(&text[..head(text)]).preamble().find(|(_, entry)| entry.key == key).map(|(_, entry)| crate::Value::of(entry.value))
}

/// Where the head of `text` ends: the byte past its last line above the first header.
pub fn head(text: &str) -> usize {
    text.split_inclusive('\n').take_while(|line| !opens_table(line)).map(str::len).sum()
}

/// Whether `line` opens a table, `[name]` or `[[name]]`: where a file's head ends.
pub fn opens_table(line: &str) -> bool {
    line.trim_start().starts_with('[')
}

impl<'a> Document<'a> {
    pub fn parse(src: &'a str) -> Self {
        Self {
            src,
            nodes: crate::scan::scan(src),
            edits: BTreeMap::new(),
        }
    }

    pub fn source(&self) -> &'a str {
        self.src
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn nodes(&self) -> impl Iterator<Item = (usize, &Node)> {
        self.nodes.iter().enumerate()
    }

    pub(crate) fn node_at(&self, at: usize) -> Option<&Node> {
        self.nodes.get(at)
    }

    pub fn kind(&self, at: usize) -> Option<Kind> {
        self.nodes.get(at).map(|n| n.kind)
    }

    /// The node's own bytes, as the file has them — never an edit's.
    pub fn text(&self, at: usize) -> &'a str {
        self.nodes
            .get(at)
            .map(|n| n.span.of(self.src))
            .unwrap_or("")
    }

    pub fn header(&self, at: usize) -> Option<Header<'a>> {
        let n = self.nodes.get(at)?;
        (n.kind == Kind::Header).then(|| Header {
            name: n.head.of(self.src),
            double: n.double,
        })
    }

    pub fn entry(&self, at: usize) -> Option<Entry<'a>> {
        let n = self.nodes.get(at)?;
        (n.kind == Kind::Entry).then(|| Entry {
            // Without its quotes, the way a header's segments are: a key
            // is a name, and `[mesh.defaults]` spells a namespaced variable
            // in the quotes a dotted name needs, for the reason a segment
            // does.
            key: crate::header::bare(n.head.of(self.src)),
            value: n.tail.of(self.src),
        })
    }

    pub fn headers(&self) -> impl Iterator<Item = (usize, Header<'a>)> + '_ {
        self.nodes
            .iter()
            .enumerate()
            .filter_map(|(at, _)| self.header(at).map(|h| (at, h)))
    }

    /// Every entry between this header and the next one, which is what "under"
    /// means in a file with no nesting but its header names.
    ///
    /// Empty when `header` is not one. Asked about an entry it would otherwise
    /// hand back that entry's neighbours, which reads as an answer and is not.
    pub fn under(&self, header: usize) -> impl Iterator<Item = (usize, Entry<'a>)> + '_ {
        let from = match self.nodes.get(header) {
            Some(n) if n.kind == Kind::Header => header + 1,
            _ => self.nodes.len(),
        };
        self.span_from(from)
    }

    /// Every node of the block this header opens, itself included, up to the
    /// next header or the end.
    ///
    /// The blank line a block ends on is inside it, because that is where it is
    /// in the file and a caller replacing a block wants what it replaces.
    pub fn block(&self, header: usize) -> std::ops::Range<usize> {
        match self.nodes.get(header) {
            Some(n) if n.kind == Kind::Header => header..self.next_header(header + 1),
            _ => header..header,
        }
    }

    /// The text of that block, which is what a caller writing one back needs.
    pub fn block_text(&self, header: usize) -> &'a str {
        let range = self.block(header);
        match (self.nodes.get(range.start), range.end.checked_sub(1)) {
            (Some(first), Some(last)) if last >= range.start => {
                let to = self.nodes[last].span.to;
                Span {
                    from: first.span.from,
                    to,
                }
                .of(self.src)
            }
            _ => "",
        }
    }

    fn next_header(&self, from: usize) -> usize {
        self.nodes[from.min(self.nodes.len())..]
            .iter()
            .position(|n| n.kind == Kind::Header)
            .map(|n| from + n)
            .unwrap_or(self.nodes.len())
    }

    /// The entries above the first header — `format` and `id`, which every one
    /// of these files opens with and no header owns. See [`stated`] to read one
    /// of them without scanning the rest of the file.
    pub fn preamble(&self) -> impl Iterator<Item = (usize, Entry<'a>)> + '_ {
        self.span_from(0)
    }

    fn span_from(&self, from: usize) -> impl Iterator<Item = (usize, Entry<'a>)> + '_ {
        let to = self.next_header(from);
        (from..to).filter_map(|at| self.entry(at).map(|e| (at, e)))
    }

    /// The **first** entry under `header` whose key is `key`.
    ///
    /// First and not last, because a key stated twice in one block is a fault
    /// rather than an override — TOML refuses it outright and the schema layer
    /// reports it.
    pub fn get(&self, header: usize, key: &str) -> Option<Entry<'a>> {
        self.under(header)
            .find(|(_, e)| e.key == key)
            .map(|(_, e)| e)
    }

    /// Replace one node's bytes. The text is written back exactly, so a caller
    /// replacing an entry owns its newline.
    pub fn set(&mut self, at: usize, text: impl Into<String>) -> bool {
        if at >= self.nodes.len() {
            return false;
        }
        self.edits.entry(at).or_default().replace = Some(text.into());
        true
    }

    pub fn remove(&mut self, at: usize) -> bool {
        self.set(at, String::new())
    }

    pub fn insert_after(&mut self, at: usize, text: impl Into<String>) -> bool {
        if at >= self.nodes.len() {
            return false;
        }
        self.edits.entry(at).or_default().after = Some(text.into());
        true
    }

    /// `line`, ending in `\n`, inserted after the node at `at` as a line of its own: in the file's own line ending,
    /// and on a new line where the node's text does not end on one.
    pub fn insert_line_after(&mut self, at: usize, line: &str) -> bool {
        let end = crate::line_end(self.src);
        let joined = !self.text(at).ends_with('\n') && at + 1 == self.nodes.len();
        let text = format!("{}{}", if joined { end } else { "" }, line.replace("\r\n", "\n").replace('\n', end));
        self.insert_after(at, text)
    }

    /// The file again. Byte-identical to the source until something is set,
    /// and borrowed rather than rebuilt while that holds.
    pub fn render(&self) -> Cow<'a, str> {
        if self.edits.is_empty() {
            return Cow::Borrowed(self.src);
        }
        let mut out = String::with_capacity(self.src.len() + 64);
        for (at, node) in self.nodes.iter().enumerate() {
            match self.edits.get(&at) {
                None => out.push_str(node.span.of(self.src)),
                Some(edit) => {
                    match &edit.replace {
                        Some(text) => out.push_str(text),
                        None => out.push_str(node.span.of(self.src)),
                    }
                    if let Some(text) = &edit.after {
                        out.push_str(text);
                    }
                }
            }
        }
        Cow::Owned(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
# a note
[[mesh]]
name          = \"Body\"

[mesh.component.0]
replaces      = { first = 0, count = 10 }
draw = [
  { at = [0, 10] },
]

[mesh.component.0.sheets]
diffuse = \"Textures/Skin.dds\"
";

    #[test]
    fn an_untouched_document_renders_its_own_bytes() {
        let doc = Document::parse(SAMPLE);
        assert!(matches!(doc.render(), Cow::Borrowed(_)));
        assert_eq!(doc.render(), SAMPLE);
    }

    #[test]
    fn the_headers_are_the_ones_the_file_states() {
        let doc = Document::parse(SAMPLE);
        let found: Vec<(&str, bool)> = doc.headers().map(|(_, h)| (h.name, h.double)).collect();
        assert_eq!(
            found,
            [
                ("mesh", true),
                ("mesh.component.0", false),
                ("mesh.component.0.sheets", false)
            ]
        );
    }

    #[test]
    fn entries_belong_to_the_header_above_them() {
        let doc = Document::parse(SAMPLE);
        let (component, _) = doc.headers().nth(1).unwrap();
        let keys: Vec<&str> = doc.under(component).map(|(_, e)| e.key).collect();
        assert_eq!(keys, ["replaces", "draw"]);
    }

    #[test]
    fn a_value_is_handed_back_unparsed_and_whole() {
        let doc = Document::parse(SAMPLE);
        let (component, _) = doc.headers().nth(1).unwrap();
        assert_eq!(
            doc.get(component, "draw").unwrap().value,
            "[\n  { at = [0, 10] },\n]"
        );
    }

    #[test]
    fn an_edit_changes_its_own_bytes_and_no_others() {
        let mut doc = Document::parse(SAMPLE);
        let (sheets, _) = doc.headers().nth(2).unwrap();
        let (at, _) = doc.under(sheets).next().unwrap();
        doc.set(at, "diffuse = \"Textures/Other.dds\"\n");
        let out = doc.render();
        assert_eq!(out, SAMPLE.replace("Skin.dds", "Other.dds"));
    }

    #[test]
    fn removing_a_node_takes_its_newline_with_it() {
        let mut doc = Document::parse(SAMPLE);
        let (sheets, _) = doc.headers().nth(2).unwrap();
        let (at, _) = doc.under(sheets).next().unwrap();
        doc.remove(at);
        assert_eq!(
            doc.render(),
            SAMPLE.replace("diffuse = \"Textures/Skin.dds\"\n", "")
        );
    }

    #[test]
    fn an_insert_lands_after_the_node_it_names() {
        let mut doc = Document::parse(SAMPLE);
        let (sheets, _) = doc.headers().nth(2).unwrap();
        let (at, _) = doc.under(sheets).next().unwrap();
        doc.insert_after(at, "normalmap = \"Textures/N.dds\"\n");
        assert!(doc
            .render()
            .contains("diffuse = \"Textures/Skin.dds\"\nnormalmap = \"Textures/N.dds\"\n"));
    }

    #[test]
    fn a_line_inserted_after_the_last_node_starts_a_line_of_its_own_in_the_file_s_own_ending() {
        let mut doc = Document::parse("format = 25\r\nid = \"1\"");
        doc.insert_line_after(1, "author = \"Kira\"\n");
        assert_eq!(doc.render(), "format = 25\r\nid = \"1\"\r\nauthor = \"Kira\"\r\n");
    }

    #[test]
    fn a_quoted_key_is_read_as_the_name_it_spells() {
        let doc = Document::parse("[mesh.defaults]\n'\\ns\\var' = 0\n");
        assert_eq!(doc.entry(1).unwrap().key, r"\ns\var");
    }

    #[test]
    fn a_document_with_no_headers_still_reads_its_entries() {
        let doc = Document::parse("format = 13\nname = \"x\"\n");
        assert_eq!(doc.headers().count(), 0);
        assert_eq!(doc.entry(0).unwrap().key, "format");
        assert_eq!(doc.entry(1).unwrap().value, "\"x\"");
    }

    #[test]
    fn the_entries_above_the_first_header_are_the_preamble() {
        let doc = Document::parse("format = 13\nid = \"abc\"\n\n[[mesh]]\nname = \"Body\"\n");
        let keys: Vec<&str> = doc.preamble().map(|(_, e)| e.key).collect();
        assert_eq!(keys, ["format", "id"]);
    }

    #[test]
    fn the_head_runs_to_the_first_line_that_opens_a_table() {
        let text = "format = 13\n\n  [[mesh]]\nname = \"Body\"\n";
        assert_eq!(&text[..head(text)], "format = 13\n\n");
    }

    #[test]
    fn a_file_that_opens_with_a_header_has_no_preamble() {
        let doc = Document::parse("[[mesh]]\nname = \"Body\"\n");
        assert_eq!(doc.preamble().count(), 0);
    }

    #[test]
    fn under_an_entry_is_empty_rather_than_its_neighbours() {
        let doc = Document::parse("[a]\nx = 1\ny = 2\n");
        let (_, entry) = doc.under(0).next().unwrap();
        assert_eq!(entry.key, "x");
        assert_eq!(doc.under(1).count(), 0);
        assert_eq!(doc.under(99).count(), 0);
    }

    #[test]
    fn a_key_stated_twice_reads_as_the_first_of_them() {
        let doc = Document::parse("[a]\nps-t0 = \"first\"\nps-t0 = \"second\"\n");
        assert_eq!(doc.get(0, "ps-t0").unwrap().value, "\"first\"");
        assert_eq!(doc.under(0).count(), 2);
    }

    #[test]
    fn an_edit_at_no_node_says_so_and_changes_nothing() {
        let mut doc = Document::parse(SAMPLE);
        assert!(!doc.set(9_999, "x"));
        assert!(!doc.insert_after(9_999, "x"));
        assert!(matches!(doc.render(), Cow::Borrowed(_)));
        assert_eq!(doc.render(), SAMPLE);
    }

    #[test]
    fn a_block_is_its_header_and_everything_under_it() {
        let doc = Document::parse(SAMPLE);
        let (component, _) = doc.headers().nth(1).unwrap();
        let text = doc.block_text(component);
        assert!(text.starts_with("[mesh.component.0]\n"));
        assert!(text.contains("draw = [\n  { at = [0, 10] },\n]\n"));
        assert!(text.ends_with("\n\n"), "the blank line it ends on is its own");
        assert!(!text.contains("sheets"));
    }

    #[test]
    fn the_last_block_of_a_file_runs_to_the_end_of_it() {
        let doc = Document::parse(SAMPLE);
        let (sheets, _) = doc.headers().nth(2).unwrap();
        assert_eq!(doc.block(sheets).end, doc.len());
        assert!(doc.block_text(sheets).ends_with("diffuse = \"Textures/Skin.dds\"\n"));
    }

    #[test]
    fn a_block_asked_of_something_that_is_not_a_header_is_empty() {
        let doc = Document::parse(SAMPLE);
        assert_eq!(doc.block_text(2), "");
        assert_eq!(doc.block_text(9_999), "");
    }

    #[test]
    fn an_empty_file_is_an_empty_document_that_renders_empty() {
        let doc = Document::parse("");
        assert!(doc.is_empty());
        assert_eq!(doc.render(), "");
    }
}
