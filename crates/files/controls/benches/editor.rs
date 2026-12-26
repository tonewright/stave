// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;

use stave_controls::{Author, Controls, Given, Symbol};
use stave_doc::{Document, Edits, Tree};
use stave_intent::{edit::{batch, Change}, Intent};
use stave_records::{File, Kind};

fn measure<T>(label: &str, repeats: u32, mut run: impl FnMut() -> T) {
    drop(black_box(run()));
    let mut samples = [0; 11];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..repeats {
            drop(black_box(run()));
        }
        *sample = start.elapsed().as_nanos() / u128::from(repeats);
    }
    samples.sort_unstable();
    println!("{label:26} {:10} ns", samples[samples.len() / 2]);
}

fn editor(n: usize, repeats: u32) {
    println!("\n{n} entries");
    let mut source = String::from("format=98\n[option.hat]\n");
    let mut state = String::from("version=1\n[chosen]\n");
    let mut materials = String::from("format=98\n[part.body]\nmaterial='last'\n[material.m0]\n");
    let mut arrays = String::new();
    let mut names = Vec::new();
    for i in 0..n {
        writeln!(source, "[piece.p{i}]\nwhen='hat'").unwrap();
        writeln!(state, "key{i}=1").unwrap();
        writeln!(materials, "[material.m{}]\nlike='m{i}'", i + 1).unwrap();
        writeln!(arrays, "a{i}=[0]").unwrap();
        names.push(format!("m{i}"));
    }
    writeln!(materials, "[material.last]\nlike='m{n}'\n[material.unused]").unwrap();
    let it = Intent::read(&source);
    let revised = source.replacen("when='hat'", "when='not hat'", 1);
    let next = Intent::read(&revised);
    let given = Given::default();
    let author = Author::read(&it, &given, Some("export=35\n"));
    let fresh = || Author::read(&next, &given, Some("export=35\n")).diagnostics();
    assert!(author.findings().is_empty() && fresh().is_empty());
    let doc = Document::parse(&source);
    measure("scan document", repeats, || Document::parse(black_box(&source)));
    measure("build tree", repeats, || Tree::of(black_box(&doc)));
    measure("read description", repeats, || Intent::read(black_box(&source)));
    measure("fresh diagnostics", repeats, fresh);
    let update = || author.recheck(&next, &given, Some("export=35\n")).diagnostics();
    assert_eq!(update(), fresh());
    measure("incremental diagnostics", repeats, update);
    measure("paired switch rename", repeats, || author.rename(Symbol::Switch("hat"), "cap").unwrap());

    let mut distinct = String::from("format=98\n");
    let width = n.isqrt() + 1;
    for i in 0..width {
        writeln!(distinct, "[option.a{i}]\n[option.b{i}]").unwrap();
    }
    for i in 0..n {
        writeln!(distinct, "[piece.p{i}]\nwhen='a{} and b{}'", i % width, i / width).unwrap();
    }
    let old = Intent::read(&distinct);
    let prior = Author::read(&old, &given, None);
    assert!(prior.findings().is_empty());
    let changed = distinct.replacen(" and ", " or ", 1);
    let current = Intent::read(&changed);
    let fresh = || Author::read(&current, &given, None).diagnostics();
    assert!(fresh().is_empty());
    let controls = prior.controls();
    let expressions: Vec<_> = current.condition_sites().map(|(_, at)| current.string(at).unwrap()).collect();
    assert_eq!(expressions.len(), n);
    measure("read conditions", repeats, || {
        let words = controls.words.clone();
        for text in &expressions {
            black_box(stave_condition::read(text, &words, &controls.named).unwrap());
        }
    });
    measure("fresh distinct", repeats, fresh);
    let update = || prior.recheck(&current, &given, None).diagnostics();
    assert_eq!(update(), fresh());
    measure("incremental distinct", repeats, update);

    let mut options = String::from("format=98\n");
    for i in 0..n {
        writeln!(options, "[option.key{i}]\nchoices=[0,1,2]\ndefault=1").unwrap();
    }
    options.push_str("[mesh.body]\nscale=1\n");
    let adjusted = options.replace("scale=1", "scale=1.5");
    let existing = Intent::read(&options);
    let revised = Intent::read(&adjusted);
    let view = Author::read(&existing, &given, None);
    assert!(view.findings().is_empty());
    assert_eq!(view.controls().switches.len(), n);
    measure("read options", repeats, || Intent::read(black_box(&options)));
    measure("build controls", repeats, || Controls::read(&revised, &given));
    measure("fresh mesh with options", repeats, || {
        let fresh = Author::read(&revised, &given, None);
        black_box(fresh.findings());
        fresh
    });
    let recheck = || view.recheck(&revised, &given, None);
    assert_eq!(recheck().findings(), Author::read(&revised, &given, None).findings());
    measure("recheck mesh with options", repeats, recheck);

    for (label, source) in [
        ("change one default", options.replacen("default=1", "default=2", 1)),
        ("change one choice", options.replacen("[0,1,2]", "[0,1,3]", 1)),
    ] {
        let changed = Intent::read(&source);
        let fresh = Author::read(&changed, &given, None);
        let update = || view.recheck(&changed, &given, None);
        assert_eq!(update().findings(), fresh.findings());
        assert_eq!(update().controls().switches, fresh.controls().switches);
        measure(label, repeats, update);
        let mut view = Some(Author::read(&existing, &given, None));
        let _ = view.as_ref().unwrap().findings();
        let mut forward = true;
        measure(&format!("replace view {label}"), repeats, || {
            let target = if forward { &changed } else { &existing };
            let next = view.take().unwrap().into_recheck(target, &given, None);
            black_box(next.controls());
            view = Some(next);
            forward = !forward;
        });
    }

    let graph = Intent::read(&materials);
    let view = Author::read(&graph, &given, Some("export=35\n"));
    assert_eq!(view.audit().iter().filter(|f| f.issue == stave_controls::Issue::UnusedMaterial).count(), 1);
    measure("material audit", repeats, || view.audit());

    let record = File::read(Kind::State, &state).unwrap();
    measure("edit saved state", repeats, || record.choose("key0", 2.0, None).unwrap());
    let empty = Intent::read("format=98\n");
    let changes: Vec<_> = names.iter().map(|name| Change::Mesh(name, "scale", "1.5")).collect();
    measure("append mesh tables", repeats, || batch(&empty, &changes).unwrap());
    let doc = Document::parse(&arrays);
    let tree = Tree::of(&doc);
    measure("append array items", repeats, || {
        let mut edits = Edits::new(&doc, &tree);
        for id in tree.children(tree.root()) {
            edits.push(id, "1");
        }
        edits.try_apply().unwrap()
    });
}

fn main() {
    editor(10, 50);
    editor(2_000, 2);
}
