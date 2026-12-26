# Contributing to Stave

## Set up the workspace

Install [rustup](https://rustup.rs/) and Git. Rustup reads [rust-toolchain.toml](rust-toolchain.toml)
when you run Cargo from the repository root. Configure Git access to the
[private dependencies](#lexicon-metronome-and-tacet) before the first build.

```sh
cargo fetch --locked
cargo build --locked --workspace
```

Read the [repository rules](CLAUDE.md) and check [who owns the change](docs/BOUNDARIES.md).
Keep each branch focused on one change. For concurrent changes, use separate worktrees so builds
have independent `target` directories.

```sh
git worktree add -b my-topic ../stave-my-topic
```

## Run the checks

Choose the shortest check that exercises your change while you work.

| Task | Command |
| --- | --- |
| Run one test or a group by name | `cargo test --locked -p stave-controls rename` |
| Run the workspace unit and integration tests | `cargo test --locked --workspace --lib --tests` |
| Check the examples for one crate | `cargo test --locked -p stave-intent --doc` |
| Measure common editor operations | `cargo bench --locked -p stave-controls --bench editor` |
| Check repository rules | `cargo test --locked -p checks` |

Before committing, run the full suite including documentation examples.

```sh
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo doc --locked --workspace --no-deps
```

[CI](.github/workflows/check.yml) runs these checks on Windows and Linux.

- **Reader behavior or performance changes** require the [real-library checks](docs/COMPARE.md).
  Report before and after measurements for performance work.
- **New languages** need an entry in `LOCALES` in [the locale registry](crates/words/locale/src/lib.rs)
  and plural examples in [plurals.json](crates/words/locale/plurals.json). Set `STAVE_BLESS=1`
  for `cargo test --locked -p stave-schema`, then review the generated schema diff.
- **Dependency changes** require `cargo deny --locked check licenses advisories sources bans`.
  Explain what the dependency saves in the commit message.

The code is formatted by hand. Keep diffs focused and leave unrelated formatting alone.
Add a regression test for each fix. Use synthetic data for committed tests. Keep real mod files,
identifiers, machine paths and run output outside the repository.

## Lexicon, Metronome and Tacet

Stave and Clef share two crates through [Lexicon](https://github.com/tonewright/lexicon).
`stave-intent` and `stave-schema` use `texture-words` to recognize texture names and suggest
corrections. `stave-controls` uses `key-chord` to parse and print key bindings such as `Ctrl+F6`.
This keeps the same names valid in imported mods and hand-written descriptions.
`stave-records` and `stave-doc` work without Lexicon. No Stave crate depends on Clef.

[Tacet 0.2.0](https://github.com/tonewright/tacet) supplies condition logic and hashing.
[Metronome](https://github.com/tonewright/metronome) checks repository rules.
Lexicon and Tacet are public. The workspace checks require read access to Metronome. Cargo uses the Git CLI for authentication.
If fetching fails, verify that Git can read each repository with your current account.

Pin revisions in the root [Cargo.toml](Cargo.toml). To test a local dependency change,
use a temporary Cargo `[patch]`. Commit the change in its own project, remove the patch and
update the pins in Stave, Clef and Overtone together where they share the dependency.

CI uses the Tonewright Dependencies GitHub App. Maintainers grant the app read access to
Metronome and configure `DEPENDENCIES_APP_CLIENT_ID` and `DEPENDENCIES_APP_PRIVATE_KEY` as a
repository variable and secret respectively. The [fetch action](.github/actions/sisters/action.yml)
limits the token to that step.

## Commits

Use a Conventional Commit subject of at most 72 characters, `type(scope): summary`.
Use `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci` or `chore`.
The optional scope is a crate name without `stave-` or a lowercase document name. Omit `!`.

Explain the cause, any behavior changes and why they are needed. Include timings for performance changes
and identify any remaining work. Include the tests and documentation for the change in the same commit.

| Trailer | When to include it |
| --- | --- |
| `Release-note` | For a user-visible feature, fix or speedup, write one sentence of at most 140 characters. Use `none` before the first release. |
| `Bumps` | For a file version change, give the file and new number, such as `description 99`. |
| `Issue`, `Regressed-by` | Include the relevant issue or regression when applicable. |
| `Reviewed` | Always last. List only the reviews that took place. |

Omit attribution lines.

## License

Contributions use [GPL-3.0-or-later](LICENSE). Keep existing notices when moving code from another
project and cite its project and revision in the commit.
