# TOML parsing and edits

**Status:** built, 2026-12-29. How `stave-doc` preserves source text, resolves keys, reports syntax errors and applies edits.

## Lines

`Document::parse` borrows the input. It records spans for headers, entries and the text between them,
including comments, blank lines and unrecognized lines. Quoted keys can contain `=` or `]`
without ending the key or header. An entry can span several lines if brackets
remain open. The spans cover every byte. Until an edit occurs, `Document::render` returns the original
string by reference, even for malformed input.

`Parsed::document` exposes those nodes beside the resolved tree. `Node::unclosed` marks an entry
that reaches the end inside a collection. In `[*]` followed by `x=[` it matters even though the
invalid header keeps the entry out of the tree. The [legacy state reader](0.5.0.md) refuses
this case because appending a section would put it inside the array.

## Meaning

`Tree::of` resolves a document into tables, arrays and values. The following three **separate files**
all store the same value at the path `["option", "hair", "0", "show"]`.

```toml
[option.hair.0]
show = ["Coat"]
```

```toml
[option.hair]
0.show = ["Coat"]
```

```toml
[option.hair]
0 = { show = ["Coat"] }
```

Use `Tree::path` with unquoted key segments. A key such as `"coat.long"` is one segment.
Each `Id` belongs to the tree that produced it. After editing, parse the new text before looking up
new IDs. `key_span` locates a key and `span` locates its value or header in the original UTF-8 bytes.

Strings borrow their source unless decoding requires a new string. Numeric accessors support TOML
forms including underscores and hexadecimal integers. The [allocation check](COMPARE.md) measures
one allocation for parsing a nonempty document and two for building a tree with at most 32 keys
per table. Wider tables use an index during construction.

### Error recovery

`Tree::faults` reports duplicate keys and tables, invalid paths, malformed keys or values, stray
lines and nesting deeper than 64 levels. The first occurrence of a duplicate key supplies the value.
The reader continues after a fault so an editor can show the rest of the file.

Stave differs from a strict TOML reader in several places.

- A multiline string produces a fault. Its opening line yields an empty string and later lines
  are parsed individually. A later line that looks like a header can start a table.
- Dates and times are checked and retained as text.
- The parser accepts non-ASCII letters in bare keys and some control characters in strings.
  Use standard TOML when writing files for other readers.

## Edits

`Edits::new` takes a document and its tree. Each operation addresses the original source.
For example, setting a field and renaming its parent in one batch updates the renamed table.

```rust
use stave_doc::{Document, Edits, Tree};

let source = "[option.hat]\nkey = 'F6' # toggle\n";
let doc = Document::parse(source);
let tree = Tree::of(&doc);
let hat = tree.path(tree.root(), &["option", "hat"]).unwrap();
let mut edits = Edits::new(&doc, &tree);
edits.set(hat, &["key"], "'F7'");
edits.rekey(hat, "cap");
assert_eq!(edits.try_apply().unwrap(), "[option.cap]\nkey = 'F7' # toggle\n");
```

| Operation | Effect |
| --- | --- |
| `set` | Replace a value or insert a key using the surrounding table's style. The value argument is TOML text. |
| `insert_entries` | Insert new values in a top-level table. New lines under a header use `key = value` spacing. An implicit parent opens before its first child. |
| `remove` | Remove an entry, an array item and its separator, or the blocks belonging to a table. |
| `rekey` | Rename a key everywhere its path occurs, quoting the new name as needed. |
| `rename` | Like `rekey` with the new key already spelled as TOML. |
| `duplicate` | Copy a header block, or copy a dotted or inline table as an inline value without comments. Nested headers prevent duplication. |
| `push` | Append array items, matching line breaks where possible. |

Repeated calls to `append_entry` share one header per table, in order of first use. A `set`
that creates a table can place it later, even if you called `set` first. Items pushed to the
same array keep their insertion order.

Array insertions accept bracketed values such as `items = [1, 2]`. Other targets, including
arrays of tables written as `[[items]]`, return `Conflict::Blocked` when you apply the batch.

`try_apply` returns the edited text or a `Conflict`. The older `apply` method returns `None` on failure.
Use `try_apply_with` to inspect the parsed output in the same pass. The callback runs only
after edit conflicts and new syntax errors have been checked. It can return its own error
to refuse the change.

A batch fails when operations overlap, a path is blocked by a scalar, a name collides, a new value
is invalid or the output introduces a syntax fault in the edited spans. Removing both a table and
one of its children counts as one removal.

A pre-existing fault outside the edits can remain. Editing a duplicate key changes its first occurrence
and leaves the later one in place. A removed line takes its own trailing comment. Standalone
comments between entries stay, including when a separator follows a comment on the next line.
A removed header block also leaves standalone comments in place. For edits inside a string, `string_offsets` maps decoded bytes back to source bytes, including escapes.

### Description batches

`stave_intent::edit::batch` accepts an existing `Intent` and a slice of `Change` values.
Use `Set` or `Remove` for a path, `Preamble` for a root field in schema order and `Mesh` for mesh
fields. Additions to the same new mesh share a header.

An unchanged result borrows the input. On failure, `Failure` identifies the operation by index
when possible. The convenience functions `preamble` and `mesh` return the input unchanged on
failure, which makes `batch` the better choice when a caller needs to distinguish failure from a no-op.

`Edits::remove_in_place` keeps blank lines above a final table, including space a preceding
opaque section owns. Ordinary `remove` may consume those lines.

## Spelling

`quote` writes a string and `float` writes a number. `toml_key` uses double quotes when needed.
`key_of` prefers single quotes for keys with backslashes, with double quotes as a fallback.
`Out` writes headers and entries.

## Versions

`stated_version` reads the root version key. `stated_version_in` uses a tree already in memory.
`file-version` distinguishes current, supported older, unsupported older, newer, missing and
malformed versions. A file type can define a default for an omitted version.
[Companion files](FILES.md#choosing-a-reader) reject unsupported versions and version-changing edits.

## Tables

`stave-table` decodes typed rows from a tree. Unknown keys produce line-specific faults unless a
table explicitly accepts them. `Spell` serializes rows deterministically. Use `Edits` to preserve
handwritten formatting.

## Description keys

`stave-schema` classifies keys as authored or derived. Treat unfamiliar keys as authored so a tool
does not overwrite them when regenerating derived fields. Full validation uses the
[editor schema](../crates/words/schema/overtone.mod.schema.json). Check `Tree::faults` separately
for syntax errors.
