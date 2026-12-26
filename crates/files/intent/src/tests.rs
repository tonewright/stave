// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn shows(src: &str) -> Vec<(String, Vec<String>)> {
    let i = Intent::read(src);
    let o = &i.options[0];
    o.content.iter().map(|c| (i.key(c.table).to_string(), c.show.map(|s| i.strings(s).map(|x| x.into_owned()).collect()).unwrap_or_default())).collect()
}

#[test]
fn a_choice_reads_the_same_in_every_spelling() {
    let want = vec![(String::from("0"), vec![String::from("a")]), (String::from("1"), vec![String::from("b")])];
    for src in [
        "[option.hair]\nchoices = [0, 1]\n\n[option.hair.0]\nshow = [\"a\"]\n\n[option.hair.1]\nshow = [\"b\"]\n",
        "[option.hair]\nchoices = [0, 1]\n0.show = [\"a\"]\n1.show = [\"b\"]\n",
        "[option.hair]\nchoices = [0, 1]\n0 = { show = [\"a\"] }\n1 = { show = [\"b\"] }\n",
        "[option]\nhair = { choices = [0, 1], 0 = { show = [\"a\"] }, 1.show = [\"b\"] }\n",
    ] {
        assert_eq!(shows(src), want, "{src}");
        assert!(Intent::read(src).unread.is_empty(), "{src}");
    }
}

#[test]
fn every_opacity_is_listed_a_piece_s_then_a_choice_s() {
    let it = Intent::read("[option.hat]\n1.opacity = 0.2\n\n[piece.A]\nopacity = 0.4\n\n[piece.B]\nname = \"Coat\"\n");
    assert_eq!(it.opacities().map(|at| it.text(at)).collect::<Vec<_>>(), ["0.4", "0.2"]);
}

#[test]
fn a_value_is_declared_by_its_slider_in_any_case_and_a_switch_declares_none() {
    let it = Intent::read("[slider.Wet]\n\n[option.Rain]\nchoices = [\"Off\", \"On\"]\n");
    assert_eq!(["wet", "Wet", "Rain", "Dry"].map(|name| it.declares_value(name)), [true, true, false, false]);
}

#[test]
fn what_a_choice_wears_is_read_from_wear() {
    let i = Intent::read("format = 1\n[option.c]\nchoices = [0]\n0.wear.3 = { diffuse = \"x.dds\" }\n");
    let wear = &i.options[0].content[0].wear;
    assert_eq!(wear.len(), 1);
    assert_eq!(i.key(wear[0]), "3");
    assert_eq!(i.text(i.tree.get(wear[0], "diffuse").unwrap()), "\"x.dds\"");
}

#[test]
fn an_option_spelled_in_two_cases_is_one_option_and_what_the_second_says_again_is_unread() {
    let mut wide = (0..100).map(|k| format!("[option.X{k}]\n")).collect::<String>();
    wide.push_str("[option.x0]\nkey='K'\n[option.x99]\nkey='J'\n");
    let i = Intent::read(&wide);
    assert_eq!(i.options.len(), 100);
    assert_eq!(i.key(i.options[0].table), "X0");
    assert_eq!(i.options[99].stated.len(), 1);
    let i = Intent::read("[option.Hair]\nchoices = [0, 1]\nkey = \"9\"\n\n[option.hair.1]\nshow = [\"b\"]\n");
    assert_eq!(i.options.len(), 1);
    assert_eq!(i.key(i.options[0].table), "Hair");
    assert_eq!(i.options[0].content.len(), 1);
    assert_eq!(i.options[0].stated.len(), 1);
    let i = Intent::read("[option.Hair]\nchoices = [0, 1]\nkey = \"9\"\n\n[option.hair]\nchoices = [0, 1, 2]\nkey = \"8\"\nname = \"Head\"\n");
    assert_eq!(i.options[0].stated.len(), 2);
    assert_eq!(i.unread.iter().map(|u| i.key(*u)).collect::<Vec<_>>(), ["choices", "key"]);
}

#[test]
fn a_table_named_group_is_a_choice_and_a_string_is_unread() {
    let i = Intent::read("format = 1\n[option.hat]\nchoices = [\"group\", \"x\"]\ngroup.show = [\"A\"]\n\n[option.cape]\ngroup = \"Back\"\n");
    assert_eq!((i.options[0].content.len(), i.options[1].stated.len()), (1, 0));
    assert_eq!(i.unread.iter().map(|u| i.key(*u)).collect::<Vec<_>>(), ["group"]);
}

#[test]
fn a_component_reads_what_it_replaces_and_its_roles() {
    let i = Intent::read("format = 1\n[part.3]\ndiffuse = \"a.dds\"\n\n[part.skirt]\nreplaces = 4\nnormalmap = \"n.dds\"\nlightmap = [{ file = \"l.dds\" }]\n");
    assert_eq!(i.components.len(), 2);
    assert_eq!(i.key(i.components[0].table), "3");
    assert_eq!(i.integer(i.components[1].replaces.unwrap()), Some(4));
    let roles: Vec<&str> = i.components[1].roles.iter().map(|r| i.key(*r)).collect();
    assert_eq!(roles, ["normalmap", "lightmap"]);
    assert!(i.unread.is_empty());
}

#[test]
fn every_key_nothing_reads_is_collected_where_it_is_written() {
    let src = "format = 7\nfrmat = 1\nrender = 3\n\n[when]\nlegs = 'a is 1'\nbad = 3\n\n[option.a]\nchoices = [0]\nkinds = \"cycle\"\n0 = { show = [\"x\"], shwo = [] }\n\n[part.1]\ndifuse = \"a.dds\"\n\n[piece.\"*\"]\nwhen = \"a is 0\"\ncolour = 1\n\n[remove.x]\noutline = 0\n\n[adjust.y]\noutline = 0\n\n[slider.s]\nrange = [0.0, 1.0]\nspeed = 2\n\n[mesh.main]\nmodel = \"model.glb\"\nsize = 2\n\n[bogus]\n";
    let i = Intent::read(src);
    let unread: Vec<&str> = i.unread.iter().map(|u| i.key(*u)).collect();
    assert_eq!(unread, ["frmat", "render", "bad", "kinds", "shwo", "colour", "outline", "speed", "size", "bogus"]);
    assert_eq!(i.adjusts[0].carries.len(), 1);
    assert_eq!(i.named.len(), 1);
}

#[test]
fn a_material_is_read_with_its_parent_and_roles_and_worn_by_components_pieces_and_choices() {
    let i = Intent::read("format = 1\n[material.red]\nover = 'leather'\ndiffuse = 'r.dds'\nshine = 1\n\n[part.3]\nmaterial = 'red'\n\n[piece.Belt]\nmaterial = 'metal'\n\n[option.c]\nchoices = [0]\n0.wear.leather = 'red'\n");
    let m = &i.materials[0];
    assert_eq!((i.key(m.table), i.string(m.over.unwrap()).unwrap().as_ref(), m.roles.len()), ("red", "leather", 1));
    assert_eq!(i.string(i.components[0].material.unwrap()).unwrap(), "red");
    assert_eq!(i.string(i.pieces[0].material.unwrap()).unwrap(), "metal");
    let wear = i.options[0].content[0].wear[0];
    assert_eq!((i.key(wear), i.string(wear).unwrap().as_ref()), ("leather", "red"));
    assert_eq!(i.unread.iter().map(|u| i.key(*u)).collect::<Vec<_>>(), ["shine"]);
}

#[test]
fn a_preamble_key_is_set_in_place_added_in_the_derive_s_order_or_cleared() {
    use edit::preamble;
    let intent = "format = 1\nid = \"1\"\nversion = \"1.0.0\"\n\n[part.0]\ndiffuse = \"a.dds\"\n";
    let named = preamble(intent, "author", Some("\"Kira\""));
    assert_eq!(named, "format = 1\nid = \"1\"\nauthor = \"Kira\"\nversion = \"1.0.0\"\n\n[part.0]\ndiffuse = \"a.dds\"\n");
    let renamed = preamble(&named, "author", Some("\"Lynn\""));
    assert!(renamed.contains("author = \"Lynn\"") && !renamed.contains("Kira"));
    assert_eq!(preamble(&named, "author", None), intent);
    assert_eq!(preamble(intent, "author", None), intent);
    assert_eq!(preamble("id = { a = 1 }\n", "id", None), "");
    assert_eq!(preamble("[part.0]\n", "name", Some("\"x\"")), "name = \"x\"\n\n[part.0]\n");
    assert_eq!(preamble("\u{feff}format = 1", "author", Some("\"K\"")), "\u{feff}format = 1\nauthor = \"K\"\n");
    assert_eq!(preamble("\u{feff}[part.0]\n", "format", Some("1")), "\u{feff}format = 1\n\n[part.0]\n");
    assert_eq!(preamble("format = 1\r\nid = \"1\"\r\n", "author", Some("\"K\"")), "format = 1\r\nid = \"1\"\r\nauthor = \"K\"\r\n");
    assert_eq!(preamble("format = 1\n", "format", Some("1")), "format = 1\n");
}

#[test]
fn a_mesh_key_is_set_where_its_table_states_it_in_any_spelling_or_in_a_table_added_at_the_end() {
    use edit::mesh;
    assert_eq!(mesh("format = 1\n\n[mesh.body]\nmodel = \"a.glb\"\n", "body", "model", "\"b.glb\""), "format = 1\n\n[mesh.body]\nmodel = \"b.glb\"\n");
    assert_eq!(mesh("format = 1\nmesh.body.model = \"a.glb\"\n", "body", "model", "\"b.glb\""), "format = 1\nmesh.body.model = \"b.glb\"\n");
    assert_eq!(mesh("[mesh.body]\nscale = 1.1\n\n[part.0]\n", "body", "model", "\"a.glb\""), "[mesh.body]\nscale = 1.1\nmodel = \"a.glb\"\n\n[part.0]\n");
    assert_eq!(mesh("mesh = { hair = { model = \"h.glb\" } }\n", "body", "model", "\"b.glb\""), "mesh = { hair = { model = \"h.glb\" }, body.model = \"b.glb\" }\n");
    assert_eq!(mesh("format = 1\r\n", "Long Hair", "model", "\"h.glb\""), "format = 1\r\n\r\n[mesh.\"Long Hair\"]\r\nmodel = \"h.glb\"\r\n");
}

#[test]
fn a_string_value_or_a_file_a_colour_space_is_stated_for_is_renamed_wherever_it_is_written_by_the_keys_it_lies_under_and_every_other_byte_kept() {
    use edit::renamed;
    let intent = "format = 1 # mine\n\n[color_space]\n\"a.png\" = \"srgb\"\nb = \"linear\"\n\n[part.0]\ndiffuse = \"a.png\"\nlightmap = 'b.dds'\n\n[option.Coat]\nwear = { \"0\" = { diffuse = \"a.png\" }, list = [\"a.png\", \"c.dds\"] }\n\n[finish.Oil]\nshine = { diffuse = \"a.png\" }\n";
    let to_dds = |keys: &[&str], value: &str| value.strip_suffix(".png").filter(|_| keys[0] != "finish" && keys.last() == Some(&"diffuse")).map(|stem| format!("/{stem}.dds"));
    let spaced = |file: &str| file.strip_suffix(".png").map_or_else(Vec::new, |stem| vec![format!("/{stem}.dds")]);
    assert_eq!(
        renamed(intent, to_dds, spaced).unwrap(),
        "format = 1 # mine\n\n[color_space]\n\"/a.dds\" = \"srgb\"\nb = \"linear\"\n\n[part.0]\ndiffuse = \"/a.dds\"\nlightmap = 'b.dds'\n\n[option.Coat]\nwear = { \"0\" = { diffuse = \"/a.dds\" }, list = [\"a.png\", \"c.dds\"] }\n\n[finish.Oil]\nshine = { diffuse = \"a.png\" }\n"
    );
    assert_eq!(renamed(intent, |_, _| None, |_| Vec::new()).unwrap(), intent);
    let both = renamed(intent, |_, _| None, |file| if file == "a.png" { vec!["a.png".into(), "a.dds".into()] } else { Vec::new() }).unwrap();
    assert_eq!(both, intent.replace("b = \"linear\"\n", "b = \"linear\"\n\"a.dds\" = \"srgb\"\n"));
    let spaces = |rows: &str| renamed(&format!("[color_space]\n{rows}"), |_, _| None, |file| if file.eq_ignore_ascii_case("a.png") { vec!["a.dds".into()] } else { Vec::new() }).unwrap();
    assert_eq!(spaces("\"a.png\" = \"srgb\"\n\"A.png\" = \"linear\"\n"), "[color_space]\n\"a.dds\" = \"srgb\"\n");
    assert_eq!(spaces("\"A.dds\" = \"linear\"\n\"a.png\" = \"srgb\"\n"), "[color_space]\n\"a.dds\" = \"srgb\"\n");
    let rows = "[material.Wet]\ninputs.ps-t5 = [{ when = 'x', value = \"a.png\" }]\n";
    assert_eq!(renamed(rows, |keys, _| (keys == ["material", "Wet", "inputs", "ps-t5", "", "value"]).then(|| "b.png".into()), |_| Vec::new()).unwrap(), rows.replace("a.png", "b.png"));
}

#[test]
fn every_key_the_table_in_names_declares_is_one_the_reader_reads() {
    use stave_schema::{Free, Seg::{Lit, Name, Number}, PREAMBLE_NAMED, SHAPES_NAMED};
    let mut text: String = PREAMBLE_NAMED.named().map(|(key, _)| format!("{key} = {}\n", if key == "format" { "1" } else { "\"v\"" })).collect();
    let mut strays = 0;
    for shape in SHAPES_NAMED {
        let name: Vec<&str> = shape.path.iter().map(|s| match s { Lit(lit) => *lit, Name => "x", Number => "0" }).collect();
        match shape.double {
            true => text.push_str(&format!("\n[[{}]]\n", name.join("."))),
            false => text.push_str(&format!("\n[{}]\n", name.join("."))),
        }
        text.extend(shape.keys.named().map(|(key, _)| format!("{key} = \"v\"\n")));
        match shape.keys.free {
            Free::Any(_) => text.push_str("anything = \"v\"\n"),
            Free::Wear(_) => text.push_str("wear.x = { diffuse = \"v\", sheen = \"v\" }\n"),
            Free::Words(_) => text.push_str("sheen = \"v\"\n"),
            Free::None => {}
        }
        if !matches!(shape.keys.free, Free::Any(_)) {
            text.push_str("Stray = \"v\"\n");
            strays += 1;
        }
    }
    let read = crate::Intent::read(&text);
    let unread: Vec<String> = read.unread.iter().map(|u| read.tree.dotted(*u)).collect();
    assert!(unread.len() == strays && unread.iter().all(|u| u.ends_with(".Stray")), "{unread:?}\n{text}");
    let ahead = SHAPES_NAMED.iter().filter(|shape| !matches!(shape.keys.free, Free::None | Free::Any(_))).count();
    assert!(read.ahead.len() == ahead && read.ahead.iter().all(|at| read.key(*at) == "sheen"), "{text}");
}

#[test]
fn only_a_string_spelled_as_a_word_no_block_names_or_its_own_keys_misspell_is_ahead_on_a_part_a_material_or_a_wear() {
    let i = Intent::read("[part.body]\nsheen = \"a.dds\"\nt5 = \"b.dds\"\nshine = 1\nwhen = \"hat\"\nmateral = \"red\"\n\n[material.red]\nblnd = \"alpha\"\nfluff = \"f.dds\"\n\n[piece.coat]\nsheen = \"c.dds\"\n\n[[rule]]\nwhen = \"hat\"\nwear.body = { over = \"m\", Sheen = \"d.dds\", fluff = \"e.dds\", gloss = 2 }\n");
    let names = |ids: &[Id]| ids.iter().map(|at| i.tree.dotted(*at)).collect::<Vec<_>>();
    assert_eq!(names(&i.ahead), ["part.body.sheen", "material.red.fluff", "rule.wear.body.fluff"]);
    assert_eq!(names(&i.unread), ["part.body.t5", "part.body.shine", "part.body.when", "part.body.materal", "material.red.blnd", "piece.coat.sheen"]);
}

#[test]
fn a_removal_names_an_underlayer_and_an_adjustment_cannot() {
    let i = Intent::read("[remove.shadow]\nunderlayer = \"skirt shadow\"\n\n[adjust.shirt]\nunderlayer = \"black shirt\"\n");
    assert_eq!(i.removes[0].underlayer.and_then(|at| i.string(at)).as_deref(), Some("skirt shadow"));
    assert_eq!((i.adjusts[0].underlayer, i.unread.len()), (None, 1));
}

#[test]
fn a_table_of_rows_stated_as_no_table_is_unread_whole_and_an_expression_is_claimed_with_each_stray_key_of_it_its_drifts_and_its_steps() {
    let i = Intent::read("look = 1\nslider = 2\nexpression = 3\ncolor_space = \"srgb\"\nfinish = 4\n");
    assert_eq!((i.unread.iter().map(|u| i.key(*u)).collect::<Vec<_>>(), i.looks.len() + i.sliders.len() + i.expressions.len() + i.spaces.len() + i.finishes.len()), (vec!["look", "slider", "expression", "color_space", "finish"], 0));
    let i = Intent::read("[expression]\nBare = 2\n\n[expression.Coy]\nkeys = { B_Happy = 1.0 }\ntakes = 1\nnote = 1\nvaries = [{ to = \"Wink\", every = [2, 4], hold = 1, often = 2 }, 7]\n\n[expression.Lick]\nsteps = [{ to = \"Wink\", keys = {}, takes = 1, hold = 1, slow = 1 }]\nends = \"loop\"\n\n[slider.s]\ndrives = []\n");
    assert_eq!(i.expressions.iter().map(|at| i.key(*at)).collect::<Vec<_>>(), ["Coy", "Lick"]);
    assert_eq!(i.unread.iter().map(|u| i.tree.dotted(*u)).collect::<Vec<_>>(), ["expression.Bare", "expression.Coy.note", "expression.Coy.varies.often", "expression.Lick.steps.slow"]);
}

#[test]
fn a_finish_is_claimed_with_each_stray_key_of_it_and_a_key_a_later_build_reads_is_left_to_the_reader() {
    let i = Intent::read("[finish]\nBare = 2\n\n[finish.oil]\nlike = \"oil\"\nrim = { width = 0.2 }\nglow = 1\n");
    assert_eq!(i.finishes.iter().map(|at| i.key(*at)).collect::<Vec<_>>(), ["oil"]);
    assert_eq!(i.unread.iter().map(|u| i.tree.dotted(*u)).collect::<Vec<_>>(), ["finish.Bare", "finish.oil.glow"]);
}

#[test]
fn each_condition_occurs_once_even_under_a_quoted_piece_or_inside_a_step() {
    let i = Intent::read(r#"[piece."coat.long"]
cut = "hat"
[piece.trim]
cut = true
[when]
warm = "hat"
[option.hat]
names.when = "caption"
[look.cold]
steps = [[[{ when = "warm", hat = "on" }]]]
[material.coat]
inputs.t0 = [{ when = "not hat", value = "a" }]
[[rule]]
when = "hat"
"#);
    let found = i.conditions().map(|(site, at)| (site, i.string(at).unwrap())).collect::<Vec<_>>();
    use crate::Site::*;
    assert_eq!(found, [(Other, "hat"), (Definition, "hat"), (Control, "warm"), (Other, "not hat"), (Other, "hat")].map(|(s, v)| (s, v.into())));
}

#[test]
fn a_batch_orders_new_keys_shares_headers_and_refuses_a_bad_last_change() {
    use crate::edit::{batch, Change::*, Failure};
    use stave_doc::Conflict;
    let it = Intent::read("format = 98\r\n[mesh.a]\r\nscale = 1 # keep\r\n");
    let changes = [Preamble("author", Some("'A'")), Preamble("name", Some("'N'")), Mesh("z", "scale", "3"),
        Mesh("b", "scale", "2"), Mesh("z", "when", "'hat'")];
    let out = batch(&it, &changes).unwrap();
    assert_eq!(out, "format = 98\r\nname   = 'N'\r\nauthor = 'A'\r\n[mesh.a]\r\nscale = 1 # keep\r\n\r\n[mesh.z]\r\nscale = 3\r\nwhen = 'hat'\r\n\r\n[mesh.b]\r\nscale = 2\r\n");
    assert!(matches!(batch(&it, &[Mesh("a", "scale", "1")]), Ok(std::borrow::Cow::Borrowed(_))));
    assert_eq!(batch(&it, &[Remove(&["mesh", "a"]), Mesh("b", "scale", "[")]), Err(Failure::At(1, Conflict::InvalidValue)));
    assert_eq!(batch(&it, &[Preamble("name", None), Remove(&["name"])]), Err(Failure::Missing(1)));
    let mixed = [Set(&["mesh", "b", "when"], "'hat'"), Mesh("b", "scale", "2"), Remove(&["mesh", "a"]), Remove(&["mesh", "a"])];
    assert_eq!(batch(&it, &mixed).unwrap(), "format = 98\r\n\r\n[mesh.b]\r\nwhen = 'hat'\r\nscale = 2\r\n");
    assert_eq!(batch(&it, &[Remove(&["mesh", "a"]), Mesh("a", "scale", "2")]), Err(Failure::Together(Conflict::Overlap)));
}
