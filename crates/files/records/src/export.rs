// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Shape, Tree};

use crate::{number, pair, text, Error, File, Kind};

/// What an export says of an option: the variable behind its key, and the value each named choice stands for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Identity {
    pub variable: Option<String>,
    pub values: Vec<(String, i32)>,
}

/// Option identities from a whole export or a fragment. Skip values that are not signed 32-bit integers.
pub fn options<'t>(t: &'t Tree<'_>) -> impl Iterator<Item = (&'t str, Identity)> + 't {
    let tables = |parent, key| t.get(parent, key).filter(|&id| t.is_table(id)).into_iter().flat_map(|id| t.children(id));
    tables(t.root(), "option").filter(|&at| t.is_table(at)).map(move |at| {
        let variable = text(t, at, "variable");
        let values = tables(at, "values").filter_map(|v| Some((t.key(v).to_owned(), t.integer(v)?.try_into().ok()?))).collect();
        (t.key(at), Identity { variable, values })
    })
}

/// The export's tables in source order. Names are the keys of their nodes.
#[derive(Debug)]
pub struct Export {
    pub meshes: Vec<Mesh>,
    pub options: Vec<Id>,
    pub shaders: Vec<Id>,
    pub unread: Vec<Id>,
}

/// One mesh and all the records beneath it. Inline fields stay on their original tables.
#[derive(Debug)]
pub struct Mesh {
    pub table: Id,
    pub vertices: Option<u32>,
    pub buffers: Option<Id>,
    pub sources: Vec<Id>,
    pub components: Vec<Component>,
    pub remaps: Vec<(u32, Id)>,
    pub palettes: Vec<(u32, Id)>,
    pub shapekeys: Option<Id>,
    pub skeleton: Option<Id>,
    pub passes: Vec<Id>,
    pub resources: Vec<Id>,
    pub materials: Vec<Id>,
}

/// A numbered component with the range it replaces and the runs it supplies.
#[derive(Debug)]
pub struct Component {
    pub table: Id,
    pub number: u32,
    pub replaces: Option<[u32; 2]>,
    pub runs: Vec<Run>,
}

/// A run, with its piece and range where stated.
#[derive(Debug)]
pub struct Run {
    pub table: Id,
    pub piece: Option<Id>,
    pub material: Option<Id>,
    pub range: Option<[u32; 2]>,
}

impl Mesh {
    /// Names of pieces in runs and the two-export record, in the tree this mesh was read from.
    pub fn pieces(&self, t: &Tree<'_>) -> Vec<Id> {
        self.components.iter().flat_map(|c| &c.runs).filter_map(|r| r.piece)
            .chain(t.path(self.table, &["two_exports", "piece"])).collect()
    }

    /// Material sites from runs, layers and resource readers. Skips malformed lists and rows.
    pub fn worn(&self, t: &Tree<'_>) -> Vec<Id> {
        self.material_sites(t).flatten().collect()
    }

    /// Collect material sites for an edit. Refuses malformed lists, rows and non-string material names.
    /// Check the export's unread blocks separately before relying on a complete inventory.
    pub fn checked_worn(&self, t: &Tree<'_>) -> Result<Vec<Id>, Id> {
        self.material_sites(t).map(|site| {
            let at = site?;
            (t.shape(at) == Shape::String).then_some(at).ok_or(at)
        }).collect()
    }

    fn material_sites<'t>(&'t self, t: &'t Tree<'_>) -> impl Iterator<Item = Result<Id, Id>> + 't {
        let runs = self.components.iter().flat_map(|c| &c.runs).filter_map(|r| r.material).map(Ok);
        let readers = self.resources.iter().filter_map(|&at| t.get(at, "readers"));
        let layers = self.components.iter().filter_map(|c| t.get(c.table, "layers"));
        runs.chain(readers.chain(layers).flat_map(|list| {
            let array = crate::array(t, list);
            let error = array.is_none().then_some(Err(list));
            error.into_iter().chain(array.into_iter().flat_map(|at| t.children(at)).filter_map(|id| {
                if t.is_table(id) { t.get(id, "material").map(Ok) } else { Some(Err(id)) }
            }))
        }))
    }
}

impl Export {
    /// The one mesh with a decodable vertex count, else the only mesh. None where ambiguous.
    pub fn only(&self) -> Option<&Mesh> {
        let mut drawing = self.meshes.iter().filter(|m| m.vertices.is_some());
        match (drawing.next(), drawing.next(), self.meshes.as_slice()) {
            (Some(one), None, _) | (None, _, [one]) => Some(one),
            _ => None,
        }
    }
}

impl<'a> File<'a> {
    /// Transfer the original parse to an export editor. Refuses other file kinds.
    pub fn into_parsed_export(self) -> Result<stave_doc::Parsed<'a>, Error> {
        self.require(Kind::Export)?;
        Ok(self.parsed)
    }

    /// Read all export blocks. Refuses other kinds. Bad block shapes and component numbers are listed in `unread`.
    pub fn export(&self) -> Result<Export, Error> {
        Ok(Export::from_tree(self.require(Kind::Export)?))
    }
}

impl Export {
    /// Project blocks from a tree already read. Accepts fragments and leaves version checks to the caller.
    pub fn from_tree(t: &Tree<'_>) -> Self {
        let root = t.root();
        let mut unread = t.entries(root).filter_map(|(name, at)| match name {
            "export" => None,
            "mesh" | "option" | "shader" if t.is_table(at) => None,
            _ => Some(at),
        }).collect::<Vec<_>>();
        let mut tables = |key| blocks(t, root, key, Shape::Table, &mut unread);
        let options = tables("option");
        let shaders = tables("shader");
        let meshes = tables("mesh").into_iter().map(|at| mesh(t, at, &mut unread)).collect();
        Export { meshes, options, shaders, unread }
    }
}

fn blocks(t: &Tree<'_>, at: Id, key: &str, shape: Shape, unread: &mut Vec<Id>) -> Vec<Id> {
    let Some(list) = t.get(at, key) else { return Vec::new() };
    if t.shape(list) != shape {
        if at != t.root() {
            unread.push(list);
        }
        return Vec::new();
    }
    t.children(list).filter(|&v| {
        if t.is_table(v) {
            true
        } else {
            unread.push(v);
            false
        }
    }).collect()
}

fn mesh(t: &Tree<'_>, table: Id, unread: &mut Vec<Id>) -> Mesh {
    let mut numbered = |key| {
        blocks(t, table, key, Shape::Table, unread).into_iter().filter_map(|id| {
            match t.key(id).parse::<u32>() {
                Ok(n) => Some((n, id)),
                Err(_) => {
                    unread.push(id);
                    None
                }
            }
        }).collect::<Vec<_>>()
    };
    let remaps = numbered("remap");
    let palettes = numbered("palette");
    let components = numbered("component").into_iter().map(|(number, table)| {
        let replaces = t.get(table, "replaces").and_then(|at| {
            let range = crate::number(t, at, "first").zip(crate::number(t, at, "count"));
            if range.is_none() {
                unread.push(at);
            }
            range.map(|(first, count)| [first, count])
        });
        let runs = blocks(t, table, "runs", Shape::Array, unread).into_iter().map(|table| {
            Run { table, material: t.get(table, "material"), piece: t.get(table, "piece"), range: t.get(table, "at").and_then(|id| pair(t, id)) }
        }).collect();
        Component { table, number, replaces, runs }
    }).collect();
    let mut single = |key| t.get(table, key).filter(|&id| {
        if !t.is_table(id) {
            unread.push(id);
        }
        t.is_table(id)
    });
    let vertices = number(t, table, "vertices");
    Mesh {
        table, vertices, components, remaps, palettes,
        buffers: single("buffers"),
        shapekeys: single("shapekeys"),
        skeleton: single("skeleton"),
        sources: blocks(t, table, "source", Shape::Table, unread),
        passes: blocks(t, table, "pass", Shape::Array, unread),
        resources: blocks(t, table, "resource", Shape::Array, unread),
        materials: blocks(t, table, "material", Shape::Table, unread),
    }
}
