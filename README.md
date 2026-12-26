# Stave

**Status:** partly built, 2026-12-26. Private Rust workspace for Overtone mod files. The APIs are under development. The companion file readers are available for testing before host adoption.

Stave lets editors and command-line tools inspect, validate and edit Overtone mod files. It works on
strings. An unchanged document round-trips byte for byte. An edit preserves unrelated text, including
comments, whitespace and line endings.

## Read and edit a description

This example changes a mesh scale and keeps the author's comment.

```rust
use stave_intent::{edit::{batch, Change}, Intent};

let source = "format = 98\n[mesh.coat]\nscale = 1.0 # fit\n";
let intent = Intent::read(source);
assert!(intent.tree.faults().is_empty());

let updated = batch(&intent, &[Change::Mesh("coat", "scale", "1.25")]).unwrap();
assert_eq!(updated, "format = 98\n[mesh.coat]\nscale = 1.25 # fit\n");
```

`Intent::read` keeps partial results for damaged files. Check `intent.tree.faults()` for syntax errors.
Use `stave_schema::validate(&intent.tree)` for a complete format 98 description, or
[`Author::findings`](docs/CONTROLS.md#editing-a-description) for editor diagnostics with source locations.

## Choose a crate

| Task | Start with | Guide |
| --- | --- | --- |
| Read `overtone.mod.toml`, edit keys or expand shorthand | `stave-intent` | [File formats](docs/FILES.md) |
| Check types, limits and allowed keys | `stave-schema` | [JSON schema](crates/words/schema/overtone.mod.schema.json) |
| Find references, rename symbols or inspect switches, sliders and looks | `stave-controls` | [Controls and editing](docs/CONTROLS.md) |
| Parse, compare or write conditions | `stave-condition` | [Condition syntax](docs/CONDITIONS.md) |
| Edit an export, import record, state or profile | `stave-records` | [Versions and APIs](docs/FILES.md#choosing-a-reader) |
| Work directly with TOML nodes and source spans | `stave-doc` | [TOML and edits](docs/DIALECT.md) |

The host supplies game data, opens files, coordinates writes and renders the mod.
See [project boundaries](docs/BOUNDARIES.md) for the division of responsibilities.

## Get started

Stave 0.3.0 supports description format 98. You need [rustup](https://rustup.rs/), Git and read access to
[Clef and Metronome](CONTRIBUTING.md#clef-metronome-and-tacet).
Run these commands from the repository root. Rustup selects the [pinned toolchain](rust-toolchain.toml).

```sh
cargo test --locked --workspace
cargo doc --locked --no-deps -p stave-intent --open
```

To use the example in another project, pin the release in `Cargo.toml`.

```toml
[dependencies]
stave-intent = { git = "https://github.com/tonewright/stave", tag = "v0.3.0" }
```

## Upgrading from 0.2.0

Format 98 files need no migration. If you use Clef or Tacet directly, match the
[shared revisions](docs/BOUNDARIES.md#shared-types) in [Cargo.toml](Cargo.toml).
Editors can [recheck a description](docs/CONTROLS.md#recheck-after-an-edit) after a change
or [reuse a parsed file](docs/FILES.md#choosing-a-reader) when checking an edit.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the development workflow and
[the documentation index](DECISIONS.md) for design decisions, compatibility and tests.

## License

[GPL-3.0-or-later](LICENSE)
