// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

mod edit;
pub use edit::MemberList;

use std::collections::{BTreeMap, BTreeSet};

use stave_doc::{Id, Shape, Tree};

use crate::{number, pair, rows, text, Error, File, Kind};

/// Active mods, saved selections and the profile's object and expression tables.
#[derive(Debug)]
pub struct Profile {
    pub serial: u64,
    pub from: Option<String>,
    pub drawn: Vec<Member>,
    pub presets: Vec<Preset>,
    pub groups: Vec<Group>,
    pub hidden: BTreeSet<String>,
    pub mixes: Vec<Mix>,
    pub faces: Vec<Id>,
    pub expressions: Vec<Id>,
    pub slots: Option<[String; 8]>,
}

/// A profile selection with its original row, including any fields added by a later tool.
#[derive(Debug)]
pub struct Member {
    pub table: Id,
    pub id: String,
    pub was: Option<String>,
    pub pieces: Option<Vec<String>>,
    pub keeps: Keeps,
}

/// Which settings a preset recalls. An explicit look takes precedence.
#[derive(Debug, PartialEq)]
pub enum Keeps {
    Current,
    Look(String),
    State(BTreeMap<String, f64>),
}

/// A saved list of mods with a quick slot and any saved faces.
#[derive(Debug)]
pub struct Preset {
    pub table: Id,
    pub slot: Option<u8>,
    pub selected: Vec<Member>,
    pub faces: Vec<Id>,
}

/// A named group and the members at rest.
#[derive(Debug)]
pub struct Group {
    pub table: Id,
    pub name: String,
    pub mods: Vec<Member>,
    pub rests: BTreeSet<String>,
}

/// The ranges of an object that come from the game or are hidden.
#[derive(Debug)]
pub struct Mix {
    pub table: Id,
    pub game: Vec<[u32; 2]>,
    pub hidden: Vec<[u32; 2]>,
}

fn members(t: &Tree<'_>, parent: Id, key: &str) -> Vec<Member> {
    let mut seen = BTreeSet::new();
    let Some(list) = t.get(parent, key).filter(|&id| t.shape(id) == Shape::Array) else { return Vec::new() };
    t.children(list).filter_map(|table| {
        let id = text(t, table, "id").filter(|s| !s.is_empty() && seen.insert(s.clone()))?;
        let pieces = t.get(table, "pieces").filter(|&id| t.shape(id) == Shape::Array).map(|list| {
            let mut seen = BTreeSet::new();
            t.texts(list).into_iter().filter(|name| seen.insert(name.clone())).collect()
        });
        let keeps = match (text(t, table, "look"), t.get(table, "state").filter(|&id| t.is_table(id))) {
            (Some(name), _) => Keeps::Look(name),
            (_, Some(state)) => Keeps::State(crate::state::values(t, state)),
            _ => Keeps::Current,
        };
        Some(Member { table, id, was: text(t, table, "was"), pieces, keeps })
    }).collect()
}

impl File<'_> {
    /// Read a profile, retaining the first member for each id in a list. Refuses other kinds.
    pub fn profile(&self) -> Result<Profile, Error> {
        let t = self.require(Kind::Profile)?;
        let root = t.root();
        let get = |key| t.get(root, key);
        let tables = |key| rows(t, root, key).filter(|&id| t.is_table(id));
        let serial = get("serial").and_then(|v| t.integer(v).or_else(|| t.string(v)?.parse().ok()))
            .and_then(|n| n.try_into().ok()).unwrap_or_default();
        let drawn = get("drawn");
        let presets = tables("preset").map(|table| Preset {
            table, slot: number(t, table, "slot").filter(|n| (1..=8).contains(n)).map(|n| n as u8),
            selected: members(t, table, "selected"), faces: rows(t, table, "face").collect(),
        }).collect();
        let groups = tables("group").map(|table| Group {
            table, name: text(t, table, "name").unwrap_or_default(), mods: members(t, table, "mods"),
            rests: rows(t, table, "mods").filter(|&item| t.get(item, "rests").and_then(|v| t.boolean(v)) == Some(true))
                .filter_map(|item| text(t, item, "id")).collect(),
        }).collect();
        let slots = get("face_wheel").or_else(|| get("expression_slots")).filter(|&id| t.shape(id) == Shape::Array).map(|at| {
            let mut names = t.children(at);
            std::array::from_fn(|_| names.next().and_then(|id| t.string(id)).unwrap_or_default().into_owned())
        });
        let mixes = tables("mix").map(|table| {
            let ranges = |key| rows(t, table, key).filter_map(|v| pair(t, v)).collect();
            Mix { table, game: ranges("game"), hidden: ranges("hidden") }
        }).collect();
        Ok(Profile {
            serial, presets, groups, slots, mixes, from: drawn.and_then(|id| text(t, id, "from")),
            drawn: drawn.map(|id| members(t, id, "selected")).unwrap_or_default(),
            hidden: rows(t, root, "hide").filter_map(|id| t.string(id)).map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()).collect(),
            faces: tables("face").collect(), expressions: tables("expression").collect(),
        })
    }
}
