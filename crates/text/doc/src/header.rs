// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A header's name, and the parts it is made of.
//!
//! Split on demand and never stored, so reading one allocates nothing.

/// `[name]`, or `[[name]]` where `double`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header<'a> {
    pub name: &'a str,
    pub double: bool,
}

impl<'a> Header<'a> {
    pub fn segments(&self) -> Segments<'a> {
        Segments {
            rest: self.name,
            done: false,
        }
    }

    /// Whether the name is these segments exactly.
    pub fn is(&self, want: &[&str]) -> bool {
        let mut mine = self.segments();
        for one in want {
            if mine.next() != Some(*one) {
                return false;
            }
        }
        mine.next().is_none()
    }
}

/// The name's parts, dot by dot, with a quoted part kept whole.
///
/// `mesh.component.3.sheets.when.'legs = 1'` is six, and the last has both a
/// space and something that would otherwise read as an operator in it.
pub struct Segments<'a> {
    rest: &'a str,
    done: bool,
}

impl<'a> Iterator for Segments<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        if self.done {
            return None;
        }
        let b = self.rest.as_bytes();
        let mut quote: Option<u8> = None;
        for (i, &c) in b.iter().enumerate() {
            match quote {
                Some(q) if c == q => quote = None,
                Some(_) => {}
                None if c == b'\'' || c == b'"' => quote = Some(c),
                None if c == b'.' => {
                    let seg = &self.rest[..i];
                    self.rest = &self.rest[i + 1..];
                    return Some(bare(seg));
                }
                None => {}
            }
        }
        self.done = true;
        Some(bare(self.rest))
    }
}

pub(crate) fn bare(seg: &str) -> &str {
    let seg = seg.trim();
    let b = seg.as_bytes();
    if b.len() >= 2 && (b[0] == b'\'' || b[0] == b'"') && b[b.len() - 1] == b[0] {
        &seg[1..seg.len() - 1]
    } else {
        seg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(name: &str) -> Vec<&str> {
        Header { name, double: false }.segments().collect()
    }

    #[test]
    fn a_plain_name_splits_at_its_dots() {
        assert_eq!(parts("mesh.component.3"), ["mesh", "component", "3"]);
    }

    #[test]
    fn a_quoted_segment_keeps_its_dots_and_loses_its_quotes() {
        assert_eq!(
            parts("mesh.component.3.sheets.when.'hair = 1.5'"),
            ["mesh", "component", "3", "sheets", "when", "hair = 1.5"]
        );
    }

    #[test]
    fn a_namespaced_variable_keeps_its_backslashes() {
        assert_eq!(
            parts(r"switch.'\cx_mod045_3\key_3'"),
            ["switch", r"\cx_mod045_3\key_3"]
        );
    }

    #[test]
    fn a_bare_name_is_one_segment() {
        assert_eq!(parts("hide"), ["hide"]);
    }

    #[test]
    fn an_empty_name_is_one_empty_segment() {
        assert_eq!(parts(""), [""]);
    }

    #[test]
    fn is_matches_the_whole_name_and_not_a_prefix() {
        let h = Header {
            name: "mesh.component.3",
            double: false,
        };
        assert!(h.is(&["mesh", "component", "3"]));
        assert!(!h.is(&["mesh", "component"]));
        assert!(!h.is(&["mesh", "component", "3", "sheets"]));
    }
}
