// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use file_version::Versions;

use crate::{Fault, Read, Spell, Text};

/// What a table is, as its declaration states it.
#[derive(Debug, Clone, Copy)]
pub struct Declared {
    /// Its file name, `objects.toml`.
    pub file: &'static str,
    /// The versions its reader takes, the oldest through the table's own steps; a table states one always.
    pub versions: Versions,
    /// Whether it is a game's and states `game`.
    pub game: bool,
}

/// A table, declared once in its subject's crate: its file and versions, and how its rows
/// read from its text.
pub trait Table: Sized + Default {
    const DECLARED: Declared;

    /// Whether a memo is keyed by its digest, which its cache then computes at the parse.
    const DIGESTED: bool = false;

    /// The key it states its version under: `version`, but where its own rows hold that key (a mod's notes state
    /// `format`).
    const VERSION_KEY: &'static str = "version";

    /// What `text` states, read through its fields; a step from an older version reads by `text.version()`.
    fn read(text: &Text<'_>) -> Self;
}

/// A table the machine writes whole, spelled in one spelling: its header comment, then its rows in key order.
pub trait Written: Table {
    /// Its header comment, each line without its `# `.
    const HEAD: &'static str;

    /// Its rows, in key order, after `version` and `game`.
    fn spell(&self, spell: &mut Spell);
}

/// The table `T` that `text` states, of `game` where it is a game's: no row read where its version is not one `T`
/// reads.
pub fn read<T: Table>(text: &str, game: Option<&str>) -> Read<T> {
    read_and_digest::<T>(text, game, false).0
}

pub(crate) fn read_and_digest<T: Table>(text: &str, game: Option<&str>, digest: bool) -> (Read<T>, Option<blake3_digest::Sum>) {
    let opened = Text::opened(text, &T::DECLARED, T::VERSION_KEY, game);
    let value = match opened.reads() {
        true => T::read(&opened),
        false => T::default(),
    };
    let digest = digest.then(|| opened.digest());
    (opened.finish(value), digest)
}

/// `table` spelled whole, of `game` where it is a game's.
pub fn spelled<T: Written>(table: &T, game: Option<&str>) -> String {
    sized(table, game, 0)
}

fn sized<T: Written>(table: &T, game: Option<&str>, size: usize) -> String {
    let mut spell = Spell::new(&T::DECLARED, T::VERSION_KEY, T::HEAD, game, size);
    table.spell(&mut spell);
    spell.finish()
}

/// A seed of `T`, for its crate's test: it reads with no fault and every key read.
pub fn seed<T: Table>(text: &str, game: Option<&str>) -> Result<T, Vec<Fault>> {
    let read = read::<T>(text, game);
    match read.faults.is_empty() {
        true => Ok(read.value),
        false => Err(read.faults),
    }
}

/// [`seed`] of a written table, which is also byte-equal to its spelling: the first line it differs at is a fault.
pub fn written_seed<T: Written>(text: &str, game: Option<&str>) -> Result<T, Vec<Fault>> {
    let table = seed::<T>(text, game)?;
    let spelled = sized(&table, game, text.len());
    match spelled == text {
        true => Ok(table),
        false => {
            let line = text.lines().zip(spelled.lines()).position(|(a, b)| a != b).unwrap_or_else(|| text.lines().count().min(spelled.lines().count()));
            let want = spelled.lines().nth(line).unwrap_or("the end of the file");
            Err(vec![Fault::at(line as u32 + 1, format!("is not as the table spells it: `{want}`"))])
        }
    }
}
