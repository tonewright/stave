// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{quote, Edits, Tree};
use stave_records::Kind;

use super::{Author, Refusal, Symbol};
use crate::Given;

impl Author<'_, '_> {
    pub(super) fn editable(t: &Tree<'_>) -> bool {
        let (key, versions) = Kind::Export.versions();
        t.faults().is_empty() && t.get(t.root(), key).is_none_or(|id| t.integer(id) == Some(versions.version().into()))
    }

    pub(super) fn changed_export(&self, edits: Edits<'_, '_>) -> Result<(String, Given), Refusal> {
        edits.try_apply_with(|parsed| {
            let (_, tree) = parsed.into_parts();
            if !Self::editable(&tree) {
                return Err(Refusal::InvalidExport);
            }
            Ok(self.given.using_export(&tree))
        })
    }

    pub(super) fn switch_export(&self, name: &str, to: &str) -> Result<(String, Given), Refusal> {
        let it = self.intent;
        let s = self.controls.switch_called(name).ok_or(Refusal::Missing)?;
        let Some((doc, t)) = &self.export else { return Err(Refusal::NeedsExport) };
        if !Self::editable(t) {
            return Err(Refusal::InvalidExport);
        }
        let count = |t: &Tree<'_>, name: &str| t.get(t.root(), "option").into_iter()
            .flat_map(|id| t.entries(id)).filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, id)| id).collect::<Vec<_>>();
        let declarations = count(&it.tree, name);
        if declarations.len() != 1 || it.controls(name).count() != 1 || !count(t, to).is_empty() {
            return Err(Refusal::Ambiguous);
        }
        let mut edits = Edits::new(doc, t);
        match count(t, name).as_slice() {
            [table] if t.is_table(*table) => {
                if t.get(*table, "variable").is_none() {
                    edits.set(*table, &["variable"], &quote(&s.variable));
                }
                edits.rekey(*table, to);
            }
            [] => {
                if self.given.identity(name).is_some() {
                    return Err(Refusal::NeedsExport);
                }
                edits.set(t.root(), &["option", to, "variable"], &quote(&s.variable));
            }
            _ => return Err(Refusal::Ambiguous),
        }
        self.changed_export(edits)
    }

    pub(super) fn asset_export(&self, symbol: Symbol<'_>, to: &str) -> Result<Option<(String, Given)>, Refusal> {
        let it = self.intent;
        let (from, target) = match symbol {
            Symbol::Material(name) => (name, Symbol::Material(to)),
            Symbol::Piece(name) => (name, Symbol::Piece(to)),
            Symbol::Mesh(name) => (name, Symbol::Mesh(to)),
            _ => unreachable!(),
        };
        if to.trim().is_empty() || to.trim() != to || to.chars().any(char::is_control) ||
            [to, from].iter().any(|s| s.contains(['/', '*']) || matches!(*s, "game" | "neutral" | "own")) {
            return Err(Refusal::InvalidName);
        }
        if !self.uses(target).is_empty() {
            return Err(Refusal::Taken);
        }
        if !matches!(symbol, Symbol::Mesh(_)) {
            for name in [from, to] {
                if it.components.iter().any(|c| it.key(c.table) == name) ||
                    (matches!(symbol, Symbol::Piece(_)) && it.materials.iter().any(|m| it.key(m.table) == name)) ||
                    (matches!(symbol, Symbol::Material(_)) && it.pieces.iter().any(|p| it.key(p.table) == name)) {
                    return Err(Refusal::Ambiguous);
                }
            }
        }
        if matches!(symbol, Symbol::Material(_)) && !it.materials.iter().any(|m| it.key(m.table) == from) {
            return Err(Refusal::Missing);
        }
        let Some((doc, t)) = &self.export else {
            return if matches!(symbol, Symbol::Material(_)) { Ok(None) } else { Err(Refusal::NeedsExport) };
        };
        if !Self::editable(t) {
            return Err(Refusal::InvalidExport);
        }
        let mut edits = Edits::new(doc, t);
        let export = stave_records::Export::from_tree(t);
        if !export.unread.is_empty() {
            return Err(Refusal::InvalidExport);
        }
        let piece = matches!(symbol, Symbol::Piece(_));
        if piece && it.namings().any(|(kind, id)| {
            use stave_intent::Names;
            let qualified = |s: &str| s.split_once('/').is_some_and(|(_, p)| p == from || p == to);
            match kind {
                Names::Part => false,
                Names::Wear | Names::Piece => qualified(it.key(id)),
                _ => it.listed(id).iter().any(|(_, s)| qualified(s)),
            }
        }) {
            return Err(Refusal::Ambiguous);
        }
        let wear = it.wears().any(|id| [from, to].contains(&it.key(id)));
        for mesh in &export.meshes {
            if matches!(symbol, Symbol::Mesh(_)) {
                if t.key(mesh.table) == to {
                    return Err(Refusal::Taken);
                }
                if t.key(mesh.table) == from {
                    edits.rekey(mesh.table, to);
                }
                continue;
            }
            if wear {
                let conflicts = |id| t.string(id).is_some_and(|s| [from, to].contains(&s.as_ref()));
                let ambiguous = if piece {
                    mesh.materials.iter().any(|&id| [from, to].contains(&t.key(id))) ||
                        mesh.worn(t).into_iter().any(conflicts)
                } else {
                    mesh.pieces(t).into_iter().any(conflicts)
                };
                if ambiguous {
                    return Err(Refusal::Ambiguous);
                }
            }
            if !piece {
                for &id in &mesh.materials {
                    if t.key(id) == to {
                        return Err(Refusal::Taken);
                    }
                    if t.key(id) == from {
                        edits.rekey(id, to);
                    }
                }
            }
            let sites = if piece { mesh.pieces(t) } else { mesh.worn(t) };
            for id in sites {
                match t.string(id).as_deref() {
                    Some(name) if name == to => return Err(Refusal::Taken),
                    Some(name) if name == from => edits.replace(id, quote(to)),
                    _ => {}
                }
            }
        }
        if edits.is_empty() {
            return if matches!(symbol, Symbol::Material(_)) { Ok(None) } else { Err(Refusal::Missing) };
        }
        self.changed_export(edits).map(Some)
    }
}
