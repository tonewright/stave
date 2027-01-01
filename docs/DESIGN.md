# Stave design decisions

**Status:** built, 2027-01-01. Crate dependencies, lossless editing and incremental validation.

## Crate layers

Stave reads [mod files](FILES.md) from text and reports problems at their source locations.
The [application](BOUNDARIES.md) supplies game data and handles file I/O.

Each layer can use crates in its own row or earlier rows. Base crates have no dependencies
on other workspace crates.

| Layer | Responsibility |
| :--- | :--- |
| `base` | File versions, digests and relative paths |
| `text` | TOML parsing, source spans, edits and typed tables |
| `words` | Description schema, localization, piece names and condition syntax |
| `files` | File readers, controls, diagnostics and paired edits |

Within `files`, `stave-intent` and `stave-records` work independently. `stave-controls`
depends on both. A tool that edits saved choices can build without the description schema
or condition evaluator. The [dependency tests](../tools/rules/rules.rs) check this across
direct and transitive build and runtime dependencies.

The state reader stays permissive for inspection. Its opt-in editable view uses the writer's
key lookup so that editing cannot silently replace a malformed value with a default.
Controls resolves the declared choices and linked values above that view. Putting those
checks in Records would make a standalone state editor depend on the description schema.

## Table caching

Use `Held::read` to manage the lifetime of a table and its optional digest. `Cache` keeps
one slot per optional game. Passing `None` skips the game comparison. An empty name
requests a comparison.

`Cache::get` checks both source and revision. Identical bytes can produce different
decisions for written and staged tables. `Cache::seed` can recognize the same static
string without recomputing its digest.

Before replacing a slot, the cache checks whether another reader filled it during lookup.
It releases the mutex before dropping the old value so a caller's destructor can request
another table.

## Shared names

[Lexicon](BOUNDARIES.md#shared-types) supplies keyboard and texture names. Stave uses
the display parser in `key-chord` with only the `serde` feature enabled. It accepts
[legacy shortcuts](CONTROLS.md#keys) and distinguishes the main keyboard's minus key
from the numeric keypad's subtract key.

## Preserve the original text

A typed model loses comments, unknown keys and spelling. `Document` records the spans of
headers, entries and intervening text. `Tree` resolves paths, including inline tables and
dotted keys. File readers keep node IDs so a tool can trace a switch or import conflict
back to the source.

`Parsed::edits` binds a [batch](DIALECT.md#edits) to one document and tree. Every edit
uses the original offsets. `Edits::try_apply_with` passes the checked output to the file
reader, which can reject the entire batch or reuse the parse. Export edits require a
valid header. Rename verification checks each distinct pair of old and new conditions once.

Tests compare results with the `toml` crate. The [dialect guide](DIALECT.md#meaning)
lists the input Stave accepts for editing beyond standard TOML.

## Editing a description

**Validation.** Stave loads the [JSON schema](../crates/words/schema/overtone.mod.schema.json)
on demand. Editors can use the same nested keys, limits and patterns. Syntax faults remain
available without schema validation. Rechecks compare keys, order, shapes and literal
values. They skip unchanged valid subtrees and revisit invalid nodes and changed alternatives.

**Layers over the scene.** `after = "scene"` is a key of a layer, and what such a layer
reads is an input of its material, `{ scene = "colour" }`. A table of its own for effects
would repeat a layer's material, condition and topology. The scene is a form of its own
because `{ game = "<word>" }` names a texture of the object, and the lit scene is none.
A structured buffer states `stride` where a typed one states `format`, since one reader
needs the element's size and the other its type. Materials and passes list their input
forms apart. One shared list would let an editor offer a pass the scene, which only a
layer drawn after it can read.

**Controls.** `Author::recheck` can share resolved controls when both trees parse cleanly
and the game facts, export facts, typed inputs and source subtrees agree. Node IDs must
also match because an insertion can move a reference without changing its value.
When an option changes, Stave compares individual tables and reuses matching switches.
`recheck` keeps the old view usable. `into_recheck` consumes it so unchanged switches
can move into the new view without copying them.

**Choices.** If one switch changes but keeps its key, variable and `also` bindings,
`Choices::replace_steps` preserves the variable's rank and aliases. Stave rebuilds the
vocabulary if switches share a variable, several tables contribute to a switch or the old
controls have faults. It rechecks dependent conditions and looks.

**Conditions.** Stave reuses results by decoded text only while the vocabulary and named
definitions agree. It computes byte offsets from the new source. Option and control lookup
use `stave_condition::folded` for the same ASCII case rules as conditions. Lowercase names
need no temporary copy.

**References.** A text search can match captions or a choice on another switch.
`Author` indexes typed references on first use and shares the index across
[renames and audits](CONTROLS.md#editing-a-description). `editorial` skips material checks.
`audit` follows `like` and `over` from known material uses. It checks cycles separately
because the two links resolve different properties.
An incomplete export cannot establish that a material is unused.

**Authoring.** [Draft expansion](FILES.md#shorter-drafts) preserves choice order and
produces the current format without requiring other readers to upgrade. Authors choose which
conditions to extract and name. Automatic extraction can separate a short expression
from the piece it controls.

## Conditions and game data

Diagnostics and evaluation share a parser. With up to four single-variable tests there
are at most 16 truth assignments, so validation can skip the decision diagram. Named
conditions can exceed that limit. Stave uses full evaluation for named conditions and
figure warnings.

Tacet represents the states in which a condition holds as a decision diagram. Expanding
alternatives joined by `and` can require exponentially many combinations. The parser
[limits variables, tests and alternatives](CONDITIONS.md#syntax-and-limits).
The vocabulary caches each toggle test on first use. Changing a variable's steps
invalidates its test and the set of reachable states. Other tests remain available.

Omitting the figure list leaves figure names unchecked. Supplying an empty list means
the object has no figures.

## Companion files

The four [companion readers](FILES.md#read-a-companion-file) share version checks and
the edit path. Node IDs give access to details outside the typed views, including shader
bindings and import evidence.

**Export declarations.** `streams` and `Component::draws` read the original tree in source
order. `Field` keeps the node of a malformed value so tools can report an invalid override
and continue checking other fields. `projected_runs` reuses decoded ranges only on request
because callers can mutate public records. `Mesh::checked_worn` rejects malformed lists,
malformed rows and non-string material names before editing.
[Export writers](FILES.md#inspect-an-export) format individual fields. The application
chooses field order, paths and omissions.

**Export reuse.** `PreparedExport` shares the parse and option identities, checks the
header once and projects records on demand. A description with local materials can reuse
the set of material names used by meshes. The caller knows when unsaved text changes and when to discard
the parse. A global cache would need its own keys and eviction policy.

**State changes.** `edit_state` separates a numeric choice from its list position so the
application can invalidate one position or the whole table. A batch indexes requested names,
walks each affected table and checks the output once. Numeric replacements use the
tree's number parser without a temporary document per value. `Edits::insert_entries`
groups new rows under a header with plain spacing. Single `choose` calls keep the
existing alignment.

**Legacy state.** The [opt-in reader](FILES.md#legacy-state) accepts old syntax without
inserting comment markers that shift source spans. It checks output under the same rules.
The scanner detects open collections even when an invalid header hides an entry from
the tree. The caller chooses how to handle aliases and rename collisions.

**Profiles.** `relocate_member` checks the source list because a projected view can omit
malformed rows and make a duplicate ID appear unique. The application chooses the path and serial.

## Reader evidence

The schema declares its readable description versions in `FORMATS`. A host using
the schema can restrict that set further. Keeping the full reader policy here
allows a later reader to accept older revisions without editing every consumer.

Record readers expose located failures from the original parse. A missing key
has a name and a present invalid field has a byte range. Readers returning only
the reason share that check. This avoids reconstructing a discarded tree in a host.

## Verification

- Randomized cases check byte preservation and compare edits against a plain table model.
- Schema tests compare editor rules with the keys and values the readers accept.
- Condition tests compare evaluation over reachable states and exercise parser limits.
- Allocation tests cover document parsing and narrow tables.
- [Real-library checks](COMPARE.md) test deployed files without writing to them.
