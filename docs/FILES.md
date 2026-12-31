# Reading and editing mod files

**Status:** built, 2026-12-30. Supported file versions, Rust examples for all five files and shorthand for descriptions.

## Choosing a reader

| File | Reader | Supported header |
| --- | --- | --- |
| `overtone.mod.toml` | `Intent::read` | `format = 98` for full validation. Fragments can omit it. |
| `.overtone/export.toml` | `File::read(Kind::Export, text)` | `export = 36` |
| `.overtone/import.toml` | `File::read(Kind::Import, text)` | `version` 1 through 24 and a `derive` number |
| `.overtone/state.toml` | `File::read(Kind::State, text)` | `version = 1` or omitted |
| `overtone.profile.toml` | `File::read(Kind::Profile, text)` | `version = 2` or omitted |

Your application reads the files, coordinates writes and saves the returned text.
See [Integrating Stave](BOUNDARIES.md) for partial reads and paired edits.

## Add the crates

Follow the [install example](../README.md#install) for each crate you need.
Use `stave-intent` and `stave-schema` for descriptions and `stave-records` for companion files.
Keep [shared dependency revisions](BOUNDARIES.md#shared-types) aligned.
Run each Rust example inside `fn main()`.

## Edit a description

```rust
use stave_intent::{edit::{batch, Change}, Intent};
use stave_schema::FORMAT;

let source = format!("format = {FORMAT}\n[mesh.coat]\nscale = 1.0 # fit\n");
let intent = Intent::read(&source);
assert!(intent.tree.faults().is_empty());
assert!(stave_schema::validate(&intent.tree).is_empty());

let updated = batch(&intent, &[Change::Mesh("coat", "scale", "1.25")]).unwrap();
assert_eq!(updated, source.replace("1.0", "1.25"));
```

`Intent::read` can return a partial description. Check `tree.faults()` for syntax errors and
`stave_schema::validate` for missing or invalid fields. For source locations and spelling
suggestions, use [`Author::findings`](CONTROLS.md#editing-a-description).

## Read a companion file

`File::read` borrows the text and checks syntax, version and the import's `derive` number.
A mismatched view such as `profile()` on a state file returns `Error::WrongKind`.
Look up node IDs in `file.tree()`. To repair syntax errors, use [`stave-doc`](DIALECT.md).

Reuse a `stave_doc::Parsed` with `Intent::from_parsed(parsed)` or `File::from_parsed(kind, parsed)`.
Both apply the same checks as `read`.

`File::edit` checks the [batch](DIALECT.md#edits) and the resulting file. It preserves the
file version, including older import versions. Use `Kind::header` to start a new file.

### Inspect an export

This edit renames the piece on the first run. For a rename across the description and
export, use a [paired edit](CONTROLS.md#rename-a-symbol).

```rust
use stave_records::{File, Kind};

let source = Kind::Export.header() + "[mesh.coat.component.0]\nruns = [{ piece = 'Collar', at = [0, 3] }]\n";
let file = File::read(Kind::Export, &source).unwrap();
let export = file.export().unwrap();
let run = &export.only().unwrap().components[0].runs[0];
let changed = file.edit(|edits| edits.replace(run.piece.unwrap(), "'Lapel'")).unwrap();
assert_eq!(changed, source.replace("Collar", "Lapel"));
```

Check `export.unread` for unknown or malformed blocks. A `Field` distinguishes absent,
malformed and decoded values. Use the same tree for all lookups.

| Task | API |
| --- | --- |
| Read buffer declarations and overrides | `streams` |
| Read every run or layer from the source | `Component::draws` |
| Read one `at` pair | `draw_range` |
| Reuse decoded ranges from an unchanged export | `Run::range_field` or `Component::projected_runs` |
| Write a complete inline stream | `write_stream` |
| Append `piece` and `at` or `first` and `count` | `write_run_fields` or `write_range_fields`. Supply the braces and optional fields. |

`Export::only` returns the unique mesh with a decodable vertex count, or the sole mesh
if its count is missing or malformed. It returns `None` for an ambiguous selection.
Use `mesh.vertex_count(tree).id().is_some()` to check whether the field is present.

Both run iterators keep the original row numbers, including malformed rows.
[Supply the export](CONTROLS.md#what-a-caller-gives) to resolve option variables and values.

### Inspect an import

```rust
use stave_records::{File, Kind};

let source = Kind::Import.header() + "derive = 7
[picks]
slots = [{ mesh = 'coat', place = 'cloth', replaces = [1, 2] }]
";
let file = File::read(Kind::Import, &source).unwrap();
let import = file.import().unwrap();
assert_eq!(import.picks[0].mesh, "coat");
assert!(import.conflicts.is_empty());
```

Incomplete picks and conflicts appear in `unread`. The original nodes hold digests, masks,
passes, grouping and composition data.

### Change a saved choice

`editable_state(names)` checks the same keys that a unique batch would edit in
`chosen` and `at`. It rejects duplicate or malformed targets and non-finite choices.
Use [editable controls](CONTROLS.md#editable-choices) to apply description rules too.

`state()` folds ASCII case in choice and position keys. [`choose`](../README.md#install)
keeps the original spelling. Pass a list position or `None` to clear it.

Use `edit_state` to apply several operations together. A refusal returns no edited text.
`StateError::operation` identifies the failing request when possible.

| `StateEdit` | Effect |
| --- | --- |
| `Switch` or `Slider` | Write an integer or float. Keep list positions. |
| `Position` | Set one position or remove it with `None`. |
| `ClearPositions` | Remove the position table. Cannot be combined with `Position`. |
| `Shape` | Set a shape value or remove it with `None`. Zero is a value. |

### Legacy state

`File::read_legacy_state` accepts standalone semicolon comments, opaque `[*]` blocks and
mixed-case headers. It preserves byte offsets. The tree retains tolerated syntax faults
and omits wildcard entries. The reader rejects ambiguous headers, dotted or inline state tables
and [unclosed collections](DIALECT.md#lines).

```rust
use stave_records::{ChoiceKeys, File, StateEdit::Switch};

let source = "; saved\n[Chosen]\nHood=0 # keep\nhood=0\n";
let file = File::read_legacy_state(source).unwrap();
let edits = [Switch("hood", 1)];
assert!(file.edit_state(&edits).is_err());
let updated = file.edit_state_with(&edits, ChoiceKeys::All).unwrap();
assert_eq!(updated, "; saved\n[Chosen]\nHood=1 # keep\nhood=1\n");
```

`ChoiceKeys::All` updates every numeric case variant in `chosen`. It still rejects malformed
values and duplicate requests. Positions and shape keys must remain unambiguous.

`rename_state(from, to, policy)` renames a variable in `chosen` and `at` together.
`Taken::Refuse` rejects an occupied destination. `Taken::Replace` removes a valid destination
only in tables that also contain a unique source.

### Read a profile

`drawn` lists active mods. The first entry for each ID wins. A saved look takes precedence
over saved state. To change only the recorded location, use `relocate_member`.

```rust
use stave_records::{File, Kind, Keeps, MemberList};

let source = "[drawn]\nselected=[{id='coat',was='old',look='Rain'}]\n";
let file = File::read(Kind::Profile, source).unwrap();
assert_eq!(file.profile().unwrap().drawn[0].keeps, Keeps::Look("Rain".into()));
let updated = file.relocate_member(MemberList::Drawn, "coat", "new").unwrap();
assert_eq!(updated, source.replace("'old'", "\"new\""));
```

Use `MemberList::Preset(name)` for an exact preset name or `MemberList::Group(index)`
for a zero-based group in source order. The edit refuses missing targets, duplicate IDs,
malformed lists and non-string locations. Your application manages the serial.

## Shorter drafts

`Intent::expand` converts inline choices to the current format. Use distinct names and one choice
syntax per list. Duplicate content fails expansion.

```rust
use stave_intent::Intent;
use stave_schema::FORMAT;

let draft = format!("format = {FORMAT}\n[option.Hair]\nchoices = [{{ name = 'Short', show = 'Cap' }}]\n");
let expanded = Intent::read(&draft).expand().unwrap();
let published = Intent::read(&expanded);
assert!(published.tree.faults().is_empty());
assert!(stave_schema::validate(&published.tree).is_empty());
let t = &published.tree;
let show = t.path(t.root(), &["option", "Hair", "Short", "show"]).unwrap();
assert_eq!(t.texts(show), ["Cap"]);
```

A single string also works in a choice's `show` or `still` and a rule's `still`.
If no expansion is needed, the result borrows the input. [Check the expanded text](CONTROLS.md#editing-a-description)
before saving it.
