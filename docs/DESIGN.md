# Stave design decisions

**Status:** partly built, 2026-12-29. Stave reads and edits all five mod files. Overtone has adopted steps 1–3.

## Scope

Stave reads [mod files](FILES.md) from text, reports problems at their source locations
and returns edited text. The [host](BOUNDARIES.md) supplies game data and handles file I/O.

## Reader dependencies and table reuse

`stave-intent` and `stave-records` work independently. `stave-controls` depends on both.
The dependency checks cover normal and build dependencies, including transitive dependencies
of `stave-records`, to keep editor code out of the readers.

Use `Held::read` when the caller manages a table and its optional digest. `Cache` keeps
one slot per optional game. A hit requires matching source and revision. Identical bytes
can produce different decisions for written and staged tables. An absent game skips a
comparison that even an empty game name requests.

On installation, the cache rechecks the seed because another reader may have filled the
slot since lookup. It releases the mutex before dropping the old value so a caller's
destructor can request another table.

## Shared names

[Lexicon](BOUNDARIES.md#shared-types) gives editors and importers the same key and texture
names without a dependency on Clef. Stave enables only `key-chord`'s `serde` feature.
The display parser accepts legacy format 98 names. The INI parser would change the
meaning of keys such as `-`.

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

## Editing format 98

**Validation.** The checker loads the editor's JSON schema on demand to share the same
nested keys, limits and patterns. Syntax faults remain available without schema validation.
Rechecks compare keys, order, shapes and literal values. They skip unchanged valid subtrees
and revisit invalid nodes and changed alternatives.

**Controls.** `Author::recheck` can share resolved controls when both trees parse cleanly
and the game facts, export facts, typed inputs and source subtrees agree. Node IDs must
also match because an insertion can move a reference without changing its value.
When an option changes, Stave compares individual tables and reuses matching switches.
`recheck` keeps the old view usable. `into_recheck` consumes it so unchanged switches
can move into the new view without changing the public `Vec<Switch>`.

**Choices.** For one changed switch with the same key, variable and riders,
`Choices::replace_steps` preserves rank and aliases. Stave rebuilds the vocabulary when
several switches or riders share the variable, several tables contribute to the switch,
or the old controls have faults. It rechecks dependent conditions and looks.

**Conditions.** Stave reuses results by decoded text only while the vocabulary and named
definitions agree. It computes byte offsets from the new source. Option and control lookup
use `stave_condition::folded` for the same ASCII case rules as conditions. Lowercase names
need no temporary copy.

**References.** A text search can match captions or a choice on another switch.
`Author` indexes typed references on first use and shares the index across
[renames and audits](CONTROLS.md#editing-a-description). `editorial` skips the material
audit for hosts running Audition. `audit` follows both material links from known uses
and checks cycles separately because the links resolve different properties.
An incomplete export cannot establish that a material is unused.

**Authoring.** [Draft expansion](FILES.md#shorter-drafts) preserves choice order and
produces format 98 without requiring other readers to upgrade. Authors choose which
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

An absent list of game facts leaves references unchecked. An empty list means the host
knows there are no entries. The host decides whether unresolved data prevents rendering.

## Companion files

The four [companion readers](FILES.md#read-a-companion-file) share version checks and
the edit path. Node IDs give access to details outside the typed views, including shader
bindings and import evidence.

**Export declarations.** `streams` and `Component::draws` read the original tree in source
order. `Field` keeps the node of a malformed value so tools can report an invalid override
and continue checking other fields. `projected_runs` reuses decoded ranges only on request
because callers can mutate public records. `Mesh::checked_worn` rejects malformed lists
and material sites before editing. [Shared writers](FILES.md#inspect-an-export) cover
fields that producers spell alike. Each producer chooses ordering, paths and omissions.

**Export reuse.** `PreparedExport` shares the parse and option identities, checks the
header once and projects records on demand. A description with local materials can reuse
the set of worn names. The caller knows when unsaved text changes and when to discard
the parse. A global cache would need its own keys and eviction policy.

**State changes.** `edit_state` separates a numeric choice from its list position so the
host can invalidate one position or the whole table. A batch indexes requested names,
walks each affected table and checks the output once. Numeric replacements use the
tree's number parser without a temporary document per value. `Edits::insert_entries`
groups new rows under a header with plain spacing. Single `choose` calls keep the
existing alignment.

**Legacy state.** The [opt-in reader](FILES.md#legacy-state) accepts old syntax without
inserting comment markers that shift source spans. It checks output under the same rules.
The scanner detects open collections even when an invalid header hides an entry from
the tree. The caller chooses how to handle aliases and rename collisions.

**Profiles.** `relocate_member` checks the source list because a projected view can omit
malformed rows and make a duplicate ID appear unique. The host chooses the path and serial.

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
