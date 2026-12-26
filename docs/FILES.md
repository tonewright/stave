# Reading and editing mod files

**Status:** built, 2026-12-26. Stave's text APIs for companion records and opt-in authoring drafts. Host adoption is tracked in [DESIGN](DESIGN.md#steps).

## Choosing a reader

| Text | Entry point | Versions read |
| :--- | :--- | :--- |
| `overtone.mod.toml` | `stave_intent::Intent::read` and `stave_schema::validate` | The reader also accepts fragments. Full validation requires `format = 98`. |
| `.overtone/export.toml` | `File::read(Kind::Export, text)` | `export = 35` |
| `.overtone/import.toml` | `File::read(Kind::Import, text)` | `version` 1 through 24, with a `derive` number |
| `.overtone/state.toml` | `File::read(Kind::State, text)` | `version = 1`, also the default |
| `overtone.profile.toml` | `File::read(Kind::Profile, text)` | `version = 2`, also the default |

Import `File` and `Kind` from `stave_records`. A `File` borrows the original text.
Use node IDs from a typed view with `file.tree()` to inspect values or show their source spans.
`File::read` rejects syntax errors and unsupported versions. Calling `profile()` on a state file,
for example, returns `Error::WrongKind`. Use `stave_doc` directly to repair syntax errors.
The host owns file paths, locks and writes.

If you already have a `stave_doc::Parsed`, pass it to `Intent::from_parsed(parsed)` or
`File::from_parsed(kind, parsed)`. Both run the same checks as their `read` methods without parsing the text again.

```rust
use stave_records::{File, Kind};

let source = "export=35\n[mesh.coat.component.0]\nruns=[{piece='Collar',at=[0,3]}] # first\n";
let file = File::read(Kind::Export, source).unwrap();
let export = file.export().unwrap();
let run = &export.only().unwrap().components[0].runs[0];
let changed = file.edit(|edits| edits.replace(run.piece.unwrap(), "'Lapel'")).unwrap();
assert_eq!(changed, source.replace("Collar", "Lapel"));
```

`File::edit` applies one [edit batch](DIALECT.md#edits) and checks the resulting syntax, header
and version. Callers changing raw values choose their TOML types. Use `Kind::header` to start a new
record. Editing an older import preserves its original version. Hosts handle migrations.

- `export()` gives meshes, components, ranges, runs, buffers, sources, remaps, palettes, shape keys,
  skeletons, passes, resources, materials, options and shaders. `options` is also the reader used by
  `stave_controls::Given`. `unread` lists unrecognised top-level blocks and malformed block structures.
- `import()` gives provenance, picks and conflicts. The original nodes hold digest, mask, pass, word,
  grouping and composition evidence. Incomplete picks and conflicts appear in `unread`.
- `state()` stores numeric choices and list positions under ASCII-lowercase names. `choose` changes a choice and
  sets or clears its list position. It refuses to overwrite an ambiguous spelling or a nonnumeric subtree.
- `profile()` gives selections, presets, groups, hidden entries, mixes, faces, expressions and slots.
  The first entry for a mod wins within a list. A saved look takes precedence over saved state.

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
