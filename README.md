# Stave

[![Check Stave](https://github.com/tonewright/stave/actions/workflows/check.yml/badge.svg?branch=main&event=push)](https://github.com/tonewright/stave/actions/workflows/check.yml)
[![License GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)

Stave is a Rust library for Overtone’s TOML mod format. Use it to validate a mod
description, inspect an export or change a player’s saved choices. Edits preserve
comments, spacing and line endings outside the text you change.

## Switch from a jacket to a raincoat

In this format 98 example, the player starts in a jacket. Selecting the raincoat
unlocks a hood switch. Pressing **F6** applies the [Rain look](docs/CONTROLS.md#looks),
which selects the raincoat and raises the hood in one step.

```toml
format = 98
name = "Changing Weather"

[option.outerwear]
choices = ["Jacket", "Raincoat"]
default = "Jacket"

[option.hood]
default = "off"
when = "outerwear is Raincoat"

[piece.Jacket]
when = "outerwear is Jacket"

[piece.Raincoat]
when = "outerwear is Raincoat"

[piece.Hood]
when = "outerwear is Raincoat and hood"

[look.Rain]
key = "F6"
outerwear = "Raincoat"
hood = "on"
```

The two hood conditions serve different purposes. On the [option](docs/CONTROLS.md#a-switchs-choices),
`when` controls whether the switch is available. On the piece, it controls visibility.
Switching back to the jacket hides the hood even if the player left the switch on.

## The five mod files

| File | What it stores | Rust API |
| --- | --- | --- |
| [`overtone.mod.toml`](docs/FILES.md#edit-a-description) | Pieces, materials, options and conditions | `Intent::read` |
| [`.overtone/export.toml`](docs/FILES.md#inspect-an-export) | Meshes, buffers and how pieces map to them | `File::export` |
| [`.overtone/import.toml`](docs/FILES.md#inspect-an-import) | Import history, texture assignments and merge conflicts | `File::import` |
| [`.overtone/state.toml`](docs/FILES.md#change-a-saved-choice) | Saved choices, list positions and shape values | `File::state` |
| [`overtone.profile.toml`](docs/FILES.md#read-a-profile) | Active mods, presets and groups | `File::profile` |

Use `stave-intent` for descriptions and `stave-records` for the other four files.
See [supported versions](docs/FILES.md#choosing-a-reader) and
[what Overtone handles](docs/BOUNDARIES.md#where-a-change-belongs).

## Change a saved choice in Rust

Add `stave-records` to your `Cargo.toml`. [Stave 0.3.1](https://github.com/tonewright/stave/releases/tag/v0.3.1)
is the first release you can build entirely from public dependencies.

```toml
[dependencies]
stave-records = { git = "https://github.com/tonewright/stave", tag = "v0.3.1" }
```

Suppose the player has already selected the raincoat. In this example, `Jacket` maps to `0`
and `Raincoat` to `1`. The hood is off. This edit turns it on in `.overtone/state.toml`
without changing the defaults in `overtone.mod.toml`.

Put this in `src/main.rs` and run `cargo run`.

```rust
use stave_records::{File, Kind};

fn main() {
    let source = "[chosen]\nouterwear = 1 # Raincoat\nhood = 0\n";
    let state = File::read(Kind::State, source).unwrap();
    let updated = state.choose("hood", 1.0, None).unwrap();
    print!("{updated}");
}
```

Only the hood value changes. Stave returns the text and leaves saving it to your application.

```toml
[chosen]
outerwear = 1 # Raincoat
hood = 1
```

## Guides

- [Read and edit each file](docs/FILES.md) or inspect the [description schema](crates/words/schema/overtone.mod.schema.json).
- [Inspect controls, diagnose errors and rename symbols](docs/CONTROLS.md).
- [Write conditions](docs/CONDITIONS.md) and [simplify expressions](docs/CONDITIONS.md#canonical-output).
- [Edit TOML directly](docs/DIALECT.md#edits) and handle conflicting changes.
- [Build and test Stave](CONTRIBUTING.md) or browse the [documentation index](DECISIONS.md).

## Project

[Contributing](CONTRIBUTING.md) · [Report a security issue](SECURITY.md) · [GPL-3.0-or-later](LICENSE)
