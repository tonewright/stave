# Testing file compatibility and performance

**Status:** built, 2026-12-30. Optional read-only checks for file compatibility, editing and performance.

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
| `stave-controls` | Valid descriptions of the current format expand unchanged. Spans are valid. Controls and findings match a fresh read after a prefix edit and a swap of two choices where available. |
| `stave-records` | Export, state, import and profile views read successfully and empty edit batches preserve the original bytes. |

The records test counts older exports 31 and 35 separately. The strict reader must refuse
them. The test checks syntax, unchanged bytes, projected blocks and material references
through the document tree. This check grants no permission to edit or draw an older export.
Other unsupported versions fail the comparison.

The records test compares the strict and legacy readers on canonical state files.
It checks both the decoded values and the result of an in-memory edit. The test reports
mixed-case and legacy inputs separately. A strict read failure still fails the test.

## Interpret failures

- Compare file paths and byte offsets. A single malformed file can fail several checks.
- For duplicate keys or headers, compare the first declaration with each later one.
- Count saved import bases under `.overtone/base` separately from current descriptions.
  A saved base and the current file can both declare the same unused material.
- Check the paired export before removing a material. Run the audit again after the edit.

Logs may include file paths and identifiers. Keep them local and reproduce failures with
synthetic examples before sharing them.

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

For export rechecks, count parses and allocations as the number of unchanged runs grows.
After preparation, a scale change should reuse the export without allocating per run.
For state batches, check the output once per changed batch and avoid scanning every key
for each request. Investigate repeatable slowdowns above 5%.

For build performance, use a fresh `CARGO_TARGET_DIR` and `cargo build --locked --workspace --timings`.
For an unchanged build, repeat the command using the same directory. To separate test execution
from compilation, compare a first `cargo test --locked --workspace` with subsequent runs.
Measure `--lib --tests` and `--doc` separately to identify documentation example overhead.
