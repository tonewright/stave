// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The changes several writers make to a description, each through [`Edits`] over its intent, so it lands where the
//! file states the key and every other byte stays as written.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use stave_doc::{toml_key, Conflict, Edits, Made, Out};

use crate::Intent;

/// A change to a description as originally read. Values are spelled as TOML.
#[derive(Clone, Copy, Debug)]
pub enum Change<'a> {
    Preamble(&'a str, Option<&'a str>),
    Mesh(&'a str, &'a str, &'a str),
    Set(&'a [&'a str], &'a str),
    Remove(&'a [&'a str]),
}

/// A refused operation by its index, or a conflict found only when the changes meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Missing(usize),
    At(usize, Conflict),
    Together(Conflict),
}

/// Apply changes together. An unchanged file is borrowed. An invalid change or conflict refuses the whole batch.
///
/// ```
/// use stave_intent::{Intent, edit::{batch, Change}};
/// let it = Intent::read("[mesh.hat]\nscale = 2\n");
/// let text = batch(&it, &[Change::Mesh("coat", "scale", "1.5")]).unwrap();
/// assert_eq!(text, "[mesh.hat]\nscale = 2\n\n[mesh.coat]\nscale = 1.5\n");
/// ```
pub fn batch<'a>(it: &Intent<'a>, changes: &[Change<'_>]) -> Result<Cow<'a, str>, Failure> {
    let tree = &it.tree;
    let root = tree.root();
    let mut edits = Edits::new(&it.doc, tree);
    let mut preamble = Vec::new();
    let mut touched = BTreeMap::new();
    let meshes = tree.get(root, "mesh");
    let appended: BTreeSet<_> = changes.iter().filter_map(|change| match *change {
        Change::Mesh(mesh, ..) if meshes.is_none_or(|id| tree.is_table(id) && tree.get(id, mesh).is_none()
            && !matches!(tree.made(id), Made::Dotted | Made::Inline)) => Some(mesh),
        _ => None,
    }).collect();
    for (index, &change) in changes.iter().enumerate() {
        let path: &[&str] = match change {
            Change::Set(path, _) | Change::Remove(path) => path,
            Change::Mesh(mesh, key, _) => &["mesh", mesh, key],
            Change::Preamble(key, _) => &[key],
        };
        let removing = matches!(change, Change::Remove(_) | Change::Preamble(_, None));
        let target = removing.then(|| tree.path(root, path).filter(|&id| id != root)).flatten();
        if target.is_none() && matches!(change, Change::Remove(_)) {
            return Err(Failure::Missing(index));
        }
        if let Some(previous) = touched.insert(path.to_vec(), removing) {
            if removing && previous {
                continue;
            }
            return Err(Failure::At(index, Conflict::Overlap));
        }
        match change {
            Change::Preamble(key, Some(value)) => preamble.push((index, key, value)),
            Change::Preamble(_, None) | Change::Remove(_) => {
                if let Some(at) = target {
                    edits.remove(at);
                }
            }
            Change::Mesh(_, _, value) | Change::Set(_, value) => match path {
                ["mesh", mesh, key] if appended.contains(mesh) => edits.append_entry(&["mesh", mesh], key, value),
                _ => _ = edits.set(root, path, value),
            },
        }
        if let Some(why) = edits.failure() {
            return Err(Failure::At(index, why));
        }
    }
    if !appended.is_empty() && (touched.contains_key(["mesh"].as_slice()) || appended.iter().any(|&mesh| touched.contains_key(["mesh", mesh].as_slice()))) {
        return Err(Failure::Together(Conflict::Overlap));
    }
    if !preamble.is_empty() {
        let order: Vec<_> = stave_schema::PREAMBLE_NAMED.named().map(|(key, _)| key).collect();
        preamble.sort_by_key(|(_, key, _)| order.iter().position(|k| k == key).unwrap_or(order.len()));
        for (index, key, value) in preamble {
            edits.set_in_order(key, value, &order);
            if let Some(why) = edits.failure() {
                return Err(Failure::At(index, why));
            }
        }
    }
    let source = tree.source();
    if edits.is_empty() {
        return Ok(Cow::Borrowed(source));
    }
    let out = edits.try_apply().map_err(Failure::Together)?;
    Ok(if out == source { Cow::Borrowed(source) } else { Cow::Owned(out) })
}

/// `intent` with the preamble key `key` spelled `value` (as TOML spells it), in place where it is stated, else after
/// the last of the keys `PREAMBLE_NAMED` lists before it; gone where `value` is `None`. `intent` comes back
/// unchanged where `value` does not read.
pub fn preamble(intent: &str, key: &str, value: Option<&str>) -> String {
    batch(&Intent::read(intent), &[Change::Preamble(key, value)]).unwrap_or(Cow::Borrowed(intent)).into_owned()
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
    let changes: Vec<_> = set.iter().map(|(path, value)| Change::Set(path, value)).chain(remove.iter().map(|path| Change::Remove(path))).collect();
    batch(&Intent::read(intent), &changes).map(Cow::into_owned).map_err(|why| match why {
        Failure::Missing(index) => Refused::Remove(index - set.len()),
        Failure::At(index, Conflict::Blocked) => Refused::Set(index),
        _ => Refused::Overlap,
    })
}

/// `intent` with `key` of the mesh `mesh`'s table spelled `value`, in place where it is stated, in whichever
/// spelling the file gives its meshes, under a table added at the end where it states none. `intent` comes
/// back unchanged where `mesh` is stated as something other than tables, or `value` does not read.
pub fn mesh(intent: &str, mesh: &str, key: &str, value: &str) -> String {
    batch(&Intent::read(intent), &[Change::Mesh(mesh, key, value)]).unwrap_or(Cow::Borrowed(intent)).into_owned()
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
