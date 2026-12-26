// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

/// A single plausible correction from the names allowed here. Ambiguous spellings have no suggestion.
pub fn correction<'a>(said: &str, names: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let mut found = None;
    for name in names {
        if said == name {
            return None;
        }
        if name.len().abs_diff(said.len()) <= 1 && name.len() <= 64 && texture_words::one_slip(said, name) {
            if found.is_some_and(|first| first != name) {
                return None;
            }
            found = Some(name);
        }
    }
    found
}

/// The kind of a switch, in the order of the reader's variants.
pub const KINDS: &[&str] = &["cycle", "toggle", "menu", "detected"];

/// What a switch decides outside its conditions and sheets.
pub const DOES: &[&str] = &["drives", "hides"];

/// The keys of one variable an option steps beside its own.
pub const RIDER: &[&str] = &["variable", "values", "default"];

/// The sides a pull can name.
pub const SIDES: &[&str] = &["left", "right"];

/// The end of a piece a pull can start at.
pub const ENDS: &[&str] = &["end"];
