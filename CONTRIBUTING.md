# Contributing to Stave

**Status:** built, 2026-12-24. The checks a change passes and how its commit is written.

Read [the rules](CLAUDE.md) and [what is whose](docs/BOUNDARIES.md), then search [the index](DECISIONS.md) for the
subject. Keep one change on a branch. For two at once use a worktree, each with its own `target`:
`git worktree add -b <topic> ../stave-<topic>`.

## Checks

While working, run the narrow test: `cargo test --locked -p <crate> <words>`. Before a commit, all of these:

```
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo doc --locked --workspace --no-deps
```

- **A change of what a reader says of a file, or of its speed**, is checked over a real library
  ([COMPARE](docs/COMPARE.md)).
- **A language added** takes its row of `crates/words/locale/plurals.json`, and writes the JSON schema's list again:
  `STAVE_BLESS=1 cargo test -p stave-schema`.
- **A change of dependencies** also runs `cargo deny --locked check licenses advisories sources bans`, and its commit
  says what the new one saves.

[The workflow](.github/workflows/check.yml) runs them all on Windows and Linux.

## Clef, Metronome and Tacet

Conditions are [Tacet](https://github.com/tonewright/tacet)'s, keys and texture words
[Clef](https://github.com/tonewright/clef)'s, and the shared rules
[Metronome](https://github.com/tonewright/metronome)'s, each pinned by commit in the root manifest. All are private: Git
needs access to them. A change of theirs is tried here through a `[patch]`, committed there, and its commit pinned here, in Clef
and in Overtone alike.

CI reads them through the Tonewright Dependencies GitHub App: the app needs read access to all three, and this repository
the Actions variable `DEPENDENCIES_APP_CLIENT_ID` and the secret `DEPENDENCIES_APP_PRIVATE_KEY`.
[The step](.github/actions/sisters/action.yml) gives Git a token that reads those three alone, for that step only.

## Commits

One commit holds one whole change with its tests and docs. Its subject is a Conventional Commit of at most 72
characters: `type(scope): what is now true`. The type is `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`,
`ci`, `chore` or `revert`; the scope is a crate without its `stave-` or a doc's name, lowercased, and may be left out.
Never `!`.

The body says the cause, the numbers (a time before and after, where speed is the point), what is read or written otherwise and why, and what was left out. Then the
trailers:

| Trailer | On |
| :--- | :--- |
| `Release-note` | a `feat`, `fix` or `perf` a host would notice: one sentence of at most 140 characters, or `none` before the first release |
| `Bumps` | a change of a file's version, with the file and its new number (`description 99`) |
| `Issue`, `Regressed-by` | a change that answers one |
| `Reviewed` | every commit, last: the reviews that took place, and only those |

No attribution lines.

## Licence

A contribution is under [GPL-3.0-or-later](LICENSE). Code moved from elsewhere keeps its notices, and its commit names
the project and revision.
