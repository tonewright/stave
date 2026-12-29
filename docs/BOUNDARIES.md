# Project boundaries

**Status:** built, 2026-12-29. Where to implement a change and how Overtone, Audition and Transcription consume Stave.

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

## Consumer checks

**Audition** resolves inheritance, binds references and checks draw ranges against supplied
file lengths. It decides reachability and severity and reports which checks lack evidence.
When Audition checks materials, use [`Author::editorial`](CONTROLS.md#editing-a-description)
to check for unused conditions and validate mesh references. Review the
[diagnostic comparison](0.4.0.md#2-give-consumers-the-original-declarations) before
combining reports. Stave has no dependency on Audition or XXMI.

**Transcription** reads its generated text back through Stave and compares meshes, ranges
and controls with its conversion plan. A valid file can still describe the wrong conversion.

## How Overtone uses Stave

Overtone pins Stave by Git revision. Some packages have local aliases, such as
`overtone-doc` for `stave-doc`. After changing a shared parser in Stave, update the pin
and test Overtone's callers.

- Overtone assigns file versions until [step 7](DESIGN.md#steps) and checks the description
  version against Stave's JSON schema. Coordinate format changes with the host reader.
- [Report refused edits](CONTROLS.md#handling-faults). Rewriting a partial read can discard user data.
- The host acquires locks and commits related files together. Stave performs no file I/O.

## Shared types

Stave uses `tacet` and `fx-hash` from Tacet, and `key-chord` and `texture-words` from [Lexicon](https://github.com/tonewright/lexicon).
Some of their types appear in Stave's public API. Two Git revisions of the same crate produce
distinct Rust types. Keep shared revisions aligned across callers. See
[dependency updates](../CONTRIBUTING.md#lexicon-metronome-and-tacet).

Tacet normalizes variable names and can remove a variable when a condition is always true.
Use the [condition writer](CONDITIONS.md#canonical-output) for canonical output and source
spans to preserve spelling.
