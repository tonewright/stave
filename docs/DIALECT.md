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
- **A date** is kept as its text, neither checked nor typed, and one with a space before its time is a fault.
- **A bare key** may hold letters outside ASCII, and a control character in a string passes.

## Edits

`Edits` changes a document by meaning, over its tree, and applies every change at once as splices of the source.

- **`set`** writes over the value where it is stated. A new key goes where its table is written: after the last entry of
  a header's block, as a line of a dotted table's own dotted key, as an item of an inline table, or under a header of
  its own.
- **`remove`** takes a key's line, its item and one comma, or every block and line that states a table.
- **`rename`** reaches every header and dotted key that names the key.
- **`duplicate`** copies a header's block line by line, and a dotted or inline table as an inline one, without its
  comments. A table with headers below it is refused.
- **`apply`** refuses two changes that write over the same bytes. One that says what is already there changes nothing.

Two things a caller minds, as nothing refuses them yet: a new key set twice in one `Edits` is written twice, and a key
set inside a table the same `Edits` removes goes with it.

## Spelling

`quote` writes a string and `float` a number. A key has two spellings: `toml_key`, in double quotes where it needs any,
which holds every name; and `key_of`, in single quotes, for a name full of backslashes, which must hold no `'` and no
line break, as it drops the one and writes the other raw. `Out` spells a table's header and lines.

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
