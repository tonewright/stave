// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Tree};

/// One `[option.<variable>]`, and the tables of its choices wherever they are written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opt {
    /// The option's table: its key is the variable. Where two spell one variable in different case, the first.
    pub table: Id,
    pub choices: Option<Id>,
    pub default: Option<Id>,
    pub when: Option<Id>,
    /// Every other key an option states (`kind`, `key`, `names`, ...), in file order.
    pub stated: Vec<Id>,
    pub content: Vec<Choice>,
}

/// What one choice shows and wears.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    /// The choice's table: its key is the choice as the file spells it.
    pub table: Id,
    pub show: Option<Id>,
    /// Each target a choice dresses, `wear.<target>`: the node's key is the target, a component, a piece or a
    /// material, and its value a material's name or roles inline.
    pub wear: Vec<Id>,
    /// `shapekeys = { <key> = <weight> }`: the weight of each shape key the option drives, while this is chosen.
    pub shapekeys: Option<Id>,
    /// `scale`: the mesh's scale while this is chosen, where the option drives it.
    pub scale: Option<Id>,
    /// The scale of the game's outline the pieces it shows ask for while this is chosen.
    pub outline: Option<Id>,
    /// Whether the game's shadow pass draws the pieces it shows while this is chosen.
    pub shadow: Option<Id>,
    /// How see-through the pieces it shows are while this is chosen.
    pub opacity: Option<Id>,
    /// A picture of the choice, and a line shown while it is chosen.
    pub picture: Option<Id>,
    pub hint: Option<Id>,
    /// `still`: the face's keys held at nought while this is chosen.
    pub still: Option<Id>,
}

/// Whether an `[option.*]` table states `key` of itself, so that no choice can be named it.
pub fn is_option_key(key: &str) -> bool {
    stave_schema::OPTION.names(key)
}

pub(crate) fn read(tree: &Tree<'_>, options: Id, out: &mut Vec<Opt>, unread: &mut Vec<Id>) {
    out.reserve(tree.len(options));
    let mut positions = (tree.len(options) > 32).then(|| {
        let mut index = fx_hash::FxMap::default();
        index.reserve(tree.len(options));
        index
    });
    for (variable, table) in tree.entries(options) {
        if !tree.is_table(table) {
            unread.push(table);
            continue;
        }
        let existing = match &mut positions {
            Some(map) => {
                let at = *map.entry(stave_condition::folded(variable)).or_insert(out.len());
                (at < out.len()).then_some(at)
            }
            None => out.iter().position(|o| tree.key(o.table).eq_ignore_ascii_case(variable)),
        };
        let at = match existing {
            Some(at) => at,
            None => {
                out.push(Opt { table, choices: None, default: None, when: None, stated: Vec::new(), content: Vec::new() });
                out.len() - 1
            }
        };
        let o = &mut out[at];
        for (key, one) in tree.entries(table) {
            match key {
                "choices" => first(&mut o.choices, one, unread),
                "default" => first(&mut o.default, one, unread),
                "when" => first(&mut o.when, one, unread),
                _ if is_option_key(key) => match o.stated.iter().any(|s| tree.key(*s) == key) {
                    true => unread.push(one),
                    false => o.stated.push(one),
                },
                _ if tree.is_table(one) => o.content.push(choice(tree, one, unread)),
                _ => unread.push(one),
            }
        }
    }
}

fn first(slot: &mut Option<Id>, one: Id, unread: &mut Vec<Id>) {
    match slot {
        Some(_) => unread.push(one),
        None => *slot = Some(one),
    }
}

fn choice(tree: &Tree<'_>, table: Id, unread: &mut Vec<Id>) -> Choice {
    let mut out = Choice { table, show: None, wear: Vec::new(), shapekeys: None, scale: None, outline: None, shadow: None, opacity: None, picture: None, hint: None, still: None };
    for (key, one) in tree.entries(table) {
        match key {
            "show" => out.show = Some(one),
            "wear" if tree.is_table(one) => out.wear.extend(tree.children(one)),
            "shapekeys" => out.shapekeys = Some(one),
            "scale" => out.scale = Some(one),
            "outline" => out.outline = Some(one),
            "shadow" => out.shadow = Some(one),
            "opacity" => out.opacity = Some(one),
            "picture" => out.picture = Some(one),
            "hint" => out.hint = Some(one),
            "still" => out.still = Some(one),
            _ => unread.push(one),
        }
    }
    out
}
