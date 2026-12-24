// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;

use super::{FaultKind, Made, Shape, Tree};
use crate::escape::escapes;
use crate::Span;

pub(super) fn keys<'a>(src: &'a str, span: Span, out: &mut Vec<(Cow<'a, str>, Span)>) -> bool {
    out.clear();
    let b = src.as_bytes();
    let (mut i, end) = (span.from as usize, span.to as usize);
    loop {
        while i < end && matches!(b[i], b' ' | b'\t') {
            i += 1;
        }
        let start = i;
        let key = match b.get(i).filter(|_| i < end) {
            Some(b'"') => {
                i = basic_end(b, i, end);
                string(&src[start..i])
            }
            Some(b'\'') => {
                i = literal_end(b, i, end);
                string(&src[start..i])
            }
            _ => {
                while i < end && bare(b[i]) {
                    i += 1;
                }
                (i > start).then(|| Cow::Borrowed(&src[start..i]))
            }
        };
        let Some(key) = key else { return false };
        out.push((key, Span::new(start, i)));
        while i < end && matches!(b[i], b' ' | b'\t') {
            i += 1;
        }
        match b.get(i).filter(|_| i < end) {
            None => return true,
            Some(b'.') => i += 1,
            Some(_) => return false,
        }
    }
}

fn bare(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'-' || c >= 0x80
}

pub(super) type Keys<'a> = Vec<(Cow<'a, str>, Span)>;

pub(super) fn value<'a>(tree: &mut Tree<'a>, keys: &mut Keys<'a>, span: Span, node: u32) -> u32 {
    let mut at = span.from as usize;
    let end = span.to as usize;
    let v = one(tree, keys, &mut at, end, node, 0);
    skip(tree.src.as_bytes(), &mut at, end, true);
    if at < end {
        tree.fault(Span::new(at, end), FaultKind::BadValue);
    }
    v
}

const DEEPEST: u32 = 64;

fn one<'a>(tree: &mut Tree<'a>, keys: &mut Keys<'a>, at: &mut usize, end: usize, node: u32, depth: u32) -> u32 {
    let b = tree.src.as_bytes();
    let start = *at;
    let (shape, made) = match b.get(start).filter(|_| start < end) {
        Some(b'"') => {
            *at = basic_end(b, start, end);
            (checked(tree.src, start, *at), Made::Inline)
        }
        Some(b'\'') => {
            *at = literal_end(b, start, end);
            (checked(tree.src, start, *at), Made::Inline)
        }
        Some(b'[' | b'{') if depth >= DEEPEST => {
            *at = end;
            (Shape::Other, Made::Inline)
        }
        Some(b'[') => return array(tree, keys, at, end, node, depth + 1),
        Some(b'{') => return table(tree, keys, at, end, node, depth + 1),
        _ => {
            while *at < end && token(b[*at]) {
                *at += 1;
            }
            if *at == start {
                while *at < end && !matches!(b[*at], b',' | b']' | b'}' | b'\n') {
                    *at += 1;
                }
            }
            (scalar(&tree.src[start..*at]), Made::Inline)
        }
    };
    let span = Span::new(start, *at);
    if shape == Shape::Other && !date(span.of(tree.src)) {
        tree.fault(span, FaultKind::BadValue);
    }
    tree.push(shape, made, span, node)
}

fn array<'a>(tree: &mut Tree<'a>, keys: &mut Keys<'a>, at: &mut usize, end: usize, node: u32, depth: u32) -> u32 {
    let b = tree.src.as_bytes();
    let start = *at;
    *at += 1;
    let list = tree.push(Shape::Array, Made::Inline, Span::new(start, start), node);
    loop {
        skip(b, at, end, true);
        match b.get(*at).filter(|_| *at < end) {
            None => {
                tree.fault(Span::new(start, *at), FaultKind::BadValue);
                break;
            }
            Some(b']') => {
                *at += 1;
                break;
            }
            _ => {}
        }
        let item = one(tree, keys, at, end, node, depth);
        tree.link(list, item);
        skip(b, at, end, true);
        match b.get(*at).filter(|_| *at < end) {
            Some(b',') => *at += 1,
            Some(b']') => {
                *at += 1;
                break;
            }
            _ => {
                tree.fault(Span::new(*at, end), FaultKind::BadValue);
                *at = end;
                break;
            }
        }
    }
    tree.slots[list as usize].span = Span::new(start, *at);
    list
}

fn table<'a>(tree: &mut Tree<'a>, keys: &mut Keys<'a>, at: &mut usize, end: usize, node: u32, depth: u32) -> u32 {
    let src = tree.src;
    let b = src.as_bytes();
    let start = *at;
    *at += 1;
    let inline = tree.push(Shape::Table, Made::Inline, Span::new(start, start), node);
    loop {
        skip(b, at, end, true);
        match b.get(*at).filter(|_| *at < end) {
            None => {
                tree.fault(Span::new(start, *at), FaultKind::BadValue);
                break;
            }
            Some(b'}') => {
                *at += 1;
                break;
            }
            _ => {}
        }
        let key_from = *at;
        let Some(eq) = equals(b, key_from, end) else {
            tree.fault(Span::new(key_from, end), FaultKind::BadKey);
            *at = end;
            break;
        };
        *at = eq + 1;
        skip(b, at, end, false);
        let value = one(tree, keys, at, end, node, depth);
        if keys_of(src, key_from, eq, keys) {
            tree.place(inline, keys, value, node);
        } else {
            tree.fault(Span::new(key_from, eq), FaultKind::BadKey);
        }
        skip(b, at, end, true);
        match b.get(*at).filter(|_| *at < end) {
            Some(b',') => *at += 1,
            Some(b'}') => {
                *at += 1;
                break;
            }
            _ => {
                tree.fault(Span::new(*at, end), FaultKind::BadValue);
                *at = end;
                break;
            }
        }
    }
    tree.slots[inline as usize].span = Span::new(start, *at);
    inline
}

fn keys_of<'a>(src: &'a str, from: usize, to: usize, out: &mut Vec<(Cow<'a, str>, Span)>) -> bool {
    let b = src.as_bytes();
    let (mut from, mut to) = (from, to);
    while from < to && matches!(b[from], b' ' | b'\t' | b'\r' | b'\n') {
        from += 1;
    }
    while to > from && matches!(b[to - 1], b' ' | b'\t' | b'\r' | b'\n') {
        to -= 1;
    }
    keys(src, Span::new(from, to), out)
}

fn equals(b: &[u8], from: usize, end: usize) -> Option<usize> {
    let mut i = from;
    while i < end {
        match b[i] {
            b'"' => i = basic_end(b, i, end),
            b'\'' => i = literal_end(b, i, end),
            b'=' => return Some(i),
            b',' | b'}' | b'\n' => return None,
            _ => i += 1,
        }
    }
    None
}

fn skip(b: &[u8], at: &mut usize, end: usize, lines: bool) {
    while *at < end {
        match b[*at] {
            b' ' | b'\t' | b'\r' => *at += 1,
            b'\n' if lines => *at += 1,
            b'#' if lines => {
                while *at < end && b[*at] != b'\n' {
                    *at += 1;
                }
            }
            _ => return,
        }
    }
}

fn token(c: u8) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, b'_' | b'+' | b'-' | b'.' | b':')
}

fn basic_end(b: &[u8], from: usize, end: usize) -> usize {
    let mut i = from + 1;
    while i < end && b[i] != b'"' && b[i] != b'\n' {
        i += if b[i] == b'\\' { 2 } else { 1 };
    }
    (i + 1).min(end)
}

fn literal_end(b: &[u8], from: usize, end: usize) -> usize {
    let mut i = from + 1;
    while i < end && b[i] != b'\'' && b[i] != b'\n' {
        i += 1;
    }
    (i + 1).min(end)
}

fn checked(src: &str, from: usize, to: usize) -> Shape {
    match quoted(&src[from..to]) {
        Some((b'\'', inner)) if !inner.contains('\'') => Shape::String,
        Some((b'"', inner)) if escapes(inner, |_, _| {}) => Shape::String,
        _ => Shape::Other,
    }
}

fn quoted(text: &str) -> Option<(u8, &str)> {
    let b = text.as_bytes();
    if b.len() < 2 || b[0] != b[b.len() - 1] || !matches!(b[0], b'"' | b'\'') || text.starts_with("\"\"\"") || text.starts_with("'''") {
        return None;
    }
    Some((b[0], &text[1..text.len() - 1]))
}

pub(super) fn string(text: &str) -> Option<Cow<'_, str>> {
    match quoted(text)? {
        (b'\'', inner) => (!inner.contains('\'')).then_some(Cow::Borrowed(inner)),
        (_, inner) if !inner.contains('\\') => (!inner.contains('"')).then_some(Cow::Borrowed(inner)),
        (_, inner) => {
            let mut out = String::with_capacity(inner.len());
            escapes(inner, |_, c| out.push(c)).then_some(Cow::Owned(out))
        }
    }
}

fn scalar(text: &str) -> Shape {
    match text {
        "true" | "false" => return Shape::Boolean,
        "inf" | "+inf" | "-inf" | "nan" | "+nan" | "-nan" => return Shape::Float,
        _ => {}
    }
    if integer(text).is_some() {
        return Shape::Integer;
    }
    if float(text).is_some() {
        return Shape::Float;
    }
    Shape::Other
}

pub(super) fn integer(text: &str) -> Option<i64> {
    let (radix, digits) = match text.get(..2) {
        Some("0x") => (16, &text[2..]),
        Some("0o") => (8, &text[2..]),
        Some("0b") => (2, &text[2..]),
        _ => (10, text),
    };
    if radix == 10 {
        let unsigned = digits.strip_prefix(['+', '-']).unwrap_or(digits);
        if unsigned.len() > 1 && unsigned.starts_with('0') {
            return None;
        }
        if !underscored(unsigned, |c| c.is_ascii_digit()) {
            return None;
        }
    } else if !underscored(digits, |c| c.is_digit(radix)) {
        return None;
    }
    i64::from_str_radix(&plain(digits), radix).ok()
}

pub(super) fn float(text: &str) -> Option<f64> {
    match text {
        "inf" | "+inf" => return Some(f64::INFINITY),
        "-inf" => return Some(f64::NEG_INFINITY),
        "nan" | "+nan" | "-nan" => return Some(f64::NAN),
        _ => {}
    }
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    let (mantissa, exponent) = match unsigned.find(['e', 'E']) {
        Some(at) => (&unsigned[..at], Some(&unsigned[at + 1..])),
        None => (unsigned, None),
    };
    let (whole, fraction) = match mantissa.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (mantissa, None),
    };
    let digits = |s: &str| underscored(s, |c| c.is_ascii_digit());
    let exponent_ok = exponent.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)));
    let whole_ok = digits(whole) && !(whole.len() > 1 && whole.starts_with('0'));
    if !whole_ok || !exponent_ok || !fraction.is_none_or(digits) || (fraction.is_none() && exponent.is_none()) {
        return None;
    }
    plain(text).parse().ok()
}

fn plain(text: &str) -> Cow<'_, str> {
    match text.contains('_') {
        true => Cow::Owned(text.replace('_', "")),
        false => Cow::Borrowed(text),
    }
}

fn underscored(s: &str, digit: impl Fn(char) -> bool) -> bool {
    !s.is_empty() && !s.starts_with('_') && !s.ends_with('_') && !s.contains("__") && s.chars().all(|c| c == '_' || digit(c))
}

fn date(text: &str) -> bool {
    let b = text.as_bytes();
    let four = b.len() >= 5 && b[..4].iter().all(u8::is_ascii_digit) && b[4] == b'-';
    let clock = b.len() >= 5 && b[..2].iter().all(u8::is_ascii_digit) && b[2] == b':';
    four || clock
}
