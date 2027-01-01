// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The table itself: every shape a description in names may state.

use super::{Arity, Free, Keys, Owner, Seg, Shape, Stated};
use texture_words::TextureWord;
use Owner::{Authored, Derived};
use Seg::{Lit, Name};

/// The lines above the first header of a description in names.
pub const PREAMBLE_NAMED: Keys = Keys {
    named: &[&[
        ("format", Derived),
        ("id", Authored),
        ("name", Authored),
        ("game", Derived),
        ("object", Authored),
        ("author", Authored),
        ("link", Authored),
        ("about", Authored),
        ("version", Authored),
        ("drape", Authored),
        ("folders", Derived),
        ("outfit", Derived),
    ]],
    free: Free::None,
};

/// The keys that step a switch or a look, in the order a switch's are written.
const BINDING: &[(&str, Owner)] = &[
    ("key", Derived),
    ("back", Derived),
    ("wrap", Derived),
    ("smart", Derived),
    ("drawn", Derived),
];

/// `[option.<name>]`'s own keys; every other key of it is a choice.
pub const OPTION: Keys = Keys {
    named: &[
        &[("choices", Derived), ("default", Derived), ("kind", Derived), ("when", Derived), ("follows", Derived), ("does", Derived)],
        BINDING,
        &[("also", Derived), ("names", Authored), ("name", Authored)],
    ],
    free: Free::None,
};

/// The words a sheet is keyed by, role or input: the closed set every game's table maps onto.
pub(crate) const TEXTURE_WORDS: &[(&str, Owner)] = &{
    let mut keyed = [("", Authored); TextureWord::ALL.len()];
    let mut at = 0;
    while at < keyed.len() {
        keyed[at] = (TextureWord::ALL[at].key(), Authored);
        at += 1;
    }
    keyed
};

/// `[slider.<variable>]`'s keys.
pub const SLIDER: Keys = Keys {
    named: &[&[("range", Derived), ("default", Derived), ("stops", Derived), ("drives", Derived), ("key", Derived), ("back", Derived), ("rate", Derived), ("name", Authored), ("hint", Authored)]],
    free: Free::None,
};

/// `[expression.<name>]`'s keys: an expression the mod states for its character.
pub const EXPRESSION: Keys = Keys { named: &[&[("keys", Authored), ("takes", Authored), ("varies", Authored), ("steps", Authored), ("ends", Authored)]], free: Free::None };

/// `[finish.<name>]`'s keys: how a surface catches light, laid over the mod's parts.
pub const FINISH: Keys = Keys {
    named: &[&[
        ("like", Authored),
        ("shine", Authored),
        ("colour", Authored),
        ("strength", Authored),
        ("blend", Authored),
        ("where", Authored),
        ("crisp", Authored),
        ("fresnel", Authored),
        ("rim", Authored),
        (TextureWord::Sparkle.key(), Authored),
        (TextureWord::Normalmap.key(), Authored),
        ("drops", Authored),
        ("rivulets", Authored),
        ("patches", Authored),
        ("flow", Authored),
        ("darken", Authored),
        ("bloom", Authored),
        ("mirror", Authored),
        ("glare", Authored),
        ("on", Authored),
        ("mask", Authored),
        ("when", Authored),
    ]],
    free: Free::None,
};

/// `[tear.<name>]`'s keys: a hole or snag in a sheer piece and the ladders it runs.
pub const TEAR: Keys = Keys {
    named: &[&[
        ("on", Authored),
        ("at", Authored),
        ("count", Authored),
        ("seed", Authored),
        ("hole", Authored),
        ("up", Authored),
        ("down", Authored),
        ("width", Authored),
        ("rungs", Authored),
        ("when", Authored),
    ]],
    free: Free::None,
};

/// `[bones.<name>]`'s keys: bones a mod moves itself and how they swing.
pub const BONES: Keys = Keys { named: &[&[("bones", Authored), ("like", Authored), ("swing_solver", Authored), ("swing", Authored), ("settle", Authored), ("limit", Authored), ("when", Authored)]], free: Free::None };

/// The keys of each drift an expression's `varies` lists.
pub const DRIFT: Keys = Keys { named: &[&[("to", Authored), ("every", Authored), ("hold", Authored)]], free: Free::None };

/// The keys of each step a sequence's `steps` lists.
pub const STEP: Keys = Keys { named: &[&[("to", Authored), ("keys", Authored), ("takes", Authored), ("hold", Authored)]], free: Free::None };

/// `[look.<name>]`'s own keys; every other key of it names a switch.
pub const LOOK: Keys = Keys { named: &[BINDING, &[("when", Derived), ("picture", Authored), ("hint", Authored), ("steps", Derived)]], free: Free::Any(Authored) };

/// `[card]`'s own keys: what a mod's card shows above its sections.
pub const CARD: Keys = Keys { named: &[&[("picture", Authored), ("colour", Authored)]], free: Free::None };

/// `[[card.section]]`'s keys.
pub const SECTION: Keys = Keys { named: &[&[("title", Authored), ("controls", Authored), ("as", Authored)]], free: Free::None };

const CLAIM: &[(&str, Owner)] = &[("mesh", Derived), ("replaces", Derived)];
const UNDERLAYER: &[(&str, Owner)] = &[("underlayer", Authored)];

/// The block whose every value is a condition, named by the key it stands under.
pub const CONDITION_BLOCK: &str = "when";

/// Every place a condition is written: a `when` in any block, a sheet set's included, a piece's `cut`, and every key
/// of `[when]`.
pub const CONDITIONS: [Stated; 3] = [
    Stated { table: None, key: Some("when") },
    Stated { table: Some(&[Lit("piece"), Name]), key: Some("cut") },
    Stated { table: Some(&[Lit(CONDITION_BLOCK)]), key: None },
];

/// Every block a description in names may hold, as its header spells it.
pub const SHAPES_NAMED: &[Shape] = &[
    Shape { path: &[Lit(CONDITION_BLOCK)], double: false, arity: Arity::Unique, keys: Keys { named: &[], free: Free::Any(Authored) } },
    Shape { path: &[Lit("option"), Name], double: false, arity: Arity::Unique, keys: OPTION },
    Shape {
        path: &[Lit("option"), Name, Name],
        double: false,
        arity: Arity::Unique,
        keys: Keys { named: &[&[("show", Derived), ("shapekeys", Derived), ("scale", Derived), ("outline", Authored), ("shadow", Authored), ("opacity", Authored), ("picture", Authored), ("hint", Authored), ("still", Authored)]], free: Free::Wear(Derived) },
    },
    Shape { path: &[Lit("rule")], double: true, arity: Arity::Repeated, keys: Keys { named: &[&[("when", Derived), ("still", Authored)]], free: Free::Wear(Derived) } },
    Shape { path: &[Lit("mask")], double: true, arity: Arity::Repeated, keys: Keys { named: &[&[("name", Derived), ("file", Derived), ("when", Derived)]], free: Free::None } },
    Shape { path: &[Lit("color_space")], double: false, arity: Arity::Unique, keys: Keys { named: &[], free: Free::Any(Derived) } },
    Shape { path: &[Lit("card")], double: false, arity: Arity::Unique, keys: CARD },
    Shape { path: &[Lit("card"), Lit("section")], double: true, arity: Arity::Repeated, keys: SECTION },
    Shape { path: &[Lit("slider"), Name], double: false, arity: Arity::Unique, keys: SLIDER },
    Shape { path: &[Lit("look"), Name], double: false, arity: Arity::Unique, keys: LOOK },
    Shape { path: &[Lit("expression"), Name], double: false, arity: Arity::Unique, keys: EXPRESSION },
    Shape { path: &[Lit("finish"), Name], double: false, arity: Arity::Unique, keys: FINISH },
    Shape { path: &[Lit("tear"), Name], double: false, arity: Arity::Unique, keys: TEAR },
    Shape { path: &[Lit("bones"), Name], double: false, arity: Arity::Unique, keys: BONES },
    Shape {
        path: &[Lit("mesh"), Name],
        double: false,
        arity: Arity::Unique,
        keys: Keys { named: &[&[("when", Derived), ("folder", Derived), ("scale", Derived), ("model", Derived)]], free: Free::None },
    },
    Shape {
        path: &[Lit("part"), Name],
        double: false,
        arity: Arity::Unique,
        keys: Keys {
            named: &[&[("mesh", Derived), ("replaces", Derived), ("material", Authored), ("outline", Authored), ("shadow", Authored), ("draws", Authored)], TEXTURE_WORDS],
            free: Free::Words(Authored),
        },
    },
    Shape {
        path: &[Lit("piece"), Name],
        double: false,
        arity: Arity::Unique,
        keys: Keys { named: &[&[("when", Derived), ("cut", Derived), ("material", Authored), ("outline", Authored), ("shadow", Authored), ("opacity", Authored), ("name", Authored)]], free: Free::None },
    },
    Shape {
        path: &[Lit("material"), Name],
        double: false,
        arity: Arity::Unique,
        keys: Keys {
            named: &[
                &[("over", Authored), ("like", Derived)],
                TEXTURE_WORDS,
                &[
                    ("hlsl", Derived),
                    ("inputs", Derived),
                    ("params", Derived),
                    ("blend", Derived),
                    ("depth_write", Derived),
                    ("depth", Derived),
                    ("write", Derived),
                    ("two_sided", Derived),
                    ("game_shader", Authored),
                    ("unknown", Derived),
                ],
            ],
            free: Free::Words(Authored),
        },
    },
    Shape { path: &[Lit("layer"), Name], double: false, arity: Arity::Unique, keys: Keys { named: &[&[("on", Derived), ("material", Derived), ("when", Derived), ("opacity", Derived), ("vertices", Derived), ("topology", Derived), ("instances", Derived), ("after", Derived)]], free: Free::None } },
    Shape {
        path: &[Lit("render"), Name],
        double: false,
        arity: Arity::Unique,
        keys: Keys {
            named: &[&[
                ("replaces", Derived),
                ("into", Derived),
                ("when", Derived),
                ("hlsl", Derived),
                ("inputs", Derived),
                ("params", Derived),
                ("size", Derived),
                ("srgb", Derived),
                ("vertices", Derived),
                ("topology", Derived),
                ("draws", Derived),
                ("clear", Derived),
                ("unknown", Derived),
            ]],
            free: Free::None,
        },
    },
    Shape {
        path: &[Lit("pass"), Name],
        double: false,
        arity: Arity::Unique,
        keys: Keys { named: &[&[("hlsl", Derived), ("runs", Derived), ("again", Derived), ("threads", Derived), ("into", Derived), ("inputs", Derived), ("params", Derived), ("unknown", Derived), ("when", Derived)]], free: Free::None },
    },
    Shape { path: &[Lit("texture"), Name], double: false, arity: Arity::Unique, keys: Keys { named: &[&[("size", Derived), ("format", Derived)]], free: Free::None } },
    Shape { path: &[Lit("buffer"), Name], double: false, arity: Arity::Unique, keys: Keys { named: &[&[("rows", Derived), ("format", Derived)]], free: Free::None } },
    Shape { path: &[Lit("remove"), Name], double: false, arity: Arity::Unique, keys: Keys { named: &[CLAIM, UNDERLAYER], free: Free::None } },
    Shape {
        path: &[Lit("adjust"), Name],
        double: false,
        arity: Arity::Unique,
        keys: Keys { named: &[CLAIM, &[("outline", Authored), ("material", Authored)]], free: Free::None },
    },
];
