// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;
use std::collections::BTreeMap;

use stave_doc::{Id, Shape, Tree};

use crate::{AssetPath, Build, Builds, Float, Layout, NameKey, TailName, TextureName, Tier};

/// A value a table states, read from one node.
pub trait Cell: Sized {
    /// What a value of the type is, for a fault: `a number`.
    const WHAT: &'static str;
    fn cell(tree: &Tree<'_>, id: Id) -> Option<Self>;
}

impl Cell for String {
    const WHAT: &'static str = "text";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<String> {
        tree.string(id).map(Cow::into_owned)
    }
}

impl Cell for bool {
    const WHAT: &'static str = "true or false";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<bool> {
        tree.boolean(id)
    }
}

impl Cell for u32 {
    const WHAT: &'static str = "a whole number of at most 4294967295";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<u32> {
        tree.integer(id).and_then(|n| u32::try_from(n).ok())
    }
}

impl Cell for u64 {
    const WHAT: &'static str = "a whole number of at least 0";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<u64> {
        tree.integer(id).and_then(|n| u64::try_from(n).ok())
    }
}

impl Cell for i64 {
    const WHAT: &'static str = "a whole number";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<i64> {
        tree.integer(id)
    }
}

impl Cell for Float {
    const WHAT: &'static str = "a number";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<Float> {
        tree.float(id).map(Float::new)
    }
}

impl Cell for Layout {
    const WHAT: &'static str = "a layout, counts joined by `-`";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<Layout> {
        tree.string(id)?.parse().ok()
    }
}

impl Cell for TextureName {
    const WHAT: &'static str = "a texture's name, eight lowercase hex digits";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<TextureName> {
        tree.string(id)?.parse().ok()
    }
}

impl Cell for Tier {
    const WHAT: &'static str = "a tier, `sd`, `hd` or `uhd`";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<Tier> {
        tree.string(id)?.parse().ok()
    }
}

impl Cell for TailName {
    const WHAT: &'static str = "a texture's tail, sixteen lowercase hex digits";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<TailName> {
        tree.string(id)?.parse().ok()
    }
}

impl Cell for NameKey {
    const WHAT: &'static str = "a name key, sixteen lowercase hex digits";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<NameKey> {
        tree.string(id)?.parse().ok()
    }
}

impl Cell for AssetPath {
    const WHAT: &'static str = "an asset's path, a `/` then folders and a name";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<AssetPath> {
        tree.string(id)?.parse().ok()
    }
}

impl Cell for Build {
    const WHAT: &'static str = "a build, one to sixteen lowercase hex digits";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<Build> {
        tree.string(id)?.parse().ok()
    }
}

impl Cell for Builds {
    const WHAT: &'static str = "a build, one to sixteen lowercase hex digits, or a list of builds";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<Builds> {
        match tree.shape(id) {
            Shape::Array => Builds::new(Vec::<Build>::cell(tree, id)?),
            _ => Builds::new(Build::cell(tree, id)),
        }
    }
}

impl Cell for blake3_digest::Sum {
    const WHAT: &'static str = "a digest, 32 lowercase hex digits";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<blake3_digest::Sum> {
        tree.string(id)?.parse().ok()
    }
}

impl<T: Cell> Cell for BTreeMap<String, T> {
    const WHAT: &'static str = "a table of values by key";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<BTreeMap<String, T>> {
        tree.is_table(id).then(|| tree.children(id).map(|at| Some((tree.key(at).to_string(), T::cell(tree, at)?))).collect()).flatten()
    }
}

impl<T: Cell> Cell for Vec<T> {
    const WHAT: &'static str = "a list";
    fn cell(tree: &Tree<'_>, id: Id) -> Option<Vec<T>> {
        if tree.shape(id) != Shape::Array {
            return None;
        }
        let mut items = Vec::with_capacity(tree.len(id));
        for item in tree.children(id) {
            items.push(T::cell(tree, item)?);
        }
        Some(items)
    }
}
