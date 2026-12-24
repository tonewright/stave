// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a description names its parts and pieces: one walk, so a rename reaches every key.

use stave_doc::Id;

use crate::Intent;

/// What a key that names parts and pieces reads a name as, and how its node holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Names {
    /// `[piece.<name>]`: the node's key is a piece, or every piece of a part.
    Piece,
    /// `wear.<name>`: the node's key is a part, a piece or a material.
    Wear,
    /// A choice's `show`: a list of pieces.
    Shown,
    /// A finish's `on` or a render's `draws`: each part or piece it names, whole.
    Covered,
    /// A layer's `on`: each part or piece it names, of a piece the first run and what it is cut with.
    Layered,
    /// A pass's `runs`: `before <name>`, the first part it names or that draws the piece.
    Before,
    /// `pull` of one of a slider's `drives`: pieces by their whole names, one garment.
    Pulled,
    /// `part` of a material's input: a part alone.
    Part,
}

impl Intent<'_> {
    /// Every key that names the mod's parts or pieces, as the node holding its names.
    pub fn namings(&self) -> impl Iterator<Item = (Names, Id)> + '_ {
        let tree = &self.tree;
        let all = |names: Names, at: Vec<Id>| at.into_iter().map(move |id| (names, id));
        let pulls = self.sliders.iter().filter_map(|&slider| tree.get(slider, "drives")).flat_map(|drives| tree.children(drives)).filter_map(|drive| tree.get(drive, "pull"));
        let inputs = self.materials.iter().filter_map(|m| m.inputs).flat_map(|inputs| tree.descendants(inputs)).filter(|&at| tree.key(at) == "part");
        all(Names::Piece, self.pieces.iter().map(|p| p.table).collect())
            .chain(all(Names::Wear, self.wears().collect()))
            .chain(all(Names::Shown, self.options.iter().flat_map(|o| &o.content).filter_map(|c| c.show).collect()))
            .chain(all(Names::Covered, self.finishes.iter().chain(&self.tears).filter_map(|&f| tree.get(f, "on")).chain(self.renders.iter().filter_map(|r| r.draws)).collect()))
            .chain(all(Names::Layered, self.layers.iter().filter_map(|l| l.on).collect()))
            .chain(all(Names::Before, self.passes.iter().filter_map(|p| p.runs).collect()))
            .chain(all(Names::Pulled, pulls.collect()))
            .chain(all(Names::Part, inputs.collect()))
    }
}
