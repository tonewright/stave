# Stave

[![Check Stave](https://github.com/tonewright/stave/actions/workflows/check.yml/badge.svg?branch=main&event=push)](https://github.com/tonewright/stave/actions/workflows/check.yml)
[![License GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue)](LICENSE)

Stave reads, validates and edits Overtone mod files in Rust. Edits preserve comments,
spacing and line endings outside the changed text. Your application handles file I/O.

In this format 98 description, **F6** selects the raincoat and raises the hood.
The option's `when` controls whether the switch is available. The piece's `when`
controls whether the hood appears.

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

## Change a saved choice in Rust

Add `stave-records` to `Cargo.toml`.

```toml
[dependencies]
stave-records = { git = "https://github.com/tonewright/stave", tag = "v0.5.0" }
```

This example turns on the hood in `.overtone/state.toml`. The comment and the saved
outerwear choice stay intact.

```rust
use stave_records::{File, Kind};

fn main() {
    let source = "[chosen]\nouterwear = 1 # Raincoat\nhood = 0\n";
    let state = File::read(Kind::State, source).unwrap();
    let updated = state.choose("hood", 1.0, None).unwrap();
    assert_eq!(updated, "[chosen]\nouterwear = 1 # Raincoat\nhood = 1\n");
}
```

## Choose a crate

| Task | Crate |
| --- | --- |
| [Read and edit a description](docs/FILES.md#edit-a-description) | `stave-intent` |
| [Validate description fields](crates/words/schema/overtone.mod.schema.json) | `stave-schema` |
| [Inspect exports and imports or edit state and profiles](docs/FILES.md#read-a-companion-file) | `stave-records` |
| [Resolve controls, check references and rename symbols](docs/CONTROLS.md) | `stave-controls` |
| [Parse and simplify conditions](docs/CONDITIONS.md) | `stave-condition` |
| [Edit TOML by source location](docs/DIALECT.md#edits) | `stave-doc` |

See [supported file versions](docs/FILES.md#choosing-a-reader) and
[upgrading to Stave 0.5.0](docs/0.5.0.md).

[Documentation](DECISIONS.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [License](LICENSE)
