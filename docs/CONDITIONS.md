# Conditions

**Status:** built, 2026-12-30. Condition syntax, name resolution, limits, game facts and canonical output in `stave-condition`.

Write conditions as TOML strings. This piece appears when the hat is on and the hair
choice is Long.

```toml
[option.hat]

[option.hair]
choices = ["Short", "Long"]

[piece.Ribbon]
when = "hat and hair is Long"
```

`Intent::conditions` lists string conditions in source order, including named conditions,
look steps, input and parameter rows, and a piece's string `cut`. It skips boolean cuts
and unrelated captions named `when`. Use `Intent::condition_sites` to include type errors.

- Use `stave_condition::read` to evaluate or print an expression.
- Use `stave_condition::check` for the errors and figure warnings of `read_doubted`
  without building a result for the caller.
- Reuse `Choices` across a description to share toggle tests. `Choices::replace_steps`
  copies one variable's names and values from another vocabulary. It returns `false`
  if either side lacks values. For file edits, [`Author::recheck`](CONTROLS.md#recheck-after-an-edit)
  accounts for variables shared by several switches.

## Syntax and limits

| Expression | Meaning |
| --- | --- |
| `hair is Long`, `hair is not Long` | Compare a switch with a choice. `==` and `!=` are equivalent. |
| `hair in [Long, Short]`, `hair not in [Long]` | Test membership or exclusion. |
| `hat` | Test whether an on/off switch is on. |
| `length >= Knee`, `size < 3` | Compare numeric values with `<`, `<=`, `>` or `>=`. |
| `bare_legs` | Evaluate a condition defined in `[when]`. |
| `not hat`, `hat and tie`, `hat or tie` | Apply Boolean operators. `not` binds first, then `and`, then `or`. Use parentheses to change the order. |
| `never` | Always false. |
| `Figure is Ice`, `Figure in [Ice, Storm]` | Match a figure or form supplied by the game. |
| `Draw has glowmask` | Test whether the current draw binds this texture. |

Switch keys ignore ASCII case. Choice names and names under `[when]` are case-sensitive.
Use quotes around a choice containing spaces or a reserved word, as in `hair is "Very Long"`.
Numeric names resolve to numbers. An unknown variable can still be compared with a number.

A named condition expands only as a standalone expression. With a comparison after it, the same
word refers to a variable. Named conditions cannot refer to other named conditions. Avoid giving
one the name of a switch because it takes precedence over that switch's bare form.

The reader accepts nested parentheses and long lists. It bounds evaluation at 128 variables,
4,096 diagram tests and 4,096 alternatives. A parse error includes the offending byte range or
the end of the input if text is missing. Editors can use `words` and `word_at` on incomplete text.

## Figure

Use `is` and `in` with figure names. Supply figures and game forms through
[`Given::figured`](CONTROLS.md#what-a-caller-gives). A name can match several forms.
If a form and a figure share a name, the form takes precedence.

When the game has yet to report a figure, a condition applies only if it holds for every figure.
With a supplied figure table, unknown names match nothing. A negative comparison also matches
figures added in the future, so Stave reports it for review. Without a table, records use `Usual`
and form names such as `Form0000af`, with six hexadecimal digits.

## Draw

The parser recognizes `Draw has <name>`. The caller decides which sites permit it.
Switches and pieces reject draw tests. Layers and passes can combine a draw test with other
conditions using `and`. They cannot place it under `not` or `or`. Use `draw::tests_draw` to
detect these tests and `draw::parted` to separate a valid draw test from other terms.

## Canonical output

[Install](../README.md#install) `stave-condition`. Use `read` to parse an expression with
the available choices and named definitions. `spell` produces a canonical expression for
the states the switches can reach.

```rust
use stave_condition::{read, spell, Choices, Named};

let mut choices = Choices::default();
choices.insert("hair", vec![("Short".into(), 0), ("Long".into(), 1)]);
let condition = read("hair is not Short", &choices, &Named::new()).unwrap();
assert_eq!(spell(&condition, &choices).as_deref(), Some("hair is Long"));
```

Here `hair is not Short` and `hair is Long` are equivalent because there are two choices.
Adding a third choice changes that result. `Space` models reachable switch states. A variable
outside that model can take any integer value.

- An always-true condition produces `None`. An always-false one produces `never`.
- Switches follow declaration order. The writer uses short forms such as `hat`, `not hat`,
  `is`, `is not`, a range from one end, or `in`.
- Ambiguous choice names are written numerically.
- Shared terms appear once, as in `hat and (hair is Long or tie)`. Ranges stay grouped if
  expansion would exceed 64 alternatives.
- When the usual appearance is included, the writer can list the excluded figures.

For a source edit, use `renamed` or `choices_respelled` to preserve unrelated text.
For a rename across a description and its export, use [`Author::rename`](CONTROLS.md#rename-a-symbol).

## Verification

Randomized tests compare evaluation across reachable states and check error spans on malformed input.
Limit tests use a 512 KiB thread stack. The [library checks](COMPARE.md) parse and rewrite real
conditions and verify that the result has the same meaning.
