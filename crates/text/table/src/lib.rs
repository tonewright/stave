// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Read and write typed TOML tables.
//! Implement [`Table`] to decode rows with [`Fields`] and [`Written`] to serialize them with [`Spell`].
//! [`Source`] sets error handling policy. [`Cache`] reuses results by source, revision and optional game.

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
