// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use tacet::{Condition, Diagram};

use crate::Fault;

/// The most variables a condition may test: each is a call deep in every walk of its diagram, and past this many a
/// thread of a small stack would overflow. The largest seen in a real library tests 16.
pub const VARIABLES: usize = 128;

/// The most tests a condition's diagram may hold, some 100 times the largest seen: a few hundred bytes of text can ask
/// for one of millions.
pub const TESTS: usize = 1 << 12;

/// The most alternatives a condition's shortest cover may hold, 100 times the most seen: each `and` of `or`s multiplies
/// them.
pub const ALTERNATIVES: usize = 1 << 12;

/// What a text means so far, and at most how many alternatives it holds in and fails in.
#[derive(Clone)]
pub(crate) struct Held {
    meaning: Diagram<bool>,
    holds: usize,
    fails: usize,
}

/// Which bound a condition passes.
pub(crate) enum TooLarge {
    Variables,
    Tests,
    Alternatives,
}

impl TooLarge {
    pub(crate) fn fault(self, end: usize) -> Fault {
        let why = match self {
            TooLarge::Variables => format!("the condition tests more than {VARIABLES} variables"),
            TooLarge::Tests => String::from("the condition is too tangled to hold: split it, or put its terms in another order"),
            TooLarge::Alternatives => format!("the condition comes to more than {ALTERNATIVES} alternatives"),
        };
        Fault { at: 0..end, why }
    }
}

impl Held {
    /// What one term means, or a condition under `[when]`, whose alternatives nobody has counted.
    pub(crate) fn of(meaning: Diagram<bool>, named: bool) -> Held {
        let most = if named { ALTERNATIVES } else { 1 };
        Held { meaning, holds: most, fails: most }
    }

    pub(crate) fn meaning(&self) -> &Diagram<bool> {
        &self.meaning
    }

    pub(crate) fn not(self) -> Held {
        Held { meaning: self.meaning.not(), holds: self.fails, fails: self.holds }
    }

    pub(crate) fn and(&self, other: &Held) -> Held {
        Held { meaning: self.meaning.and(&other.meaning), holds: self.holds.saturating_mul(other.holds), fails: self.fails.saturating_add(other.fails) }
    }

    pub(crate) fn or(&self, other: &Held) -> Held {
        Held { meaning: self.meaning.or(&other.meaning), holds: self.holds.saturating_add(other.holds), fails: self.fails.saturating_mul(other.fails) }
    }

    /// It with `variable` told to be `value`.
    pub(crate) fn fixed(&self, variable: &str, value: i32) -> Held {
        Held { meaning: self.meaning.fixed(variable, value), ..*self }
    }

    /// It, where its meaning is one that can be walked.
    pub(crate) fn bounded(self) -> Result<Held, TooLarge> {
        // A diagram holds a test of each variable at least, so a small one need not be asked for them.
        match self.meaning.size() {
            size if size > TESTS => Err(TooLarge::Tests),
            size if size > VARIABLES && self.meaning.support().len() > VARIABLES => Err(TooLarge::Variables),
            _ => Ok(self),
        }
    }

    pub(crate) fn finished(self) -> Result<Condition, TooLarge> {
        match self.holds > ALTERNATIVES && !self.meaning.covered_within(ALTERNATIVES) {
            true => Err(TooLarge::Alternatives),
            false => Ok(Condition::of(&self.meaning)),
        }
    }
}

/// `each` joined in pairs, so a long run costs little more than its last join; what no term is joined to holds always.
pub(crate) fn joined(mut each: Vec<Held>, join: impl Fn(&Held, &Held) -> Held) -> Result<Held, TooLarge> {
    while each.len() > 2 {
        each = each.chunks(2).map(|pair| if let [one, other] = pair { join(one, other).bounded() } else { Ok(pair[0].clone()) }).collect::<Result<_, _>>()?;
    }
    match each.as_slice() {
        [one, other] => join(one, other).bounded(),
        _ => Ok(each.pop().unwrap_or_else(|| Held::of(Diagram::always(), false))),
    }
}
