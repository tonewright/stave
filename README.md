# Stave

Stave is a Rust library for Overtone’s TOML mod format. Use it to validate a mod
description, inspect an export or change a player’s saved choices. Edits preserve
comments, spacing and line endings outside the text you change.

[Stave 0.3.0](https://github.com/tonewright/stave/releases/tag/v0.3.0) · [File formats](docs/FILES.md) · [Contributing](CONTRIBUTING.md) · [GPL-3.0-or-later](LICENSE)

## A format 98 example

This `overtone.mod.toml` gives the player a switch called `hood`. The `when`
condition shows the hood only while the switch is on.

```toml
format = 98

[option.hood]
default = "off"

[piece.Hood]
when = "hood"
```

The hood starts hidden. Overtone saves the player's choice in `.overtone/state.toml`,
so turning the hood on leaves the author's default intact.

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

Add `stave-records` to your `Cargo.toml`. You need Git read access to Stave.

```toml
[dependencies]
stave-records = { git = "https://github.com/tonewright/stave", tag = "v0.3.0" }
```

Put this in `src/main.rs` and run `cargo run`. The example changes the saved value from
`0` (off) to `1` (on) in memory. Your application decides when to write the result.

```rust
use stave_records::{File, Kind};

fn main() {
    let source = "[chosen]\nhood = 0 # rain gear\n";
    let state = File::read(Kind::State, source).unwrap();
    let updated = state.choose("hood", 1.0, None).unwrap();
    print!("{updated}");
}
```

The comment stays in place.

```toml
[chosen]
hood = 1 # rain gear
```

## Guides

- [Read and edit each file](docs/FILES.md) or inspect the [description schema](crates/words/schema/overtone.mod.schema.json).
- [Inspect controls, diagnose errors and rename symbols](docs/CONTROLS.md).
- [Write conditions](docs/CONDITIONS.md) and [simplify expressions](docs/CONDITIONS.md#canonical-output).
- [Edit TOML directly](docs/DIALECT.md#edits) and handle conflicting changes.
- [Build and test Stave](CONTRIBUTING.md) or browse the [documentation index](DECISIONS.md).
