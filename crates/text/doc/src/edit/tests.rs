// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn edited(src: &str, change: impl Fn(&Tree<'_>, &mut Edits<'_, '_>)) -> String {
    let doc = Document::parse(src);
    let tree = Tree::of(&doc);
    let mut edits = Edits::new(&doc, &tree);
    change(&tree, &mut edits);
    edits.apply().expect("no two changes meet")
}

fn at(tree: &Tree<'_>, path: &[&str]) -> Id {
    tree.path(tree.root(), path).unwrap_or_else(|| panic!("{path:?}"))
}

fn means(a: &str, b: &str) {
    let (a_, b_): (toml::Value, toml::Value) = (toml::from_str(a).unwrap_or_else(|e| panic!("{e}\n{a}")), toml::from_str(b).unwrap());
    assert_eq!(a_, b_, "\n{a}\n---\n{b}");
}

const SPELLINGS: [&str; 5] = [
    "[option.hair]\nchoices = [0, 1]\n\n[option.hair.0]\nshow = [\"a\"] # kept\n",
    "[option.hair]\nchoices = [0, 1]\n0.show = [\"a\"] # kept\n",
    "[option.hair]\nchoices = [0, 1]\n0 = { show = [\"a\"] } # kept\n",
    "option.hair.choices = [0, 1]\noption.hair.0.show = [\"a\"] # kept\n",
    "[option]\nhair = { choices = [0, 1], 0 = { show = [\"a\"] } } # kept\n",
];

#[test]
fn a_value_set_or_added_lands_where_its_table_is_written_in_every_spelling() {
    let want = "[option.hair]\nchoices = [0, 1]\n\n[option.hair.0]\nshow = [\"b\"]\nwear.body = { t0 = \"x\" }\n";
    for src in SPELLINGS {
        let out = edited(src, |tree, e| {
            let zero = at(tree, &["option", "hair", "0"]);
            assert!(e.set(zero, &["show"], "[\"b\"]"));
            assert!(e.set(zero, &["wear", "body"], "{ t0 = \"x\" }"));
        });
        means(&out, want);
        assert!(out.contains("# kept"), "{out}");
    }
    let below = "[fruit]\napple.color = \"red\"\n\n[fruit.apple.texture]\nsmooth = true\n";
    let out = edited(below, |tree, e| assert!(e.set(at(tree, &["fruit", "apple"]), &["taste"], "1")));
    assert_eq!(out, "[fruit]\napple.color = \"red\"\napple.taste = 1\n\n[fruit.apple.texture]\nsmooth = true\n");
}

#[test]
fn a_line_added_under_a_header_takes_its_neighbours_indent_and_alignment() {
    let src = "[a]\n  kind    = \"cycle\"\n  diffuse = 1\n\n[b]\n";
    let out = edited(src, |tree, e| {
        let a = at(tree, &["a"]);
        assert!(e.set(a, &["key"], "2"));
        assert!(e.set(a, &["normalmap"], "3"));
    });
    assert_eq!(out, "[a]\n  kind    = \"cycle\"\n  diffuse = 1\n  key     = 2\n  normalmap = 3\n\n[b]\n");
}

#[test]
fn a_plain_key_added_to_a_table_goes_above_its_dotted_lines() {
    let src = "[option.hair]\nkind    = \"cycle\"\n0.show  = [\"a\"]\n";
    let out = edited(src, |tree, e| assert!(e.set(at(tree, &["option", "hair"]), &["name"], "\"Hair\"")));
    assert_eq!(out, "[option.hair]\nkind    = \"cycle\"\nname    = \"Hair\"\n0.show  = [\"a\"]\n");
}

#[test]
fn a_key_added_to_a_table_only_headers_below_it_name_opens_its_own_header_above_them() {
    let src = "format = 25\n\n[option.hair.0.wear]\nbody = 1\n";
    let out = edited(src, |tree, e| assert!(e.set(at(tree, &["option", "hair", "0"]), &["show"], "[\"a\"]")));
    assert_eq!(out, "format = 25\n\n[option.hair.0]\nshow = [\"a\"]\n\n[option.hair.0.wear]\nbody = 1\n");
    let top = edited(src, |tree, e| assert!(e.set(tree.root(), &["id"], "\"x\"")));
    assert_eq!(top, "format = 25\nid     = \"x\"\n\n[option.hair.0.wear]\nbody = 1\n");
    let bare = edited("[a]\n", |tree, e| assert!(e.set(tree.root(), &["id"], "\"x\"")));
    assert_eq!(bare, "id = \"x\"\n\n[a]\n");
    let deeper = edited(src, |tree, e| {
        assert!(e.set(tree.root(), &["option", "hair", "1", "show"], "[\"b\"]"));
        assert!(e.set(tree.root(), &["option", "hair", "1", "name"], "\"B\""));
    });
    assert_eq!(deeper, "format = 25

[option.hair.1]
show = [\"b\"]
name = \"B\"

[option.hair.0.wear]
body = 1
");
}

#[test]
fn a_table_the_root_lacks_opens_one_header_at_the_end_unless_the_file_dots_it() {
    let src = "name = \"x\"\nid   = \"y\"\n\n[part.0]\ndiffuse = \"a.dds\"\n";
    let out = edited(src, |tree, e| {
        assert!(e.set(tree.root(), &["finish", "oil", "like"], "\"oil\""));
        assert!(e.set(tree.root(), &["finish", "oil", "on"], "[\"0\"]"));
        assert!(e.set(tree.root(), &["finish", "wet", "like"], "\"wet\""));
    });
    assert_eq!(out, format!("{src}\n[finish.oil]\nlike = \"oil\"\non = [\"0\"]\n\n[finish.wet]\nlike = \"wet\"\n"));
    let empty = edited("", |tree, e| assert!(e.set(tree.root(), &["finish", "oil", "like"], "\"oil\"")));
    assert_eq!(empty, "[finish.oil]\nlike = \"oil\"\n");
    let whole = edited("", |tree, e| assert!(e.set(tree.root(), &["part", "main 0"], "{ mesh = \"main\", on.x = 1 }")));
    assert_eq!(whole, "[part.\"main 0\"]\nmesh = \"main\"\non.x = 1\n");
    let dotted = "name = \"x\"\nfinish.wet.like = \"wet\"\n";
    let out = edited(dotted, |tree, e| assert!(e.set(tree.root(), &["finish", "oil", "like"], "\"oil\"")));
    assert_eq!(out, "name = \"x\"\nfinish.wet.like = \"wet\"\nfinish.oil.like = \"oil\"\n");
}

#[test]
fn a_key_that_holds_a_value_on_the_way_is_not_set_and_a_table_set_to_a_value_is_replaced_by_it() {
    let src = "[a]\nb = 1\n\n[a.c]\nd = 2\n";
    assert_eq!(edited(src, |tree, e| assert!(!e.set(at(tree, &["a"]), &["b", "x"], "1"))), src);
    assert_eq!(edited(src, |tree, e| assert!(e.set(at(tree, &["a"]), &["c"], "[1, 2]"))), "[a]\nb = 1\nc = [1, 2]\n");
    let dotted = "[a]\nc.x = 1\nc.y = 2\nz = 3\n";
    assert_eq!(edited(dotted, |tree, e| assert!(e.set(at(tree, &["a"]), &["c"], "{ w = 0 }"))), "[a]\nz = 3\nc = { w = 0 }\n");
    let inline = "x = { a.b = 1 }\n";
    assert_eq!(edited(inline, |tree, e| assert!(!e.set(at(tree, &["x"]), &["a"], "2"))), inline);
}

#[test]
fn a_value_added_before_or_after_an_item_keeps_the_arrays_other_bytes() {
    let src = "a = [ \"x\", 'y' ] # note\n";
    let out = edited(src, |tree, e| {
        let a = at(tree, &["a"]);
        e.add_before(tree.children(a).next().unwrap(), "\"w\"");
        e.add_after(tree.children(a).nth(1).unwrap(), "\"z\"");
    });
    assert_eq!(out, "a = [ \"w\", \"x\", 'y', \"z\" ] # note\n");
}

#[test]
fn an_entry_added_to_an_inline_table_follows_the_last_that_stays_however_it_is_laid_out() {
    let cases: [(&str, &[&str], &str); 9] = [
        ("{ a = 1 }", &[], "{ a = 1, b = 2, c = 3 }"),
        ("{ a = 1, }", &[], "{ a = 1, b = 2, c = 3, }"),
        ("{ a = 1 # kept, too\n}", &[], "{ a = 1, b = 2, c = 3 # kept, too\n}"),
        ("{\n  z = 0,\n  a = 1 # kept\n}", &[], "{\n  z = 0,\n  a = 1, # kept\n  b = 2,\n  c = 3\n}"),
        ("{\n  a = 1, # kept\n}", &[], "{\n  a = 1, # kept\n  b = 2,\n  c = 3,\n}"),
        ("{ a = 1 }", &["a"], "{ b = 2, c = 3 }"),
        ("{ a = 1, z = 0 }", &["z"], "{ a = 1, b = 2, c = 3 }"),
        ("{\n  a = 1,\n  z = 0,\n}", &["z"], "{\n  a = 1,\n  b = 2,\n  c = 3,\n}"),
        ("{}", &[], "{ b = 2, c = 3 }"),
    ];
    for (table, gone, want) in cases {
        let out = edited(&format!("x = {table}\n"), |tree, e| {
            gone.iter().for_each(|key| e.remove(at(tree, &["x", key])));
            assert!(e.set(at(tree, &["x"]), &["b"], "2") && e.set(at(tree, &["x"]), &["c"], "3") && !e.is_empty());
        });
        assert_eq!(out, format!("x = {want}\n"));
    }
}

#[test]
fn an_item_added_to_an_array_written_a_line_an_item_gets_a_line_of_its_own_ending_in_its_note() {
    let src = "a = [\n  { id = \"x\" }, # x\n  { id = \"y\" } # y\n]\nb = []\nc = [\n  # none yet\n]\nd = [1, 2]\n";
    let out = edited(src, |tree, e| {
        e.add_noted_line_before(tree.children(at(tree, &["a"])).nth(1).unwrap(), "{ id = \"w\" }", "new");
        e.push(at(tree, &["a"]), "{ id = \"z\" }");
        e.push_noted(at(tree, &["b"]), "1", "one");
        e.push(at(tree, &["c"]), "1");
        e.push_noted(at(tree, &["d"]), "3", "lost on a line of several");
    });
    assert_eq!(
        out,
        "a = [\n  { id = \"x\" }, # x\n  { id = \"w\" }, # new\n  { id = \"y\" }, # y\n  { id = \"z\" },\n]\nb = [\n  1, # one\n]\nc = [\n  # none yet\n  1,\n]\nd = [1, 2, 3]\n"
    );
}

#[test]
fn a_removed_key_takes_its_line_or_its_item_and_one_comma() {
    let src = "[a]\nx = 1\ny = { p = 1, q = 2, r = 3 }\nz = [\n  \"m\", # m\n  \"n\",\n]\nw = { only = 1 }\n";
    let out = edited(src, |tree, e| {
        e.remove(at(tree, &["a", "x"]));
        e.remove(at(tree, &["a", "y", "q"]));
        e.remove(at(tree, &["a", "y", "r"]));
        e.remove(tree.children(at(tree, &["a", "z"])).nth(1).unwrap());
        e.remove(at(tree, &["a", "w", "only"]));
    });
    assert_eq!(out, "[a]\ny = { p = 1 }\nz = [\n  \"m\", # m\n]\nw = {}\n");
}

#[test]
fn a_removed_table_takes_every_line_and_block_that_states_it() {
    for src in SPELLINGS.iter().chain(&["[option.hair]\nchoices = [0, 1]\n\n[option.hair.0]\nshow = [\"a\"]\nwear.body = 1\n\n[option.hair.0.wear.face]\nt0 = 2\n"]) {
        let out = edited(src, |tree, e| e.remove(at(tree, &["option", "hair", "0"])));
        means(&out, "[option.hair]\nchoices = [0, 1]\n");
    }
    let blocks = "[a]\nx = 1\n\n[a.b]\ny = 2\n\n[c]\nz = 3\n";
    assert_eq!(edited(blocks, |tree, e| e.remove(at(tree, &["a"]))), "[c]\nz = 3\n");
    assert_eq!(edited(blocks, |tree, e| e.remove(at(tree, &["c"]))), "[a]\nx = 1\n\n[a.b]\ny = 2\n");
}

#[test]
fn a_table_renamed_is_renamed_in_every_header_and_dotted_key_that_names_it() {
    for src in SPELLINGS.iter().chain(&["[option.hair]\nchoices = [0, 1]\n0.show = [\"a\"]\n0.wear.body = 1\n\n[option.hair.0.wear.face]\nt0 = 2\n"]) {
        let out = edited(src, |tree, e| e.rename(at(tree, &["option", "hair", "0"]), "\"Short Hair\""));
        let doc = Document::parse(&out);
        let tree = Tree::of(&doc);
        assert!(tree.faults().is_empty(), "{out}");
        assert!(tree.path(tree.root(), &["option", "hair", "0"]).is_none(), "{out}");
        assert!(tree.path(tree.root(), &["option", "hair", "Short Hair", "show"]).is_some(), "{out}");
    }
    let array = edited("[[mesh]]\nname = 1\n[mesh.component.0]\nx = 1\n", |tree, e| e.rename(at(tree, &["mesh"]), "m"));
    assert_eq!(array, "[[m]]\nname = 1\n[m.component.0]\nx = 1\n");
}

#[test]
fn a_table_duplicated_is_stated_again_under_its_new_key_as_the_original_is_spelled() {
    let header = edited("[piece.Coat]\nwhen = 'hair is 1'\n\n[x]\n", |tree, e| assert!(e.duplicate(at(tree, &["piece", "Coat"]), "0/Braid")));
    assert_eq!(header, "[piece.Coat]\nwhen = 'hair is 1'\n\n[piece.\"0/Braid\"]\nwhen = 'hair is 1'\n\n[x]\n");
    let inline = edited("[piece]\nCoat = { when = 'hair is 1' }\n", |tree, e| assert!(e.duplicate(at(tree, &["piece", "Coat"]), "0/Braid")));
    assert_eq!(inline, "[piece]\nCoat = { when = 'hair is 1' }\n\"0/Braid\" = { when = 'hair is 1' }\n");
    let below = "[piece.Coat]\nwhen = 'hair is 1'\n\n[piece.Coat.x]\ny = 1\n";
    assert_eq!(edited(below, |tree, e| assert!(!e.duplicate(at(tree, &["piece", "Coat"]), "0/Braid"))), below);
}

#[test]
fn changes_that_reach_the_same_bytes_are_refused_and_removals_inside_one_another_are_one() {
    let src = "a = { x = 1 }\nb = 2\n";
    let doc = Document::parse(src);
    let tree = Tree::of(&doc);
    let mut e = Edits::new(&doc, &tree);
    e.replace(at(&tree, &["b"]), "3");
    e.replace(at(&tree, &["b"]), "4");
    assert_eq!(e.apply(), None);
    let out = edited(src, |tree, e| {
        e.remove(at(tree, &["a", "x"]));
        e.remove(at(tree, &["a"]));
        e.add_after(at(tree, &["b"]), "5");
    });
    assert_eq!(out, "b = 2, 5\n");
}

#[test]
fn a_key_rekeyed_is_spelled_anew_quoted_where_toml_needs_it_and_one_spelled_as_it_is_kept() {
    let src = "[color_space]\n\"a.png\" = \"srgb\" # kept\n";
    assert_eq!(edited(src, |tree, e| e.rekey(at(tree, &["color_space", "a.png"]), "Body/b c.png")), "[color_space]\n\"Body/b c.png\" = \"srgb\" # kept\n");
    assert_eq!(edited(src, |tree, e| e.rekey(at(tree, &["color_space", "a.png"]), "a.png")), src);
}
