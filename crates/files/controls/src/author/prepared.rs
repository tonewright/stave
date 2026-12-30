// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::{Arc, OnceLock};

use stave_doc::{stated_version_in, Edits, Parsed, Tree};
use stave_records::{Error, Export, File, Kind};

use super::{Author, Refusal};
use crate::Given;
use crate::given::Identities;

/// An immutable export shared across editor views. Prepare another when any source byte changes.
///
/// ```
/// use stave_controls::{Author, Given, PreparedExport};
/// use stave_intent::Intent;
/// use stave_records::Kind;
/// let source = Kind::Export.header() + "[mesh.body]\n";
/// let export = PreparedExport::read(&source);
/// let given = Given::default();
/// let it = Intent::read("[mesh.body]\nscale=1\n");
/// let view = Author::with_export(&it, &given, &export);
/// let next = Intent::read("[mesh.body]\nscale=2\n");
/// let updated = view.into_recheck_with_export(&next, &given, &export);
/// assert!(updated.findings().is_empty());
/// ```
#[derive(Clone)]
pub struct PreparedExport<'a>(Arc<Snapshot<'a>>);

struct Snapshot<'a> {
    parsed: Parsed<'a>,
    identities: Identities,
    header: Header,
    records: OnceLock<Export>,
    worn: OnceLock<Option<BTreeSet<Cow<'a, str>>>>,
}

#[derive(PartialEq)]
enum Header { Invalid, Fragment, Versioned }

fn header(tree: &Tree<'_>) -> Header {
    let (key, versions) = Kind::Export.versions();
    if !tree.faults().is_empty() {
        Header::Invalid
    } else if versions.read_at(stated_version_in(&versions, tree, key)).is_some() {
        Header::Versioned
    } else if tree.get(tree.root(), key).is_none() {
        Header::Fragment
    } else {
        Header::Invalid
    }
}

impl<'a> PreparedExport<'a> {
    /// Parse once. Fragments can supply identities. Syntax faults or an unsupported version prevent edits.
    pub fn read(text: &'a str) -> Self {
        Self::from_parsed(Parsed::read(text))
    }

    /// Take an existing parse, including a fragment. Syntax or version faults suppress identities and edits.
    pub fn from_parsed(parsed: Parsed<'a>) -> Self {
        let header = header(parsed.tree());
        Self::new(parsed, header)
    }

    /// Take an already checked export without reparsing it. Refuses other file kinds.
    pub fn from_file(file: File<'a>) -> Result<Self, Error> {
        Ok(Self::new(file.into_parsed_export()?, Header::Versioned))
    }

    fn new(parsed: Parsed<'a>, header: Header) -> Self {
        let identities = if header == Header::Invalid { None } else { Given::identities(parsed.tree()) };
        Self(Arc::new(Snapshot { parsed, identities, header, records: OnceLock::new(), worn: OnceLock::new() }))
    }

    /// The original tree, including faults and fields absent from typed records.
    pub fn tree(&self) -> &Tree<'a> {
        self.0.parsed.tree()
    }

    /// Whether the syntax and header are valid. Check [`Export::unread`] separately for incomplete records.
    pub fn is_versioned(&self) -> bool {
        self.0.header == Header::Versioned
    }

    /// Project once on demand, even for fragments. Only a valid, complete export can prove absence.
    pub fn records(&self) -> &Export {
        self.0.records.get_or_init(|| Export::from_tree(self.tree()))
    }

    pub(super) fn edits(&self) -> Result<Edits<'_, 'a>, Refusal> {
        if self.0.header == Header::Invalid {
            return Err(Refusal::InvalidExport);
        }
        Ok(self.0.parsed.edits())
    }

    pub(super) fn worn(&self) -> Option<&BTreeSet<Cow<'a, str>>> {
        if !self.is_versioned() || !self.records().unread.is_empty() {
            return None;
        }
        self.0.worn.get_or_init(|| {
            let tree = self.tree();
            let mut names = BTreeSet::new();
            for mesh in &self.records().meshes {
                for id in mesh.checked_worn(tree).ok()? {
                    names.insert(tree.string(id)?);
                }
            }
            Some(names)
        }).as_ref()
    }

    /// Share this export's identities with a controls reader. Absent or non-table options
    /// fall back to caller facts. Replaces any previous prepared export.
    pub fn given(&self, facts: &Given) -> Given {
        facts.with_export(self.0.identities.clone())
    }
}

impl Author<'_, '_> {
    pub(super) fn changed_export(&self, edits: Edits<'_, '_>) -> Result<(String, Given), Refusal> {
        edits.try_apply_with(|parsed| {
            if header(parsed.tree()) == Header::Invalid {
                return Err(Refusal::InvalidExport);
            }
            Ok(self.given.with_export(Given::identities(parsed.tree())))
        })
    }
}

#[test]
fn prepared_facts_share_one_projection_and_never_reuse_an_old_export() {
    use crate::Identity;
    let host = Identity { variable: Some("fallback".into()), values: Vec::new() };
    let base = Given::default().identified("hat", host.clone());
    let versioned = stave_records::Kind::Export.header() + "[option.hat.values]\na=1\nb=0x10\nbad='x'";
    for text in ["[option.Hat]\nvalues={a=1,b=0x10,bad='x'}", &versioned] {
        let parsed = Parsed::read(text);
        let id = parsed.tree().get(parsed.tree().root(), "option").unwrap();
        let prepared = PreparedExport::from_parsed(parsed);
        assert_eq!(prepared.tree().key(id), "option");
        let facts = prepared.given(&base);
        let identity = facts.identity("HAT").unwrap();
        assert_eq!(identity.values, [("a".to_owned(), 1), ("b".to_owned(), 16)]);
        assert!(std::ptr::eq(identity, prepared.given(&base).identity("hat").unwrap()));
        assert!(prepared.0.records.get().is_none());
        let empty = PreparedExport::read("[option.hat]\nvariable=5\nvalues={bad='x'}");
        assert_eq!(empty.given(&base).identity("hat"), Some(&Identity::default()));
        for next in ["", "export=999\n[option.hat]", "[option.hat]\nx=["] {
            assert_eq!(PreparedExport::read(next).given(&facts).identity("hat"), Some(&host));
        }
    }
}

#[test]
fn checking_editorial_references_alone_never_walks_material_uses() {
    let text = stave_records::Kind::Export.header() + "[mesh.a.component.0]\nruns=[{material='blue'}]";
    let source = PreparedExport::read(&text);
    let empty = stave_intent::Intent::read("[option.hat]\n");
    assert!(Author::with_export(&empty, &Given::default(), &source).audit().is_empty());
    assert!(source.0.records.get().is_none());
    let it = stave_intent::Intent::read("[material.blue]\n[material.red]\n");
    let view = Author::with_export(&it, &Given::default(), &source);
    assert!(view.editorial().is_empty());
    assert!(source.0.records.get().is_none());
    assert_eq!(view.audit().len(), 1);
    assert!(source.0.worn.get().is_some());
}
