// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;

use stave_controls::{Author, Controls, Given, PreparedExport, Symbol};
use stave_doc::{Document, Edits, Tree};
use stave_intent::{edit::{batch, Change}, Intent};
use stave_records::{File, Kind, StateEdit};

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
    let identities = options.replace("format=98", "export=35").replace("choices=[0,1,2]\ndefault=1", "values={a=1,b=2}");
    let prepared = PreparedExport::read(&identities);
    assert_eq!(prepared.given(&given).identity("KEY0").unwrap().values.len(), 2);
    measure("prepare export options", repeats, || PreparedExport::read(&identities));
    measure("share export options", repeats, || prepared.given(&given));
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
    assert!(view.editorial().is_empty());
    measure("warm editorial references", repeats, || view.editorial());

    let record = File::read(Kind::State, &state).unwrap();
    measure("edit saved state", repeats, || record.choose("key0", 2.0, None).unwrap());
    let keys: Vec<_> = (0..n).map(|i| format!("key{i}")).collect();
    let state_edits: Vec<_> = keys.iter().map(|name| StateEdit::Switch(name, 2)).collect();
    for size in [1, 32, n].into_iter().filter(|&size| size <= n) {
        let run = || record.edit_state(&state_edits[..size]).unwrap();
        assert_eq!(run().matches("=2\n").count(), size);
        measure(&format!("batch {size} state changes"), repeats, run);
    }
    let legacy = state.replace("key", "; saved\nkey");
    let legacy = File::read_legacy_state(&legacy).unwrap();
    let run = || legacy.edit_state(&state_edits).unwrap();
    assert_eq!(run().matches("=2\n").count(), n);
    measure("batch with legacy comments", repeats, run);
    let upper = state.replace("key", "KEY");
    let case = File::read(Kind::State, &upper).unwrap();
    let run = || case.edit_state(&state_edits[..n.min(32)]).unwrap();
    assert_eq!(run().matches("=2\n").count(), n.min(32));
    measure("batch uppercase keys", repeats, run);

    let inline = format!("at={{{}}}\n", keys.iter().map(|k| format!("{k}=1")).collect::<Vec<_>>().join(","));
    let record = File::read(Kind::State, &inline).unwrap();
    let cuts: Vec<_> = keys.iter().step_by(2).map(|name| StateEdit::Position(name, None)).collect();
    let run = || record.edit_state(&cuts).unwrap();
    assert_eq!(run().matches("=1").count(), n / 2);
    measure("remove alternate positions", repeats, run);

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

fn export_edits(n: usize, repeats: u32) {
    println!("\n{n} export runs");
    let mut source = String::from("export=35\n[mesh.body.component.0]\nruns=[\n");
    for i in 0..n {
        writeln!(source, "{{piece='piece{i}',at=[{},3]}},", i * 3).unwrap();
    }
    source.push_str("]\n");
    let given = Given::default();
    let first = Intent::read("format=98\n[mesh.body]\nscale=1\n");
    let next = Intent::read("format=98\n[mesh.body]\nscale=2\n");
    let export = PreparedExport::read(&source);
    let before = Author::with_export(&first, &given, &export);
    assert!(before.findings().is_empty());
    let fresh = || before.recheck(&next, &given, Some(&source));
    let reused = || before.recheck_with_export(&next, &given, &export);
    assert_eq!(fresh().findings(), reused().findings());
    measure("prepare export", repeats, || PreparedExport::read(black_box(&source)));
    measure("recheck from text", repeats, fresh);
    measure("recheck prepared export", repeats, reused);
    let part = &export.records().only().unwrap().components[0];
    let full = || part.draws(export.tree(), stave_records::DrawKind::Run).value().unwrap();
    let projected = || part.projected_runs(export.tree()).value().unwrap();
    assert!(projected().eq(full()));
    measure("read run fields", repeats, || full().for_each(|row| { black_box(row); }));
    measure("projected run fields", repeats, || projected().for_each(|row| { black_box(row); }));

    let materials = source.replace("piece=", "material='Blue',piece=");
    let export = PreparedExport::read(&materials);
    let intent = Intent::read("format=98\n[material.Blue]\nover='own'\n[mesh.body]\nscale=1\n");
    let edit = Intent::read("format=98\n[material.Blue]\nover='own'\n[mesh.body]\nscale=2\n");
    let original = Author::with_export(&intent, &given, &export);
    let audit = || original.recheck_with_export(&edit, &given, &export).audit();
    assert_eq!(audit(), Author::read(&edit, &given, Some(&materials)).audit());
    measure("prepared recheck and audit", repeats, audit);
    let editorial = || original.recheck_with_export(&edit, &given, &export).editorial();
    assert!(editorial().is_empty());
    measure("recheck and editorial", repeats, editorial);
}

fn main() {
    for n in [0, 10, 2_000] {
        export_edits(n, if n < 100 { 500 } else { 10 });
    }
    editor(10, 50);
    editor(2_000, 2);
}
