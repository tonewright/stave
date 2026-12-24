// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the version a file states says to the build reading it: its own, an older one it steps
//! from, one older than it reads, a newer build's, or none. The one rule every reader of a versioned file
//! judges by, however it read the number; a reader of the dialect reaches it through `stave-doc`.

#[cfg(test)]
mod tests;

/// The versions a file's reader takes, declared once beside it as a constant, so a declaration that breaks the rule's
/// order fails to compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Versions {
    version: u32,
    oldest: u32,
    unstated: Option<u32>,
}

/// What a file's stated version says to its reader. Only [`Standing::Newer`] keeps a file from being written over;
/// what each other unreadable standing does to a write is its reader's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// This build's own.
    Current,
    /// An older one it reads, its reader stepping from it.
    Stepped(u32),
    /// One older than any it reads.
    Behind(u32),
    /// One a newer build wrote.
    Newer(u32),
    /// None, where a file stating none is unreadable.
    Unstated,
    /// A value that is no version.
    Garbled,
}

impl Versions {
    /// A reader of `version`, stepping from as far back as `oldest`; a file stating none is unreadable.
    pub const fn new(version: u32, oldest: u32) -> Versions {
        assert!(oldest <= version, "a reader's oldest version is above its own");
        Versions { version, oldest, unstated: None }
    }

    /// The same reader, a file stating no version read as `version`.
    pub const fn unstated_as(self, version: u32) -> Versions {
        assert!(self.oldest <= version && version <= self.version, "a file stating none reads as a version its reader does not take");
        Versions { unstated: Some(version), ..self }
    }

    /// The version this build reads and writes.
    pub const fn version(&self) -> u32 {
        self.version
    }

    /// The version a file standing so states, where this reader reads it: its own, or one it steps from.
    pub fn read_at(&self, standing: Standing) -> Option<u32> {
        match standing {
            Standing::Current => Some(self.version),
            Standing::Stepped(v) => Some(v),
            _ => None,
        }
    }

    /// What a version `said`, however its reader read it, says to this reader.
    pub fn judge(&self, said: Option<u32>) -> Standing {
        match said.or(self.unstated) {
            Some(v) if v == self.version => Standing::Current,
            Some(v) if v > self.version => Standing::Newer(v),
            Some(v) if v >= self.oldest => Standing::Stepped(v),
            Some(v) => Standing::Behind(v),
            None => Standing::Unstated,
        }
    }

    /// The version a file whose `key` stands so is read as, its reader stepping from an older one; else why it is not.
    pub fn read(&self, key: &'static str, standing: Standing) -> Result<u32, Unread> {
        match standing {
            Standing::Current => Ok(self.version),
            Standing::Stepped(v) => Ok(v),
            _ => Err(Unread { key, standing, versions: *self }),
        }
    }
}

/// Why a file is not read: its key's standing to the reader that judged it. Shown, it is the one wording of the
/// standing, to follow the file's name in a log or a refusal, never on a screen: `states format 27, which a newer
/// build wrote; this build reads format 26`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unread {
    key: &'static str,
    standing: Standing,
    versions: Versions,
}

impl Unread {
    /// What the key's version says to its reader, for a screen to word in its own copy.
    pub fn standing(&self) -> Standing {
        self.standing
    }
}

impl std::fmt::Display for Unread {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (key, versions) = (self.key, self.versions);
        match self.standing {
            Standing::Behind(v) => write!(f, "states {key} {v}, older than this build reads")?,
            Standing::Newer(v) => write!(f, "states {key} {v}, which a newer build wrote")?,
            Standing::Unstated => write!(f, "states no {key}")?,
            Standing::Current | Standing::Stepped(_) | Standing::Garbled => write!(f, "states a {key} that is no number")?,
        }
        match versions.oldest < versions.version {
            true => write!(f, "; this build reads {key} {} to {}", versions.oldest, versions.version),
            false => write!(f, "; this build reads {key} {}", versions.version),
        }
    }
}

impl Standing {
    /// Whether a file standing so is read: this build's version or an older one it steps from.
    pub fn reads(self) -> bool {
        matches!(self, Standing::Current | Standing::Stepped(_))
    }

    /// Whether a file standing so is never written over: one a newer build wrote, which knows more than this build.
    pub fn kept(self) -> bool {
        matches!(self, Standing::Newer(_))
    }
}
