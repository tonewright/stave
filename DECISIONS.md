# Stave documentation

## Using Stave

| Guide | What it covers |
| :--- | :--- |
| [Getting started](README.md) | Install Stave, choose a crate and change a saved choice. |
| [File formats](docs/FILES.md) | Check supported versions and work with each of the five files. |
| [Controls and editing](docs/CONTROLS.md) | Resolve switches, sliders and looks, diagnose faults and rename symbols. |
| [Conditions](docs/CONDITIONS.md) | Parse expressions, resolve names and write canonical conditions. |
| [TOML and edits](docs/DIALECT.md) | Understand syntax recovery, source spans and edit conflicts. |
| [Integrating Stave](docs/BOUNDARIES.md) | Supply data, handle partial reads and save changes safely. |

## Upgrading

- [0.4.0 to 0.5.0](docs/0.5.0.md) covers the new `StateEdit` variant, legacy state files and export reuse.
- [0.3.1 to 0.4.0](docs/0.4.0.md) covers cache behavior, state batches and export declarations.

## Contributing

- [Contributor guide](CONTRIBUTING.md) covers setup, tests, dependencies and commit conventions.
- [Design decisions](docs/DESIGN.md) explains crate boundaries, lossless editing and incremental checks.
- [Compatibility and performance](docs/COMPARE.md) explains how to test a local mod library and run benchmarks.
