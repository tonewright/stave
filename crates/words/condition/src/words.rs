// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A condition's words, each with the part it plays: the one scanner the parser, a rename, a respelling
//! and an editor's completion read through.

use std::ops::Range;

use tacet::Compare;

use crate::draw::{DRAW, HAS};

/// The words the language keeps for itself.
pub const KEYWORDS: [&str; 6] = ["and", "or", "not", "is", "in", "never"];

/// The part a word plays in its condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// An option's variable, or a name from `[when]`.
    Variable,
    /// A choice or a number a variable is compared with.
    Value,
    /// One of [`KEYWORDS`].
    Keyword,
    /// A comparison, a bracket or a comma.
    Operator,
}

/// One word of a condition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Word<'t> {
    /// Where it is written in the condition, in bytes, its quotes included.
    pub at: Range<usize>,
    /// What it says, without its quotes.
    pub text: &'t str,
    pub role: Role,
    /// The variable a value is compared with, where it follows one.
    pub of: Option<&'t str>,
    pub(crate) kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Bare,
    Quoted { closed: bool },
    Compare(Option<Compare>),
    Open,
    Close,
    OpenList,
    CloseList,
    Comma,
}

/// Every word of `text`, in order. A condition that does not read still has its words: a quote nobody closed runs to
/// the end, and `=` or `!` alone is an operator the parser refuses.
pub fn words(text: &str) -> Vec<Word<'_>> {
    let mut reading = Reading::default();
    lexemes(text).into_iter().map(|(at, kind)| reading.word(text, at, kind)).collect()
}

/// The word of `text` at byte `at`: the one whose text, inside its quotes, it lies in or ends, else an empty word
/// there, playing the part a word written there would. A place inside a character is that character's start, and one past
/// the end is the end.
pub fn word_at(text: &str, at: usize) -> Word<'_> {
    let at = text.floor_char_boundary(at);
    let inside = |w: &Word| {
        let from = w.at.start + usize::from(matches!(w.kind, Kind::Quoted { .. }));
        matches!(w.kind, Kind::Bare | Kind::Quoted { .. }) && from <= at && at <= from + w.text.len()
    };
    if let Some(w) = words(text).into_iter().find(inside) {
        return w;
    }
    let mut reading = Reading::default();
    for (span, kind) in lexemes(&text[..at]) {
        reading.word(text, span, kind);
    }
    let role = if reading.value_next() { Role::Value } else { Role::Variable };
    Word { at: at..at, text: "", role, of: reading.of(role), kind: Kind::Bare }
}

/// Whether `text` reads as one name, a variable or a `[when]` name, written bare.
pub fn is_name(text: &str) -> bool {
    matches!(words(text).as_slice(), [w] if w.role == Role::Variable && w.kind == Kind::Bare && w.at == (0..text.len()))
}

/// Whether `name` is spelled as one of the format's own values, `@...`, which no switch of a mod may be called.
pub fn is_own_name(name: &str) -> bool {
    name.starts_with('@')
}

/// Whether `name` can be a choice as a header and a condition both spell it: not a number, a keyword, or a string
/// either would read differently.
pub fn is_choice_name(name: &str) -> bool {
    !name.trim().is_empty() && name.trim() == name && !is_number(name) && !KEYWORDS.contains(&name) && !name.contains(['\'', '"', '\\'])
}

/// A choice as a condition writes it: bare where it reads as one name, else in double quotes.
pub fn spelled_choice(name: &str) -> String {
    match is_name(name) {
        true => name.to_string(),
        false => format!("\"{name}\""),
    }
}

/// Whether `text` reads as a number where a value stands.
pub fn is_number(text: &str) -> bool {
    number(text).is_some()
}

/// The number `text` reads as where a value stands, quoted or not.
pub fn number(text: &str) -> Option<i32> {
    text.parse().ok()
}

const MARKS: &str = "()[],=!<>'\"";

fn lexemes(text: &str) -> Vec<(Range<usize>, Kind)> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let one = at + c.len_utf8();
        let (end, kind) = match c {
            _ if c.is_whitespace() => {
                at = one;
                continue;
            }
            '(' => (one, Kind::Open),
            ')' => (one, Kind::Close),
            '[' => (one, Kind::OpenList),
            ']' => (one, Kind::CloseList),
            ',' => (one, Kind::Comma),
            '\'' | '"' => match text[one..].find(c) {
                Some(k) => (one + k + 1, Kind::Quoted { closed: true }),
                None => (text.len(), Kind::Quoted { closed: false }),
            },
            '=' | '!' | '<' | '>' => {
                let (compare, len) = match (text.get(at..at + 2).unwrap_or(""), c) {
                    ("==", _) => (Some(Compare::Eq), 2),
                    ("!=", _) => (Some(Compare::Ne), 2),
                    ("<=", _) => (Some(Compare::Le), 2),
                    (">=", _) => (Some(Compare::Ge), 2),
                    (_, '<') => (Some(Compare::Lt), 1),
                    (_, '>') => (Some(Compare::Gt), 1),
                    _ => (None, 1),
                };
                (at + len, Kind::Compare(compare))
            }
            _ => (text[at..].find(|d: char| d.is_whitespace() || MARKS.contains(d)).map_or(text.len(), |k| at + k), Kind::Bare),
        };
        out.push((at..end, kind));
        at = end;
    }
    out
}

#[derive(Default)]
struct Reading<'t> {
    depth: usize,
    after_is: bool,
    after_compare: bool,
    after_draw: bool,
    after_has: bool,
    subject: Option<&'t str>,
}

impl<'t> Reading<'t> {
    fn value_next(&self) -> bool {
        self.depth > 0 || self.after_is || self.after_compare || self.after_has
    }

    fn of(&self, role: Role) -> Option<&'t str> {
        (role == Role::Value && self.value_next()).then_some(self.subject).flatten()
    }

    fn word(&mut self, text: &'t str, at: Range<usize>, kind: Kind) -> Word<'t> {
        let said = match kind {
            Kind::Quoted { closed } => &text[at.start + 1..at.end - usize::from(closed)],
            _ => &text[at.clone()],
        };
        let role = match kind {
            Kind::Bare if self.after_is && said == "not" => Role::Keyword,
            Kind::Bare if self.after_draw && said == HAS => Role::Keyword,
            Kind::Bare | Kind::Quoted { .. } if self.value_next() => Role::Value,
            Kind::Quoted { .. } => Role::Value,
            Kind::Bare if KEYWORDS.contains(&said) => Role::Keyword,
            Kind::Bare if is_number(said) => Role::Value,
            Kind::Bare => Role::Variable,
            _ => Role::Operator,
        };
        let of = self.of(role);
        match kind {
            Kind::OpenList => self.depth += 1,
            Kind::CloseList => self.depth = self.depth.saturating_sub(1),
            _ => {}
        }
        self.after_is = role == Role::Keyword && (said == "is" || (self.after_is && said == "not"));
        self.after_compare = matches!(kind, Kind::Compare(_));
        self.after_has = role == Role::Keyword && self.after_draw;
        self.after_draw = role == Role::Variable && kind == Kind::Bare && said == DRAW;
        if role == Role::Variable {
            self.subject = Some(said);
        }
        Word { at, text: said, role, of, kind }
    }
}

#[cfg(test)]
mod tests;
