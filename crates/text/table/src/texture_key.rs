// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! How a table spells the register a texture is bound at, `t` and its number; a role's word is spelled
//! as texture-words says.

/// The register `spelled` names, `t` and its number.
pub fn register(spelled: &str) -> Option<u32> {
    crate::numbered('t', spelled)
}
