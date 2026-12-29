# Reading and editing mod files

**Status:** built, 2026-12-29. Supported file versions, Rust examples for all five files and shorthand for format 98 descriptions.

## Choosing a reader

| Text | Entry point | Versions read |
| :--- | :--- | :--- |
| `overtone.mod.toml` | `stave_intent::Intent::read` and `stave_schema::validate` | The reader also accepts fragments. Full validation requires `format = 98`. |
| `.overtone/export.toml` | `File::read(Kind::Export, text)` | `export = 35` |
| `.overtone/import.toml` | `File::read(Kind::Import, text)` | `version` 1 through 24, with a `derive` number |
| `.overtone/state.toml` | `File::read(Kind::State, text)` | `version = 1`, also the default |
| `overtone.profile.toml` | `File::read(Kind::Profile, text)` | `version = 2`, also the default |

[Stave 0.5.0](0.5.0.md) keeps the 0.4.0 file versions. Add `Shape` to exhaustive `StateEdit` matches.
Your application opens files, coordinates writes and saves the text Stave returns.
[Host integration](DESIGN.md#steps) tracks which readers Overtone uses.

## Add the crates

Add the crates you need to `Cargo.toml`. The description examples use `stave-intent` and
`stave-schema`. The other four files use `stave-records`. Run each snippet inside `fn main()`.

```toml
[dependencies]
stave-intent = { git = "https://github.com/tonewright/stave", tag = "v0.5.0" }
stave-schema = { git = "https://github.com/tonewright/stave", tag = "v0.5.0" }
stave-records = { git = "https://github.com/tonewright/stave", tag = "v0.5.0" }
```

Use the same Git URL and tag for each crate. For [controls](CONTROLS.md), add `stave-controls` and
`stave-intent`. For [conditions](CONDITIONS.md), add `stave-condition`. For [TOML edits](DIALECT.md),
add `stave-doc`.

Since 0.3.1, Stave uses [Lexicon](../CONTRIBUTING.md#lexicon-metronome-and-tacet) for keyboard
and texture names. Earlier tags require private crates from Clef. If your application uses
`xxmi-key` directly with Stave, switch to `key-chord` at the [revision Stave uses](../Cargo.toml)
so the [shared types](BOUNDARIES.md#shared-types) match.

## Edit a description

This edit changes one mesh scale and preserves the author's comment.

```rust
use stave_intent::{edit::{batch, Change}, Intent};

let source = "format = 98\n[mesh.coat]\nscale = 1.0 # fit\n";
let intent = Intent::read(source);
assert!(intent.tree.faults().is_empty());
assert!(stave_schema::validate(&intent.tree).is_empty());

let updated = batch(&intent, &[Change::Mesh("coat", "scale", "1.25")]).unwrap();
assert_eq!(updated, "format = 98\n[mesh.coat]\nscale = 1.25 # fit\n");
```

`Intent::read` returns partial results even for damaged text. Check `tree.faults()` for syntax errors
and `stave_schema::validate` for missing or invalid fields. For spelling suggestions and source
locations, use [`Author::findings`](CONTROLS.md#editing-a-description). An editor can
[recheck the next revision](CONTROLS.md#recheck-after-an-edit) after each change.

## Read a companion file

`File::read` checks syntax, version and the import's `derive` number. It borrows the source text.
Choose the matching view for the record. Calling `profile()` on a state file returns `Error::WrongKind`.
Use `file.tree()` with a view's node IDs to locate values in the source.
Use [`stave_doc`](DIALECT.md) directly to repair syntax errors.

If you already have a `stave_doc::Parsed`, pass it to `Intent::from_parsed(parsed)` or
`File::from_parsed(kind, parsed)`. Both run the same checks as their `read` methods without parsing the text again.

`File::edit` applies one [edit batch](DIALECT.md#edits) and checks the resulting syntax, header
and version. Callers changing raw values choose their TOML types. Use `Kind::header` to start a new
record. Editing an older import preserves its original version. Hosts handle migrations.

### Inspect an export

A mesh component has runs that associate a range with a piece. This edit renames the piece
on the first run. To rename a symbol across both files, use a [paired edit](CONTROLS.md#rename-a-symbol).

```rust
use stave_records::{File, Kind};

let source = "export = 35
[mesh.coat.component.0]
runs = [{ piece = 'Collar', at = [0, 3] }] # first
";
let file = File::read(Kind::Export, source).unwrap();
let export = file.export().unwrap();
let run = &export.only().unwrap().components[0].runs[0];
let changed = file.edit(|edits| edits.replace(run.piece.unwrap(), "'Lapel'")).unwrap();
assert_eq!(changed, source.replace("Collar", "Lapel"));
```

`export()` also exposes buffers, remaps, palettes, shape keys, skeletons, passes, resources,
materials, options and shaders. Check `unread` for unknown blocks or malformed structures.
Pass the original tree to `streams` and `Component::draws`. A `Field` distinguishes absent,
malformed and decoded values. `draw_range` reads one site. With an unchanged projection use
`Run::range_field` or `Component::projected_runs` to reuse ranges. See [0.5.0 writers](0.5.0.md).
[Supply the export](CONTROLS.md#what-a-caller-gives) to resolve option variables and values.

### Inspect an import

Read the evidence behind a texture assignment or inspect both sides of a merge conflict.

```rust
use stave_records::{File, Kind};

let source = "version = 24
derive = 7
[picks]
slots = [{ mesh = 'coat', place = 'cloth', replaces = [1, 2] }]
";
let file = File::read(Kind::Import, source).unwrap();
let import = file.import().unwrap();
assert_eq!(import.picks[0].mesh, "coat");
assert!(import.conflicts.is_empty());
```

Incomplete picks and conflicts appear in `unread`. The original nodes hold digests, masks,
passes, grouping and composition data.

### Change a saved choice

`state()` looks up variables by lowercase ASCII spelling. `choose` keeps the spelling in the file.
Pass a list position as the last argument, or `None` to clear a previous position.

```rust
use stave_records::{File, Kind};

let file = File::read(Kind::State, "[chosen]\nHood = 0\n").unwrap();
assert_eq!(file.state().unwrap().chosen["hood"], 0.0);
assert_eq!(file.choose("hood", 1.0, None).unwrap(), "[chosen]\nHood = 1\n");
```

`choose` refuses ambiguous spellings and nonnumeric values. For several changes, pass a slice of
`StateEdit` to `edit_state`. `Switch` writes an integer and `Slider` writes a float. Both preserve
positions. `Position` sets or removes one and `ClearPositions` removes the table. The strict batch
refuses mixed-case headers. `StateError::operation` identifies a bad request where possible.
See [0.5.0](0.5.0.md) for `read_legacy_state`, shape changes, alias handling and renames.

### Read a profile

`drawn` lists the active mods. The first entry for a mod wins within a list.
A saved look takes precedence over saved state.

```rust
use stave_records::{File, Kind, Keeps};

let source = "version = 2
[drawn]
selected = [{ id = 'coat', look = 'Rain' }]
";
let file = File::read(Kind::Profile, source).unwrap();
let profile = file.profile().unwrap();
assert_eq!(profile.drawn[0].keeps, Keeps::Look("Rain".into()));
```

`profile()` also gives access to presets, groups, hidden entries, mixes, faces, expressions and slots.
[`relocate_member`](0.5.0.md) changes one recorded location in the original list.

## Shorter drafts

An editor may accept this draft before saving a description.

```toml
format = 98
[option.Hair]
choices = [
  { name = "Short", show = "Short Hair" },
  { name = "Long", show = "Long Hair" }
]
```

`Intent::read(draft).expand()` writes ordinary format 98. The result has the meaning of this example.

```toml
format = 98
[option.Hair]
choices = ["Short", "Long"]
Short.show = ["Short Hair"]
Long.show = ["Long Hair"]
```

Choice order is explicit. Each record must give a distinct usable name. Mixing records and ordinary choices,
or defining the same content twice, fails. Single strings also work in ordinary choice `show` and `still`
fields and in a rule's `still`. When no expansion is needed, the result borrows the original text.
Keep the draft in the editor. Validate the expanded text and run the
[authoring checks](CONTROLS.md#editing-a-description) before saving. A host reading format 98 directly expects the expanded spelling.

```rust
use stave_intent::Intent;

let draft = "format = 98\n[option.hat]\non.show = 'Cap' # keep\n";
let expanded = Intent::read(draft).expand().unwrap();
assert_eq!(expanded, "format = 98\n[option.hat]\non.show = ['Cap'] # keep\n");
let published = Intent::read(&expanded);
assert!(published.tree.faults().is_empty());
assert!(stave_schema::validate(&published.tree).is_empty());
```
