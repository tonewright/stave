// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;

use super::*;
use crate::Document;

fn meaning(tree: &Tree<'_>, id: Id) -> toml::Value {
    match tree.shape(id) {
        Shape::Table => toml::Value::Table(tree.entries(id).map(|(k, c)| (k.to_string(), meaning(tree, c))).collect()),
        Shape::Array => toml::Value::Array(tree.children(id).map(|c| meaning(tree, c)).collect()),
        Shape::String => toml::Value::String(tree.string(id).unwrap().into_owned()),
        Shape::Integer => toml::Value::Integer(tree.integer(id).unwrap()),
        Shape::Float => toml::Value::Float(tree.float(id).unwrap()),
        Shape::Boolean => toml::Value::Boolean(tree.boolean(id).unwrap()),
        Shape::Other => toml::Value::String(format!("other {}", tree.text(id))),
    }
}

fn read(src: &str) -> (toml::Value, Vec<FaultKind>) {
    let doc = Document::parse(src);
    let tree = Tree::of(&doc);
    (meaning(&tree, tree.root()), tree.faults().iter().map(|f| f.kind).collect())
}

fn agrees(src: &str) {
    let theirs: toml::Value = toml::from_str(src).unwrap_or_else(|e| panic!("{e}\n{src}"));
    let (ours, faults) = read(src);
    assert!(faults.is_empty(), "{faults:?}\n{src}");
    assert_eq!(ours, theirs, "{src}");
}

#[test]
fn every_spelling_of_a_choice_means_the_same_table() {
    let spellings = [
        "[option.hair]\nchoices = [0, 1]\n\n[option.hair.0]\nshow = [\"a\", \"b\"]\n",
        "[option.hair]\nchoices = [0, 1]\n0.show = [\"a\", \"b\"]\n",
        "[option.hair]\nchoices = [0, 1]\n0 = { show = [\"a\", \"b\"] }\n",
        "option.hair.choices = [0, 1]\noption.hair.0.show = [\"a\", \"b\"]\n",
        "[option]\nhair = { choices = [0, 1], 0 = { show = [\"a\", \"b\"] } }\n",
    ];
    let first = read(spellings[0]).0;
    for one in spellings {
        agrees(one);
        assert_eq!(read(one).0, first, "{one}");
    }
}

#[test]
fn the_shapes_a_description_and_its_files_use_read_as_toml_reads_them() {
    for src in [
        "format = 25\nid = \"18d3\"\nfolders = [\"\", \"Extra\"]\n",
        "[[mesh]]\nname = \"A\"\n[mesh.component.0]\nhidden = true\n[[mesh]]\nname = \"B\"\n",
        "[switch.'\\cx\\key']\nvalues = [0, 1]\nlabels = { 0 = \"Off\", 1 = \"On\" }\n",
        "[mesh.main.component.3]\nruns = [\n  { piece = \"Belt\", at = [0, 12] }, # a note\n  { piece = \"Body\", at = [12, 30], cut = true },\n]\n",
        "[part.3]\ndiffuse = [\n  { when = \"a is 0\", file = \"x.dds\" },\n  { file = \"y.dds\" },\n]\n",
        "\"quoted.key\" = 1\n'lit' = 'a\\b'\nx.\"y.z\" = 2\n",
        "[a]\nb.c = 1\nb.d = 2\n[e.f]\ng = { h.i = 3, j = [] }\n",
        "[a.b]\nx = 1\n[a]\ny = 2\n",
        "[[a]]\nx = 1\n[a.b]\ny = 2\n[[a]]\nx = 3\n",
        "n = [1_000, 0xff, 0o7, 0b1, -5, +7]\nf = [1.5, -2e3, 6.02E+23, 1_0.5, inf, -inf]\n",
        "t = true\nfalse_ = false\nu = \"\\u00e9\\t\\\"q\\\"\"\n",
        "[[mesh]]\nname = \"Body\"\n\n[mesh.component.0]\nreplaces = { first = 0, count = 10 }\n",
        "[[mesh]]\n[mesh.component.3]\nhidden = true\n[[mesh.component.3.sheets]]\nwhen = 'hair == 1'\nps-t3 = \"a/b.dds\"\n",
        "[hide]\nshapes = [{ at = [0, 10] }]\n",
    ] {
        agrees(src);
    }
    agrees(&wide(40));
}

fn wide(keys: usize) -> String {
    let inline: Vec<String> = (0..keys).map(|k| format!("k{k} = {k}")).collect();
    let mut src = format!("i = {{ {} }}\n[w]\n", inline.join(", "));
    for k in 0..keys {
        src.push_str(&format!("k{k} = {k}\nd{k}.x = {k}\n"));
    }
    for k in 0..keys {
        src.push_str(&format!("[h.t{k}.x]\ny = {k}\n"));
    }
    for k in 0..keys {
        src.push_str(&format!("[h.t{k}]\nz = {k}\n"));
    }
    src
}

#[test]
fn a_key_stated_twice_is_a_fault_and_the_first_is_read() {
    let (ours, faults) = read("[a]\nx = 1\nx = 2\n");
    assert_eq!(ours["a"]["x"].as_integer(), Some(1));
    assert_eq!(faults, [FaultKind::KeyTwice]);
    for keys in [32, 33] {
        let src: String = (0..keys).map(|k| format!("k{k} = {k}\n")).collect();
        let (ours, faults) = read(&format!("[w]\n{src}k0 = -1\nk{} = -1\n", keys - 1));
        assert_eq!((ours["w"]["k0"].as_integer(), ours["w"].as_table().unwrap().len()), (Some(0), keys), "{keys}");
        assert_eq!(faults, [FaultKind::KeyTwice, FaultKind::KeyTwice], "{keys}");
    }
}

#[test]
fn a_table_stated_twice_is_a_fault_and_both_blocks_read() {
    let (ours, faults) = read("[a]\nx = 1\n[a]\ny = 2\n");
    assert_eq!(ours["a"]["y"].as_integer(), Some(2));
    assert_eq!(faults, [FaultKind::TableTwice]);
    assert_eq!(read("[a.b]\nx = 1\n[a]\nb.y = 2\n").1, [FaultKind::TableTwice]);
}

#[test]
fn a_value_is_not_a_table_and_an_inline_table_is_closed() {
    assert_eq!(read("a = 1\n[a]\nx = 2\n").1, [FaultKind::NotATable]);
    assert_eq!(read("a = 1\na.b = 2\n").1, [FaultKind::NotATable]);
    assert_eq!(read("a = { x = 1 }\n[a]\ny = 2\n").1, [FaultKind::NotATable]);
    assert_eq!(read("a = { x = 1 }\na.y = 2\n").1, [FaultKind::NotATable]);
}

#[test]
fn a_line_nothing_reads_and_a_value_nothing_reads_are_faults() {
    assert_eq!(read("what is this\n").1, [FaultKind::Stray]);
    assert_eq!(read("a = 01\n").1, [FaultKind::BadValue]);
    assert_eq!(read("a = \"x\\q\"\n").1, [FaultKind::BadValue]);
    assert_eq!(read("a = [1, 2\n").1, [FaultKind::BadValue]);
    assert_eq!(read("a..b = 1\n").1, [FaultKind::BadKey]);
    assert_eq!(read("a = 1 2\n").1, [FaultKind::BadValue]);
    assert_eq!(read("a = 'first' 'second'\n").1, [FaultKind::BadValue]);
    assert_eq!(read("a = \"first\" \"second\"\n").1, [FaultKind::BadValue]);
    assert_eq!(read("path = \"C:\\").1, [FaultKind::BadValue]);
    assert_eq!(read("a = [\"x\\").1, [FaultKind::BadValue, FaultKind::BadValue]);
    assert!(!read(&format!("a = {}", "[".repeat(100_000))).1.is_empty());
    assert_eq!(read("[a] name = \"x\"\n").1, [FaultKind::Stray]);
    assert_eq!(read("[a]]\n").1, [FaultKind::Stray]);
    assert!(read("[a] # a note\n[[b]]  \n").1.is_empty());
    assert_eq!(read("; not toml\n").1, [FaultKind::Stray]);
}

#[test]
fn a_node_says_the_span_and_document_node_it_was_written_at() {
    let src = "[option.hair]\nchoices = [0, 1]\n0.show = [\"a\"]\n\n[option.hair.1]\nshow = [\"b\"]\n";
    let doc = Document::parse(src);
    let tree = Tree::of(&doc);
    let hair = tree.path(tree.root(), &["option", "hair"]).unwrap();
    let zero = tree.get(hair, "0").unwrap();
    assert_eq!(tree.made(zero), Made::Dotted);
    assert_eq!(tree.key_span(zero).of(src), "0");
    let shown = tree.get(zero, "show").unwrap();
    assert_eq!(tree.text(shown), "[\"a\"]");
    assert_eq!(doc.entry(tree.node(shown)).unwrap().key, "0.show");
    let one = tree.get(hair, "1").unwrap();
    assert_eq!(tree.made(one), Made::Header);
    assert_eq!(doc.header(tree.node(one)).unwrap().name, "option.hair.1");
    assert_eq!(tree.text(one), "option.hair.1");
}

#[test]
fn a_string_is_borrowed_unless_it_carries_an_escape() {
    let src = "a = 'x\\y'\nb = \"plain\"\nc = \"t\\u00e9\"\n";
    let doc = Document::parse(src);
    let tree = Tree::of(&doc);
    let get = |k: &str| tree.string(tree.get(tree.root(), k).unwrap()).unwrap();
    assert!(matches!(get("a"), Cow::Borrowed("x\\y")));
    assert!(matches!(get("b"), Cow::Borrowed("plain")));
    assert!(matches!(get("c"), Cow::Owned(ref s) if s == "té"));
}

#[test]
fn a_node_is_spelled_inline_whichever_way_the_file_made_it() {
    let src = "[a]\nlabels.0 = \"x\"\nlabels.'b c' = [1, { d = 2 }]\n\n[a.list]\nv = 1\n\n[[t]]\nx = 1\n[[t]]\ny = { z = true }\n\n[e]\n";
    let doc = Document::parse(src);
    let tree = Tree::of(&doc);
    let get = |p: &[&str]| tree.spelled(tree.path(tree.root(), p).unwrap()).into_owned();
    assert_eq!(get(&["a", "labels"]), "{ 0 = \"x\", \"b c\" = [1, { d = 2 }] }");
    assert_eq!(get(&["a", "list"]), "{ v = 1 }");
    assert_eq!(get(&["t"]), "[{ x = 1 }, { y = { z = true } }]");
    assert_eq!(get(&["e"]), "{}");
    assert!(matches!(tree.spelled(tree.path(tree.root(), &["a", "labels", "0"]).unwrap()), Cow::Borrowed("\"x\"")));
    let back: toml::Value = toml::from_str(&format!("v = {}", get(&["a", "labels"]))).unwrap();
    assert_eq!(back["v"]["b c"][1]["d"].as_integer(), Some(2));
}

#[test]
fn a_date_or_time_is_a_fault_where_toml_refuses_it_and_nowhere_else() {
    let days = ["1979-05-27", "2024-02-29", "2023-02-29", "1900-02-29", "2000-02-29", "1979-13-01", "1979-00-01", "1979-04-31", "1979-01-00", "1979-1-01", "1979-banana", "1979-", "197-05-27"];
    let times = ["07:32:00", "07:32:00.999", "07:32:00.", "24:00:00", "07:60:00", "23:59:60", "23:59:61", "7:32:00", "07:3:00", "07:banana", "07:32:00Z", "07:32:00z", "07:32:00-07:00", "07:32:00+24:00", "07:32:00+07", "07:32:00.5+07:30"];
    let mut cases: Vec<String> = days.iter().chain(&times).map(|s| s.to_string()).collect();
    for day in ["1979-05-27", "1979-13-01"] {
        for between in ["T", "t", " ", "  ", "x"] {
            cases.extend(times.iter().map(|time| format!("{day}{between}{time}")));
        }
    }
    for value in cases {
        for text in [format!("d = {value}\nb = 1\n"), format!("d = [{value}, {value}] # note\n"), format!("d = {{ a = {value} }}\n")] {
            let doc = Document::parse(&text);
            let refused = !Tree::of(&doc).faults().is_empty();
            assert_eq!(refused, toml::from_str::<toml::Value>(&text).is_err(), "{text}");
        }
    }
    let doc = Document::parse("d = 1979-05-27 07:32:00 # note\n");
    let tree = Tree::of(&doc);
    assert_eq!(tree.text(tree.get(tree.root(), "d").unwrap()), "1979-05-27 07:32:00");
}

#[test]
fn the_items_of_an_array_of_tables_are_tables_in_file_order() {
    let src = "[[t]]\nx = 1\n[[t]]\nx = 2\n";
    let doc = Document::parse(src);
    let tree = Tree::of(&doc);
    let t = tree.get(tree.root(), "t").unwrap();
    let xs: Vec<i64> = tree.children(t).map(|item| tree.integer(tree.get(item, "x").unwrap()).unwrap()).collect();
    assert_eq!(xs, [1, 2]);
    assert_eq!(tree.len(t), 2);
}

fn against_toml(text: &str) -> Option<Result<(), String>> {
    let theirs: toml::Value = toml::from_str(text).ok()?;
    let doc = Document::parse(text);
    let tree = Tree::of(&doc);
    if let Some(fault) = tree.faults().first() {
        return Some(Err(format!("{:?} at `{}`", fault.kind, fault.span.of(text))));
    }
    Some(if meaning(&tree, tree.root()) == theirs { Ok(()) } else { Err(String::from("means something else")) })
}

#[test]
fn a_list_of_sheet_sets_is_an_array_to_both_in_the_same_order() {
    let text = "[[mesh]]\nname = \"A\"\n\n[[mesh.component.0.sheets]]\nps-t0 = \"a\"\n\n[[mesh.component.0.sheets]]\nps-t0 = \"b\"\n";
    let theirs: toml::Value = toml::from_str(text).expect("toml reads it");
    let sets = theirs["mesh"][0]["component"]["0"]["sheets"].as_array().unwrap();
    let said: Vec<&str> = sets.iter().map(|s| s["ps-t0"].as_str().unwrap()).collect();
    assert_eq!(said, ["a", "b"]);
    let doc = Document::parse(text);
    let ours: Vec<&str> = doc
        .headers()
        .filter(|(_, h)| h.double && h.name == "mesh.component.0.sheets")
        .map(|(at, _)| doc.under(at).next().unwrap().1.value.trim())
        .collect();
    assert_eq!(ours, ["\"a\"", "\"b\""]);
}

#[test]
#[ignore = "needs OVERTONE_LIBRARY"]
fn every_file_of_a_real_library_means_to_the_tree_what_it_means_to_toml() {
    let Ok(root) = std::env::var("OVERTONE_LIBRARY") else {
        return;
    };
    let kept = ["overtone.mod.toml", "export.toml", "import.toml", "observed.toml", "state.toml", "overtone.profile.toml"];
    let (mut checked, mut refused, mut long_strings) = (0usize, 0usize, 0usize);
    let mut wrong: Vec<String> = Vec::new();
    let mut stack = vec![std::path::PathBuf::from(root)];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let path = e.path();
            if e.file_type().map(|k| k.is_dir()).unwrap_or(false) {
                stack.push(path);
                continue;
            }
            if !path.file_name().and_then(|n| n.to_str()).is_some_and(|n| kept.contains(&n)) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if text.contains("\"\"\"") {
                long_strings += 1;
                continue;
            }
            match against_toml(&text) {
                None => refused += 1,
                Some(Ok(())) => checked += 1,
                Some(Err(why)) => wrong.push(format!("{}: {why}", path.display())),
            }
        }
    }
    for one in wrong.iter().take(10) {
        println!("  DIFFERS {one}");
    }
    println!("  {checked} agree with toml, {refused} it will not read, {long_strings} with multi-line strings not compared");
    assert!(wrong.is_empty(), "{} files read differently", wrong.len());
    assert_eq!(refused, 0, "files toml will not read");
    assert!(checked > 100, "only {checked} files were checked");
}

#[test]
fn any_string_quoted_reads_back_as_itself() {
    for s in ["plain", "with \"quotes\" and \\slashes\\", "two\nlines\tand\r\u{1}\u{7f}", "\u{30e9}\u{30a4}"] {
        let text = format!("k = {}\n", crate::quote(s));
        let doc = Document::parse(&text);
        let tree = Tree::of(&doc);
        let k = tree.get(tree.root(), "k").unwrap();
        assert_eq!(tree.string(k).as_deref(), Some(s), "{text}");
    }
}

#[test]
fn a_place_finds_its_node_again_after_an_edit_elsewhere() {
    let before = "[option.hat]\n0.show = [\"a\", \"b\"]\n\n[[rule]]\nwear.x = 1\n\n[[rule]]\nwear.x = 2\n\n[mesh.body]\n";
    let doc = Document::parse(before);
    let tree = Tree::of(&doc);
    let show = tree.path(tree.root(), &["option", "hat", "0", "show"]).unwrap();
    let rules = tree.get(tree.root(), "rule").unwrap();
    let second = tree.path(tree.children(rules).nth(1).unwrap(), &["wear", "x"]).unwrap();
    let marked = [tree.children(show).nth(1).unwrap(), second, tree.get(tree.root(), "mesh").unwrap()];
    let places: Vec<Place> = marked.iter().map(|at| tree.place_of(*at)).collect();
    assert_eq!(places.iter().map(|p| tree.at_place(p)).collect::<Vec<_>>(), marked.map(Some));
    let mut edits = crate::Edits::new(&doc, &tree);
    edits.remove(tree.children(show).next().unwrap());
    edits.set(tree.path(tree.root(), &["mesh", "body"]).unwrap(), &["folder"], "\"f\"");
    let after = edits.apply().unwrap();
    let doc = Document::parse(&after);
    let tree = Tree::of(&doc);
    let found: Vec<String> = places.iter().map(|p| tree.at_place(p).map_or_else(String::new, |at| tree.spelled(at).into_owned())).collect();
    assert_eq!(found, ["\"b\"", "2", "{ body = { folder = \"f\" } }"], "{after}");
}
