// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use stave_condition::{read, spell};
use stave_controls::{Author, Controls, Given, Slider};
use stave_doc::{Document, Tree};
use stave_intent::Intent;

fn descriptions(dir: &Path, out: &mut Vec<PathBuf>) {
    for path in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| entry.path()) {
        match path.is_dir() {
            true => descriptions(&path, out),
            false if path.file_name().is_some_and(|name| name == "overtone.mod.toml") => out.push(path),
            false => {}
        }
    }
}

fn library() -> Option<Vec<PathBuf>> {
    let root = std::env::var("OVERTONE_LIBRARY").ok()?;
    let mut found = Vec::new();
    descriptions(Path::new(&root), &mut found);
    Some(found)
}

fn export(path: &Path) -> Option<String> {
    let beside = [path.with_file_name(".overtone").join("export.toml"), path.with_file_name("export.toml")];
    beside.iter().find_map(|path| std::fs::read_to_string(path).ok())
}

fn given(path: &Path) -> Given {
    let export = export(path).unwrap_or_default();
    Given::default().exported(&Tree::of(&Document::parse(&export)))
}

#[test]
#[ignore = "needs OVERTONE_LIBRARY"]
fn every_control_in_a_real_library_reads_and_its_sliders_are_written_to_read_back_as_themselves() {
    let Some(found) = library() else { return };
    let (mut held, mut told, mut wrong, mut read_in) = ([0usize; 3], 0usize, 0usize, Duration::ZERO);
    for path in &found {
        let Ok(text) = std::fs::read_to_string(path) else { continue };
        let given = given(path);
        let intent = Intent::read(&text);
        let from = Instant::now();
        let controls = Controls::read(&intent, &given);
        read_in += from.elapsed();
        for (held, more) in held.iter_mut().zip([controls.switches.len(), controls.sliders.len(), controls.looks.len()]) {
            *held += more;
        }
        for fault in &controls.faults {
            told += 1;
            println!("  {}: {}: {}", path.display(), intent.tree.dotted(fault.at), fault.wrong);
        }
        let mut written = String::new();
        controls.sliders.iter().for_each(|slider| slider.write(&mut written));
        let back = Controls::read(&Intent::read(&written), &Given::default());
        let bare = |sliders: Vec<Slider>| sliders.into_iter().map(|slider| Slider { table: None, ..slider }).collect::<Vec<_>>();
        if bare(back.sliders) != bare(controls.sliders) {
            wrong += 1;
            println!("  {}: its sliders are written as others", path.display());
        }
    }
    println!("  {} switches, {} sliders and {} looks read in {read_in:?}; {told} faults told", held[0], held[1], held[2]);
    assert!(found.len() > 100);
    assert_eq!(wrong, 0);
}

#[test]
#[ignore = "needs OVERTONE_LIBRARY"]
fn every_condition_in_a_real_library_reads_and_is_spelled_to_read_back_as_itself() {
    let Some(found) = library() else { return };
    let (mut held, mut wrong, mut read_in, mut spelled_in) = (0usize, Vec::new(), std::time::Duration::ZERO, std::time::Duration::ZERO);
    for path in found {
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let intent = Intent::read(&text);
        let controls = Controls::read(&intent, &given(&path));
        let (choices, named) = (&controls.words, &controls.named);
        let empty = stave_condition::Named::new();
        for (site, at) in intent.conditions() {
            let Some(text) = intent.string(at) else { continue };
            let names = if site == stave_intent::Site::Definition { &empty } else { named };
            held += 1;
            let from = std::time::Instant::now();
            let when = read(&text, choices, names);
            read_in += from.elapsed();
            let checked = stave_condition::check(&text, choices, names);
            let full = stave_condition::read_doubted(&text, choices, names).map(|(_, doubts)| doubts);
            assert_eq!(checked, full, "{}", path.display());
            let when = match when {
                Ok(when) => when,
                Err(fault) => {
                    wrong.push(format!("{}: `{text}`: {fault}", path.display()));
                    continue;
                }
            };
            let from = std::time::Instant::now();
            let spelled = spell(&when, choices);
            spelled_in += from.elapsed();
            let back = spelled.as_deref().map(|said| read(said, choices, names));
            let same = match &back {
                None => choices.space().always(when.meaning()),
                Some(back) => back.as_ref().is_ok_and(|back| choices.space().same(back.meaning(), when.meaning())),
            };
            if !same {
                wrong.push(format!("{}: `{text}` is spelled {spelled:?}", path.display()));
            }
        }
    }
    for one in wrong.iter().take(10) {
        println!("  {one}");
    }
    println!("  {held} conditions, {} wrong; read in {read_in:?}, spelled in {spelled_in:?}", wrong.len());
    assert!(held > 1000);
    assert!(wrong.is_empty());
}

#[test]
#[ignore = "needs OVERTONE_LIBRARY"]
fn authoring_is_lossless_for_published_descriptions() {
    use stave_controls::Issue;
    use std::collections::BTreeMap;
    let Some(found) = library() else { return };
    let mut files = 0;
    let mut refused = 0;
    let mut swaps = 0;
    let mut counts = BTreeMap::new();
    let mut unused = [0; 2];
    for path in &found {
        let text = std::fs::read_to_string(path).unwrap();
        let it = Intent::read(&text);
        if it.format.and_then(|v| it.integer(v)) != Some(stave_schema::FORMAT.into()) {
            continue;
        }
        if !it.tree.faults().is_empty() {
            refused += 1;
            continue;
        }
        files += 1;
        assert!(it.expand().unwrap() == text);
        let export = export(path);
        let prepared = export.as_deref().map(stave_controls::PreparedExport::read);
        let a = match &prepared {
            Some(data) => Author::with_export(&it, &Given::default(), data),
            None => Author::read(&it, &Given::default(), None),
        };
        let saved = path.parent().is_some_and(|p| p.ends_with(".overtone/base"));
        let findings = a.diagnostics();
        let shifted = format!("# edit\n{text}");
        let revised = Intent::read(&shifted);
        let next = match &prepared {
            Some(data) => a.recheck_with_export(&revised, &Given::default(), data),
            None => a.recheck(&revised, &Given::default(), None),
        };
        let fresh = Author::read(&revised, &Given::default(), export.as_deref());
        compare(&next, &fresh, path);
        assert_eq!(next.audit(), fresh.audit());
        drop(next);
        for f in findings.into_iter().chain(a.audit()) {
            if f.issue == Issue::UnusedMaterial {
                unused[usize::from(saved)] += 1;
            }
            assert!(text.get(f.span.from as usize..f.span.to as usize).is_some());
            let kind = match f.issue {
                Issue::Schema(_) => "schema",
                Issue::Control(_) => "control",
                Issue::UncheckedFigure | Issue::UncheckedValues | Issue::UncheckedMaterial | Issue::UncheckedMesh => "unchecked",
                Issue::UnusedCondition | Issue::UnusedMaterial => "unused",
                Issue::MissingMaterial | Issue::MissingMesh | Issue::CircularMaterial => "reference",
                _ => "other",
            };
            *counts.entry(kind).or_insert(0usize) += 1;
        }
        for symbol in a.symbols() {
            for r in a.uses(symbol) {
                assert!(text.get(r.span.from as usize..r.span.to as usize).is_some());
            }
        }
        if let Some(changed) = swap_choices(&it, &text) {
            let edited = Intent::read(&changed);
            let fresh = Author::read(&edited, &Given::default(), export.as_deref());
            compare(&a.recheck(&edited, &Given::default(), export.as_deref()), &fresh, path);
            compare(&a.into_recheck(&edited, &Given::default(), export.as_deref()), &fresh, path);
            swaps += 1;
        }
    }
    eprintln!("{files} descriptions of this format, {swaps} choice swaps, {refused} syntax refusals, findings {counts:?}, unused materials [current, base] {unused:?}");
}

fn compare(next: &Author<'_, '_>, fresh: &Author<'_, '_>, path: &Path) {
    assert_eq!(next.findings(), fresh.findings(), "{}", path.display());
    let (reused, rebuilt) = (next.controls(), fresh.controls());
    assert!(reused.switches == rebuilt.switches && reused.stuck == rebuilt.stuck
        && reused.sliders == rebuilt.sliders && reused.looks == rebuilt.looks
        && reused.faults == rebuilt.faults && reused.words.same_vocabulary(&rebuilt.words)
        && reused.named == rebuilt.named, "{}", path.display());
}

fn swap_choices(it: &Intent<'_>, text: &str) -> Option<String> {
    let list = it.options.iter().filter_map(|o| o.choices)
        .find(|&at| it.tree.shape(at) == stave_doc::Shape::Array && it.tree.len(at) >= 2)?;
    let mut spans = it.tree.children(list).map(|id| it.tree.span(id));
    let (a, b) = (spans.next()?, spans.next()?);
    let mut changed = text.to_string();
    changed.replace_range(b.from as usize..b.to as usize, a.of(text));
    changed.replace_range(a.from as usize..a.to as usize, b.of(text));
    Some(changed)
}
