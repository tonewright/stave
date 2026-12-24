// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Tree};

/// One `[render.<name>]`: a texture the mod draws from its own files in place of one it replaces, each key where it states it.
#[derive(Debug, Clone)]
pub struct Render {
    /// Its table: its key is the render's name.
    pub table: Id,
    /// The texture of the mod it draws in place of.
    pub replaces: Option<Id>,
    /// The textures of the mod's own it composes, in the order of its targets.
    pub into: Option<Id>,
    /// Where it is drawn, by the mod's switches.
    pub when: Option<Id>,
    /// The shader file its vertex and pixel stages compile from.
    pub hlsl: Option<Id>,
    /// What each register it reads holds: a file of the mod or `false`.
    pub inputs: Option<Id>,
    /// The numbers its stages read: a value, a switch, rows by condition or `{ time }`.
    pub params: Option<Id>,
    /// Its texture's `[width, height]`.
    pub size: Option<Id>,
    /// Whether its texture is sRGB.
    pub srgb: Option<Id>,
    /// How many vertices it draws.
    pub vertices: Option<Id>,
    /// How those vertices are joined: a list or a strip.
    pub topology: Option<Id>,
    /// The registers and parameters the import could not state.
    pub unknown: Option<Id>,
    /// The mod's pieces drawn into it from the game's camera.
    pub draws: Option<Id>,
    /// The colour it is cleared to at each use, or `transparent`.
    pub clear: Option<Id>,
}

pub(crate) fn renders(tree: &Tree<'_>, all: Id, out: &mut Vec<Render>, unread: &mut Vec<Id>) {
    for (_, table) in tree.entries(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut r = Render { table, replaces: None, into: None, when: None, hlsl: None, inputs: None, params: None, size: None, srgb: None, vertices: None, topology: None, unknown: None, draws: None, clear: None };
        for (key, one) in tree.entries(table) {
            let slot = match key {
                "replaces" => &mut r.replaces,
                "into" => &mut r.into,
                "when" => &mut r.when,
                "hlsl" => &mut r.hlsl,
                "inputs" => &mut r.inputs,
                "params" => &mut r.params,
                "size" => &mut r.size,
                "srgb" => &mut r.srgb,
                "vertices" => &mut r.vertices,
                "topology" => &mut r.topology,
                "unknown" => &mut r.unknown,
                "draws" => &mut r.draws,
                "clear" => &mut r.clear,
                _ => {
                    unread.push(one);
                    continue;
                }
            };
            *slot = Some(one);
        }
        out.push(r);
    }
}

/// One `[pass.<name>]`: a compute shader of the mod's own that writes its textures, each key where it states it.
#[derive(Debug, Clone)]
pub struct Pass {
    /// Its table: its key is the pass's name.
    pub table: Id,
    pub hlsl: Option<Id>,
    /// Where it runs: `before <piece>`.
    pub runs: Option<Id>,
    /// How often there: `every draw`, `once per model` or `on change`.
    pub again: Option<Id>,
    /// Its thread groups: `{ groups = [x, y, z] }`.
    pub threads: Option<Id>,
    /// The textures it writes, in its shader's `u` order.
    pub into: Option<Id>,
    pub inputs: Option<Id>,
    pub params: Option<Id>,
    /// What its import could not state, refused where its shader reads it.
    pub unknown: Option<Id>,
    /// When it runs, a draw test among it.
    pub when: Option<Id>,
}

/// One `[texture.<name>]`: a picture of the mod's own a pass writes, each key where it states it.
#[derive(Debug, Clone)]
pub struct Texture {
    pub table: Id,
    /// Its `[width, height]`.
    pub size: Option<Id>,
    /// Its DXGI format; 8 bits a channel where left out.
    pub format: Option<Id>,
}

/// One `[buffer.<name>]`: rows of the mod's own a pass writes, each key where it states it.
#[derive(Debug, Clone)]
pub struct Buffer {
    pub table: Id,
    /// How many rows it holds.
    pub rows: Option<Id>,
    /// Its rows' DXGI format; four 32-bit floats, a constant buffer's row, where left out.
    pub format: Option<Id>,
}

pub(crate) fn passes(tree: &Tree<'_>, all: Id, out: &mut Vec<Pass>, unread: &mut Vec<Id>) {
    for (_, table) in tree.entries(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut p = Pass { table, hlsl: None, runs: None, again: None, threads: None, into: None, inputs: None, params: None, unknown: None, when: None };
        for (key, one) in tree.entries(table) {
            let slot = match key {
                "hlsl" => &mut p.hlsl,
                "when" => &mut p.when,
                "runs" => &mut p.runs,
                "again" => &mut p.again,
                "threads" => &mut p.threads,
                "into" => &mut p.into,
                "inputs" => &mut p.inputs,
                "params" => &mut p.params,
                "unknown" => &mut p.unknown,
                _ => {
                    unread.push(one);
                    continue;
                }
            };
            *slot = Some(one);
        }
        out.push(p);
    }
}

pub(crate) fn textures(tree: &Tree<'_>, all: Id, out: &mut Vec<Texture>, unread: &mut Vec<Id>) {
    for (_, table) in tree.entries(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut t = Texture { table, size: None, format: None };
        for (key, one) in tree.entries(table) {
            match key {
                "size" => t.size = Some(one),
                "format" => t.format = Some(one),
                _ => unread.push(one),
            }
        }
        out.push(t);
    }
}

pub(crate) fn buffers(tree: &Tree<'_>, all: Id, out: &mut Vec<Buffer>, unread: &mut Vec<Id>) {
    for (_, table) in tree.entries(all) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let mut b = Buffer { table, rows: None, format: None };
        for (key, one) in tree.entries(table) {
            match key {
                "rows" => b.rows = Some(one),
                "format" => b.format = Some(one),
                _ => unread.push(one),
            }
        }
        out.push(b);
    }
}
