// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Tree};

/// One `[material.<name>]`: a named set of roles, the material its missing roles come from, and
/// how what wears it is drawn.
#[derive(Debug, Clone)]
pub struct Material {
    /// Its table: its key is the material's name.
    pub table: Id,
    pub over: Option<Id>,
    /// The material it draws like in all it does not state.
    pub like: Option<Id>,
    /// Each role it states, in file order: the node's key is the role.
    pub roles: Vec<Id>,
    /// `hlsl`, `inputs`, `params`, `blend`, `depth_write`, `depth`, `write`, `two_sided` and `game_shader`, each where
    /// it states it: how it draws, with its `like`.
    pub hlsl: Option<Id>,
    pub inputs: Option<Id>,
    pub params: Option<Id>,
    pub blend: Option<Id>,
    pub depth_write: Option<Id>,
    pub depth: Option<Id>,
    pub write: Option<Id>,
    pub two_sided: Option<Id>,
    pub game_shader: Option<Id>,
    pub unknown: Option<Id>,
}

impl Material {
    /// Each key it states of how it draws, as the file holds it.
    pub fn drawn(&self) -> impl Iterator<Item = Id> + '_ {
        [self.like, self.hlsl, self.inputs, self.params, self.blend, self.depth_write, self.depth, self.write, self.two_sided, self.game_shader].into_iter().flatten()
    }
}

/// One `[layer.<name>]`: a run drawn again over a part or piece.
#[derive(Debug, Clone)]
pub struct Layer {
    /// Its table: its key is the layer's name.
    pub table: Id,
    pub on: Option<Id>,
    pub material: Option<Id>,
    pub when: Option<Id>,
    pub opacity: Option<Id>,
    pub vertices: Option<Id>,
    pub topology: Option<Id>,
    pub instances: Option<Id>,
    /// What of the frame it is drawn after, where not its part: `"scene"`.
    pub after: Option<Id>,
}

pub(crate) fn materials(tree: &Tree<'_>, all: Id, out: &mut Vec<Material>, unread: &mut Vec<Id>) {
    for (_, table) in tree.entries(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut m = Material { table, over: None, like: None, roles: Vec::new(), hlsl: None, inputs: None, params: None, blend: None, depth_write: None, depth: None, write: None, two_sided: None, game_shader: None, unknown: None };
        for (key, one) in tree.entries(table) {
            let slot = match key {
                "over" => &mut m.over,
                "like" => &mut m.like,
                "hlsl" => &mut m.hlsl,
                "inputs" => &mut m.inputs,
                "params" => &mut m.params,
                "blend" => &mut m.blend,
                "depth_write" => &mut m.depth_write,
                "depth" => &mut m.depth,
                "write" => &mut m.write,
                "two_sided" => &mut m.two_sided,
                "game_shader" => &mut m.game_shader,
                "unknown" => &mut m.unknown,
                _ if texture_words::TextureWord::of_key(key).is_some() => {
                    m.roles.push(one);
                    continue;
                }
                _ => {
                    unread.push(one);
                    continue;
                }
            };
            *slot = Some(one);
        }
        out.push(m);
    }
}

pub(crate) fn layers(tree: &Tree<'_>, all: Id, out: &mut Vec<Layer>, unread: &mut Vec<Id>) {
    for (_, table) in tree.entries(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut l = Layer { table, on: None, material: None, when: None, opacity: None, vertices: None, topology: None, instances: None, after: None };
        for (key, one) in tree.entries(table) {
            match key {
                "on" => l.on = Some(one),
                "material" => l.material = Some(one),
                "when" => l.when = Some(one),
                "opacity" => l.opacity = Some(one),
                "vertices" => l.vertices = Some(one),
                "topology" => l.topology = Some(one),
                "instances" => l.instances = Some(one),
                "after" => l.after = Some(one),
                _ => unread.push(one),
            }
        }
        out.push(l);
    }
}
