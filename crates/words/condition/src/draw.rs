// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! `Draw has <name>`, a condition's test of the game's draw a pass or a layer runs at: one variable a name, which holds
//! where the draw binds a texture of that name. [`read`](crate::read) takes one anywhere: whoever holds a condition no draw
//! answers refuses it by [`tests_draw`], and one that runs at a draw takes it by [`parted`].

use tacet::{Compare, Condition};

const PREFIX: &str = "@draw ";

/// The word a condition names the game's draw by.
pub const DRAW: &str = "Draw";

/// The word after [`DRAW`] that names what the draw binds.
pub const HAS: &str = "has";

/// The variable a test of `name` reads: one no mod can declare, as it starts with `@`.
pub fn variable(name: &str) -> String {
    format!("{PREFIX}{name}")
}

/// The name a variable a test reads names, where it is one.
pub fn named(variable: &str) -> Option<&str> {
    variable.strip_prefix(PREFIX)
}

/// Where the draw binds a texture of `name`.
pub fn has(name: &str) -> Condition {
    Condition::term(variable(name), Compare::Eq, 1)
}

/// Whether `c` tests the game's draw anywhere.
pub fn tests_draw(c: &Condition) -> bool {
    c.variables().iter().any(|v| named(v).is_some())
}

/// `c` parted into what it says of the mod's switches and figure, and the names the draw must bind besides, in name
/// order; `None` where it tests the draw other than as names `and`ed with the rest.
pub fn parted(c: &Condition) -> Option<(Condition, Vec<String>)> {
    let names: Vec<String> = c.variables().into_iter().filter_map(named).map(str::to_string).collect();
    if names.is_empty() {
        return Some((c.clone(), names));
    }
    let rest = Condition::of(&names.iter().fold(c.meaning().clone(), |m, name| m.fixed(&variable(name), 1)));
    let rebuilt = names.iter().fold(rest.clone(), |all, name| all.and(&has(name)));
    (*rebuilt.meaning() == *c.meaning()).then_some((rest, names))
}

#[cfg(test)]
mod tests;
