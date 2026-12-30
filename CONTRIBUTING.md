# Contributing to Stave

For security issues affecting `main`, [report privately](https://github.com/tonewright/stave/security).
Include the revision and relevant file format version.

## Set up the workspace

Install [rustup](https://rustup.rs/) and Git. Rustup reads [rust-toolchain.toml](rust-toolchain.toml)
when you run Cargo from the repository root. All [dependencies](#lexicon-metronome-and-tacet) are public.

```sh
cargo fetch --locked
cargo build --locked --workspace
```

Review the [crate layers](docs/DESIGN.md#crate-layers) and [application responsibilities](docs/BOUNDARIES.md).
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
| Run the README and guide examples | `cargo test --locked -p checks` |
| Check the repository's rules | `cargo test --locked --manifest-path tools/rules/Cargo.toml` |

Before committing, run the full suite including documentation examples.

```sh
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo test --locked --manifest-path tools/rules/Cargo.toml
cargo doc --locked --workspace --no-deps
```

[CI](.github/workflows/check.yml) runs these checks on Windows and Linux. It treats rustdoc warnings as errors.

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

The [workspace manifest](Cargo.toml) pins two shared dependencies.

- [Lexicon](https://github.com/tonewright/lexicon) supplies `texture-words` for texture names
  and `key-chord` for keyboard bindings.
- [Tacet](https://github.com/tonewright/tacet) supplies `tacet` for conditions and `fx-hash`
  for hashing.

The [rules workspace](tools/rules/Cargo.toml) pins [Metronome](https://github.com/tonewright/metronome)
separately. It checks crate dependencies, names and source conventions.

Use a temporary Cargo `[patch]` to test a local dependency. Remove it before committing
and pin a published revision. Check [shared types](docs/BOUNDARIES.md#shared-types)
when changing dependencies that appear in Stave's public API.

## Pull requests

For an architectural change, link the relevant section of [the design](docs/DESIGN.md). Identify
each affected file format and version. Keep examples synthetic and remove personal paths from logs.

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
