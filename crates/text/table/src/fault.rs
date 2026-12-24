// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

use file_version::Standing;

/// Something a table states that its reader refuses, at the line it states it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    /// Counted from 1.
    pub line: u32,
    pub what: String,
}

impl Fault {
    pub fn at(line: u32, what: impl Into<String>) -> Fault {
        Fault { line, what: what.into() }
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.what)
    }
}

/// Where a table's text came from, which decides what a fault in it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Compiled in: a test reads every seed with no fault, so a fault here is a build's broken table.
    Seed,
    /// A data release staged on the machine: a fault passes the whole set over for the seeds.
    Staged,
    /// A file the machine wrote, the facts: a faulty row is left out, and the next write spells the file whole.
    Written,
}

/// A table as its reader read it: what it holds, the version it stated and every fault, the rows they were in left out.
#[derive(Debug, Clone)]
pub struct Read<T> {
    pub value: T,
    /// The table's file, as its declaration names it.
    pub file: &'static str,
    /// What the version said to the reader; whether the table was read is its faults, as one of another game is not.
    pub stated: Standing,
    pub faults: Vec<Fault>,
}

/// What a caller does with a [`Read`] by its source, each with the one line to log.
#[derive(Debug, Clone, PartialEq)]
pub enum Judged<T> {
    /// Use it; `said` is the faults left out of it, where any were.
    Use { value: T, said: Option<String> },
    /// A staged table with a fault: take the seeds instead.
    PassedOver(String),
    /// A newer build's: neither read nor written.
    Newer(String),
}

impl<T> Read<T> {
    /// The same read, its value made `f` of it.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Read<U> {
        Read { value: f(self.value), file: self.file, stated: self.stated, faults: self.faults }
    }

    /// A table kept by hand, refused whole for any fault, at its line, a version it does not read among them.
    pub fn whole(self) -> Result<T, String> {
        match self.faults.is_empty() {
            true => Ok(self.value),
            false => Err(format!("{}: {}", self.file, self.faults.iter().map(Fault::to_string).collect::<Vec<_>>().join("; "))),
        }
    }

    /// What a caller does with the table read from `source`: a newer build's is neither read nor written.
    pub fn judged(self, source: Source) -> Judged<T> {
        let file = self.file;
        let said = (!self.faults.is_empty()).then(|| format!("{file}: {}", self.faults.iter().map(Fault::to_string).collect::<Vec<_>>().join("; ")));
        if let Standing::Newer(_) = self.stated {
            let then = if source == Source::Staged { "passed over for the seeds" } else { "left as it is" };
            return Judged::Newer(format!("{}; it is {then}", said.unwrap_or_default()));
        }
        match (source, said) {
            (Source::Staged, Some(said)) => Judged::PassedOver(said),
            (_, said) => Judged::Use { value: self.value, said },
        }
    }
}
