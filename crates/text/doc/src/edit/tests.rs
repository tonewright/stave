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
    refused(src, |tree, e| assert!(!e.set(at(tree, &["a"]), &["b", "x"], "1") && !e.is_empty()));
    assert_eq!(edited(src, |tree, e| assert!(e.set(at(tree, &["a"]), &["c"], "[1, 2]"))), "[a]\nb = 1\nc = [1, 2]\n");
    let dotted = "[a]\nc.x = 1\nc.y = 2\nz = 3\n";
    assert_eq!(edited(dotted, |tree, e| assert!(e.set(at(tree, &["a"]), &["c"], "{ w = 0 }"))), "[a]\nz = 3\nc = { w = 0 }\n");
    let inline = "x = { a.b = 1 }\n";
    refused(inline, |tree, e| assert!(!e.set(at(tree, &["x"]), &["a"], "2")));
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
        e.push_noted(at(tree, &["b"]), "2", "two");
    });
    assert_eq!(
        out,
        "a = [\n  { id = \"x\" }, # x\n  { id = \"w\" }, # new\n  { id = \"y\" }, # y\n  { id = \"z\" },\n]\nb = [\n  1, # one\n  2, # two\n]\nc = [\n  # none yet\n  1,\n]\nd = [1, 2, 3]\n"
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
    let both = edited("[a.one]\nx = 1\n[a.two]\ny = 2\n", |tree, e| {
        e.rekey(at(tree, &["a", "one"]), "two");
        e.rekey(at(tree, &["a", "two"]), "one");
        e.rekey(at(tree, &["a"]), "b");
    });
    assert_eq!(both, "[b.two]\nx = 1\n[b.one]\ny = 2\n");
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
    refused(below, |tree, e| assert!(!e.duplicate(at(tree, &["piece", "Coat"]), "0/Braid")));
}

#[test]
fn changes_that_reach_the_same_bytes_are_refused_and_removals_inside_one_another_are_one() {
    let src = "a = { x = 1 }\nb = [2]\n";
    let doc = Document::parse(src);
    let tree = Tree::of(&doc);
    let mut e = Edits::new(&doc, &tree);
    e.replace(at(&tree, &["b"]), "3");
    e.replace(at(&tree, &["b"]), "4");
    assert_eq!(e.apply(), None);
    let out = edited(src, |tree, e| {
        e.remove(at(tree, &["a", "x"]));
        e.remove(at(tree, &["a"]));
        e.add_after(tree.children(at(tree, &["b"])).next().unwrap(), "5");
    });
    assert_eq!(out, "b = [2, 5]\n");
}

fn refused(src: &str, change: impl Fn(&Tree<'_>, &mut Edits<'_, '_>)) {
    let doc = Document::parse(src);
    let tree = Tree::of(&doc);
    let mut edits = Edits::new(&doc, &tree);
    change(&tree, &mut edits);
    assert_eq!(edits.apply(), None, "{src}");
}

#[test]
fn a_value_or_name_that_does_not_read_is_refused_whatever_the_file_held() {
    let src = "a = tru\nb = [\n  1,\n]\n\n[c.d]\nx = 1\n";
    for value in ["0xF", "-2", "1_000", "+1.5e-2"] {
        assert_eq!(edited("a=1", |tree, e| e.replace(at(tree, &["a"]), value)), format!("a={value}"));
    }
    for value in ["01", "1e", "0x", "+2__0", "[1", "", "1 2", "{ x = 1, x = 2 }", "{ x = 1 } y", "1\n[z]", "\"\"\"x\"\"\""] {
        refused(src, |tree, e| e.replace(at(tree, &["a"]), value));
        refused(src, |tree, e| e.push(at(tree, &["b"]), value));
        refused(src, |tree, e| e.add_line_before(tree.children(at(tree, &["b"])).next().unwrap(), value));
        for keys in [["new"].as_slice(), &["c", "new"], &["new", "new"]] {
            refused(src, |tree, e| assert!(e.set(tree.root(), keys, value)));
        }
        refused(src, |_, e| assert!(e.set_in_order("id", value, &["a"])));
    }
    refused(src, |tree, e| e.rename(at(tree, &["c"]), "x.y"));
    refused(src, |tree, e| e.rename(at(tree, &["a"]), "x = 2 #"));
    refused(src, |tree, e| e.push_noted(at(tree, &["b"]), "2", "two\n  3, # three"));
    refused(src, |_, e| e.append("[z]\nx = tru\n"));
    assert_eq!(edited(src, |tree, e| e.remove(at(tree, &["b"]))), "a = tru\n\n[c.d]\nx = 1\n");
    assert_eq!(edited("a = 1\nstray", |_, e| e.append("[z]\n")), "a = 1\nstray\n[z]\n");
}

#[test]
fn a_name_two_changes_give_or_another_key_has_is_refused_unless_that_key_goes() {
    for src in SPELLINGS {
        let zero = |tree: &Tree<'_>| at(tree, &["option", "hair", "0"]);
        refused(src, |tree, e| assert!(e.set(zero(tree), &["name"], "1") && e.set(zero(tree), &["name"], "2")));
        refused(src, |tree, e| assert!(e.set(zero(tree), &["name"], "1") && e.set(zero(tree), &["name", "x"], "2")));
        refused(src, |tree, e| assert!(e.duplicate(zero(tree), "choices")));
        refused(src, |tree, e| assert!(e.duplicate(zero(tree), "1") && e.duplicate(zero(tree), "1")));
        refused(src, |tree, e| e.rename(zero(tree), "choices"));
        refused(src, |tree, e| e.rekey(zero(tree), "choices"));
        let swapped = edited(src, |tree, e| {
            e.rename(at(tree, &["option", "hair", "choices"]), "0");
            e.rename(zero(tree), "choices");
        });
        means(&swapped, "[option.hair]\n0 = [0, 1]\nchoices.show = [\"a\"]\n");
    }
    for tables in ["[hair.x]\n[fur.y]\n", "hair.x = 1\nfur.y = 2\n", "[[hair]]\n[[fur]]\n"] {
        refused(tables, |tree, e| e.rename(at(tree, &["hair"]), "fur"));
        refused(tables, |tree, e| {
            e.rename(at(tree, &["hair"]), "wool");
            e.rename(at(tree, &["fur"]), "wool");
        });
        refused(tables, |tree, e| {
            e.rename(at(tree, &["hair"]), "wool");
            assert!(e.set(tree.root(), &["wool", "z"], "1"));
        });
    }
    refused("", |tree, e| assert!(e.set(tree.root(), &["a", "b"], "{ x = 1 }") && e.set(tree.root(), &["a", "b"], "{ y = 1 }")));
    let faulty = "a = 1\na = 2\nb = 3\n";
    refused(faulty, |tree, e| {
        e.remove(at(tree, &["a"]));
        assert!(e.set(tree.root(), &["c"], "1") && e.set(tree.root(), &["c"], "2"));
    });
}

#[test]
fn a_change_inside_what_another_removes_is_refused_in_every_spelling_whichever_comes_first() {
    type Change = fn(&Tree<'_>, &mut Edits<'_, '_>);
    let zero = |tree: &Tree<'_>| at(tree, &["option", "hair", "0"]);
    let show = |tree: &Tree<'_>| at(tree, &["option", "hair", "0", "show"]);
    let changes: [Change; 5] = [
        |tree, e| assert!(e.set(at(tree, &["option", "hair", "0"]), &["name"], "1")),
        |tree, e| assert!(e.set(at(tree, &["option", "hair", "0"]), &["show"], "[\"b\"]")),
        |tree, e| e.push(at(tree, &["option", "hair", "0", "show"]), "\"b\""),
        |tree, e| e.add_after(tree.children(at(tree, &["option", "hair", "0", "show"])).next().unwrap(), "\"b\""),
        |tree, e| e.rename(at(tree, &["option", "hair", "0", "show"]), "shown"),
    ];
    for src in SPELLINGS {
        for change in changes {
            refused(src, |tree, e| {
                e.remove(zero(tree));
                change(tree, e);
            });
            refused(src, |tree, e| {
                change(tree, e);
                e.remove(zero(tree));
            });
        }
        let beside = edited(src, |tree, e| {
            e.remove(show(tree));
            assert!(e.set(zero(tree), &["name"], "1"));
        });
        means(&beside, "[option.hair]\nchoices = [0, 1]\n0.name = 1\n");
    }
}

#[test]
fn a_change_inside_a_value_another_writes_over_is_refused() {
    let src = "a = { x = 1, z = [1] }\n\n[b]\nx = 1\n";
    type Change = fn(&Tree<'_>, &mut Edits<'_, '_>);
    let inside: [Change; 5] = [
        |tree, e| e.remove(at(tree, &["a", "x"])),
        |tree, e| e.replace(at(tree, &["a", "x"]), "2"),
        |tree, e| e.push(at(tree, &["a", "z"]), "2"),
        |tree, e| assert!(e.set(at(tree, &["a"]), &["y"], "2")),
        |tree, e| e.replace(at(tree, &["a"]), "7"),
    ];
    for change in inside {
        refused(src, |tree, e| {
            assert!(e.set(tree.root(), &["a"], "{ x = 1, y = 2 }"));
            change(tree, e);
        });
    }
    refused(src, |tree, e| {
        assert!(e.set(tree.root(), &["b"], "1"));
        e.rename(at(tree, &["b"]), "c");
    });
}

#[test]
fn a_key_added_and_a_table_copied_take_the_new_name_of_a_table_renamed_beside_them() {
    for src in SPELLINGS.iter().chain(&["[option.hair.0]\nshow = [\"a\"]\n"]) {
        let out = edited(src, |tree, e| {
            let hair = at(tree, &["option", "hair"]);
            e.rename(hair, "\"my fur\"");
            assert!(e.set(hair, &["name"], "1") && e.duplicate(at(tree, &["option", "hair", "0"]), "1"));
        });
        let doc = Document::parse(&out);
        let tree = Tree::of(&doc);
        let fur = at(&tree, &["option", "my fur"]);
        assert!(tree.get(fur, "name").is_some() && tree.path(fur, &["1", "show"]).is_some(), "{out}");
        assert!(tree.path(tree.root(), &["option", "hair"]).is_none(), "{out}");
    }
}

#[test]
fn a_key_lands_in_its_table_though_a_table_was_copied_or_appended_after_it_first() {
    let out = edited("[a]\nx = 1\n", |tree, e| {
        e.append("\n[b]\ny = 1\n");
        assert!(e.duplicate(at(tree, &["a"]), "c") && e.set(at(tree, &["a"]), &["z"], "2"));
    });
    assert_eq!(out, "[a]\nx = 1\nz = 2\n\n[c]\nx = 1\n\n[b]\ny = 1\n");
}

#[test]
fn a_table_ending_the_file_set_to_a_value_leaves_room_for_the_header_that_holds_it() {
    let out = edited("v = 1\n\n[option.hair.keys]\n3 = 1.0\n", |tree, e| assert!(e.set(at(tree, &["option", "hair"]), &["keys"], "[3]")));
    assert_eq!(out, "v = 1\n\n[option.hair]\nkeys = [3]\n\n");
}

#[test]
fn several_items_pushed_onto_an_array_are_added_in_turn_and_after_what_stays() {
    let cases = [
        ("[]", "[\n  8,\n  9,\n]"),
        ("[1]", "[1, 8, 9]"),
        ("[\n  1\n]", "[\n  1,\n  8,\n  9,\n]"),
        ("[\n  # none\n]", "[\n  # none\n  8,\n  9,\n]"),
    ];
    for (array, want) in cases {
        let out = edited(&format!("a = {array}\n"), |tree, e| ["8", "9"].iter().for_each(|item| e.push(at(tree, &["a"]), item)));
        assert_eq!(out, format!("a = {want}\n"));
    }
    for (array, want) in [("[1]", "[\n  8,\n]"), ("[1, 2]", "[1, 8]"), ("[\n  1,\n  2,\n]", "[\n  1,\n  8,\n]"), ("[\n  1,\n  2 ]", "[\n  1, 8 ]")] {
        let out = edited(&format!("a = {array}\n"), |tree, e| {
            e.push(at(tree, &["a"]), "8");
            e.remove(tree.children(at(tree, &["a"])).last().unwrap());
        });
        assert_eq!(out, format!("a = {want}\n"));
    }
}

#[test]
fn array_insertions_refuse_scalars_tables_and_arrays_of_tables() {
    for src in ["a=1\n", "a='x'\n", "a={}\n", "[a]\n", "[[a]]\nx=1\n"] {
        let doc = Document::parse(src);
        let tree = Tree::of(&doc);
        let a = at(&tree, &["a"]);
        let mut edits = Edits::new(&doc, &tree);
        edits.push(a, "3");
        assert_eq!(edits.try_apply(), Err(Conflict::Blocked), "{src}");
        let mut edits = Edits::new(&doc, &tree);
        edits.add_before(tree.children(a).next().unwrap_or(a), "3");
        assert_eq!(edits.try_apply(), Err(Conflict::Blocked), "{src}");
    }
}

#[test]
fn several_items_given_as_one_are_added_or_stand_in_place_of_one() {
    let src = "a = [\n  1,\n  2,\n]\nb = ['x', 'y']\n";
    let out = edited(src, |tree, e| {
        e.push(at(tree, &["a"]), "3,\n  4");
        e.add_noted_line_before(tree.children(at(tree, &["a"])).nth(1).unwrap(), "8, # eight\n  9", "nine");
        e.replace(tree.children(at(tree, &["b"])).next().unwrap(), "'w', 'z'");
    });
    assert_eq!(out, "a = [\n  1,\n  8, # eight\n  9, # nine\n  2,\n  3,\n  4,\n]\nb = ['w', 'z', 'y']\n");
}

#[test]
fn a_comment_beside_what_goes_stays_where_the_brackets_are_emptied_or_the_last_item_goes() {
    let cases: [(&str, &[usize], &str); 6] = [
        ("[\n  # why\n  1,\n]", &[0], "[\n  # why\n  8,\n]"),
        ("[ 1, # why\n  2, # two\n]", &[0, 1], "[ # why\n  8,\n]"),
        ("[\n  1, # one\n  2]", &[1], "[\n  1, 8, # one\n  ]"),
        ("[\n  1, # one\n  2,]", &[1], "[\n  1, 8, # one\n  ]"),
        ("[\n  '#', 2]", &[0, 1], "[\n  8,\n]"),
        ("[1, 2 # two\n]", &[1], "[1, 8 # two\n]"),
    ];
    for (array, gone, want) in cases {
        let out = edited(&format!("a = {array}\n"), |tree, e| {
            let items: Vec<Id> = tree.children(at(tree, &["a"])).collect();
            gone.iter().for_each(|n| e.remove(items[*n]));
            e.push(at(tree, &["a"]), "8");
        });
        assert_eq!(out, format!("a = {want}\n"));
    }
    let table = edited("a = {\n  # why\n  x = 1,\n}\nb = {\n  # none\n}\n", |tree, e| {
        e.remove(at(tree, &["a", "x"]));
        assert!(e.set(at(tree, &["b"]), &["y"], "2"));
    });
    assert_eq!(table, "a = {\n  # why\n}\nb = {\n  # none\n  y = 2,\n}\n");
}

#[test]
fn a_byte_order_mark_stays_first() {
    for (src, want) in [("a.b = 1\n", "c = 1\na.b = 1\n"), ("[t]\n", "c = 1\n\n[t]\n"), ("# note\n[t.u]\n", "c = 1\n# note\n[t.u]\n")] {
        let out = edited(&format!("\u{feff}{src}"), |tree, e| {
            assert!(tree.faults().is_empty(), "{src}");
            assert!(e.set(tree.root(), &["c"], "1"));
        });
        assert_eq!(out, format!("\u{feff}{want}"));
    }
    let gone = edited("\u{feff}a = 1\nb = 2\n", |tree, e| e.remove(at(tree, &["a"])));
    assert_eq!(gone, "\u{feff}b = 2\n");
}

#[test]
fn edits_that_only_open_a_table_are_not_empty() {
    let doc = Document::parse("");
    let tree = Tree::of(&doc);
    let mut e = Edits::new(&doc, &tree);
    assert!(e.is_empty() && e.set(tree.root(), &["a", "b"], "1") && !e.is_empty());
}

#[test]
fn a_key_rekeyed_is_spelled_anew_quoted_where_toml_needs_it_and_one_spelled_as_it_is_kept() {
    let src = "[color_space]\n\"a.png\" = \"srgb\" # kept\n";
    assert_eq!(edited(src, |tree, e| e.rekey(at(tree, &["color_space", "a.png"]), "Body/b c.png")), "[color_space]\n\"Body/b c.png\" = \"srgb\" # kept\n");
    assert_eq!(edited(src, |tree, e| e.rekey(at(tree, &["color_space", "a.png"]), "a.png")), src);
}
