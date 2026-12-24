# Dialect

**Status:** built, 2026-12-24. The TOML an Overtone mod's files are written in: how `stave-doc` reads it without loss, what it means, how it is edited and spelled, and the rules a table adds.

Every file Overtone writes is strict TOML. What is read is a little more than that, as a person writes some of these
files by hand and a fault in one line must not lose the rest.

## Lines

`Document::parse` splits a text into nodes of three kinds that tile it: a header (`[a.b]`, `[[a.b]]`), an entry
(`key = value`, over several lines where its brackets are), and trivia, which is comments, blank lines and anything
else.

- **Lossless.** `render` writes each node's own bytes back, so an unchanged document is its own text, for any input.
- **Lazy.** A node is a span. A value is parsed only when asked for.
- **One allocation** a parse, and none to read what was parsed.

## Meaning

A document knows lines; `Tree::of` knows what they mean. These are one table holding one key, and a reader asks once,
whichever the author wrote:

```toml
[option.hair.0]
show = ["a"]

[option.hair]
0.show = ["a"]
0 = { show = ["a"] }
```

- **Every table, array and value** is kept with its key, the span it is written at, its document node, and how it came
  to be: by a header, a dotted key, an inline table, or on the way to a deeper one.
- **Values are typed on demand.** A string stays borrowed unless it holds an escape. Numbers are read in TOML's forms,
  underscores and hex among them.
- **Faults are kept, not thrown**: a key stated twice, of which the first is read; a table stated twice; a key used as a
  table where it holds a value; a value or key it cannot read; a value nested deeper than 64; a stray line. Each is at
  its span, and the rest still reads.
- **Two allocations** a tree whose tables hold 32 keys or fewer. A wider table's keys are found through an index, so a
  build stays linear in them.

Where it reads otherwise than TOML:

- **A multi-line string** (`"""`, `'''`) is a fault: its key reads as an empty string, and each line after the first is
  read as a line of its own, a header among them.
- **A date or time** is checked as TOML's and kept as its text, not typed.
- **A bare key** may hold letters outside ASCII, and a control character in a string passes.

## Edits

`Edits` changes a document by meaning, over its tree, and applies every change at once as splices of the source.

- **`set`** writes over the value where it is stated. A new key goes where its table is written: after the last entry of
  a header's block, as a line of a dotted table's own dotted key, as an item of an inline table, or under a header of
  its own.
- **`remove`** takes a key's line, its item and one comma, or every block and line that states a table.
- **`rename`** and **`rekey`** reach every header and dotted key that names the key.
- **`duplicate`** copies a header's block line by line, and a dotted or inline table as an inline one, without its
  comments. A table with headers below it cannot be copied.
- **`push`** adds items after those that stay, each on a line of its own where the last one has its own. A comment in
  the brackets stays, but for one on the line of an item that goes.
- **`apply`** gives the new text, or nothing where the changes do not go together. A change that says what is already
  there is none.

Each change speaks of the file as it was read, whatever the others do: a key set in a table that is renamed beside it
lands in that table, under its new name. `apply` refuses them all where:

- one cannot be made: a key set under one that holds a value, or a dotted table written over inside an inline one
- two write over the same bytes, or one is made inside what another removes or writes over; removing a table and what it
  holds is one removal
- two give a table the same name, or one gives a name that a key which stays already has
- a value, a name or an appended text does not read, or a new key is stated twice. A fault the file already had, and no
  change touches, is let be

A key the file states twice is changed where it is read, at its first statement; the other stays.

A test holds this for files and changes made at random, against the same changes to a plain table of keys. Arrays of
tables, notes and items added beside another are held by cases alone.

## Spelling

`quote` writes a string and `float` a number. A key has two spellings: `toml_key`, in double quotes where it needs any,
and `key_of`, in single quotes, so a name full of backslashes stays readable, or in double quotes where single ones
cannot hold it. Both read back as the name. `Out` spells a table's header and lines.

## Versions

A file states its version in a key at its head: `format` in a description, `version` or the file's own word elsewhere.
`stated_version` reads it and `file-version` judges it: this build's own, an older one it steps from, one older than it
reads, a newer build's, none, or no number at all. Only a newer build's keeps a file from being written over.

## Tables

`stave-table` reads a file of rows into types and spells it back. A key no row reads is a fault, unless its table passes
unknown keys on; a fault names its line. The keys tables share (a layout, a texture's hash, a game's build) each have one
spelling. A table written whole is the same bytes for the same rows; one kept by hand is changed in place through
`Edits`.

## The keys of a description

`stave-schema` lists every block of `overtone.mod.toml` and its keys, once, each owned by a person or by the tool that
derives the file. A key the list lacks is a person's, so nothing that rewrites the file takes it out. The JSON schema
beside it, for an editor, is held to the list by a test.
