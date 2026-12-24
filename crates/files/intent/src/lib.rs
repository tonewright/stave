// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! `overtone.mod.toml` as a person writes it: every fact it states, read by what its TOML means and kept as a node of
//! its tree, so a reader finds it whichever spelling the author chose and an edit lands where they wrote it.
//!
//! ```
//! use stave_intent::{edit, Intent};
//!
//! let text = "format = 98\n\n[option.Hair] # the one on F6\nchoices = [\"Short\", \"Long\"]\n";
//! let intent = Intent::read(text);
//! let hair = &intent.options[0];
//! assert_eq!(intent.key(hair.table), "Hair");
//! assert!(intent.unread.is_empty());
//!
//! let named = edit::preamble(text, "name", Some("\"Summer\""));
//! assert_eq!(named, text.replace("format = 98\n", "format = 98\nname   = \"Summer\"\n"));
//! ```

mod card;
mod claim;
pub mod edit;
mod look;
mod mask;
mod material;
mod naming;
mod option;
mod part;
mod render;
mod rule;
mod shapekey;

#[cfg(test)]
mod tests;

use texture_words::TextureWord;
use std::borrow::Cow;

use stave_doc::{Document, Id, Shape, Tree};

pub use card::{is_told_key, Card, Named, Section};
pub use claim::{Claim, Mesh, Piece};
pub use look::{is_look_key, Look, Step as LookStep};
pub use material::{Layer, Material};
pub use option::{is_option_key, Choice, Opt};
pub use part::Component;
pub use render::{Buffer, Pass, Render, Texture};
pub use mask::Mask;
pub use naming::Names;
pub use rule::Rule;

/// A description's intent: each fact it states, as a node of [`Intent::tree`].
pub struct Intent<'a> {
    pub doc: Document<'a>,
    pub tree: Tree<'a>,
    pub format: Option<Id>,
    pub id: Option<Id>,
    pub name: Option<Id>,
    /// `game`: the id of the game the mod is for; absent, the game the build hosts.
    pub game: Option<Id>,
    /// `object`: the game object the mod dresses, a name from the game's list.
    pub object: Option<Id>,
    /// `author`, `link`, `about`, `version`: what the mod says of itself.
    pub author: Option<Id>,
    pub link: Option<Id>,
    pub about: Option<Id>,
    pub version: Option<Id>,
    pub drape: Option<Id>,
    pub folders: Option<Id>,
    /// An outfit's mods, by folder in draw order.
    pub outfit: Option<Id>,
    /// `[when]`: each name, holding the condition it stands for.
    pub named: Vec<Id>,
    pub options: Vec<Opt>,
    /// `[[rule]]`, in file order.
    pub rules: Vec<Rule>,
    /// `[[mask]]`, in file order.
    pub masks: Vec<Mask>,
    /// `[color_space]`: each file, holding the colour space it is read in.
    pub spaces: Vec<Id>,
    /// `[card]`: how its controls are laid out.
    pub card: Option<Card>,
    /// `[look.<name>]`, in file order.
    pub looks: Vec<Look>,
    /// Each `[slider.<variable>]` table.
    pub sliders: Vec<Id>,
    /// Each `[expression.<name>]` table: an expression the mod states for its character.
    pub expressions: Vec<Id>,
    /// Each `[finish.<name>]` table: how a surface catches light, over the mod's parts.
    pub finishes: Vec<Id>,
    /// Each `[tear.<name>]` table: a hole or snag in sheer pieces and its ladders.
    pub tears: Vec<Id>,
    /// Each `[bones.<name>]` table: bones the mod moves itself.
    pub bones: Vec<Id>,
    /// `[part.<key>]`, in file order.
    pub components: Vec<Component>,
    pub pieces: Vec<Piece>,
    /// `[material.<name>]`, in file order.
    pub materials: Vec<Material>,
    /// `[layer.<name>]`, in file order.
    pub layers: Vec<Layer>,
    /// `[render.<name>]`, in file order.
    pub renders: Vec<Render>,
    /// `[pass.<name>]`, `[texture.<name>]` and `[buffer.<name>]`, in file order.
    pub passes: Vec<Pass>,
    pub textures: Vec<Texture>,
    pub buffers: Vec<Buffer>,
    pub removes: Vec<Claim>,
    pub adjusts: Vec<Claim>,
    pub meshes: Vec<Mesh>,
    /// Every key nothing here reads, at the node it is written.
    pub unread: Vec<Id>,
    /// Every sheet a part, a material or a wear names by a word ahead of this build, at the node it is written: kept
    /// and written back for a build that knows it.
    pub ahead: Vec<Id>,
}

impl<'a> Intent<'a> {
    /// The intent `src` states.
    pub fn read(src: &'a str) -> Self {
        let doc = Document::parse(src);
        let tree = Tree::of(&doc);
        let mut out = Intent {
            doc,
            tree,
            format: None,
            id: None,
            name: None,
            game: None,
            object: None,
            author: None,
            link: None,
            about: None,
            version: None,
            drape: None,
            folders: None,
            outfit: None,
            named: Vec::new(),
            options: Vec::new(),
            rules: Vec::new(),
            masks: Vec::new(),
            spaces: Vec::new(),
            card: None,
            looks: Vec::new(),
            sliders: Vec::new(),
            expressions: Vec::new(),
            finishes: Vec::new(),
            tears: Vec::new(),
            bones: Vec::new(),
            components: Vec::new(),
            pieces: Vec::new(),
            materials: Vec::new(),
            layers: Vec::new(),
            renders: Vec::new(),
            passes: Vec::new(),
            textures: Vec::new(),
            buffers: Vec::new(),
            removes: Vec::new(),
            adjusts: Vec::new(),
            meshes: Vec::new(),
            unread: Vec::new(),
            ahead: Vec::new(),
        };
        let tree = &out.tree;
        let mut unread = Vec::new();
        for (key, at) in tree.entries(tree.root()) {
            let table = tree.is_table(at);
            match key {
                "format" => out.format = Some(at),
                "id" => out.id = Some(at),
                "name" => out.name = Some(at),
                "game" => out.game = Some(at),
                "object" => out.object = Some(at),
                "author" => out.author = Some(at),
                "link" => out.link = Some(at),
                "about" => out.about = Some(at),
                "version" => out.version = Some(at),
                "drape" => out.drape = Some(at),
                "folders" => out.folders = Some(at),
                "outfit" => out.outfit = Some(at),
                "when" if table => {
                    for (_, one) in tree.entries(at) {
                        match tree.shape(one) {
                            Shape::String => out.named.push(one),
                            _ => unread.push(one),
                        }
                    }
                }
                "option" if table => option::read(tree, at, &mut out.options, &mut unread),
                "rule" => rule::rules(tree, at, &mut out.rules, &mut unread),
                "mask" => mask::masks(tree, at, &mut out.masks, &mut unread),
                "color_space" if table => {
                    for (_, one) in tree.entries(at) {
                        match tree.shape(one) {
                            Shape::String => out.spaces.push(one),
                            _ => unread.push(one),
                        }
                    }
                }
                "card" if table => out.card = Some(card::card(tree, at, &mut unread)),
                "look" if table => look::looks(tree, at, &mut out.looks, &mut unread),
                "slider" if table => claim::tables(tree, at, &stave_schema::SLIDER, &mut out.sliders, &mut unread),
                "expression" if table => claim::expressions(tree, at, &mut out.expressions, &mut unread),
                "finish" if table => claim::tables(tree, at, &stave_schema::FINISH, &mut out.finishes, &mut unread),
                "tear" if table => claim::tables(tree, at, &stave_schema::TEAR, &mut out.tears, &mut unread),
                "bones" if table => claim::tables(tree, at, &stave_schema::BONES, &mut out.bones, &mut unread),
                "part" if table => part::components(tree, at, &mut out.components, &mut unread),
                "piece" if table => claim::pieces(tree, at, &mut out.pieces, &mut unread),
                "material" if table => material::materials(tree, at, &mut out.materials, &mut unread),
                "layer" if table => material::layers(tree, at, &mut out.layers, &mut unread),
                "render" if table => render::renders(tree, at, &mut out.renders, &mut unread),
                "pass" if table => render::passes(tree, at, &mut out.passes, &mut unread),
                "texture" if table => render::textures(tree, at, &mut out.textures, &mut unread),
                "buffer" if table => render::buffers(tree, at, &mut out.buffers, &mut unread),
                "remove" if table => claim::claims(tree, at, false, &mut out.removes, &mut unread),
                "adjust" if table => claim::claims(tree, at, true, &mut out.adjusts, &mut unread),
                "mesh" if table => claim::meshes(tree, at, &mut out.meshes, &mut unread),
                _ => unread.push(at),
            }
        }
        let parts = out.components.iter().map(|c| (c.table, "part"));
        let blocks: Vec<(Id, &str)> = parts.chain(out.materials.iter().map(|m| (m.table, "material"))).collect();
        let block = |at: Id| tree.parent(at).and_then(|p| blocks.iter().find(|(table, _)| *table == p)).map(|(_, head)| *head);
        let (mut ahead, unread): (Vec<Id>, Vec<Id>) = unread.into_iter().partition(|at| block(*at).is_some_and(|head| is_ahead(tree, *at, own_keys(head))));
        ahead.extend(out.wears().flat_map(|w| tree.entries(w)).filter(|(key, at)| *key != "over" && TextureWord::of_key(key).is_none() && is_ahead(tree, *at, ["over"].into_iter())).map(|(_, at)| at));
        ahead.sort_unstable();
        out.unread = unread;
        out.ahead = ahead;
        out
    }

    /// A node's text as the file writes it.
    pub fn text(&self, id: Id) -> &'a str {
        self.tree.text(id)
    }

    pub fn string(&self, id: Id) -> Option<Cow<'a, str>> {
        self.tree.string(id)
    }

    pub fn integer(&self, id: Id) -> Option<i64> {
        self.tree.integer(id)
    }

    /// The key a node is held under.
    pub fn key(&self, id: Id) -> &str {
        self.tree.key(id)
    }

    /// Whether its kept cloth lies over the legs, as `drape` states, or where that is stated wrong and how.
    pub fn drapes(&self) -> Result<bool, (Id, String)> {
        let Some(at) = self.drape else { return Ok(true) };
        match self.tree.boolean(at) {
            Some(_) if self.outfit.is_some() => Err((at, String::from("drape is a mod's own: state it in each mod of the outfit"))),
            Some(drapes) => Ok(drapes),
            None => Err((at, format!("drape = {} is not true or false", self.text(at)))),
        }
    }

    /// Every `outline` it states: on a component, a piece, a choice or an adjustment.
    pub fn outlines(&self) -> impl Iterator<Item = Id> + '_ {
        let tree = &self.tree;
        self.components
            .iter()
            .filter_map(|c| c.outline)
            .chain(self.pieces.iter().filter_map(|p| p.outline))
            .chain(self.options.iter().flat_map(|o| o.content.iter().filter_map(|c| c.outline)))
            .chain(self.adjusts.iter().flat_map(move |a| a.carries.iter().copied().filter(move |at| tree.key(*at) == "outline")))
    }

    /// Every `shadow` it states: on a component, a piece or a choice.
    pub fn shadows(&self) -> impl Iterator<Item = Id> + '_ {
        self.components.iter().filter_map(|c| c.shadow).chain(self.pieces.iter().filter_map(|p| p.shadow)).chain(self.options.iter().flat_map(|o| o.content.iter().filter_map(|c| c.shadow)))
    }

    /// Every `opacity` it states: on a piece or a choice.
    pub fn opacities(&self) -> impl Iterator<Item = Id> + '_ {
        self.pieces.iter().filter_map(|p| p.opacity).chain(self.options.iter().flat_map(|o| o.content.iter().filter_map(|c| c.opacity)))
    }

    /// Whether `name`, in any case, is a value it declares for a finish or an opacity to follow: a `[slider.<name>]`.
    pub fn declares_value(&self, name: &str) -> bool {
        self.sliders.iter().any(|at| self.tree.key(*at).eq_ignore_ascii_case(name))
    }

    /// Every `wear.<target>` it states: each choice's, then each `[[rule]]`'s.
    pub fn wears(&self) -> impl Iterator<Item = Id> + '_ {
        let chosen = self.options.iter().flat_map(|o| &o.content).flat_map(|c| c.wear.iter().copied());
        chosen.chain(self.rules.iter().flat_map(|r| r.wear.iter().copied()))
    }

    /// Every variable the file declares, with the node declaring it: each option.
    pub fn variables(&self) -> impl Iterator<Item = (&str, Id)> + '_ {
        let tree = &self.tree;
        self.options.iter().map(move |o| (tree.key(o.table), o.table))
    }

    /// Each string of a key that holds one or a list of them, in order, with its node.
    pub fn listed(&self, id: Id) -> Vec<(Id, Cow<'a, str>)> {
        let items = if self.tree.shape(id) == Shape::Array { self.tree.children(id).collect() } else { vec![id] };
        items.into_iter().filter_map(|item| Some((item, self.tree.string(item)?))).collect()
    }

    /// Each string of an array, in order; those that are not strings are left out.
    pub fn strings(&self, id: Id) -> impl Iterator<Item = Cow<'a, str>> + '_ {
        self.tree.children(id).filter_map(|c| self.tree.string(c))
    }
}

fn own_keys(head: &'static str) -> impl Iterator<Item = &'static str> {
    let shape = stave_schema::SHAPES_NAMED.iter().find(move |shape| shape.path == [stave_schema::Seg::Lit(head), stave_schema::Seg::Name]);
    shape.into_iter().flat_map(|shape| shape.keys.named().map(|(key, _)| key))
}

fn is_ahead<'k>(tree: &Tree<'_>, at: Id, mut own: impl Iterator<Item = &'k str>) -> bool {
    let key = tree.key(at);
    let read_otherwise = stave_schema::named_anywhere().any(|named| named == key) || own.any(|named| TextureWord::of_key(named).is_none() && texture_words::one_slip(key, named));
    TextureWord::spelled(key) && tree.string(at).is_some() && !read_otherwise
}
