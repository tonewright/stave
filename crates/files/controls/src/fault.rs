// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

use stave_doc::Id;

/// Something a description states of a control that is not read as it is written, or that its author likely did not
/// mean, at its node of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub at: Id,
    pub wrong: Wrong,
}

/// What is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wrong {
    /// A switch, rider or slider whose variable starts with `@`, which names a value of the format's own.
    OwnName(String),
    /// A switch called `Figure`, which every condition reads as the body's figure.
    Figure,
    /// Choices that mix numbers and names.
    Mixed,
    /// A choice the export gives no value.
    Unexported(String),
    /// A switch that states no choices, so is on and off, to which the export gives the choices named.
    NotOnOff(String),
    /// A choice that is neither a name nor a whole number.
    NoName,
    /// A switch of no choices.
    NoChoices,
    /// A choice its switch lacks.
    NoChoice { switch: String, said: String },
    /// A switch the description lacks.
    NoSwitch(String),
    /// A switch nothing moves, for what is told of its own table.
    Stuck(String),
    /// A figure's name the mod's object lacks: the condition holds nowhere by it.
    NoFigure(String),
    /// A condition that holds at the figures it is not, so at any the game gains later too.
    NegatedFigure,
    /// A choice of a look beside the steps it states, which alone are worn.
    BesideSteps,
    /// A step of a look that is neither a table of choices nor a list of such tables.
    NoStep,
    /// A condition that does not read.
    Condition(stave_condition::Fault),
    /// A condition of a control that tests the game's draw.
    TestsDraw,
    /// A value that is not text.
    NotText,
    /// A value that is not a finite number, or a whole one where only that will do.
    NotNumber,
    /// A value that is not `true` or `false`.
    NotBoolean,
    /// A value that is not a list.
    NotList,
    /// A value that is not a table.
    NotTable,
    /// A table without a key it needs.
    Lacks(&'static str),
    /// A key nothing reads where it stands.
    Unread,
    /// A word that is not one of those its key takes.
    NotAmong { said: String, words: &'static [&'static str] },
    /// What `key` or `back` holds that is no key of a keyboard.
    NoKey(String),
    /// A slider's second chord, which no press reaches.
    SecondKey,
    /// A range that is not two finite numbers.
    NoRange,
    /// A drive that is none a slider has.
    NoDrive,
}

impl Wrong {
    /// Whether what is stated is read as it is written, and is told as its author likely did not mean it.
    pub fn is_read(&self) -> bool {
        matches!(self, Wrong::Figure | Wrong::NoFigure(_) | Wrong::NegatedFigure | Wrong::BesideSteps)
    }
}

impl fmt::Display for Wrong {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Wrong::OwnName(name) => write!(f, "{name} starts with @, which names a value of the format's own: give it another name"),
            Wrong::Figure => f.write_str("every condition reads `Figure` as the body's figure: give the switch another name"),
            Wrong::Mixed => f.write_str("some are numbers and some are names: write all of them one way"),
            Wrong::Unexported(name) => write!(f, "the export gives no value for a choice called `{name}`"),
            Wrong::NotOnOff(names) => write!(f, "it states no choices, so it is `on` and `off`, and the export gives it {names}"),
            Wrong::NoName => f.write_str("a choice is a name in quotes or a whole number"),
            Wrong::NoChoices => f.write_str("it has no choices"),
            Wrong::NoChoice { switch, said } => write!(f, "{switch} has no choice called `{said}`"),
            Wrong::NoSwitch(name) => write!(f, "no switch is called `{name}`"),
            Wrong::Stuck(name) => write!(f, "`{name}` cannot be changed, for what is wrong with it"),
            Wrong::NoFigure(name) => write!(f, "no figure of this object is called `{name}`, so it holds nowhere by it"),
            Wrong::NegatedFigure => f.write_str("it holds at every figure but those it names, so at any the game gains later: write the figures it holds in"),
            Wrong::BesideSteps => f.write_str("a look that states `steps` wears the choices in them alone"),
            Wrong::NoStep => f.write_str("a step is a table of choices, a list of such tables, or a list of such lists"),
            Wrong::Condition(fault) => fault.fmt(f),
            Wrong::TestsDraw => f.write_str("it tests the game's draw, which only a layer's or a pass's `when` can"),
            Wrong::NotText => f.write_str("it is not text"),
            Wrong::NotNumber => f.write_str("it is not a number"),
            Wrong::NotBoolean => f.write_str("it is not `true` or `false`"),
            Wrong::NotList => f.write_str("it is not a list"),
            Wrong::NotTable => f.write_str("it is not a table"),
            Wrong::Lacks(key) => write!(f, "it states no `{key}`"),
            Wrong::Unread => f.write_str("nothing reads this key here"),
            Wrong::NotAmong { said, words } => write!(f, "`{said}` is none of {}", words.iter().map(|word| format!("`{word}`")).collect::<Vec<_>>().join(", ")),
            Wrong::NoKey(said) => write!(f, "`{said}` is no key: write one in quotes as a keyboard prints it, as \"Ctrl+5\""),
            Wrong::SecondKey => f.write_str("a slider takes one key each way: this one moves nothing"),
            Wrong::NoRange => f.write_str("it is not two numbers, the lowest and the highest"),
            Wrong::NoDrive => f.write_str("a slider drives a `shapekey`, `mesh_scale = true` or a `pull` of pieces"),
        }
    }
}
