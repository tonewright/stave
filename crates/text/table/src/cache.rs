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
    game: Option<String>,
    source: Source,
    revision: Option<Revision>,
    seed: Option<&'static str>,
    slot: Slot<T>,
}

impl<T> Entry<T> {
    fn matches(&self, source: Source, revision: Option<&Revision>, seed: Option<&str>) -> bool {
        let same_seed = self.seed.zip(seed).is_some_and(|(a, b)| std::ptr::eq(a, b));
        self.source == source && (same_seed || revision.is_some() && self.revision.as_ref() == revision)
    }
}

/// One current table per game. Changing the revision or source replaces the slot.
/// Callers can keep a previous result while its replacement is read.
pub struct Cache<T> {
    held: Mutex<Vec<Entry<T>>>,
}

impl<T: Table> Cache<T> {
    pub const fn new() -> Cache<T> {
        Cache { held: Mutex::new(Vec::new()) }
    }

    /// `game`'s table `text` at `revision`, read from `source`, parsed where it is not held.
    pub fn get(&self, game: Option<&str>, text: &str, revision: Revision, source: Source) -> Arc<Held<T>> {
        self.slot(game, source, Some(revision), None).get_or_init(|| Arc::new(Held::read(game, text, source))).clone()
    }

    /// A seed compiled in, whose bytes never change in a process: known again by its own text, its bytes digested only
    /// where another text of its game is held.
    pub fn seed(&self, game: Option<&str>, text: &'static str) -> Arc<Held<T>> {
        let (held, other) = {
            let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
            let entry = held.iter().find(|e| e.game.as_deref() == game);
            let hit = entry.filter(|e| e.matches(Source::Seed, None, Some(text)));
            (hit.map(|e| Arc::clone(&e.slot)), entry.is_some())
        };
        let slot = held.unwrap_or_else(|| self.slot(game, Source::Seed, other.then(|| Revision::of(text)), Some(text)));
        slot.get_or_init(|| Arc::new(Held::read(game, text, Source::Seed))).clone()
    }

    /// Lets go of every table held: one asked for again is parsed again, and a caller's `Arc` stays its own.
    pub fn let_go(&self) {
        let held = std::mem::take(&mut *self.held.lock().unwrap_or_else(PoisonError::into_inner));
        drop(held);
    }

    fn slot(&self, game: Option<&str>, source: Source, revision: Option<Revision>, seed: Option<&'static str>) -> Slot<T> {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let at = held.iter().position(|e| e.game.as_deref() == game);
        if let Some(e) = at.map(|at| &mut held[at]).filter(|e| e.matches(source, revision.as_ref(), seed)) {
            e.seed = e.seed.or(seed);
            return Arc::clone(&e.slot);
        }
        let entry = Entry { game: game.map(str::to_owned), source, revision, seed, slot: Slot::default() };
        let slot = Arc::clone(&entry.slot);
        match at {
            Some(at) => {
                let retired = std::mem::replace(&mut held[at], entry);
                drop(held);
                drop(retired);
            }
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

impl<T: Table> Held<T> {
    /// Read and judge one table without caching it. Includes its digest when requested by the table.
    ///
    /// ```
    /// use stave_table::{Held, Source, Table};
    /// fn load<T: Table>(game: &str, text: &str) -> Held<T> {
    ///     Held::read(Some(game), text, Source::Staged)
    /// }
    /// ```
    pub fn read(game: Option<&str>, text: &str, source: Source) -> Self {
        let (read, digest) = crate::table::read_and_digest::<T>(text, game, T::DIGESTED);
        match read.judged(source) {
            Judged::Use { value, said } => Held { table: value, digest, judged: Judged::Use { value: (), said } },
            Judged::PassedOver(said) => Held { table: T::default(), digest, judged: Judged::PassedOver(said) },
            Judged::Newer(said) => Held { table: T::default(), digest, judged: Judged::Newer(said) },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Probe;
    static CACHE: Cache<Probe> = Cache::new();
    impl Table for Probe {
        const DECLARED: crate::Declared = crate::Declared {
            file: "test.toml", versions: file_version::Versions::new(1, 1), game: false,
        };
        fn read(_: &crate::Text<'_>) -> Self { Probe }
    }
    impl Drop for Probe {
        fn drop(&mut self) {
            assert!(CACHE.held.try_lock().is_ok());
        }
    }

    #[test]
    fn replacing_a_slot_releases_the_cache_before_dropping_the_table() {
        for source in [Source::Written, Source::Staged] {
            drop(CACHE.get(None, "version=1\n", Revision::Number(1), source));
        }
        CACHE.let_go();
    }

    #[test]
    fn cold_seed_lookups_that_both_missed_share_the_installed_slot() {
        let cache = Cache::<Probe>::new();
        let cold = || cache.slot(None, Source::Seed, None, Some("version=1\n"));
        assert!(Arc::ptr_eq(&cold(), &cold()));
    }
}
