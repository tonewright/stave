// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Shape};

use crate::Intent;

/// Where a condition stands. A definition cannot refer to other definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    Definition,
    Control,
    Other,
}

impl Intent<'_> {
    /// Each condition in source order, including a named one and a row of inputs or parameters.
    /// Omits boolean cuts and values that are not strings.
    pub fn conditions(&self) -> impl Iterator<Item = (Site, Id)> + '_ {
        self.condition_sites().filter(|&(_, at)| self.tree.shape(at) == Shape::String)
    }

    /// Sites that require conditions, including non-string values for diagnostics. A boolean cut needs no condition.
    pub fn condition_sites(&self) -> impl Iterator<Item = (Site, Id)> {
        let tree = &self.tree;
        let mut sites = Vec::new();
        sites.extend(self.named.iter().map(|&at| (Site::Definition, at)));
        let mut add = |site, at: Option<Id>| {
            if let Some(at) = at {
                sites.push((site, at));
            }
        };
        for option in &self.options {
            add(Site::Control, option.when);
        }
        for look in &self.looks {
            add(Site::Control, look.when);
            for step in &look.steps {
                add(Site::Control, step.when);
                for piece in step.groups.iter().flatten() {
                    add(Site::Control, piece.when);
                }
            }
        }
        let mut other = |at| add(Site::Other, at);
        for piece in &self.pieces {
            other(piece.when);
            other(piece.cut.filter(|&at| tree.shape(at) != Shape::Boolean));
        }
        self.rules.iter().for_each(|r| other(r.when));
        self.masks.iter().for_each(|m| other(m.when));
        self.meshes.iter().for_each(|m| other(m.when));
        self.layers.iter().for_each(|l| other(l.when));
        self.renders.iter().for_each(|r| other(r.when));
        self.passes.iter().for_each(|p| other(p.when));
        for &at in self.finishes.iter().chain(&self.tears).chain(&self.bones) {
            other(tree.get(at, "when"));
        }
        let rows = self.materials.iter().map(|m| [m.inputs, m.params])
            .chain(self.renders.iter().map(|r| [r.inputs, r.params]))
            .chain(self.passes.iter().map(|p| [p.inputs, p.params]));
        for table in rows.flatten().flatten() {
            for list in tree.children(table).filter(|at| tree.shape(*at) == Shape::Array) {
                for row in tree.children(list) {
                    other(tree.get(row, "when"));
                }
            }
        }
        sites.sort_unstable_by_key(|&(_, at)| tree.span(at).from);
        sites.into_iter()
    }
}
