// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The changes several writers make to a description, each through [`Edits`] over its intent, so it lands where the
//! file states the key and every other byte stays as written.

use std::collections::BTreeSet;

use stave_doc::{toml_key, Edits, Made, Out};

use crate::Intent;

/// `intent` with the preamble key `key` spelled `value` (as TOML spells it), in place where it is stated, else after
/// the last of the keys `PREAMBLE_NAMED` lists before it; gone where `value` is `None`. `intent` comes back
/// unchanged where `value` does not read.
pub fn preamble(intent: &str, key: &str, value: Option<&str>) -> String {
    let it = Intent::read(intent);
    let mut edits = Edits::new(&it.doc, &it.tree);
    match (it.tree.get(it.tree.root(), key), value) {
        (_, Some(value)) => _ = edits.set_in_order(key, value, &stave_schema::PREAMBLE_NAMED.named().map(|(k, _)| k).collect::<Vec<_>>()),
        (Some(at), None) => edits.remove(at),
        (None, None) => {}
    }
    edits.apply().unwrap_or_else(|| intent.to_string())
}

/// Why [`keys`] changed nothing: the place in its lists of the key that could not be set or removed, or that the
/// changes do not go together, as [`Edits::apply`] says.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    Set(usize),
    Remove(usize),
    Overlap,
}

/// `intent` with each of `set`'s keys, a path of tables from the root, spelled its value (as TOML spells it), its tables
/// made where the file states none, and each of `remove`'s taken out.
pub fn keys(intent: &str, set: &[(Vec<&str>, String)], remove: &[Vec<&str>]) -> Result<String, Refused> {
    let it = Intent::read(intent);
    let mut edits = Edits::new(&it.doc, &it.tree);
    for (at, (path, value)) in set.iter().enumerate() {
        if !edits.set(it.tree.root(), path, value) {
            return Err(Refused::Set(at));
        }
    }
    for (at, path) in remove.iter().enumerate() {
        edits.remove(it.tree.path(it.tree.root(), path).ok_or(Refused::Remove(at))?);
    }
    edits.apply().ok_or(Refused::Overlap)
}

/// `intent` with `key` of the mesh `mesh`'s table spelled `value`, in place where it is stated, in whichever
/// spelling the file gives its meshes, under a table added at the end where it states none. `intent` comes
/// back unchanged where `mesh` is stated as something other than tables, or `value` does not read.
pub fn mesh(intent: &str, mesh: &str, key: &str, value: &str) -> String {
    let it = Intent::read(intent);
    let mut edits = Edits::new(&it.doc, &it.tree);
    let table = it.meshes.iter().find(|m| it.key(m.table) == mesh).map(|m| m.table);
    let spelled = it.tree.get(it.tree.root(), "mesh").filter(|all| matches!(it.tree.made(*all), Made::Inline | Made::Dotted));
    match (table, spelled) {
        (Some(table), _) => _ = edits.set(table, &[key], value),
        (None, Some(_)) => _ = edits.set(it.tree.root(), &["mesh", mesh, key], value),
        (None, None) => {
            let mut block = String::new();
            block.head(&format!("mesh.{}", toml_key(mesh)), false);
            block.line(&toml_key(key), value);
            edits.append_lines(if intent.trim_end().is_empty() { block.trim_start() } else { &block });
        }
    }
    edits.apply().unwrap_or_else(|| intent.to_string())
}

/// A part a description gives back to the game, by its key, and where the description has no table for it, the mesh
/// and the component of that mesh it stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToGame<'a> {
    pub key: &'a str,
    pub of: Option<(&'a str, u32)>,
}

/// `intent` with each of `parts` drawn by the game as it is without the mod (`draws = "game"`), its roles dropped, a
/// table added for one it states none for; `None` where the edits do not go together.
pub fn to_game(intent: &str, parts: &[ToGame<'_>]) -> Option<String> {
    let it = Intent::read(intent);
    let mut edits = Edits::new(&it.doc, &it.tree);
    let mut added = String::new();
    for part in parts {
        match it.components.iter().find(|c| it.key(c.table) == part.key) {
            Some(c) => {
                c.roles.iter().for_each(|&role| edits.remove(role));
                _ = edits.set(c.table, &["draws"], "\"game\"");
            }
            None => {
                added.head(&format!("part.{}", toml_key(part.key)), false);
                if let Some((mesh, replaces)) = part.of {
                    added.line("mesh", &stave_doc::quote(mesh));
                    added.line("replaces", &replaces.to_string());
                }
                added.line("draws", "\"game\"");
            }
        }
    }
    edits.append_lines(&added);
    edits.apply()
}

/// `intent` with each string value `rename` answers for, given the keys it lies under from the top (an array's item under
/// an empty one) and the value, spelled as its answer, and what `[color_space]` states for a file stated for each file
/// `spaced` answers in its place, where it answers any, the first to name a file, by its letters alone, kept of two, before
/// one `spaced` leaves; every other byte as written; `None` where the edits do not go together.
pub fn renamed(intent: &str, rename: impl Fn(&[&str], &str) -> Option<String>, spaced: impl Fn(&str) -> Vec<String>) -> Option<String> {
    let it = Intent::read(intent);
    let mut edits = Edits::new(&it.doc, &it.tree);
    for id in it.tree.descendants(it.tree.root()) {
        let Some(value) = it.tree.string(id) else { continue };
        let mut keys: Vec<&str> = std::iter::successors(Some(id), |&at| it.tree.parent(at)).map(|at| it.tree.key(at)).collect();
        keys.pop();
        keys.reverse();
        if let Some(spelled) = rename(&keys, &value) {
            edits.replace(id, stave_doc::quote(&spelled));
        }
    }
    let mut named = BTreeSet::new();
    let mut left = Vec::new();
    for &id in &it.spaces {
        let Some(space) = it.tree.string(id) else { continue };
        let mut files = spaced(it.tree.key(id));
        if files.is_empty() {
            left.push(id);
            continue;
        }
        files.retain(|file| named.insert(file.to_ascii_lowercase()));
        let Some((first, rest)) = files.split_first() else {
            edits.remove(id);
            continue;
        };
        edits.rekey(id, first);
        for file in rest {
            edits.set(it.tree.root(), &["color_space", file], &stave_doc::quote(&space));
        }
    }
    left.into_iter().filter(|id| named.contains(&it.tree.key(*id).to_ascii_lowercase())).for_each(|id| edits.remove(id));
    edits.apply()
}
