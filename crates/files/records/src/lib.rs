// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Read a versioned [`File`] and inspect its export, import, state or profile data.
//! [`File::edit`] returns the updated text. The caller handles file access and locking.
//!
//! ```
//! use stave_records::{File, Kind};
//! let file = File::read(Kind::State, "[chosen]\nHat = 0 # keep\n").unwrap();
//! assert_eq!(file.state().unwrap().chosen["hat"], 0.0);
//! assert_eq!(file.choose("hat", 1.0, None).unwrap(), "[chosen]\nHat = 1 # keep\n");
//! ```

mod draw;
mod export;
mod import;
mod profile;
mod state;

#[cfg(test)]
mod tests;

use file_version::{Unread, Versions};
use stave_doc::{stated_version_in, Conflict, Edits, Fault, Id, Parsed, Shape, Tree};

pub use export::{options, Component, Export, Identity, Mesh, Run};
pub use draw::{draw_range, streams, write_range_fields, write_run_fields, write_stream, Draw, DrawKind, Field, Stream};
pub use import::{Import, Merge, Pick};
pub use profile::{Keeps, Member, MemberList, Preset, Profile, Group, Mix};
pub use state::{ChoiceKeys, State, StateEdit, StateError, Taken};

/// The four records beside a description.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    State,
    Import,
    Profile,
    Export,
}

impl Kind {
    /// The version key and versions read, including the default for an omitted version. This is the one place each
    /// number is stated: a host reads its own from here.
    pub const fn versions(self) -> (&'static str, Versions) {
        match self {
            Self::State => ("version", Versions::new(1, 1).unstated_as(1)),
            Self::Profile => ("version", Versions::new(2, 2).unstated_as(2)),
            Self::Import => ("version", Versions::new(24, 1)),
            Self::Export => ("export", Versions::new(36, 36)),
        }
    }

    /// The first line of a new record. An import also needs its derive number.
    pub fn header(self) -> String {
        let (key, versions) = self.versions();
        format!("{key} = {}\n", versions.version())
    }
}

/// Why a record cannot be read or changed without loss.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Version(Unread),
    Syntax(Fault),
    Field(Id),
    WrongKind,
    ChangedVersion,
    Conflict(Conflict),
    InvalidNumber,
}

impl From<Conflict> for Error {
    fn from(why: Conflict) -> Self {
        Self::Conflict(why)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reader {
    Strict(Kind),
    LegacyState,
}

impl Reader {
    fn kind(self) -> Kind {
        match self {
            Self::Strict(kind) => kind,
            Self::LegacyState => Kind::State,
        }
    }
}

/// A read failure with evidence from the original parse. Byte ranges are half open.
#[derive(Debug, PartialEq, Eq)]
pub struct ReadFailure {
    /// The same reason returned by [`File::read`].
    pub reason: Error,
    /// The offending field or fault, absent for a missing key.
    pub span: Option<stave_doc::Span>,
    /// Name of the required field when it was absent.
    pub missing: Option<&'static str>,
}

impl ReadFailure {
    fn at(reason: Error, tree: &Tree<'_>, required: &'static str) -> Self {
        let span = match &reason {
            Error::Syntax(fault) => Some(fault.span),
            Error::Version(_) => tree.get(tree.root(), required).map(|id| tree.span(id)),
            Error::Field(id) if *id != tree.root() => Some(tree.span(*id)),
            _ => None,
        };
        let missing = (span.is_none() && matches!(reason, Error::Version(_) | Error::Field(_))).then_some(required);
        Self { reason, span, missing }
    }
}

/// A checked record. All node ids in its views refer to this tree.
pub struct File<'a> {
    reader: Reader,
    version: u32,
    parsed: Parsed<'a>,
}

impl<'a> File<'a> {
    /// Read one record. Refuses unsupported versions, broken syntax and missing import derive numbers.
    pub fn read(kind: Kind, source: &'a str) -> Result<Self, Error> {
        Self::from_parsed(kind, Parsed::read(source))
    }

    /// Reuse a parsed record. The same version, syntax and import checks apply as in [`Self::read`].
    ///
    /// ```
    /// use stave_doc::Parsed;
    /// use stave_records::{File, Kind};
    /// let source = Kind::Export.header();
    /// let file = File::from_parsed(Kind::Export, Parsed::read(&source)).unwrap();
    /// assert_eq!(file.version(), Kind::Export.versions().1.version());
    /// ```
    pub fn from_parsed(kind: Kind, parsed: Parsed<'a>) -> Result<Self, Error> {
        Self::checked(Reader::Strict(kind), parsed)
    }

    /// Like [`Self::read`], retaining a source location or the name of an absent field on failure.
    ///
    /// ```
    /// use stave_records::{File, Kind};
    /// let input = Kind::Import.header();
    /// let failure = File::read_located(Kind::Import, &input).err().unwrap();
    /// assert_eq!(failure.missing, Some("derive"));
    /// ```
    pub fn read_located(kind: Kind, source: &'a str) -> Result<Self, ReadFailure> {
        Self::located(Reader::Strict(kind), Parsed::read(source))
    }

    fn checked(reader: Reader, parsed: Parsed<'a>) -> Result<Self, Error> {
        Self::located(reader, parsed).map_err(|failure| failure.reason)
    }

    fn located(reader: Reader, parsed: Parsed<'a>) -> Result<Self, ReadFailure> {
        let kind = reader.kind();
        let tree = parsed.tree();
        let (key, versions) = kind.versions();
        let version = versions.read(key, stated_version_in(&versions, tree, key)).map_err(|why| ReadFailure::at(Error::Version(why), tree, key))?;
        if reader == Reader::LegacyState {
            state::check_legacy(&parsed).map_err(|why| ReadFailure::at(why, tree, key))?;
        } else if let Some(fault) = tree.faults().first() {
            return Err(ReadFailure::at(Error::Syntax(*fault), tree, key));
        }
        let file = Self { reader, version, parsed };
        if kind == Kind::Import {
            file.derive_number().map_err(|why| ReadFailure::at(why, file.tree(), "derive"))?;
        }
        Ok(file)
    }

    /// The version read, including a default where the file allows it.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// Original declarations and source spans. Legacy state trees retain tolerated syntax
    /// faults and omit entries under opaque wildcard headers.
    pub fn tree(&self) -> &Tree<'a> {
        self.parsed.tree()
    }

    /// Apply one batch against this tree. Refuses conflicts, invalid output and changes of version.
    pub fn edit(&self, change: impl FnOnce(&mut Edits<'_, 'a>)) -> Result<String, Error> {
        let mut edits = self.parsed.edits();
        change(&mut edits);
        if edits.is_empty() && edits.failure().is_none() {
            return Ok(self.tree().source().to_owned());
        }
        let (text, version) = edits.try_apply_with(|parsed| File::checked(self.reader, parsed).map(|file| file.version))?;
        if self.version != version {
            return Err(Error::ChangedVersion);
        }
        Ok(text)
    }

    fn require(&self, kind: Kind) -> Result<&Tree<'a>, Error> {
        if self.reader.kind() == kind { Ok(self.tree()) } else { Err(Error::WrongKind) }
    }
}

fn text(tree: &Tree<'_>, at: Id, key: &str) -> Option<String> {
    tree.string(tree.get(at, key)?).map(|s| s.into_owned())
}

fn number(tree: &Tree<'_>, at: Id, key: &str) -> Option<u32> {
    tree.integer(tree.get(at, key)?).and_then(|n| n.try_into().ok())
}

fn rows<'t>(t: &'t Tree<'_>, at: Id, key: &str) -> impl Iterator<Item = Id> + 't {
    t.get(at, key).into_iter().flat_map(|id| t.children(id))
}

fn array(t: &Tree<'_>, id: Id) -> Option<Id> {
    (t.shape(id) == Shape::Array).then_some(id)
}

fn pair(t: &Tree<'_>, id: Id) -> Option<[u32; 2]> {
    if t.shape(id) != Shape::Array || t.len(id) != 2 {
        return None;
    }
    let mut items = t.children(id);
    let mut next = || u32::try_from(t.integer(items.next()?)?).ok();
    Some([next()?, next()?])
}
