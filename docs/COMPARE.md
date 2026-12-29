# Testing against a real library

**Status:** built, 2026-12-29. Optional read-only checks for file compatibility, editing and performance.

The regular workspace tests use synthetic examples. Run the eight ignored library tests when a
change affects what a reader accepts, the meaning it assigns or its speed. They read the folder
named by `OVERTONE_LIBRARY` and leave the files unchanged.

## Run the checks

Use a library with more than 100 descriptions and more than 1,000 condition sites.
A missing environment variable can cause a test to return early, so verify the counts in the output.
Run from the workspace root and replace `../my-library` with the path to your library.
The commands resolve it to an absolute path because Cargo starts each test in its crate's
directory. Tests run sequentially and continue if one test target fails.

### PowerShell

```powershell
$env:OVERTONE_LIBRARY = (Resolve-Path -LiteralPath '../my-library').Path
cargo test --locked --release --no-fail-fast -p stave-doc -p stave-intent -p stave-controls -p stave-records -- --ignored --nocapture --test-threads=1
```

### Bash

```sh
library=$(cd -- "../my-library" && pwd -P) &&
OVERTONE_LIBRARY="$library" cargo test --locked --release --no-fail-fast \
  -p stave-doc -p stave-intent -p stave-controls -p stave-records \
  -- --ignored --nocapture --test-threads=1
```

## What each test checks

| Crate | Check |
| --- | --- |
| `stave-doc` | Unchanged documents render byte for byte. |
| `stave-doc` | The tree agrees with the independent `toml` parser. Multiline strings are counted separately. |
| `stave-doc` | The allocation test measures parsing and tree construction and reports throughput. |
| `stave-intent` | Descriptions parse without unread keys or syntax faults. |
| `stave-controls` | Condition checks agree with full reads. Spelling and reparsing preserve meaning. |
| `stave-controls` | Sliders round-trip. The test reports control faults for review. |
| `stave-controls` | Valid format 98 descriptions expand unchanged. Spans are valid. Controls and findings match a fresh read after a prefix edit and a swap of two choices where available. |
| `stave-records` | Export, state, import and profile views read successfully and empty edit batches preserve the original bytes. |

The records check compares an in-memory state change with both readers on canonical files.
It counts strict-only, legacy or mixed-case, and refused inputs separately. The strict corpus
gate still reports syntax refusals. Use synthetic cases to exercise spellings absent from a library.

## Interpret failures

One malformed file can fail both the independent parser comparison and the description check.
Compare paths and byte offsets before counting separate defects. For duplicate tables or keys,
inspect the first declaration and each subsequent declaration. Repeated headers can contain different
values even when their names match.

The traversal includes saved import bases under `.overtone/base`. These are historical inputs to a
merge. Separate them from current descriptions when counting affected mods. A base and the current
description can both declare the same unused material. An unused declaration is a review candidate.
The audit follows material dependencies and counts current descriptions and saved bases separately.
Check the paired export, then run the audit again after any proposed removal.

Logs can contain private paths and identifiers. Keep them local. Reproduce parser defects with
synthetic fixtures before adding a regression test.

## Measure a change

Run `cargo bench --locked -p stave-controls --bench editor`. The benchmark uses synthetic
inputs, excludes setup and reports median nanoseconds per operation over 11 samples after
warm-up. Timings do not affect test results.

| Case | What to compare |
| --- | --- |
| Description | Compare `Intent::read` on pieces and options. The piece case also times scanning and tree building separately. |
| Diagnostics | Start from a parsed description. Change one repeated or distinct expression, or one mesh scale with all switches unchanged. |
| Options | Change one default or choice. Compare `recheck`, which keeps the old view, with `into_recheck`, which alternates between revisions. |
| References | Compare paired renames, material audits and `editorial` on a warm index with 10 and 2,000 entries. |
| Exports | At 0, 10 and 2,000 runs, compare scale edits from text and a `PreparedExport`. Measure preparation separately. Compare `draws` with `projected_runs` and rechecks with `audit` or `editorial`. |
| Export options | Compare preparing the export with sharing its option identities through `given`. |
| State | Compare `choose` with a one-key batch, then change 32 or all keys. Include legacy comments, uppercase keys and alternating inline removals. Contiguous deletions can hide a scan per cut. |

Use the same toolchain, machine, build profile and input library for both revisions. On CPUs
with different types of cores, run both executables on the same core. Keep other workloads
quiet, alternate revisions and report the median. Record the input counts and separate elapsed
time from the reader timings printed by the tests.

For build performance, use a fresh `CARGO_TARGET_DIR` and `cargo build --locked --workspace --timings`.
For an unchanged build, repeat the command using the same directory. To separate test execution
from compilation, compare a first `cargo test --locked --workspace` with subsequent runs.
Measure `--lib --tests` and `--doc` separately to identify documentation example overhead.
