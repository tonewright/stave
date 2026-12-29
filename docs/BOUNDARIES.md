# Project boundaries

**Status:** built, 2026-12-29. Where to implement a change and how Overtone, Audition and Transcription consume Stave.

Stave turns text into structured data, diagnostics and edited text. A host such as Overtone supplies
the file contents and game data. It decides when to write files and how to apply the result.

## Where a change belongs

| Responsibility | Owner |
| --- | --- |
| TOML parsing, source spans, typed rows and edits | Stave `text` |
| Description keys, allowed values, localization and condition syntax | Stave `words` |
| Description, export, import, profile and state views | Stave `files` |
| Switches, sliders, looks, references and paired edits | Stave `files` |
| Keyboard chords, key names and texture vocabulary | Lexicon |
| XXMI source interpretation and INI evaluation | Libretto and Clef |
| Condition evaluation and equivalence | Tacet |
| Object layouts, forms and game-specific expressions | Each game's repository |
| Portable native checks across files, assets and supplied target facts | [Audition](https://github.com/tonewright/audition/blob/v0.1.0/docs/BOUNDARIES.md) |
| Mapping source data to native records and checking the conversion against its plan | Transcription |
| Installed import pipeline, merge decisions, migrations and rendering | Overtone |
| Observations in `observed.toml`, model stacks and Paint layers | Overtone |
| File discovery, locks, writes and asset decoding | The host |
| Library, interface and settings | Timbre |
| Bodies, fits and authoring | Cadenza |

One legacy exception remains. `stave-table::Tier` describes three texture quality levels for one
game. Overtone still imports it from the table codec. Move it when that game's facts have their own crate.

Audition reads a description and its original export through Stave. It binds references, checks
draws against supplied file lengths and reports which checks lack evidence. Stave's
[`Author::audit`](CONTROLS.md) also checks some mesh and material references for editors.
Use `Author::editorial` when Audition handles materials. It keeps unused condition and mesh
findings. See the [diagnostic comparison](0.4.0.md) before combining reports. Stave has no
dependency on Audition or XXMI.

Transcription writes native text and reads it back through Stave. It checks that meshes, ranges
and controls match the conversion it intended. A file can read correctly and still describe the
wrong conversion.

## How Overtone uses Stave

Overtone pins a Git revision of this workspace. Its manifest still uses older package aliases such
as `overtone-doc` for `stave-doc`. A change to a shared parser belongs in Stave. Once that revision is
available, update Overtone's pin and test its callers. [DESIGN](DESIGN.md#steps) tracks which readers
the host has adopted.

- Overtone checks the description version against Stave's JSON schema. Coordinate changes to the
  accepted file format and the host reader. Until step 7, Overtone assigns the version numbers.
- If Stave refuses an edit, the host must surface the failure. A full rewrite from a partial read
  could discard user data. See [handling faults](CONTROLS.md#handling-faults).
- The host acquires locks and commits related files together. Stave performs no file I/O.

## Shared types

Stave uses `tacet` and `fx-hash` from Tacet, and `key-chord` and `texture-words` from [Lexicon](https://github.com/tonewright/lexicon).
Some of their types appear in Stave's public API. Two Git revisions of the same crate produce
distinct Rust types. Keep shared revisions aligned across callers. See
[dependency updates](../CONTRIBUTING.md#lexicon-metronome-and-tacet).

Tacet normalizes conditions by meaning. It lowercases variable names and can remove a variable
when a condition is always true. Expanding clauses across variables can multiply the work.
Use the [condition writer](CONDITIONS.md#canonical-output) for a canonical expression and the
original source spans for edits that must preserve spelling.
