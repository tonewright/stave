# Stave

**Status:** partly built, 2026-12-25. Steps 1 and 3 of [the steps](#steps) are built, and 2 but for controls. What Stave is, the five files it holds, the facts a caller supplies, and how it gets there.

## Today

The crates here came from Overtone, which takes them from here: the dialect every file is written in, the table codec, the keys a
description may state, and `stave-intent`, which reads `overtone.mod.toml` and edits it in place. Over those stand the
language of its [conditions](CONDITIONS.md) and its [controls](CONTROLS.md), on Tacet's algebra; Overtone still reads
controls by its own. The other four files and most edits and checks are Overtone's.

## What Stave is

1. **It says what a mod's files state.** Not how the mod is drawn, nor where its files came from. A description's
   meaning to a game, its lowering into draws, stays Overtone's.
2. **It holds five files**, each with its reader, its editor and its version:

   | File | Stave reads and edits | Its host's |
   | :--- | :--- | :--- |
   | `overtone.mod.toml` | every block, names by language, renames, the canonical spelling | lowering it, writing one from inis |
   | `.overtone/export.toml` | the numbers behind the names, as plain data | building meshes and switches from them |
   | `.overtone/import.toml` | how a mod was imported, picks, conflicts listed | deriving, merging, settling a conflict |
   | `.overtone/state.toml` | the player's choices, sliders and shape | applying them |
   | `overtone.profile.toml` | mods drawn, presets, groups, mixes | finding mods, what draws together |

3. **It takes text and gives text.** An edit gives back the file's new text, and one that reaches two files gives both.
   A host that lands them follows the locks these files are written under, which Stave states and does not take.
4. **It says what is wrong**: a key nothing reads, a value of the wrong shape, a name that stands for nothing in the
   mod's own files, each at its place. Whether a mod draws, and why not, is its host's to explain.
5. **A game is an argument.** Whoever has a game's facts hands them over; each is optional, and without it a name of
   that kind is reported unchecked:
   - the games' ids; a game's objects with their layouts; the names of a character's forms
   - which texture words a game reads, and as what
   - the names of expressions and of the finishes a host ships

## Held right

| Held by | What it catches |
| :--- | :--- |
| Texts made at random, rendered back | a byte lost |
| The `toml` crate as a second opinion, in tests alone | a meaning read otherwise than TOML's |
| Conditions made at random in every spelling, against a plain walk of what each says | a condition read or spelled as another |
| Edits made at random in every spelling, against the same changes to a plain table | an edit lost, doubled or misplaced, or that works in one spelling only |
| The JSON schema held to the table of keys | an editor told otherwise than the reader reads |
| Allocations counted | a read that got dearer |
| A real library, by hand ([COMPARE](COMPARE.md)) | what the cases do not reach |

## Steps

| Step | Lands | Gate |
| :--- | :--- | :--- |
| 1 | The dialect, the tables, the words and the description's reader standing alone | their own tests, on nothing of Overtone's |
| 2 | Overtone over to these crates, its copies deleted | every description the same, and every caller of an edit ready for one that is refused |
| 3 | Conditions, switches, keys and sliders, over Tacet's algebra | every condition and control of a library the same |
| 4 | State, import record and profile, their text apart from their files | the same bytes written |
| 5 | The export as plain data, read and written | the same bytes written |
| 6 | What a name stands for, then the edits and checks that ask it | the same edits, the same findings |
| 7 | The versions of the five files and the reference of every key, moved here | one home for each number |

Step 2 is built for all but controls, which wait on what a player is told of one that does not read
([BOUNDARIES](BOUNDARIES.md)). Steps 4 and 5 may change places. A step lands here and in Overtone together.

## Why not

- **Every crate moved at once.** What reads these files today reaches over a hundred of Overtone's packages, its games
  and its ini evaluator among them. Most of that is drawing.
- **Overtone's `overtone-format`, whole.** Most of it is the lowering, which only what draws needs.
- **The standard TOML crates.** They read every value whether asked or not, and an edit through them loses more than it
  changes. They are the tests' second opinion.
- **A condition kept as the clauses it was written in**, as Overtone reads one. Lists joined by `and` multiply: a
  condition of 1,400 characters took 26 ms that way and takes 0.14 as the diagram of where it holds.
- **Files opened and locked here.** A tool in a browser, a game's process and a desktop app each land a file their own
  way.
- **A looser licence.** A tool that ships with this code shares its own under the GPL, as its owner chose.

## Left out

- **A second format beside TOML**, or a file of Stave's own.
- **Mods of other loaders.** An import from one is a description before it is Stave's.
