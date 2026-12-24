// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Tree};

/// One `[part.<key>]`: the game's part it stands for, and the roles it wears.
#[derive(Debug, Clone)]
pub struct Component {
    /// Its table: its key is a component number, or a name with `replaces` beside it.
    pub table: Id,
    pub replaces: Option<Id>,
    pub mesh: Option<Id>,
    /// The material its runs wear where nothing stronger dresses them.
    pub material: Option<Id>,
    /// The scale of the game's outline its runs ask for.
    pub outline: Option<Id>,
    /// Whether the game's shadow pass draws its runs.
    pub shadow: Option<Id>,
    /// Who draws it: `"game"` where the game draws its own part as it does without the mod.
    pub draws: Option<Id>,
    /// Each role it states, in file order: the node's key is the role.
    pub roles: Vec<Id>,
}

pub(crate) fn components(tree: &Tree<'_>, parts: Id, out: &mut Vec<Component>, unread: &mut Vec<Id>) {
    for (_, table) in tree.entries(parts) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut c = Component { table, replaces: None, mesh: None, material: None, outline: None, shadow: None, draws: None, roles: Vec::new() };
        for (key, one) in tree.entries(table) {
            match key {
                "replaces" => c.replaces = Some(one),
                "mesh" => c.mesh = Some(one),
                "material" => c.material = Some(one),
                "outline" => c.outline = Some(one),
                "shadow" => c.shadow = Some(one),
                "draws" => c.draws = Some(one),
                _ if texture_words::TextureWord::of_key(key).is_some() => c.roles.push(one),
                _ => unread.push(one),
            }
        }
        out.push(c);
    }
}
