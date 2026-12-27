# Working in Stave

Stave reads the files of an Overtone mod, changes them without losing anything, and says what is wrong with them. It is
a library for anyone who makes a tool for these mods; Overtone is its first user. It says what a file states, never how
a mod is drawn.

## Start with the subject

1. Look at the working tree, and leave what somebody else changed there alone.
2. Search [DECISIONS.md](DECISIONS.md) for the subject and read the docs it names. Whether a change is Stave's at all,
   and where it is made today, is [BOUNDARIES](docs/BOUNDARIES.md); where Stave is going is [DESIGN](docs/DESIGN.md);
   how the files' text is read is [DIALECT](docs/DIALECT.md).
3. Find the code that already does what you need, and its tests.

## Layers

Crates lie in `crates/<layer>/<crate>`. A crate uses only its own layer and those above it in this table; a
dev-dependency may reach down, since a test is not what ships.

| Layer | Holds |
| :--- | :--- |
| `base` | what depends on nothing: a digest, a file's version, a path kept inside its folder |
| `text` | the files' dialect of TOML, read, spelled and edited; tables of typed rows in it |
| `words` | what a statement is made of: the keys of every block, names by language, how pieces are named, conditions |
| `files` | each file of a mod, read as what it states and changed where it states it, and the controls it states |

New code goes to the layer whose question it answers. A rule belongs to the highest layer that can hold it.

A crate of `base` has a plain name, which means the same in any project (`file-version`). Every other is
`stave-<folder>` (`stave-doc`), as its folder's name alone says too little where a host lists it.

## Rules

- **Nothing is lost.** What is read and written back unchanged is the same bytes. An edit reaches its own bytes and no
  others, comments and spacing among them.
- **Never a guess.** A key nothing reads, a word ahead of this build and a version it does not read are said, at their
  place in the text. What a caller supplied no facts for is unchecked, not wrong.
- **The same text gives the same answer and the same bytes**, on every machine. No clock, no map's order, no machine's
  path reaches either. Work is bounded by counting it, never by time. A change of speed states its measure before and
  after.
- **No effects.** A library crate opens no file, writes none, takes no lock, reads no setting or environment and logs
  nothing. It is handed text and gives back text or data.
- **No game in the code.** A game's facts are an argument, and code compares no game's name.
- **A file's version moves with what the file may say.** A key added, dropped or read otherwise is a new number of that
  file, its commit naming both. Until DESIGN's step 7 the numbers are chosen in Overtone, and a commit here names the one
  it brings.
- **One subject, one implementation.** Find the existing one first. A replacement deletes the old one in the same change.
- **Small crates, small files.** A crate is one subject, at most 5,000 lines of code, its tests aside; a file at most 500,
  tests included. At the ceiling, find the second subject. No crate, folder or file is called `util`, `common`,
  `helpers` or `misc`. No module cycles.
- **Few abstractions.** Write the plain thing, and cut an interface at the second example.
- **Fix the cause where it lives.** A mitigation is called one.
- **Comments are for the public API**: one or two lines saying what an item does, never restating its signature. An
  item of a `files` crate, which a host calls, also says what it fails on, and its main ones show an example that runs.
  Private code and tests carry none, but for a hazard the code cannot state: a quirk of TOML, the cause of a past
  regression. History and reasons go in the commit message.
- **Every test earns its place.** One test a claim, named as the claim. Before adding one, find the test that covers it
  and extend that. No test asserts a time it measured, reads a player's files unless told where by a variable, or leaves
  anything on the disk.
- **Every bug fixed leaves a case** that failed before it.
- **No mod's text in the repository.** A case is a description written for it. No run's output, no machine's path, no
  player's or author's name.
- **A character has no gender in our words**: say the character, its name or the body.
- **Words**: plain, short, present tense, for a reader who has not seen the code.
- **Never run `cargo fmt`.** The code is hand-formatted.
- **Dependencies are few and named once**, in the root manifest. A new one says in its commit what it saves.

`cargo test --manifest-path tools/rules/Cargo.toml` holds the rules every repository of ours shares, as
[Metronome](https://github.com/tonewright/metronome) reads them, over the layers above, the crates' names and the words this
repository leaves unsaid. It is a workspace of its own. What is over a ceiling today is listed in `tools/rules/over.txt`,
and that list only shrinks.

## Working

- One feature or one defect at a time, whole with its tests and docs. The checks it passes and its commit are
  [CONTRIBUTING](CONTRIBUTING.md)'s.
- A change of what a reader says of a file, or of its speed, is checked over a real library
  ([COMPARE](docs/COMPARE.md)). A player's mods are read, never written.
- A substantial change is reviewed for code, architecture and performance by somebody who did not write it, once a first
  diff works; a small one in place. Its commit names only the reviews that took place.
- A choice that moves the interface, a layer or a format is written in DESIGN in the same commit, with what it beat.
- Nothing is pushed and no repository is made public without the owner's word.

## Docs

- A **subject doc** says how one part works now, a **decision** records a choice and what it beat, a **record** is only
  added to. Each fact is stated once and linked from elsewhere; history is git's.
- A decision says what holds now. The change that makes it false rewrites it where it stands, its number kept and what
  it replaced a line of what it beat; no doc amends or supersedes another.
- Open the README with Stave's purpose and a short format example. Keep the status line in `docs/` only.
- Each guide in `docs/` opens with `**Status:**`, one of built, partly built, design or record, a date and what it
  covers, under 300 characters. List each guide in DECISIONS.
- Keep Markdown files within 24,000 characters of text outside code blocks and 200 lines.
- What took runs or debugging to learn of the dialect is a rule of DIALECT, with a case. Anything else hard won is a
  record, with its cause and a check.
