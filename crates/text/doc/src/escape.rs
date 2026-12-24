// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reading a basic string's escapes, the one reader every value of the dialect is read through.

use std::str::CharIndices;

pub(crate) fn escapes(inner: &str, mut each: impl FnMut(usize, char)) -> bool {
    let mut chars = inner.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => return false,
            '\\' => {}
            _ => {
                each(at, c);
                continue;
            }
        }
        let decoded = match chars.next().map(|(_, c)| c) {
            Some('b') => Some('\u{8}'),
            Some('t') => Some('\t'),
            Some('n') => Some('\n'),
            Some('f') => Some('\u{c}'),
            Some('r') => Some('\r'),
            Some('e') => Some('\u{1b}'),
            Some('"') => Some('"'),
            Some('\\') => Some('\\'),
            Some('u') => hex(&mut chars, 4),
            Some('U') => hex(&mut chars, 8),
            _ => None,
        };
        match decoded {
            Some(c) => each(at, c),
            None => return false,
        }
    }
    true
}

fn hex(chars: &mut CharIndices<'_>, n: usize) -> Option<char> {
    let mut v = 0u32;
    for _ in 0..n {
        v = v * 16 + chars.next()?.1.to_digit(16)?;
    }
    char::from_u32(v)
}

/// A basic string's text between its quotes with its escapes read, and for each byte of it the byte of `inner` it was
/// written from, `inner`'s length last; `None` where an escape does not read.
pub fn unescaped(inner: &str) -> Option<(String, Vec<usize>)> {
    let mut text = String::with_capacity(inner.len());
    let mut from = Vec::with_capacity(inner.len() + 1);
    let read = escapes(inner, |at, c| {
        text.push(c);
        from.extend(std::iter::repeat_n(at, c.len_utf8()));
    });
    from.push(inner.len());
    read.then_some((text, from))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unescaped_byte_knows_where_it_was_written() {
        assert_eq!(unescaped(r#"\\m\"é\u00e9"#), Some((r#"\m"éé"#.to_string(), vec![0, 2, 3, 5, 5, 7, 7, 13])));
        assert_eq!(unescaped(r"top \q"), None);
    }
}
