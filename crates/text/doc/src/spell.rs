// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Writing the dialect: how a key and a string are spelled.
//!
//! The other half of reading one. They live together so that what is written
//! here comes back the same through [`crate::Value`] -- a key quoted one way
//! and unquoted another is a switch that silently stops being found.

/// A basic string as TOML spells it, every character a string cannot hold as written escaped.
pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    quote_into(&mut out, s);
    out
}

/// `texts` as a key that takes one text or a list of them writes them: one [quoted](quote), more or none as a list.
pub fn quoted<S: AsRef<str>>(texts: &[S]) -> String {
    match texts {
        [one] => quote(one.as_ref()),
        all => format!("[{}]", all.iter().map(|one| quote(one.as_ref())).collect::<Vec<_>>().join(", ")),
    }
}

/// [`quote`] written onto the end of `out`.
pub fn quote_into(out: &mut String, s: &str) {
    out.push('"');
    escape_into(out, s);
    out.push('"');
}

/// `s` as a basic string holds it between its quotes.
pub fn escaped(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    escape_into(&mut out, s);
    out
}

fn escape_into(out: &mut String, s: &str) {
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            _ => out.push(c),
        }
    }
}

/// A name as a table header spells it: bare where it can be, and in a TOML
/// *literal* string otherwise.
///
/// Literal rather than quoted, because a namespaced global is
/// `\chixia\master\swapvar` and a basic string would have to escape every
/// one of those backslashes -- in a file somebody is meant to read. A name a
/// literal cannot hold is spelled as [`toml_key`] does.
pub fn key_of(name: &str) -> String {
    let plain = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if plain {
        name.to_string()
    } else {
        literal(name)
    }
}

/// A number as a float TOML reads back to the same number: `1.0`, `0.25`, `1e21`, `inf`, `nan`.
pub fn float(n: f64) -> String {
    match n {
        n if n.is_nan() => String::from("nan"),
        n if n.is_infinite() => String::from(if n > 0.0 { "inf" } else { "-inf" }),
        n => format!("{n:?}"),
    }
}

/// A string in single quotes, its backslashes as they are; [`quote`]d where it holds a `'` or a control character, which
/// single quotes cannot.
pub fn literal(name: &str) -> String {
    match name.chars().any(|c| c == '\'' || (c.is_control() && c != '\t')) {
        true => quote(name),
        false => format!("'{name}'"),
    }
}

/// The line ending a new line in this file takes: its own, or `\n` where it
/// has none yet.
pub fn line_end(text: &str) -> &'static str {
    match text.contains("\r\n") {
        true => "\r\n",
        false => "\n",
    }
}

/// A table key as TOML accepts it: bare where it can be, quoted otherwise.
///
/// **Not [`key_of`], though both spell a key.** This quotes with a basic string
/// and that with a literal, so a namespaced name comes out `"\a\b"` here and
/// `'\a\b'` there. Both read back the same, so never compare two keys as text.
pub fn toml_key(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    key_into(&mut out, key);
    out
}

/// [`toml_key`] written onto the end of `out`.
pub fn key_into(out: &mut String, key: &str) {
    let bare = !key.is_empty() && key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-');
    match bare {
        true => out.push_str(key),
        false => quote_into(out, key),
    }
}

#[cfg(test)]
mod tests;
