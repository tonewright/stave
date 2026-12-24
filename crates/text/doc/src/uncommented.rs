// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::skip::{basic, literal};

/// `source` with every comment taken out and every key, value and header kept as written: a line that held only a
/// comment goes, and a comment after a value, in an array too, goes with the spaces before it. A `#` in a string stays.
pub fn uncommented(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    for line in source.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        match comment(body) {
            Some(at) if body[..at].trim().is_empty() => {}
            Some(at) => {
                out.push_str(body[..at].trim_end());
                out.push_str(&line[body.len()..]);
            }
            None => out.push_str(line),
        }
    }
    out
}

/// What one line of a table says in words rather than states.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Said<'a> {
    /// Each string's body, escapes kept as written; a string the line leaves open runs to its end.
    pub strings: Vec<&'a str>,
    /// What follows its `#`.
    pub comment: Option<&'a str>,
}

impl<'a> Said<'a> {
    /// Its strings' bodies, then its comment.
    pub fn all(&self) -> impl Iterator<Item = &'a str> + '_ {
        self.strings.iter().copied().chain(self.comment)
    }
}

/// What `line` says: its strings and its comment, never its keys.
pub fn said(line: &str) -> Said<'_> {
    let b = line.as_bytes();
    let (mut out, mut i) = (Said::default(), 0);
    while i < b.len() {
        match b[i] {
            quote @ (b'\'' | b'"') => {
                let end = if quote == b'"' { basic(b, i) } else { literal(b, i) };
                let close = usize::from(end > i + 1 && b[end - 1] == quote);
                out.strings.push(&line[i + 1..end - close]);
                i = end;
            }
            b'#' => {
                out.comment = Some(&line[i + 1..]);
                break;
            }
            _ => i += 1,
        }
    }
    out
}

pub(crate) fn comment(line: &str) -> Option<usize> {
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\'' => i = literal(b, i),
            b'"' => i = basic(b, i),
            b'#' => return Some(i),
            _ => i += 1,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_comment_goes_and_every_key_value_and_string_stays() {
        let source = "# by Ana\r\nformat = 26 # mine\r\n[mesh.main] # here\nruns = [\n  1, # first\n  2,\n]\nnote = \"a # b\" # c\nlit = 'x#y'\nesc = \"q\\\"# r\"\n";
        let want = "format = 26\r\n[mesh.main]\nruns = [\n  1,\n  2,\n]\nnote = \"a # b\"\nlit = 'x#y'\nesc = \"q\\\"# r\"\n";
        assert_eq!(uncommented(source), want);
    }

    #[test]
    fn a_line_says_its_strings_bodies_and_its_comment_and_never_its_keys() {
        let line = said("sk_a = [\"x # y\", 'q\\'] # z \"w\"");
        assert_eq!((line.all().collect::<Vec<_>>(), line.comment), (vec!["x # y", "q\\", " z \"w\""], Some(" z \"w\"")));
        assert_eq!(said("e = \"a\\\"b\" c = \"open"), Said { strings: vec!["a\\\"b", "open"], comment: None });
        assert_eq!((said("k = 1"), said("k = \"").strings), (Said::default(), vec![""]));
    }
}
