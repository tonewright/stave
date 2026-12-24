// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use crate::{Judged, Source, Table};

/// Which text of a table a parse read: a data release's revision, or the bytes' digest where it has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Revision {
    Number(u64),
    Bytes(blake3_digest::Sum),
}

impl Revision {
    /// The revision of `text`, by its bytes.
    pub fn of(text: &str) -> Revision {
        Revision::Bytes(blake3_digest::of(text.as_bytes()))
    }
}

/// A table parsed once, as the error rule judged it, and the digest of what it means, which a memo keyed by the
/// table takes.
#[derive(Debug)]
pub struct Held<T> {
    table: T,
    digest: Option<blake3_digest::Sum>,
    judged: Judged<()>,
}

impl<T> Held<T> {
    /// What it holds: nothing where the rule leaves it unread.
    pub fn table(&self) -> &T {
        &self.table
    }

    /// The digest of what its text states, for a table [`Table::DIGESTED`].
    pub fn digest(&self) -> Option<blake3_digest::Sum> {
        self.digest
    }

    /// How the rule judged it: `Use` with the faults said, passed over or a newer build's.
    pub fn judged(&self) -> &Judged<()> {
        &self.judged
    }
}

impl<T> std::ops::Deref for Held<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.table
    }
}

type Slot<T> = Arc<OnceLock<Arc<Held<T>>>>;

struct Entry<T> {
    game: String,
    revision: Option<Revision>,
    seed: Option<&'static str>,
    slot: Slot<T>,
}

/// Each table parsed once a revision, per game: a new revision replaces the one held, so
/// no revision outlives the passes holding its `Arc`. One table's parse waits on no other's.
pub struct Cache<T> {
    held: Mutex<Vec<Entry<T>>>,
}

impl<T: Table> Cache<T> {
    pub const fn new() -> Cache<T> {
        Cache { held: Mutex::new(Vec::new()) }
    }

    /// `game`'s table `text` at `revision`, read from `source`, parsed where it is not held.
    pub fn get(&self, game: Option<&str>, text: &str, revision: Revision, source: Source) -> Arc<Held<T>> {
        self.slot(game, Some(revision), None).get_or_init(|| Arc::new(parse(game, text, source))).clone()
    }

    /// A seed compiled in, whose bytes never change in a process: known again by its own text, its bytes digested only
    /// where another text of its game is held.
    pub fn seed(&self, game: Option<&str>, text: &'static str) -> Arc<Held<T>> {
        let (held, other) = {
            let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
            let key = game.unwrap_or("");
            let entry = held.iter().find(|e| e.game == key);
            (entry.filter(|e| e.seed.is_some_and(|s| std::ptr::eq(s, text))).map(|e| Arc::clone(&e.slot)), entry.is_some())
        };
        let slot = held.unwrap_or_else(|| self.slot(game, other.then(|| Revision::of(text)), Some(text)));
        slot.get_or_init(|| Arc::new(parse(game, text, Source::Seed))).clone()
    }

    /// Lets go of every table held: one asked for again is parsed again, and a caller's `Arc` stays its own.
    pub fn let_go(&self) {
        let held = std::mem::take(&mut *self.held.lock().unwrap_or_else(PoisonError::into_inner));
        drop(held);
    }

    fn slot(&self, game: Option<&str>, revision: Option<Revision>, seed: Option<&'static str>) -> Slot<T> {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let key = game.unwrap_or("");
        let at = held.iter().position(|e| e.game == key);
        if let Some(e) = at.map(|at| &mut held[at]).filter(|e| revision.is_some() && e.revision == revision) {
            e.seed = e.seed.or(seed);
            return Arc::clone(&e.slot);
        }
        let entry = Entry { game: key.to_string(), revision, seed, slot: Slot::default() };
        let slot = Arc::clone(&entry.slot);
        match at {
            Some(at) => held[at] = entry,
            None => held.push(entry),
        }
        slot
    }
}

impl<T: Table> Default for Cache<T> {
    fn default() -> Self {
        Cache::new()
    }
}

fn parse<T: Table>(game: Option<&str>, text: &str, source: Source) -> Held<T> {
    let (read, digest) = crate::table::read_and_digest::<T>(text, game, T::DIGESTED);
    match read.judged(source) {
        Judged::Use { value, said } => Held { table: value, digest, judged: Judged::Use { value: (), said } },
        Judged::PassedOver(said) => Held { table: T::default(), digest, judged: Judged::PassedOver(said) },
        Judged::Newer(said) => Held { table: T::default(), digest, judged: Judged::Newer(said) },
    }
}
