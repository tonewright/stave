# Checking a change over a real library

**Status:** built, 2026-12-24. How a change of a reader is checked over a folder of mods on your own disk, and timed.

Four tests are left out of a plain run, as they read a library. Name its folder in `OVERTONE_LIBRARY`; each walks it
whole, writes nothing and prints what it read.

```
OVERTONE_LIBRARY=<folder> cargo test --release -p stave-doc -p stave-intent -- --ignored --nocapture
```

| Test | Holds |
| :--- | :--- |
| `stave-doc` `lossless` | every file Overtone keeps in a mod renders back to its own bytes |
| `stave-doc` `tree` | each means to the tree what it means to the `toml` crate; one with a multi-line string is counted and passed over |
| `stave-doc` `budget` | a description's parse is one allocation, and its tree two where no table holds over 32 keys; prints the rate |
| `stave-intent` `library` | every description reads with no key left unread and no fault |

`tree` and `library` fail on a library holding a file with a fault of its own, a table stated twice or a mistyped key;
`library` names it. Look at the file before the reader. All four ask for more than a hundred files. Add
`--no-fail-fast` to run what is left after one fails.

For a time, run the build before the change and the build after it in turn, more than once, with nothing else busy.
