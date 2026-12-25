# Stave

**Status:** partly built, 2026-12-24. Early and private: it reads and edits a mod's description; the mod's other files come next, and its interface will change.

Stave reads the files of an Overtone mod, changes them without losing anything, and says what is wrong with them. A
stave is the lines music is written on.

A mod is described in `overtone.mod.toml`: its pieces, what they wear, its switches and their keys. Stave finds each
fact whichever way the author spelled it, and an edit lands where they wrote it, with every comment left as it was.

```rust
use stave_intent::{edit, Intent};

let text = "format = 98\n\n[option.Hair] # the one on F6\nchoices = [\"Short\", \"Long\"]\n";
let intent = Intent::read(text);
let hair = &intent.options[0];
assert_eq!(intent.key(hair.table), "Hair");
assert!(intent.unread.is_empty());

let named = edit::preamble(text, "name", Some("\"Summer\""));
assert_eq!(named, text.replace("format = 98\n", "format = 98\nname   = \"Summer\"\n"));
```

Over it, `stave-controls` reads what a player changes (switches, sliders and looks, their keys and choices) and
`stave-condition` the conditions they hold, each with what is wrong and where.

`intent.unread` is every key of a block that nothing reads, and `intent.ahead` every texture word newer than this build.
Keys inside a value (`rim = { width = 1 }`) are not checked yet. It opens no file: a caller hands it text and writes
what it gives back.

An editor can check a description as it is typed, with the JSON schema
[`overtone.mod.schema.json`](crates/words/schema/overtone.mod.schema.json).

## Build and try it

rustup installs the pinned toolchain. Three sister projects it is built on are private for now, so Git needs access to them
(see [CONTRIBUTING](CONTRIBUTING.md#clef-metronome-and-tacet)).

```
cargo test --locked --workspace
```

## Find your way

- [CLAUDE.md](CLAUDE.md): the layers and the rules, for people and agents alike.
- [CONTRIBUTING.md](CONTRIBUTING.md): the checks to run and how a commit is written.
- [DECISIONS.md](DECISIONS.md): every doc, a line each.

## Licence

[GPL-3.0-or-later](LICENSE).
