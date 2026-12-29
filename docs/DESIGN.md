# Stave design decisions

**Status:** partly built, 2026-12-29. Stave reads and edits all five mod files. Overtone has adopted steps 1–3.

## Scope

A tool should be able to read an Overtone file, explain a problem at its source location and
change a single value without reformatting the file. A tool should also be able to use the parser
without installing a game.

[File formats](FILES.md) lists the supported versions and APIs.
[Project boundaries](BOUNDARIES.md) identifies which project owns each operation.

## Reader dependencies and table reuse

The two file readers stand apart. Controls depend on both. Reversing either edge would bring
the editor into a reader. The rules check build and normal dependencies, including the full
dependency tree of the companion reader.

Hosts can use `Held::read` for one judged table and its optional digest, and decide when to
evict it. The existing `Cache` keeps one current slot per optional game. A hit requires both
revision and source. Identical bytes can yield different decisions for written and staged
tables. Keying only by digest would reuse the wrong decision. Supplying no game skips a
comparison that even an empty game name requests. Recheck a seed's identity when installing
its slot, since another reader can fill it after the first lookup. Release the mutex before
dropping the retired value. A caller's destructor can itself ask for a table.

## Shared names

Stave reads keyboard chords and texture names through [Lexicon](BOUNDARIES.md#shared-types).
Keeping copies here would let the importer and editor accept different spellings. Taking these
crates from Clef required access to the evaluator repository to build a description editor.
Stave enables only the `serde` feature of `key-chord` for public keys. Its display parser
accepts legacy key names in format 98 without the `xxmi` feature. Using the INI parser for
descriptions would change the meaning of keys such as `-`.

## Preserve the original text

A typed model alone loses comments, unknown keys and the user's spelling. Stave keeps three views
of the same source.

1. `Document` records the spans of entries, headers and intervening text.
2. `Tree` resolves TOML paths, including inline tables and dotted keys.
3. File readers use node IDs to connect domain concepts such as a switch or an import conflict
   to the original source.

A batch of [edits](DIALECT.md#edits) targets the original tree. The caller receives a single
result or a refusal. This avoids the offset errors that occur when each change starts from
the text produced by the previous one.

**Checking edits.** `Edits::try_apply_with` gives the file reader the document and tree it just
checked. Both `Intent::from_parsed` and `File::from_parsed` accept that pair, so callers can
reuse the parser's work. A checked export passes its `Parsed` value to the editor intact.
`Parsed::edits` binds the batch to the original tree, avoiding a separate document argument
that could belong to another revision. The editor checks the header before opening any export
edit. The reader can refuse a batch without returning changed text.
Rename verification checks each distinct pair of original and updated conditions once.

A general TOML serializer would rewrite unrelated text. The `toml` crate instead serves as an
independent reference in tests. Stave tolerates some nonstandard input to support editors.
[The dialect guide](DIALECT.md#meaning) lists those differences.

## Editing format 98

**Validation.** The checker reads the editor's JSON schema on demand. This gives tools the same
nested keys, limits and patterns without maintaining a second set of validation rules. Syntax
faults remain available even if a caller skips schema validation.

**Controls.** Rebuilding every switch after a mesh edit repeats work. `Author::recheck` shares
the resolved controls when both trees parse cleanly and the game facts, including those from
the export, agree. It compares the typed inputs and their source subtrees. Matching values
alone would let a control point to the wrong node after an insertion, so IDs must also match.
The new view can outlive the old one.

When an option changes, the reader compares each option table and reuses matching switches.
`recheck` keeps the old view usable. `into_recheck` gives up the old view so an editor can
move its switches without changing the public `Vec<Switch>` or sharing mutable state.

**Choice edits.** Rebuilding the whole vocabulary repeats every name lookup. For one changed
switch with the same key, variable and riders, `Choices::replace_steps` can replace that
variable's choices and preserve its rank and aliases. The reader checks dependent conditions
and looks again. A switch sharing its variable with another switch or rider requires the
combined steps, so Stave rebuilds the vocabulary. Faults in the previous controls or several
tables contributing to one switch also prevent individual replacement.

**Incremental checks.** A new option can change the meaning of a condition elsewhere.
Stave reuses expression results by decoded text only when the vocabulary and named
definitions still agree. It never reuses a byte offset. Schema checks compare keys, order,
shapes and literal values. Unchanged valid subtrees can be skipped. Invalid nodes and changed
alternatives are checked again.

**Names.** The option reader and control lookups use `stave_condition::folded` to compare
names with the same ASCII case rules as conditions. Lowercase names need no temporary copy.

A text search for a choice can also find a caption or a choice on another switch.
`Author` indexes typed references on the first lookup. Repeated lookups reuse the index.
[Renames](CONTROLS.md#editing-a-description) can update a description and its export together.

**Material use.** A reference count misses chains and cycles that no part or exported run uses.
The audit follows both material links from known uses. It checks each kind of cycle separately
because the two links resolve different properties. An incomplete export cannot prove absence.

**Shorthand.** An editor can [expand a draft](FILES.md#shorter-drafts) into format 98 before
saving. An immediate format change would require all existing readers to upgrade. Expansion
keeps the order explicit and leaves ordinary descriptions unchanged.

**Repeated conditions.** Authors choose which expressions to extract and what to call them.
Automatic extraction could make a short condition harder to understand by moving it away from
the piece it controls.

## Conditions and game data

Diagnostics use the same parser as evaluation. With up to four single-variable tests there
are at most 16 truth assignments, so validation can skip the diagram. A named condition
can expand beyond those limits, and figure warnings depend on meaning. Both use full
evaluation. When a caller needs the diagram, the vocabulary caches each toggle test on
first use. Changing a variable's steps discards its cached test and the set of reachable
states. The other tests remain available.

Tacet represents the states in which a condition holds as a decision diagram. Enumerating
all combinations of alternatives joined by `and` can grow exponentially. The parser limits
variables, diagram tests and alternatives. See [condition limits](CONDITIONS.md#syntax-and-limits).

The host supplies facts such as figure names and switch values. A missing fact leaves a
reference unchecked. Supplying an empty list explicitly tells the checker that there are
no entries. The host decides whether unresolved data should prevent rendering.

## Companion files

The four [companion readers](FILES.md#choosing-a-reader) share version checks and a lossless
edit path. Structured views expose fields needed by editors. Other details, including shader
bindings and import evidence, remain accessible through node IDs.

Moving Overtone's entire format implementation here would introduce dependencies on rendering,
game layouts and the INI evaluator. Stave keeps its APIs independent of these components.
The host can run in a game process, a desktop application or another environment with its own
file access rules.

**Original declarations.** `streams` and `Component::draws` borrow the original export in source
order. `Field` retains a node even on a bad value. Flattening an override into an inherited
stream would lose the site of a bad declaration. Treating every field error as an unread
inventory would stop independent checks. `Mesh::checked_worn` rejects malformed lists and
material sites for edits. This keeps a misshapen layer from being rewritten as a known row.
Audition decides what each draw can use. Writers can share `write_stream` for the inline
value. Ordering, paths and omission rules vary by caller.

**Editor lifetime.** A `PreparedExport` shares the document, tree and option identities. It
classifies the header once and projects records on demand. A description with local materials
can reuse the set of worn names. Incomplete evidence suppresses advice about unused materials.
A global cache would need an eviction policy and a key for unsaved text. The caller already
knows when bytes change and can retain the previous view. Game facts are supplied separately.

**State changes.** `edit_state` separates the numeric choice from its list position. The host
knows when a change invalidates one position or the whole table. A list of repeated `choose`
calls would both choose a policy implicitly and reparse every intermediate file. The batch
indexes the requested names, walks each affected table and checks the final output once.
The text editor checks numeric replacements with the tree's number parser. Building a temporary
document for each number adds allocations without checking anything else about that value.
A permanent index would cost every reader. Under a header, `Edits::insert_entries` groups
new rows with plain spacing. Single `choose` calls keep their existing alignment.

**[0.5.0](0.5.0.md) editing.** An opt-in state reader checks the original document and retains
the same policy for output. Prefixing old lines with comment markers shifts every later span.
Permitting them in the general reader would change all files. The scanner reports an open
collection even where the tree skipped an entry. State edits require an explicit collision rule.
Profile edits find one member in the source list because projecting it can drop malformed rows.
Neither operation allocates a serial, chooses a path or acquires a lock.

Prepared facts share immutable identity maps. `projected_runs` explicitly uses an unchanged
projection because a caller can mutate public records. `draws` keeps reading the original tree.
Shared writers stop at the fields both producers spell alike. `editorial` reuses the reference
index and omits the material audit for hosts running Audition. A second validator here would
duplicate decisions about native reachability and severity.

## Steps

A step is complete once Overtone uses the implementation and the compatibility check passes.
Other tools can already use the [file readers and editors](FILES.md#add-the-crates) and
[authoring APIs](CONTROLS.md#editing-a-description) in steps 4–6.

| Step | Scope | Compatibility check | State |
| --- | --- | --- | --- |
| 1 | TOML, typed rows, vocabulary and description reader | Tests run without Overtone | Complete |
| 2 | Overtone adopts the shared readers | Equivalent descriptions and explicit edit failures | Complete |
| 3 | Conditions and controls | Compare real conditions and controls | Complete |
| 4 | State, import and profile text | Compare edited bytes with the host's writers | Stave API available |
| 5 | Export data and edits | Compare export bytes with the host's writer | Stave API available |
| 6 | Reference lookup, edits and diagnostics | Compare host edits and findings | Stave API available |
| 7 | File versions and key reference | One authoritative source per version | Planned |

For steps 4–6, compare real files and host behavior before removing the existing host code.
A successful unchanged round trip alone cannot establish writer compatibility.

## Verification

- Randomized cases check byte preservation and compare edits against a plain table model.
- Schema tests compare editor rules with the keys and values the readers accept.
- Condition tests compare evaluation over reachable states and exercise parser limits.
- Allocation tests cover document parsing and narrow tables.
- [Real-library checks](COMPARE.md) test deployed files without writing to them.
