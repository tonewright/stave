# What is Stave's

**Status:** built, 2026-12-24. What belongs in Stave and what in its host or in Clef, where a change is made until Overtone uses Stave, and where its rules differ from its sister projects'.

## Where a change belongs

Stave takes text and gives back what it states, the text changed, or what is wrong with it. What needs a file's bytes, a
game or a screen is its host's.

| Change | Home |
| :--- | :--- |
| What a key of a mod's file is, where it may stand and what its value may be | Stave, `words` |
| How a file's text is parsed, spelled and edited | Stave, `text` |
| A fact read out of a file, or changed in it | Stave, `files` |
| What an ini of an XXMI mod does | Clef |
| A condition over a mod's switches and its algebra | Clef, whose crate Stave will use |
| Which objects, layouts, forms and expressions a game has | the game's own repository, read by the host and handed to Stave |
| Turning a description into draws, a mod's inis into a description, merging a new import | Overtone |
| Finding a mod's files, locking and landing them, decoding a texture or a mesh | the host |
| What the running game showed (`observed.toml`), a borrowed model's stack, Paint's layers | Overtone |
| The library, screens and settings | Timbre |
| Bodies, fits and authoring | Cadenza |

One game's fact is here against that rule: `stave-table`'s `Tier`, the three qualities one game ships its textures in. It
came with the table codec and leaves for that game's crate at the switch.

Nothing here builds against a host, a sibling folder or a game, a test included.

## Held in two places

Until Overtone uses Stave, these crates live in both. **The format still moves in Overtone**, where the code that draws a
new key lands with it, so a change of what a file may say is made there and brought here, never the other way. `SOURCE`
names the Overtone commit this copy matches, and moves in the commit that brings the changes over.

| Here | In Overtone |
| :--- | :--- |
| `stave-doc`, `stave-table` | `crates/formats/doc`, `crates/formats/table` |
| `blake3-digest`, `contained`, `file-version`, `fx-hash`, `texture-words` | `crates/formats/<name>` |
| `stave-schema`, `stave-wording`, `stave-locale`, `stave-piece-names`, `stave-intent` | `overtone-<name>`, among the runtime's core crates |

What to bring is Overtone's own diff of those folders from the commit in `SOURCE` to its main. What differs here by
intent, and is kept:

- the crates' names, their manifests and a licence header on every source
- comments and the JSON schema's descriptions, where they named Overtone's docs or its parts
- `STAVE_BLESS` in the schema's language test, without the half that writes Overtone's guide to translating names
- the names of four tests, one line of `stave-intent`'s library test that clippy asked for, and that crate's example

The one version of a file stated here is the `format` of the JSON schema. The test that holds it to the reader's own is
Overtone's, so it moves only when brought over.

At the switch Overtone takes these crates from here and deletes its copies. It can keep its own names for them, as a
manifest may import `stave-doc` as `overtone-doc`, so no source of it changes. From then on a change is made here.

## The crates Clef has too

`fx-hash` and `texture-words` are Clef's as well. They are copied here only while Clef has no address to pin. Once it
has, Stave takes both from Clef with its condition crate, and the copies are deleted before Overtone uses either
repository, as two of `texture-words` would be two types for one word.

## Beside its sister projects

Overtone, Clef, Cadenza and Stave share their rules: code, comments, tests, commits, docs, licence. What differs here,
and why:

| Stave | Because |
| :--- | :--- |
| A workspace of small crates in layers, as Clef | a tool that reads one file should not build the rest |
| `cargo test --workspace` before a commit | it takes seconds; Overtone picks packages because its passes take minutes |
| Stable Rust, as Clef and Cadenza | a host brings its own toolchain, and anyone can build it |
| No file is opened, no lock taken | each host has its own way to land a file, and the text is all a rule needs |
| What cannot be read is said, never refused by the reader alone | an author's file is kept whatever is wrong in it |
| Real mods stay out, a name included; a case is a description written for it | a mod is its author's |
