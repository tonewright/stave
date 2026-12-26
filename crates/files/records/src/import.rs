// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::Id;

use crate::{number, pair, rows, text, Error, File, Kind};

/// Import provenance, with the original nodes for digests, evidence and work still waiting.
#[derive(Debug)]
pub struct Import {
    pub derive: u32,
    pub grouping: u32,
    pub from: Option<Id>,
    pub seen: Option<Id>,
    pub again: Option<Id>,
    pub wrote: Option<Id>,
    pub stated: Option<Id>,
    pub base: Option<Id>,
    pub laid: Option<Id>,
    pub filed: Option<Id>,
    pub parted: bool,
    pub facts: Option<Id>,
    pub passes: Option<Id>,
    pub words: Option<Id>,
    pub held: Option<Id>,
    pub held_cause: Option<Id>,
    pub held_derive: Option<Id>,
    pub held_from: Option<Id>,
    pub held_seen: Option<Id>,
    pub unmade: Option<Id>,
    pub unmade_cause: Option<Id>,
    pub unmade_derive: Option<Id>,
    pub unmade_wrote: Option<Id>,
    pub masks: Option<Id>,
    pub masks_kept: Option<Id>,
    pub missing: Option<Id>,
    pub dumped: Option<Id>,
    pub lengthless: Option<Id>,
    pub removals: Option<Id>,
    pub removals_unplaced: Option<u32>,
    pub shader_skips: Option<u32>,
    pub unplaced: Option<Id>,
    pub hashes: Option<Id>,
    pub picks: Vec<Pick>,
    pub library: Option<Id>,
    pub shipped: Option<Id>,
    pub renders: Option<Id>,
    pub pictured: Vec<Id>,
    pub composed: Option<Id>,
    pub conflicts: Vec<Merge>,
    pub unread: Vec<Id>,
}

/// A texture placement. Its evidence and rule live on the same row.
#[derive(Debug)]
pub struct Pick {
    pub table: Id,
    pub mesh: String,
    pub replaces: [u32; 2],
    pub when: Option<String>,
    pub place: String,
    pub file: Option<String>,
    pub by: Option<String>,
    pub sure: Option<u32>,
    pub rule: Option<String>,
}

/// The three spellings of a statement in a merge, with its address and kind.
#[derive(Debug)]
pub struct Merge {
    pub table: Id,
    pub at: String,
    pub kind: String,
    pub base: Option<String>,
    pub ours: String,
    pub theirs: String,
}

impl File<'_> {
    pub(crate) fn derive_number(&self) -> Result<u32, Error> {
        let t = self.tree();
        number(t, t.root(), "derive").ok_or_else(|| Error::Field(t.get(t.root(), "derive").unwrap_or(t.root())))
    }

    /// Read an import as stated, without migrating older evidence. Refuses other kinds and lists incomplete rows.
    pub fn import(&self) -> Result<Import, Error> {
        let t = self.require(Kind::Import)?;
        let root = t.root();
        let get = |key| t.get(root, key);
        let pick = |table| {
            let file = text(t, table, "file");
            if let Some(path) = &file {
                contained::local(path).ok()?;
            }
            Some(Pick {
                table, file, mesh: text(t, table, "mesh")?,
                replaces: pair(t, t.get(table, "replaces")?)?,
                when: text(t, table, "when"), place: text(t, table, "place")?,
                by: text(t, table, "by"), sure: number(t, table, "sure"), rule: text(t, table, "rule"),
            })
        };
        let merge = |table| Some(Merge {
            table, at: text(t, table, "at")?, kind: text(t, table, "kind")?,
            base: text(t, table, "base"), ours: text(t, table, "ours")?, theirs: text(t, table, "theirs")?,
        });
        let mut unread = Vec::new();
        let picks = get("picks").into_iter().flat_map(|at| rows(t, at, "slots")).filter_map(|id| {
            pick(id).or_else(|| { unread.push(id); None })
        }).collect();
        let conflicts = rows(t, root, "conflict").filter_map(|id| {
            merge(id).or_else(|| { unread.push(id); None })
        }).collect();
        Ok(Import {
            derive: self.derive_number()?, grouping: number(t, root, "grouping").unwrap_or_default(),
            from: get("from"), seen: get("seen"), again: get("again"), wrote: get("wrote"),
            stated: get("stated"), base: get("base"), laid: get("laid"), filed: get("filed"),
            parted: get("parted").and_then(|id| t.boolean(id)).unwrap_or_default(),
            facts: get("facts"), passes: get("passes"), words: get("words"), held: get("held"),
            held_cause: get("held_cause"), held_derive: get("held_derive"), held_from: get("held_from"), held_seen: get("held_seen"),
            unmade: get("unmade"), unmade_cause: get("unmade_cause"), unmade_derive: get("unmade_derive"), unmade_wrote: get("unmade_wrote"),
            removals_unplaced: number(t, root, "removals_unplaced"), shader_skips: number(t, root, "shader_skips"),
            masks: get("masks"), masks_kept: get("masks_kept"), missing: get("missing"), dumped: get("dumped"),
            lengthless: get("lengthless"), removals: get("removals"), unplaced: get("unplaced"), hashes: get("hashes"),
            library: get("library"), shipped: get("shipped"), renders: get("renders"), composed: get("composed"),
            pictured: rows(t, root, "pictured").collect(), picks, conflicts, unread,
        })
    }
}
