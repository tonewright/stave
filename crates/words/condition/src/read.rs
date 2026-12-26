// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;

use tacet::{Compare, Condition, Diagram, Values};

use crate::draw::{self, DRAW, HAS};
use crate::figure::{self, Doubts};
use crate::held::{joined, Held, TooLarge};
use crate::look::{is_figure, FIGURE};
use crate::words::{words, Kind, Role, Word};
use crate::Choices;

/// Conditions an author has given a name under `[when]`, by that name.
pub type Named = BTreeMap<String, Condition>;

/// A condition parse error with its location in the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    /// Offending byte range. Empty at an unexpected end of input. Covers the whole input for a size limit.
    pub at: Range<usize>,
    /// Human-readable explanation.
    pub why: String,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.why)
    }
}

impl std::error::Error for Fault {}

/// Parse an expression using switch choices and named conditions. Rejects invalid syntax, unknown choices,
/// unresolved bare names and expressions exceeding [`crate::VARIABLES`], [`crate::TESTS`] or [`crate::ALTERNATIVES`].
pub fn read(text: &str, choices: &Choices, named: &Named) -> Result<Condition, Fault> {
    told(text, parsed(text, &words(text), choices, named)?, choices)
}

/// Parse as in [`read`] and report unknown or negated figure names.
pub fn read_doubted(text: &str, choices: &Choices, named: &Named) -> Result<(Condition, Doubts), Fault> {
    doubted(text, &words(text), choices, named)
}

/// Check a condition without retaining its meaning. Reports the same faults and figure doubts as [`read_doubted`].
pub fn check(text: &str, choices: &Choices, named: &Named) -> Result<Doubts, Fault> {
    let words = words(text);
    // Four single-variable tests have at most 16 truth assignments. Names can expand to an
    // arbitrary diagram and figures need the actual meaning to check negation.
    let mut tests = 0;
    for word in &words {
        if word.role == Role::Variable {
            tests += 1;
            if tests > 4 || named.contains_key(word.text) || is_figure(choices.variable(word.text)) {
                return doubted(text, &words, choices, named).map(|(_, doubts)| doubts);
            }
        }
    }
    Parser::new(text, &words, choices, named)?.parse(text, false)?;
    Ok(Doubts::default())
}

fn doubted(text: &str, words: &[Word<'_>], choices: &Choices, named: &Named) -> Result<(Condition, Doubts), Fault> {
    let raw = parsed(text, words, choices, named)?;
    if !figure::mentions(text, choices) {
        return Ok((told(text, raw, choices)?, Doubts::default()));
    }
    let when = told(text, raw.clone(), choices)?;
    let doubts = figure::doubts(text, raw.meaning(), choices);
    Ok((when, doubts))
}

fn told(text: &str, held: Held, choices: &Choices) -> Result<Condition, Fault> {
    figure::told(held, choices).and_then(Held::finished).map_err(|large| large.fault(text.len()))
}

fn parsed(text: &str, words: &[Word<'_>], choices: &Choices, named: &Named) -> Result<Held, Fault> {
    Parser::new(text, words, choices, named)?.parse(text, true)
}

impl Word<'_> {
    fn fault(&self, why: String) -> Fault {
        Fault { at: self.at.clone(), why }
    }

    fn is(&self, keyword: &str) -> bool {
        self.kind == Kind::Bare && self.text == keyword
    }
}

struct Parser<'a> {
    words: &'a [Word<'a>],
    at: usize,
    end: usize,
    choices: &'a Choices,
    named: &'a Named,
}

#[derive(Default)]
struct Level {
    any: Vec<Held>,
    all: Vec<Held>,
    negated: bool,
}

impl Level {
    fn close(self) -> Result<Held, TooLarge> {
        let Level { mut any, all, .. } = self;
        let term = joined(all, Held::and)?;
        if any.is_empty() {
            return Ok(term);
        }
        any.push(term);
        joined(any, Held::or)
    }

    fn alternative(&mut self) -> Result<(), TooLarge> {
        self.any.push(joined(std::mem::take(&mut self.all), Held::and)?);
        Ok(())
    }

    fn take(&mut self, held: Held) {
        self.all.push(if std::mem::take(&mut self.negated) { held.not() } else { held });
    }
}

impl<'a> Parser<'a> {
    fn new(text: &str, words: &'a [Word<'a>], choices: &'a Choices, named: &'a Named) -> Result<Self, Fault> {
        for word in words {
            match word.kind {
                Kind::Quoted { closed: false } => return Err(word.fault(format!("unclosed quote in `{text}`"))),
                Kind::Compare(None) => return Err(word.fault(format!("`{}` is not an operator in `{text}`", word.text))),
                _ => {}
            }
        }
        Ok(Self { words, at: 0, end: text.len(), choices, named })
    }

    fn parse(&mut self, text: &str, build: bool) -> Result<Held, Fault> {
        let condition = self.whole(build)?;
        match self.peek() {
            None => Ok(condition),
            Some(extra) => Err(extra.fault(format!("unexpected `{}` in `{text}`", extra.text))),
        }
    }

    fn peek(&self) -> Option<&'a Word<'a>> {
        self.words.get(self.at)
    }

    fn ahead(&self, keywords: &[&str]) -> bool {
        keywords.iter().enumerate().all(|(i, keyword)| self.words.get(self.at + i).is_some_and(|word| word.is(keyword)))
    }

    fn eat(&mut self, keywords: &[&str]) -> bool {
        let yes = self.ahead(keywords);
        self.at += if yes { keywords.len() } else { 0 };
        yes
    }

    fn next(&mut self) -> Result<&'a Word<'a>, Fault> {
        let word = self.peek().ok_or_else(|| Fault { at: self.end..self.end, why: String::from("the condition ends too early") })?;
        self.at += 1;
        Ok(word)
    }

    fn whole(&mut self, build: bool) -> Result<Held, Fault> {
        let end = self.end;
        let large = |large: TooLarge| large.fault(end);
        let mut open: Vec<Level> = Vec::new();
        let mut level = Level::default();
        loop {
            while self.eat(&["not"]) {
                level.negated = !level.negated;
            }
            if self.peek().is_some_and(|word| word.kind == Kind::Open) {
                self.at += 1;
                open.push(std::mem::take(&mut level));
                continue;
            }
            let named = self.peek().and_then(|word| self.named.get(word.text));
            if let Some(atom) = self.atom(build)? {
                level.take(Held::of(atom, named.is_some()));
            }
            loop {
                if self.eat(&["and"]) {
                    break;
                }
                if self.eat(&["or"]) {
                    if build {
                        level.alternative().map_err(large)?;
                    }
                    break;
                }
                let Some(outer) = open.pop() else { return level.close().map_err(large) };
                let close = self.next()?;
                if close.kind != Kind::Close {
                    return Err(close.fault(format!("expected `)`, found `{}`", close.text)));
                }
                let inner = std::mem::replace(&mut level, outer);
                if build {
                    level.take(inner.close().map_err(large)?);
                }
            }
        }
    }

    fn atom(&mut self, build: bool) -> Result<Option<Diagram<bool>>, Fault> {
        let said = self.next()?;
        if said.is("never") {
            return Ok(build.then(Diagram::never));
        }
        if said.role != Role::Variable {
            return Err(said.fault(format!("expected a variable, found `{}`", said.text)));
        }
        if said.text == DRAW && self.eat(&[HAS]) {
            return self.draw(build);
        }
        let variable = self.choices.variable(said.text);
        if is_figure(variable) {
            return self.figure(said).map(Some);
        }
        if self.eat(&["is"]) {
            let compare = if self.eat(&["not"]) { Compare::Ne } else { Compare::Eq };
            let value = self.value(variable)?;
            return Ok(build.then(|| Diagram::compare(variable, compare, value)));
        }
        let negated = self.eat(&["not", "in"]);
        if negated || self.eat(&["in"]) {
            let mut held = Vec::new();
            self.list(variable, |parser| {
                let value = parser.value(variable)?;
                if build {
                    held.push(value);
                }
                Ok(())
            })?;
            return Ok(build.then(|| {
                let held = Diagram::within(variable, &Values::of(held));
                if negated { held.not() } else { held }
            }));
        }
        if let Some(Kind::Compare(Some(compare))) = self.peek().map(|word| word.kind) {
            self.at += 1;
            let value = self.value(variable)?;
            return Ok(build.then(|| Diagram::compare(variable, compare, value)));
        }
        if let Some(named) = self.named.get(said.text) {
            return Ok(Some(named.meaning().clone()));
        }
        let missing = || said.fault(format!("`{}` is neither a name under [when] nor an option with a choice named `on`", said.text));
        if build {
            self.choices.on(variable).map(Some).ok_or_else(missing)
        } else {
            self.choices.toggle(variable).map(|_| None).ok_or_else(missing)
        }
    }

    fn figure(&mut self, said: &Word<'_>) -> Result<Diagram<bool>, Fault> {
        if self.eat(&["is"]) {
            let negated = self.eat(&["not"]);
            let held = figure::among(self.figures()?);
            return Ok(if negated { held.not() } else { held });
        }
        let negated = self.eat(&["not", "in"]);
        if !negated && !self.eat(&["in"]) {
            return Err(said.fault(format!("{FIGURE} is read as `{FIGURE} is` or `{FIGURE} in` a figure's name")));
        }
        let mut held = Vec::new();
        self.list(FIGURE, |parser| {
            held.extend(parser.figures()?);
            Ok(())
        })?;
        let held = figure::among(held);
        Ok(if negated { held.not() } else { held })
    }

    fn figures(&mut self) -> Result<Vec<i32>, Fault> {
        let said = self.next()?;
        match said.kind {
            Kind::Bare | Kind::Quoted { .. } => figure::named(self.choices, said.text).map_err(|why| said.fault(why)),
            _ => Err(said.fault(format!("expected a figure's name, found `{}`", said.text))),
        }
    }

    fn draw(&mut self, build: bool) -> Result<Option<Diagram<bool>>, Fault> {
        let said = self.next()?;
        match said.kind {
            Kind::Bare | Kind::Quoted { .. } if !said.text.is_empty() => Ok(build.then(|| draw::has(said.text).meaning().clone())),
            _ => Err(said.fault(format!("expected a texture's name after `{DRAW} {HAS}`, found `{}`", said.text))),
        }
    }

    fn list(&mut self, variable: &str, mut item: impl FnMut(&mut Self) -> Result<(), Fault>) -> Result<(), Fault> {
        let open = self.next()?;
        if open.kind != Kind::OpenList {
            return Err(open.fault(format!("expected `[` after `{variable} in`")));
        }
        loop {
            item(self)?;
            let after = self.next()?;
            match after.kind {
                Kind::Comma => continue,
                Kind::CloseList => return Ok(()),
                _ => return Err(after.fault(format!("expected `,` or `]`, found `{}`", after.text))),
            }
        }
    }

    fn value(&mut self, variable: &str) -> Result<i32, Fault> {
        let said = self.next()?;
        if !matches!(said.kind, Kind::Bare | Kind::Quoted { .. }) {
            return Err(said.fault(format!("expected a value, found `{}`", said.text)));
        }
        self.choices.value(variable, said.text).ok_or_else(|| said.fault(format!("{} has no choice called `{}`", self.choices.key(variable), said.text)))
    }
}

#[cfg(test)]
mod tests;
