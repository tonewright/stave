// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A value, read when somebody asks and not before.
//!
//! A document holds many more values than any one caller asks for, so each is
//! its text until it is asked for.

use std::borrow::Cow;

use crate::escape::escapes;

/// The text of one value. Nothing has been parsed yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Value<'a>(&'a str);

impl<'a> Value<'a> {
    pub fn of(text: &'a str) -> Self {
        Self(text.trim())
    }

    pub fn raw(&self) -> &'a str {
        self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The string it holds, quotes removed. Borrowed unless a basic string
    /// carries an escape, which is what the `Cow` is for and what almost no
    /// value in these files has.
    pub fn as_str(&self) -> Option<Cow<'a, str>> {
        let b = self.0.as_bytes();
        if b.len() < 2 || b[0] != b[b.len() - 1] {
            return None;
        }
        match b[0] {
            b'\'' => Some(Cow::Borrowed(&self.0[1..self.0.len() - 1])),
            b'"' => {
                let inner = &self.0[1..self.0.len() - 1];
                if !inner.contains('\\') {
                    return Some(Cow::Borrowed(inner));
                }
                let mut out = String::with_capacity(inner.len());
                escapes(inner, |_, c| out.push(c)).then_some(Cow::Owned(out))
            }
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        self.0.parse().ok()
    }

    pub fn as_u32(&self) -> Option<u32> {
        self.0.parse().ok()
    }

    /// An integer's or a float's value as a float, read as TOML reads one.
    pub fn as_f64(&self) -> Option<f64> {
        crate::tree::number(self.0)
    }

    /// The items of `[…]`, each still unparsed.
    pub fn array(&self) -> Option<Items<'a>> {
        Some(Items {
            rest: inside(self.0, b'[', b']')?,
        })
    }

    /// The pairs of `{ a = 1, b = 2 }`, each value still unparsed.
    pub fn table(&self) -> Option<Pairs<'a>> {
        Some(Pairs {
            items: Items {
                rest: inside(self.0, b'{', b'}')?,
            },
        })
    }

    /// The value `key` holds in an inline table, still unparsed.
    pub fn get(&self, key: &str) -> Option<Value<'a>> {
        self.table()?.find_map(|(k, v)| (k == key).then_some(v))
    }
}

fn inside(text: &str, open: u8, close: u8) -> Option<&str> {
    let b = text.as_bytes();
    if b.len() < 2 || b[0] != open || b[b.len() - 1] != close {
        return None;
    }
    Some(&text[1..text.len() - 1])
}

pub struct Items<'a> {
    rest: &'a str,
}

impl<'a> Iterator for Items<'a> {
    type Item = Value<'a>;

    fn next(&mut self) -> Option<Value<'a>> {
        loop {
            let (one, rest) = split(self.rest)?;
            self.rest = rest;
            let one = uncommented(one);
            if !one.trim().is_empty() {
                return Some(Value::of(one));
            }
            if self.rest.is_empty() {
                return None;
            }
        }
    }
}

pub struct Pairs<'a> {
    items: Items<'a>,
}

impl<'a> Iterator for Pairs<'a> {
    type Item = (&'a str, Value<'a>);

    fn next(&mut self) -> Option<(&'a str, Value<'a>)> {
        self.items.find_map(|one| {
            let text = one.raw();
            let at = top_level(text, b'=')?;
            Some((text[..at].trim(), Value::of(&text[at + 1..])))
        })
    }
}

fn split(rest: &str) -> Option<(&str, &str)> {
    if rest.is_empty() {
        return None;
    }
    match top_level(rest, b',') {
        Some(at) => Some((&rest[..at], &rest[at + 1..])),
        None => Some((rest, "")),
    }
}

fn top_level(text: &str, want: u8) -> Option<usize> {
    let b = text.as_bytes();
    let mut depth = 0i32;
    let mut quote: Option<u8> = None;
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        match quote {
            Some(q) => {
                if c == b'\\' && q == b'"' {
                    i += 2;
                    continue;
                }
                if c == q {
                    quote = None;
                }
            }
            None => match c {
                b'\'' | b'"' => quote = Some(c),
                b'[' | b'{' => depth += 1,
                b']' | b'}' => depth -= 1,
                b'#' => i = text[i..].find('\n').map_or(b.len(), |n| i + n),
                _ if c == want && depth <= 0 => return Some(i),
                _ => {}
            },
        }
        i += 1;
    }
    None
}

fn uncommented(item: &str) -> &str {
    if !item.contains('#') {
        return item;
    }
    let mut text = item.trim_start();
    while let Some(rest) = text.strip_prefix('#') {
        text = rest.find('\n').map_or("", |n| &rest[n + 1..]).trim_start();
    }
    comment(text).map_or(text, |at| &text[..at])
}

fn comment(text: &str) -> Option<usize> {
    let b = text.as_bytes();
    let mut quote: Option<u8> = None;
    let mut depth = 0i32;
    let mut i = 0;
    while i < b.len() {
        match (quote, b[i]) {
            (Some(b'"'), b'\\') => i += 1,
            (Some(q), c) if c == q => quote = None,
            (None, c @ (b'\'' | b'"')) => quote = Some(c),
            (None, b'[' | b'{') => depth += 1,
            (None, b']' | b'}') => depth -= 1,
            (None, b'#') if depth <= 0 => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_literal_string_is_borrowed_without_its_quotes() {
        let v = Value::of("'hair == 1'");
        assert_eq!(v.as_str().unwrap(), "hair == 1");
        assert!(matches!(v.as_str().unwrap(), Cow::Borrowed(_)));
    }

    #[test]
    fn a_basic_string_with_no_escape_is_borrowed_too() {
        let v = Value::of("\"Textures/Skin.dds\"");
        assert!(matches!(v.as_str().unwrap(), Cow::Borrowed(_)));
    }

    #[test]
    fn a_basic_string_with_an_escape_is_rebuilt() {
        let v = Value::of("\"a\\\"b\"");
        assert_eq!(v.as_str().unwrap(), "a\"b");
    }

    #[test]
    fn a_backslash_in_a_literal_string_is_a_backslash() {
        let v = Value::of(r"'\cx\key'");
        assert_eq!(v.as_str().unwrap(), r"\cx\key");
    }

    #[test]
    fn numbers_read_as_themselves() {
        assert_eq!(Value::of("13").as_i64(), Some(13));
        assert_eq!(Value::of("230679").as_u32(), Some(230679));
        assert_eq!(Value::of("\"13\"").as_i64(), None);
    }

    #[test]
    fn an_array_yields_its_items_unparsed() {
        let v = Value::of("[0, 1, 2]");
        let got: Vec<&str> = v.array().unwrap().map(|i| i.raw()).collect();
        assert_eq!(got, ["0", "1", "2"]);
    }

    #[test]
    fn a_trailing_comma_does_not_yield_an_empty_item() {
        let v = Value::of("[\n  { at = [0, 10] },\n]");
        assert_eq!(v.array().unwrap().count(), 1);
    }

    #[test]
    fn a_nested_array_is_one_item() {
        let v = Value::of("[[0, 1], [2, 3]]");
        let got: Vec<&str> = v.array().unwrap().map(|i| i.raw()).collect();
        assert_eq!(got, ["[0, 1]", "[2, 3]"]);
    }

    #[test]
    fn a_comment_inside_an_array_is_no_item_and_splits_nothing() {
        let v = Value::of("[\n  # the outfit I'm trying, maybe\n  { id = \"a\" },\n  { id = \"b\" } # b's\n]");
        let got: Vec<&str> = v.array().unwrap().map(|i| i.raw()).collect();
        assert_eq!(got, ["{ id = \"a\" }", "{ id = \"b\" }"]);
        let nested = Value::of("[{ name = 'a', at = [0,\n  # note\n  1] }]");
        let at: Vec<i64> = nested.array().unwrap().next().unwrap().get("at").unwrap().array().unwrap().filter_map(|n| n.as_i64()).collect();
        assert_eq!(at, [0, 1]);
    }

    #[test]
    fn a_comma_inside_a_string_does_not_split_an_array() {
        let v = Value::of("['a, b', 'c']");
        let got: Vec<&str> = v.array().unwrap().map(|i| i.raw()).collect();
        assert_eq!(got, ["'a, b'", "'c'"]);
    }

    #[test]
    fn a_table_yields_its_pairs() {
        let v = Value::of("{ first = 0, count = 10 }");
        let got: Vec<(&str, i64)> = v
            .table()
            .unwrap()
            .map(|(k, v)| (k, v.as_i64().unwrap()))
            .collect();
        assert_eq!(got, [("first", 0), ("count", 10)]);
        assert_eq!((v.get("count").and_then(|c| c.as_i64()), v.get("buffer")), (Some(10), None));
    }

    #[test]
    fn a_run_reads_the_way_the_format_writes_one() {
        let v = Value::of("{ at = [114369, 1938], opacity = 0.92, when = 'cape < 2' }");
        let mut at = None;
        let mut opacity = None;
        let mut when = None;
        for (key, value) in v.table().unwrap() {
            match key {
                "at" => at = Some(value),
                "opacity" => opacity = Some(value.raw()),
                "when" => when = value.as_str(),
                _ => {}
            }
        }
        let at: Vec<u32> = at.unwrap().array().unwrap().filter_map(|v| v.as_u32()).collect();
        assert_eq!(at, [114369, 1938]);
        assert_eq!(opacity, Some("0.92"));
        assert_eq!(when.unwrap(), "cape < 2");
    }

    #[test]
    fn an_equals_inside_a_condition_does_not_split_the_pair() {
        let v = Value::of("{ when = 'a == 1 and b == 2' }");
        let (key, value) = v.table().unwrap().next().unwrap();
        assert_eq!(key, "when");
        assert_eq!(value.as_str().unwrap(), "a == 1 and b == 2");
    }

    #[test]
    fn a_value_that_is_not_an_array_or_table_says_so() {
        assert!(Value::of("13").array().is_none());
        assert!(Value::of("13").table().is_none());
        assert!(Value::of("[0, 1]").table().is_none());
    }

    #[test]
    fn a_malformed_value_yields_items_rather_than_looping() {
        assert_eq!(Value::of("[a]b]").array().unwrap().count(), 1);
        assert_eq!(Value::of("[,,,]").array().unwrap().count(), 0);
        assert!(Value::of("[").array().is_none());
        assert_eq!(Value::of("{ a = }").table().unwrap().count(), 1);
        assert_eq!(Value::of("{ a }").table().unwrap().count(), 0);
        assert_eq!(Value::of("['unterminated]").array().unwrap().count(), 1);
    }

    #[test]
    fn an_empty_array_yields_nothing() {
        assert_eq!(Value::of("[]").array().unwrap().count(), 0);
    }
}
