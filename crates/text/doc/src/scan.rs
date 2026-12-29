// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! One byte pass over a file, into nodes that tile it exactly.
//!
//! Bytes and not chars: the structure is ASCII — brackets, quotes, `=`, the
//! newline — and a value is a span nobody has looked inside yet, so nothing
//! here decodes UTF-8. A multi-byte character can only appear inside a span
//! this treats as opaque, and slicing on a span whose ends are ASCII bytes
//! cannot land mid-character.
//!
//! **Quotes are tracked, and that is the whole of the difficulty.** A `#` in a
//! path is not a comment, a `]` inside `'…'` does not close a header, and a
//! bracket inside a string does not open an array. Counting them naively is
//! the bug this would otherwise ship.

use crate::skip::{basic, literal, to};
use crate::{Kind, Span};

#[derive(Debug, Clone, Copy)]
pub struct Node {
    pub kind: Kind,
    /// The node's own bytes. Consecutive spans tile the source exactly, which
    /// is what the render rests on.
    pub span: Span,
    /// A header's name inside its brackets; an entry's key. Trimmed.
    pub(crate) head: Span,
    /// An entry's value, trimmed, without any trailing comment. Empty for the
    /// rest.
    pub(crate) tail: Span,
    pub(crate) double: bool,
    /// The entry reached the end of the source inside a collection, even if its key was skipped.
    pub unclosed: bool,
}

impl Node {
    pub(crate) fn trivia(span: Span) -> Self {
        Self {
            kind: Kind::Trivia,
            span,
            head: Span::default(),
            tail: Span::default(),
            double: false,
            unclosed: false,
        }
    }

    pub(crate) fn header(span: Span, name: Span, double: bool) -> Self {
        Self {
            kind: Kind::Header,
            span,
            head: name,
            tail: Span::default(),
            double,
            unclosed: false,
        }
    }

    pub(crate) fn entry(span: Span, key: Span, value: Span, unclosed: bool) -> Self {
        Self {
            kind: Kind::Entry,
            span,
            head: key,
            tail: value,
            double: false,
            unclosed,
        }
    }
}


pub(crate) fn scan(src: &str) -> Vec<Node> {
    let b = src.as_bytes();
    // **Counted, not guessed.** A node never spans less than a line, so the
    // newlines are an exact upper bound and the list is allocated once and
    // never grown. A guess by bytes a node is faster and grows on some files.
    let mut nodes: Vec<Node> = Vec::with_capacity(lines(b));
    let mut i = 0usize;

    while i < b.len() {
        let start = i;
        // A byte-order mark opens a file but is no part of its first key.
        let mut at = if i == 0 && b.starts_with("\u{feff}".as_bytes()) { 3 } else { i };
        while at < b.len() && matches!(b[at], b' ' | b'\t' | b'\r') {
            at += 1;
        }

        if at >= b.len() || b[at] == b'\n' || b[at] == b'#' || b[at] == b';' {
            i = line_end(b, at);
            nodes.push(Node::trivia(Span::new(start, i)));
            continue;
        }

        if b[at] == b'[' {
            if let Some(node) = header(b, start, at, &mut i) {
                nodes.push(node);
                continue;
            }
            i = line_end(b, at);
            nodes.push(Node::trivia(Span::new(start, i)));
            continue;
        }

        if let Some(node) = entry(b, start, at, &mut i) {
            nodes.push(node);
            continue;
        }
        i = line_end(b, at);
        nodes.push(Node::trivia(Span::new(start, i)));
    }

    nodes
}

#[inline]
fn delimiter(b: &[u8], mut at: usize, stop: u8) -> Option<usize> {
    loop {
        at = to(b, at, [stop, b'\n', b'\'', b'"']);
        match b.get(at)? {
            b'\'' => at = literal(b, at),
            b'"' => at = basic(b, at),
            b'\n' => return None,
            _ => return Some(at),
        }
    }
}

fn header(b: &[u8], start: usize, at: usize, i: &mut usize) -> Option<Node> {
    let double = b.get(at + 1) == Some(&b'[');
    let open = at + if double { 2 } else { 1 };

    let j = delimiter(b, open, b']')?;
    if double && b.get(j + 1) != Some(&b']') {
        return None;
    }

    let name = trimmed(b, open, j);
    let end = j + 1 + usize::from(double);
    *i = if b.get(end) == Some(&b'\n') { end + 1 } else { line_end(b, end) };
    Some(Node::header(Span::new(start, *i), name, double))
}

fn entry(b: &[u8], start: usize, at: usize, i: &mut usize) -> Option<Node> {
    let j = delimiter(b, at, b'=')?;
    let key = trimmed(b, at, j);
    if key.is_empty() {
        return None;
    }

    let mut vs = j + 1;
    while vs < b.len() && matches!(b[vs], b' ' | b'\t' | b'\r') {
        vs += 1;
    }
    let (value_end, node_end, unclosed) = value(b, vs);
    *i = node_end;
    Some(Node::entry(
        Span::new(start, node_end),
        key,
        trimmed(b, vs, value_end),
        unclosed,
    ))
}

fn value(b: &[u8], start: usize) -> (usize, usize, bool) {
    let mut i = start;
    let mut depth = 0i32;
    loop {
        if i >= b.len() {
            return (i, i, depth > 0);
        }
        match b[i] {
            b'\'' => i = literal(b, i),
            b'"' => i = basic(b, i),
            b'#' => {
                if depth <= 0 {
                    return (i, line_end(b, i), false);
                }
                // A comment inside an array is the array's, not the value's
                // end: `draw = [` spans lines and a note between its entries
                // is somebody explaining one of them.
                i = to(b, i, [b'\n']);
            }
            b'\n' => {
                if depth <= 0 {
                    return (i, i + 1, false);
                }
                i += 1;
            }
            b'[' | b'{' => {
                depth += 1;
                i += 1;
            }
            b']' | b'}' => {
                // Never below zero: a stray closer is a malformed file, and
                // running past the end of it looking for balance would swallow
                // every line after.
                depth = (depth - 1).max(0);
                i += 1;
            }
            _ => i += 1,
        }
    }
}

fn lines(b: &[u8]) -> usize {
    crate::skip::count(b, b"\n") + 1
}

fn line_end(b: &[u8], at: usize) -> usize {
    (to(b, at, [b'\n']) + 1).min(b.len())
}

fn trimmed(b: &[u8], mut from: usize, mut to: usize) -> Span {
    while from < to && matches!(b[from], b' ' | b'\t' | b'\r' | b'\n') {
        from += 1;
    }
    while to > from && matches!(b[to - 1], b' ' | b'\t' | b'\r' | b'\n') {
        to -= 1;
    }
    Span::new(from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<Kind> {
        scan(src).iter().map(|n| n.kind).collect()
    }

    fn tiles(src: &str) -> bool {
        let nodes = scan(src);
        let mut at = 0u32;
        for n in &nodes {
            if n.span.from != at {
                return false;
            }
            at = n.span.to;
        }
        at as usize == src.len()
    }

    #[test]
    fn the_nodes_tile_the_source() {
        for src in [
            "",
            "\n",
            "a = 1",
            "a = 1\n",
            "[x]\na = 1\n\n# note\n",
            "[[mesh]]\r\nname = \"Body\"\r\n",
            "draw = [\n  { at = [0, 1] },\n]\nx = 2\n",
            "unterminated = 'oops\nnext = 1\n",
            "]stray\n",
        ] {
            assert!(tiles(src), "{src:?}");
        }
    }

    #[test]
    fn a_blank_line_and_a_comment_are_trivia() {
        assert_eq!(
            kinds("\n# one\n; two\n"),
            [Kind::Trivia, Kind::Trivia, Kind::Trivia]
        );
    }

    #[test]
    fn a_header_is_one_node_and_a_double_is_marked() {
        let nodes = scan("[a.b]\n[[mesh]]\n");
        assert_eq!(nodes[0].kind, Kind::Header);
        assert!(!nodes[0].double);
        assert_eq!(nodes[1].kind, Kind::Header);
        assert!(nodes[1].double);
    }

    #[test]
    fn a_bracket_inside_a_quoted_header_does_not_close_it() {
        let src = "[mesh.component.0.sheets.when.'a]b']\n";
        let nodes = scan(src);
        assert_eq!(nodes[0].kind, Kind::Header);
        assert_eq!(nodes[0].head.of(src), "mesh.component.0.sheets.when.'a]b'");
    }

    #[test]
    fn delimiters_across_word_boundaries_ignore_quoted_bytes_and_stop_at_line_ends() {
        for n in 0..24 {
            let prefix = "x".repeat(n);
            let name = format!("{prefix}.'a]b'.\"c\\\"=d\"");
            let src = format!("[[{name}]]\r\n{name} = '\u{e9}'\n[{prefix} # incomplete\nbare\nlast=2");
            let nodes = scan(&src);
            assert!(nodes[0].double);
            assert_eq!(nodes[0].head.of(&src), name);
            assert_eq!(nodes[1].head.of(&src), name);
            assert_eq!(nodes[1].tail.of(&src), "'\u{e9}'");
            assert_eq!(nodes[2].kind, Kind::Trivia);
            assert_eq!(nodes[3].kind, Kind::Trivia);
            assert_eq!(nodes[4].head.of(&src), "last");
        }
    }

    #[test]
    fn an_array_that_spans_lines_is_one_entry() {
        let src = "draw = [\n  { at = [0, 1] },\n]\nnext = 2\n";
        let nodes = scan(src);
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].kind, Kind::Entry);
        assert_eq!(nodes[0].tail.of(src), "[\n  { at = [0, 1] },\n]");
        assert_eq!(nodes[1].tail.of(src), "2");
    }

    #[test]
    fn a_hash_inside_a_string_is_not_a_comment() {
        let src = "file = \"Textures/a#b.dds\" # and this is\n";
        let nodes = scan(src);
        assert_eq!(nodes[0].tail.of(src), "\"Textures/a#b.dds\"");
    }

    #[test]
    fn a_bracket_inside_a_string_does_not_open_an_array() {
        let src = "file = \"a[b\"\nnext = 1\n";
        let nodes = scan(src);
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].tail.of(src), "\"a[b\"");
    }

    #[test]
    fn an_equals_inside_a_quoted_key_is_not_the_separator() {
        let src = "'a = b' = 1\n";
        let nodes = scan(src);
        assert_eq!(nodes[0].head.of(src), "'a = b'");
        assert_eq!(nodes[0].tail.of(src), "1");
    }

    #[test]
    fn a_stray_closing_bracket_does_not_swallow_the_file() {
        let src = "a = ]\nb = 1\nc = 2\n";
        assert_eq!(scan(src).len(), 3);
    }

    #[test]
    fn an_unterminated_string_ends_at_its_line() {
        let src = "a = 'oops\nb = 1\n";
        let nodes = scan(src);
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[1].tail.of(src), "1");
    }

    #[test]
    fn a_line_that_is_neither_is_trivia() {
        assert_eq!(kinds("what even is this\n"), [Kind::Trivia]);
    }

    #[test]
    fn a_header_that_does_not_close_is_trivia() {
        assert_eq!(kinds("[open\n"), [Kind::Trivia]);
    }

    #[test]
    fn a_comment_inside_an_array_stays_inside_it() {
        let src = "draw = [\n  # why\n  1,\n]\n";
        let nodes = scan(src);
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].kind, Kind::Entry);
    }
}
