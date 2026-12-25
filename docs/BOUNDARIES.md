# What is Stave's

**Status:** built, 2026-12-25. What belongs in Stave and what in its host, in Clef or in Tacet, how Overtone takes it, what is still held in both, and where its rules differ from its sister projects'.

## Where a change belongs

Stave takes text and gives back what it states, the text changed, or what is wrong with it. What needs a file's bytes, a
game or a screen is its host's.

| Change | Home |
| :--- | :--- |
| What a key of a mod's file is, where it may stand and what its value may be | Stave, `words` |
| How a file's text is parsed, spelled and edited | Stave, `text` |
| A fact read out of a file, or changed in it | Stave, `files` |
| What an ini of an XXMI mod does | Clef |
| What a condition is once read, and its algebra | Tacet, whose crates Stave uses |
| A key of a keyboard, and the words a texture is called by | Clef, whose crates Stave uses |
| How a description writes a condition, and in which words | Stave, `words` |
| Which choices, keys and ends a control has | Stave, `files` |
| What a press does to a running mod, and what a choice draws | Overtone |
| Which objects, layouts, forms and expressions a game has | the game's own repository, read by the host and handed to Stave |
| Turning a description into draws, a mod's inis into a description, merging a new import | Overtone |
| Finding a mod's files, locking and landing them, decoding a texture or a mesh | the host |
| What the running game showed (`observed.toml`), a borrowed model's stack, Paint's layers | Overtone |
| The library, screens and settings | Timbre |
| Bodies, fits and authoring | Cadenza |

One game's fact is here against that rule: `stave-table`'s `Tier`, the three qualities one game ships its textures in. It
came with the table codec, Overtone uses it from here, and it leaves once that game's facts have a crate of their own.

Nothing here builds against a host, a sibling folder or a game, a test included.

## How Overtone takes it

Overtone pins one commit of Stave and holds no copy of what it takes: `stave-doc`, `stave-table`, `stave-schema`,
`stave-intent`, `stave-wording`, `stave-locale` and `stave-piece-names`, which its manifest imports under its older names
(`stave-doc` as `overtone-doc`), `stave-condition`, `blake3-digest`, `contained` and `file-version`. A change of theirs is
made here, pushed, and pinned there.

- **What a file may say** lands here right before the change of Overtone that reads it: Overtone's tests hold the
  `format` of the JSON schema to the version its reader reads, so a Stave ahead of it stops whoever needs a newer pin.
- **An edit this refuses** is refused in Overtone too, and each caller there says so.

**Still held in both:** `stave-controls`, which Overtone has as `overtone-slider-table` and, of `overtone-format`, the
reading of options and looks. A new key of a control moves in Overtone and is brought here: `SOURCE` names the Overtone
commit this copy matches, and what to bring is Overtone's own diff of those from that commit to its main. The two differ
in one thing by intent: this leaves out a control that does not read and tells it, where Overtone refuses the whole
description.

## What Stave takes from Tacet and Clef

From Tacet `tacet` (a condition and its algebra) and `fx-hash`, from Clef `xxmi-key` (a key as a keyboard prints it) and
`texture-words`, each project at one commit pinned in the root manifest. Their types are in Stave's interface, so whoever
uses Stave with Clef or Tacet takes them at the same commits, or one condition is two types that do not meet; the
projects move to a new one together. Nothing here copies them, and a change of theirs is made there.

A condition read here is held by its meaning, so its clauses are those of its cover, it names no variable where it always
holds, and its variables are named in lowercase. A host that compares such a name letter for letter, or walks the clauses,
which multiply across variables, writes the condition out again in its own names first, as Overtone does in one place.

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
