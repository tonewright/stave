// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The codec of every table kept beside mods or shipped with a host: a [`Table`] declared once in its
//! subject's crate, its text read through the dialect's tree into typed rows by [`Fields`], every key read or a fault,
//! and a [`Written`] one spelled back by [`Spell`]; the keys tables share; one error rule by [`Source`]; and a [`Cache`]
//! by revision. It opens and writes no file.

mod cache;
mod cell;
mod digest;
mod edit;
mod fault;
mod keys;
mod refers;
mod spell;
mod table;
mod text;
mod texture_key;

#[cfg(test)]
mod tests;

pub use cache::{Cache, Held, Revision};
pub use edit::{edited, opening};
pub use fault::{Fault, Judged, Read, Source};
pub use cell::Cell;
pub use keys::{AssetPath, Build, Builds, DHash, Float, Layout, NameKey, TailName, TextureName, Tier};
pub use refers::refers;
pub use spell::{numbered, Cells, Inline, Numbered, Spell, Spelled};
pub use table::{read, seed, spelled, written_seed, Declared, Table, Written};
pub use text::{Fields, Node, Text};
pub use texture_key::register;
