// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

/// The word a condition names the figure by, which no switch of a mod may take.
pub const FIGURE: &str = "Figure";

/// The variable [`FIGURE`] reads: one no mod can declare.
pub const VARIABLE: &str = "@figure";

/// What [`VARIABLE`] is in a body no figure is told for yet, which holds what every figure does, and in a character's
/// usual look; the table's figures are 1 on.
pub const UNTOLD: i32 = 0;

/// Where a form's values start: a form is this plus its id, below 2^24, so no figure of a table and never [`UNTOLD`].
pub const FORM_BASE: i32 = 1 << 24;

/// What a record spells the usual look by, where no table tells [`FIGURE`].
pub const USUAL: &str = "Usual";

/// What a value of `Figure` is, one variable holding three kinds: no other code compares a value with [`FORM_BASE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// [`UNTOLD`]: no figure told, or the character's usual look.
    Usual,
    /// A figure of the object's table, by its number from 1.
    Figure(u32),
    /// A form the game ships, by its id.
    Form(u32),
}

impl Look {
    /// What `value` of `Figure` is.
    pub fn of(value: i32) -> Self {
        match value {
            ..=UNTOLD => Look::Usual,
            1..FORM_BASE => Look::Figure(value as u32),
            _ => Look::Form((value - FORM_BASE) as u32),
        }
    }

    /// The value `Figure` reads it by.
    pub fn value(self) -> i32 {
        match self {
            Look::Usual => UNTOLD,
            Look::Figure(number) => number as i32,
            Look::Form(id) => FORM_BASE + (id & 0x00ff_ffff) as i32,
        }
    }
}

/// The name a record spells a form by: `Form` and its id in six hex digits, read as that form wherever no table tells
/// `Figure`.
pub fn form_name(id: u32) -> String {
    format!("Form{:06x}", id & 0x00ff_ffff)
}

/// Whether `variable` is the one `Figure` reads.
pub fn is_figure(variable: &str) -> bool {
    variable.eq_ignore_ascii_case(VARIABLE)
}

/// Whether `key` is the word `Figure`, whatever its case: what a switch may not be called.
pub fn is_reserved(key: &str) -> bool {
    key.eq_ignore_ascii_case(FIGURE)
}

pub(crate) fn tableless(said: &str) -> Option<i32> {
    if said.eq_ignore_ascii_case(USUAL) {
        return Some(UNTOLD);
    }
    let hex = said.get(..4).filter(|head| head.eq_ignore_ascii_case("form")).and(said.get(4..))?;
    let id = u32::from_str_radix(hex, 16).ok().filter(|id| !hex.starts_with('+') && *id <= 0x00ff_ffff)?;
    Some(Look::Form(id).value())
}

pub(crate) fn spelled(value: i32) -> Option<String> {
    match Look::of(value) {
        Look::Usual => Some(USUAL.to_string()),
        Look::Form(id) => Some(form_name(id)),
        Look::Figure(_) => None,
    }
}
