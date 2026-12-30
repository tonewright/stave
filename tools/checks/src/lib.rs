// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

#[cfg(doctest)]
mod guides {
    #[doc = include_str!("../../../README.md")]
    struct Readme;
    #[doc = include_str!("../../../docs/FILES.md")]
    struct Files;
    #[doc = include_str!("../../../docs/CONTROLS.md")]
    struct Controls;
    #[doc = include_str!("../../../docs/CONDITIONS.md")]
    struct Conditions;
    #[doc = include_str!("../../../docs/DIALECT.md")]
    struct Dialect;
}

#[test]
fn the_readme_look_selects_the_raincoat_and_raises_the_hood() {
    use stave_controls::{Author, Given};
    use stave_intent::Intent;
    use stave_records::Kind;

    let readme = include_str!("../../../README.md");
    let (_, example) = readme.split_once("```toml").unwrap();
    let (source, _) = example.split_once("```").unwrap();
    let intent = Intent::read(source);
    let export = Kind::Export.header() + "[option.outerwear.values]\nJacket = 0\nRaincoat = 1\n";
    let view = Author::read(&intent, &Given::default(), Some(&export));
    assert!(view.findings().is_empty(), "{:?}", view.findings());
    let rain = &view.controls().looks[0];
    assert_eq!(rain.name, "Rain");
    assert_eq!(key_chord::printed(&rain.binding.forward[0]), "F6");
    assert_eq!(rain.steps[0].wears, [("outerwear".into(), 1), ("hood".into(), 1)]);
}

#[test]
fn the_guides_state_the_versions_the_readers_take() {
    use stave_records::Kind;

    let format = format!("format = {}", stave_schema::FORMAT);
    let readme = include_str!("../../../README.md");
    assert_eq!(readme.lines().filter(|l| l.starts_with("format = ")).collect::<Vec<_>>(), [format.as_str()]);
    let guide = include_str!("../../../docs/FILES.md");
    let import = format!("`version` 1 through {}", Kind::Import.versions().1.version());
    let headers = [Kind::Export, Kind::State, Kind::Profile].map(|kind| kind.header().trim().to_owned());
    for (file, stated) in [
        ("overtone.mod.toml", format!("`{format}`")),
        (".overtone/import.toml", import),
        (".overtone/export.toml", format!("`{}`", headers[0])),
        (".overtone/state.toml", format!("`{}`", headers[1])),
        ("overtone.profile.toml", format!("`{}`", headers[2])),
    ] {
        let row = guide.lines().find(|l| l.starts_with(&format!("| `{file}` |"))).unwrap();
        assert!(row.contains(&format!("| {stated}")), "docs/FILES.md states another version of {file} than {stated}: {row}");
    }
}
