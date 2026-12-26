// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Tree};

/// One `[remove.<key>]` or `[adjust.<key>]`: the game's components it claims, and for an adjustment what it carries.
#[derive(Debug, Clone)]
pub struct Claim {
    pub table: Id,
    pub mesh: Option<Id>,
    pub replaces: Option<Id>,
    /// The underlayer of the object's table a removal names, in place of `mesh` and `replaces`.
    pub underlayer: Option<Id>,
    /// An adjustment's `outline` and `material`, in file order.
    pub carries: Vec<Id>,
}

/// One `[piece.<name>]`: a piece named, `<component>/<name>`, or a selector (`*`, `<component>/*`).
#[derive(Debug, Clone)]
pub struct Piece {
    pub table: Id,
    pub when: Option<Id>,
    pub cut: Option<Id>,
    /// The material its runs wear.
    pub material: Option<Id>,
    /// The scale of the game's outline its runs ask for.
    pub outline: Option<Id>,
    /// Whether the game's shadow pass draws its runs.
    pub shadow: Option<Id>,
    /// How see-through its runs are.
    pub opacity: Option<Id>,
    /// What a person calls the piece where they show it.
    pub name: Option<Id>,
}

/// One `[mesh.<key>]` of the intent: what a person says about a mesh of the export.
#[derive(Debug, Clone)]
pub struct Mesh {
    pub table: Id,
    pub model: Option<Id>,
    pub when: Option<Id>,
    pub folder: Option<Id>,
    pub scale: Option<Id>,
}

pub(crate) fn claims(tree: &Tree<'_>, all: Id, adjust: bool, out: &mut Vec<Claim>, unread: &mut Vec<Id>) {
    for (_, table) in tree.entries(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut c = Claim { table, mesh: None, replaces: None, underlayer: None, carries: Vec::new() };
        for (key, one) in tree.entries(table) {
            match key {
                "mesh" => c.mesh = Some(one),
                "replaces" => c.replaces = Some(one),
                "underlayer" if !adjust => c.underlayer = Some(one),
                "outline" | "material" if adjust => c.carries.push(one),
                _ => unread.push(one),
            }
        }
        out.push(c);
    }
}

pub(crate) fn pieces(tree: &Tree<'_>, all: Id, out: &mut Vec<Piece>, unread: &mut Vec<Id>) {
    out.reserve(tree.len(all));
    for (_, table) in tree.entries(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut p = Piece { table, when: None, cut: None, material: None, outline: None, shadow: None, opacity: None, name: None };
        for (key, one) in tree.entries(table) {
            match key {
                "when" => p.when = Some(one),
                "cut" => p.cut = Some(one),
                "material" => p.material = Some(one),
                "outline" => p.outline = Some(one),
                "shadow" => p.shadow = Some(one),
                "opacity" => p.opacity = Some(one),
                "name" => p.name = Some(one),
                _ => unread.push(one),
            }
        }
        out.push(p);
    }
}

pub(crate) fn meshes(tree: &Tree<'_>, all: Id, out: &mut Vec<Mesh>, unread: &mut Vec<Id>) {
    out.reserve(tree.len(all));
    for (_, table) in tree.entries(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut m = Mesh { table, model: None, when: None, folder: None, scale: None };
        for (key, one) in tree.entries(table) {
            match key {
                "model" => m.model = Some(one),
                "when" => m.when = Some(one),
                "folder" => m.folder = Some(one),
                "scale" => m.scale = Some(one),
                _ => unread.push(one),
            }
        }
        out.push(m);
    }
}

pub(crate) fn expressions(tree: &Tree<'_>, all: Id, out: &mut Vec<Id>, unread: &mut Vec<Id>) {
    tables(tree, all, &stave_schema::EXPRESSION, out, unread);
    for (list, keys) in [("varies", &stave_schema::DRIFT), ("steps", &stave_schema::STEP)] {
        for item in out.iter().filter_map(|row| tree.get(*row, list)).flat_map(|items| tree.children(items)) {
            unread.extend(tree.entries(item).filter(|(key, _)| !keys.names(key)).map(|(_, one)| one));
        }
    }
}

pub(crate) fn tables(tree: &Tree<'_>, all: Id, keys: &stave_schema::Keys, out: &mut Vec<Id>, unread: &mut Vec<Id>) {
    for (_, table) in tree.entries(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        unread.extend(tree.entries(table).filter(|(key, _)| !keys.names(key)).map(|(_, one)| one));
        out.push(table);
    }
}
