// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_condition::{read, spell, Choices, Named};
use stave_doc::{Id, Tree};
use stave_intent::Intent;

fn choices(intent: &Intent<'_>) -> Choices {
    let mut out = Choices::default();
    for option in &intent.options {
        let named: Vec<String> = match option.choices {
            Some(at) => intent.tree.children(at).map(|one| intent.string(one).map_or_else(|| intent.text(one).to_string(), |said| said.into_owned())).collect(),
            None => vec![String::from("off"), String::from("on")],
        };
        let numbers: Option<Vec<i32>> = named.iter().map(|name| name.parse().ok()).collect();
        match numbers {
            Some(numbers) => out.steps(intent.key(option.table), numbers),
            None => out.insert(intent.key(option.table), named.into_iter().zip(0..).collect()),
        }
    }
    out
}

fn conditions(tree: &Tree<'_>, table: Id, out: &mut Vec<Id>) {
    let header = tree.dotted(table);
    for (key, at) in tree.entries(table) {
        match tree.string(at) {
            Some(_) if stave_schema::holds_a_condition(&header, key) => out.push(at),
            Some(_) => {}
            None => conditions(tree, at, out),
        }
    }
    tree.children(table).filter(|at| tree.is_table(*at)).for_each(|at| conditions(tree, at, out));
}

#[test]
#[ignore = "needs OVERTONE_LIBRARY"]
fn every_condition_in_a_real_library_reads_and_is_spelled_to_read_back_as_itself() {
    let Ok(root) = std::env::var("OVERTONE_LIBRARY") else {
        return;
    };
    let (mut held, mut wrong, mut read_in, mut spelled_in) = (0usize, Vec::new(), std::time::Duration::ZERO, std::time::Duration::ZERO);
    let mut stack = vec![std::path::PathBuf::from(root)];
    while let Some(dir) = stack.pop() {
        for path in std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|entry| entry.path()) {
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let Some(text) = path.file_name().filter(|name| *name == "overtone.mod.toml").and_then(|_| std::fs::read_to_string(&path).ok()) else {
                continue;
            };
            let intent = Intent::read(&text);
            let choices = choices(&intent);
            let named: Named = intent.named.iter().filter_map(|at| Some((intent.key(*at).to_string(), read(&intent.string(*at)?, &choices, &Named::new()).ok()?))).collect();
            let mut found = Vec::new();
            conditions(&intent.tree, intent.tree.root(), &mut found);
            for text in found.into_iter().filter_map(|at| intent.string(at)) {
                held += 1;
                let from = std::time::Instant::now();
                let when = read(&text, &choices, &named);
                read_in += from.elapsed();
                let when = match when {
                    Ok(when) => when,
                    Err(fault) => {
                        wrong.push(format!("{}: `{text}`: {fault}", path.display()));
                        continue;
                    }
                };
                let from = std::time::Instant::now();
                let spelled = spell(&when, &choices);
                spelled_in += from.elapsed();
                let back = spelled.as_deref().map(|said| read(said, &choices, &named));
                let same = match &back {
                    None => choices.space().always(when.meaning()),
                    Some(back) => back.as_ref().is_ok_and(|back| choices.space().same(back.meaning(), when.meaning())),
                };
                if !same {
                    wrong.push(format!("{}: `{text}` is spelled {spelled:?}", path.display()));
                }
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
