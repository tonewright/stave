# Integrating Stave

**Status:** built, 2026-12-30. What Stave checks, what the application supplies and how to share Rust types.

Stave works on text in memory. An editor can check an unsaved description, show a problem
at its source location and apply a change before writing any file.

## Responsibilities

| Task | Stave | Your application |
| :--- | :--- | :--- |
| Read a file | Parse text and expose source locations, typed fields and syntax faults. | Find the file, read its contents and select the [reader](FILES.md#choosing-a-reader). |
| Check a description | Validate fields, resolve controls and check references using the supplied facts. | Supply export data and game-specific names. Decide how to display unchecked references. |
| Inspect an export | Expose declarations, overrides, draw ranges and malformed fields. | Check asset availability, buffer sizes and whether a draw can use a resource. |
| Edit saved choices | Apply a checked batch and preserve unrelated text. | Decide which positions to clear and how to handle name collisions. |
| Relocate a profile member | Update one recorded location. | Choose the path and manage the profile serial. |
| Save changes | Return the edited text or an error. | Detect concurrent changes, coordinate writes and handle recovery. |

## Save an edit safely

1. Keep the text and the parse together. Node IDs and byte spans refer to that revision.
2. [Check for faults](CONTROLS.md#handling-faults). A partial model can omit malformed
   or unknown fields. Rebuilding the file from that model can discard them.
3. Apply a [batch](DIALECT.md#edits) to the original text. If Stave refuses it, report the
   error and keep the original file.
4. For a [paired rename](CONTROLS.md#rename-a-symbol), save the description and any changed
   export together. Read the updated text before using source locations again.

## Shared types

Stave uses `key-chord` and `texture-words` from [Lexicon](https://github.com/tonewright/lexicon)
and `tacet` and `fx-hash` from [Tacet](https://github.com/tonewright/tacet).
If your code exchanges types from these crates with Stave, use the same Git revisions.
Rust treats types from different revisions as distinct.

Check the [workspace manifest](../Cargo.toml) for the Stave version you use.
Run `cargo tree -d` in your application to find duplicate dependencies.
