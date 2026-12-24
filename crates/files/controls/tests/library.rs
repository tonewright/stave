// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use stave_controls::{Controls, Given, Slider};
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

#[test]
#[ignore = "needs OVERTONE_LIBRARY"]
fn every_control_in_a_real_library_reads_and_its_sliders_are_written_to_read_back_as_themselves() {
    let Ok(root) = std::env::var("OVERTONE_LIBRARY") else {
        return;
    };
    let mut found = Vec::new();
    descriptions(Path::new(&root), &mut found);
    let (mut held, mut told, mut wrong, mut read_in) = ([0usize; 3], 0usize, 0usize, Duration::ZERO);
    for path in &found {
        let Ok(text) = std::fs::read_to_string(path) else { continue };
        let beside = [path.with_file_name(".overtone").join("export.toml"), path.with_file_name("export.toml")];
        let export = beside.iter().find_map(|path| std::fs::read_to_string(path).ok()).unwrap_or_default();
        let given = Given::default().exported(&Tree::of(&Document::parse(&export)));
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
