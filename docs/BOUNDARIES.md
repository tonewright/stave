# What is Stave's

**Status:** built, 2026-12-24. What belongs in Stave and what in its host, in Clef or in Tacet, where a change is made until Overtone uses Stave, and where its rules differ from its sister projects'.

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
came with the table codec and leaves for that game's crate at the switch.

Nothing here builds against a host, a sibling folder or a game, a test included.

## Held in two places

Until Overtone uses Stave, these crates live in both, and a change is made in one of them:

- **What a file may say** moves in Overtone, where the code that draws a new key lands with it, and is brought here.
  `SOURCE` names the Overtone commit this copy matches, and moves in the commit that brings the changes over.
- **How a text is read, spelled and edited** is fixed here, and Overtone has the fix at the switch.

| Here | In Overtone |
| :--- | :--- |
| `stave-doc`, `stave-table` | `crates/formats/doc`, `crates/formats/table` |
| `blake3-digest`, `contained`, `file-version` | `crates/formats/<name>` |
| `stave-condition` | `overtone-condition`, with `draw_test` and `space` of `overtone-mods` |
| `stave-controls` | `overtone-slider-table`, and of `overtone-format` the reading of options and looks |
| `stave-schema`, `stave-wording`, `stave-locale`, `stave-piece-names`, `stave-intent` | `overtone-<name>`, among the runtime's core crates |

What to bring is Overtone's own diff of those folders from the commit in `SOURCE` to its main. What differs here by
intent, and is kept:

- the crates' names, their manifests and a licence header on every source
- comments and the JSON schema's descriptions, where they named Overtone's docs or its parts
- `STAVE_BLESS` in the schema's language test, without the half that writes Overtone's guide to translating names
- the fixes below
- the names of four tests, one line of `stave-intent`'s library test that clippy asked for, and that crate's example

The one version of a file stated here is the `format` of the JSON schema. The test that holds it to the reader's own is
Overtone's, so it moves only when brought over.

Fixed here and not in Overtone, for the switch to check its callers against:

| In `stave-doc` | Overtone's copy |
| :--- | :--- |
| `apply` refuses a key set twice, a name given twice or taken, a change inside what another removes or writes over, a value that does not read | writes the key twice, merges the two tables, drops the change or puts it in the table above, writes the value |
| A key lands in its own table beside an appended, copied or renamed one | lands in the appended or copied one, or under the old name |
| Several items pushed onto one array | a comma twice, or refused |
| A byte-order mark stays first, and a blank or comment after it is no fault | a key is written before it, the line is a fault |
| `rekey` of a table reaches every line that names it | reaches one |
| `key_of` and `literal` spell a name with a `'` or a line break in double quotes | drop the `'`, write the break raw |
| A date is checked, and may have a space before its time | any text that starts like one passes, the space is a fault |
| `is_empty` is false once a new table is opened | true |

Two tests there hold the old way: renaming a piece within a numbered part writes that part's table once a mesh, which is
refused here; and the step from description 31 expects a refusal of a file that is now stepped. Some callers take a
refusal for no change, and are to say it.

At the switch Overtone takes these crates from here and deletes its copies. It can keep its own names for them, as a
manifest may import `stave-doc` as `overtone-doc`, so no source of it changes. From then on a change is made here.

## What Stave takes from Tacet and Clef

From Tacet `tacet` (a condition and its algebra) and `fx-hash`, from Clef `xxmi-key` (a key as a keyboard prints it) and
`texture-words`, each project at one commit pinned in the root manifest. Their types are in Stave's interface, so whoever
uses Stave with Clef or Tacet takes them at the same commits, or one condition is two types that do not meet; the
projects move to a new one together. Nothing here copies them, and a change of theirs is made there.

At the switch Overtone's callers of a condition meet two differences. One read here is held by its meaning, so its
clauses are those of its cover, it names no variable where it always holds, and its variables are named in lowercase.
What compares such a name letter for letter folds it first, or warns of a switch that is used and moves a pinned read: in
`overtone-check` the lints of what a switch changes, in `overtone-format` the homes of a rule, in `overtone-renders` a
render's keys, in `overtone-mods` the gates and the menu. And a control's reader leaves out what does not read and tells
it, where Overtone refuses the whole description.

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
