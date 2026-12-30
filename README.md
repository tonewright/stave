<h1 align="center">Stave</h1>

<p align="center">Read, check and edit Overtone mod files in Rust.</p>

<p align="center">
  <a href="https://github.com/tonewright/stave/actions/workflows/check.yml"><img src="https://github.com/tonewright/stave/actions/workflows/check.yml/badge.svg?branch=main&amp;event=push" alt="Check Stave"></a>
  <a href="rust-toolchain.toml"><img src="https://img.shields.io/badge/Rust-1.95-d9c08a?labelColor=161920" alt="Rust 1.95"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-d9c08a?labelColor=161920" alt="GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#choose-a-crate">Crates</a> ·
  <a href="docs/FILES.md">File formats</a> ·
  <a href="docs/CONTROLS.md">Controls</a> ·
  <a href="#performance">Performance</a>
</p>

Find a misspelled key, rename a switch across files or change a saved choice.
Your application supplies the text and saves the result. Stave preserves comments,
spacing and line endings outside the edit.

In this `overtone.mod.toml`, **F6** selects the raincoat and raises the hood.
The hood switch is available only with the raincoat.

```toml
format = 98
name = "Changing Weather"

[option.outerwear]
choices = ["Jacket", "Raincoat"]
default = "Jacket"

[option.hood]
default = "off"
when = "outerwear is Raincoat"

[piece.Hood]
when = "outerwear is Raincoat and hood"

[look.Rain]
key = "F6"
outerwear = "Raincoat"
hood = "on"
```

## Install

Add `stave-records` to `Cargo.toml` to edit saved choices. Use the same revision for
[other Stave crates](#choose-a-crate). If you use 0.4, see the [upgrade notes](docs/0.5.0.md).

```toml
[dependencies]
stave-records = { git = "https://github.com/tonewright/stave", rev = "0a8f72bbc9fadfb6a9973ea95384d142482344a9" }
```

<details>
<summary><strong>Try it in Rust</strong> · Change a saved choice</summary>

Paste this into `src/main.rs` and run `cargo run`. The example turns on the hood
in a sample `.overtone/state.toml` and checks that only the hood value changed.

```rust
use stave_records::{File, Kind};

fn main() {
    let source = "[chosen]\nouterwear = 1 # Raincoat\nhood = 0\n";
    let state = File::read(Kind::State, source).unwrap();
    let updated = state.choose("hood", 1.0, None).unwrap();
    assert_eq!(updated, "[chosen]\nouterwear = 1 # Raincoat\nhood = 1\n");
}
```

</details>

## Choose a crate

| Crate | Use it for |
| :--- | :--- |
| [stave-intent](docs/FILES.md#edit-a-description) | Read and edit a mod description. |
| [stave-schema](crates/words/schema/overtone.mod.schema.json) | Check description fields against the editor schema. |
| [stave-records](docs/FILES.md#read-a-companion-file) | Inspect exports and imports or edit saved choices and profiles. |
| [stave-controls](docs/CONTROLS.md) | Resolve switches, sliders and looks, check references and rename symbols. |
| [stave-condition](docs/CONDITIONS.md) | Parse and simplify conditions. |
| [stave-doc](docs/DIALECT.md#edits) | Edit TOML by source location. |

## Performance

When editing a description, [prepare the export once](docs/CONTROLS.md#recheck-after-an-edit)
and reuse it until the export changes. To save several choices, use
[`edit_state`](docs/FILES.md#change-a-saved-choice) to check the result once per batch.
[Run the editor benchmarks](docs/COMPARE.md#measure-a-change).

## Project

[Documentation](DECISIONS.md) · [Design](docs/DESIGN.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [GPL-3.0-or-later](LICENSE)
