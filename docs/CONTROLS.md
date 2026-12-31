# Controls and editing

**Status:** built, 2026-12-30. Reading switches, sliders and looks, diagnosing invalid controls and editing references with `stave-controls`.

Use `Controls::read` to inspect switches, sliders and looks. Use `Author::read` for
diagnostics, references and edits. Both take a parsed `Intent` and optional facts in `Given`.

For this example, [install](../README.md#install) `stave-controls` and `stave-intent`.

```rust
use stave_controls::{Author, Given, Symbol};
use stave_intent::Intent;

let source = "[option.hat]\n[piece.Ribbon]\nwhen = 'hat'\n";
let intent = Intent::read(source);
let view = Author::read(&intent, &Given::default(), None);
assert_eq!(view.controls().switches.len(), 1);
assert_eq!(view.uses(Symbol::Switch("hat")).len(), 2);
```

## What a caller gives

| Information | How to supply it | If omitted |
| --- | --- | --- |
| Switch variables and named choice values | `Given::exported` for a parsed export, or `Given::identified` for one switch | Each key names its own variable. The reader assigns fallback values. |
| Raw export text for paired edits | Third argument of `Author::read` | An edit that needs the export can return `NeedsExport`. |
| Object figures and game forms | `Given::figured` | Figure names remain unchecked. |

A supplied export takes precedence over matching keys in `Given`. An empty figure list
means the object has no figures. See [figure conditions](CONDITIONS.md#figure).

## A switch's choices

Declare a switch in `[option.<key>]`. Conditions can reference a switch before its declaration.

| Declaration | Values without an export | Default if omitted |
| --- | --- | --- |
| No `choices` field | `on` = 1, `off` = 0 | `on` |
| `choices = ["off", "on"]` | `off` = 0, `on` = 1 | `off` |
| `choices = ["Short", "Long"]` | Zero-based positions | `Short` |
| `choices = [2, 4]` | The stated integers | `2` |

An export can assign different values to named choices. Numeric choices keep their values,
including quoted integer strings. `default` accepts a choice or a number. A mod may start at
a value that the user cannot reach by cycling.

Empty lists, mixed names and numbers, or incomplete export mappings can leave a switch in
`Controls::stuck`. Stave reports the first choice error and skips the remaining settings.
Conditions can still reference the switch. Use its default until the choices are valid.

- `kind` determines how a switch moves. Without an explicit kind, a switch with a key cycles
  and a switch without one uses the menu.
- `names` supplies display labels. Use the choice name, or a number for numeric and on/off choices.
- `also` moves additional variables with the same press. A shorter value list repeats its final
  value. An invalid list leaves the additional variable at its default.

## Editable choices

Use `Controls::editable_state` with a state file before exposing edits. It resolves switches
and linked variables by folded name and sliders in declaration order. It checks control faults,
key collisions, saved integers and declared choices. A linked variable may also be a switch
if both agree on its default. Each saved variable keeps its own value on load.

`Switch::selection(Some(value))` returns the switch and linked values for one unambiguous
position. It refuses repeated values because they can move linked variables differently.
`selection(None)` restores each variable's own default. The application decides when a
choice is available, how to group edits and when to save.

## Keys

Switches and looks accept one chord or a list of chords in `key` and `back`. The first chord
is the display binding. A slider accepts one chord in each direction.

A description uses keyboard names such as `Ctrl+F6` and `Numpad7`. Use `-` for the main keyboard's
minus key and `Subtract` for the numeric keypad. Stave also reads legacy spellings such as
`NO_CTRL VK_UP` and `CTRL VK_F6`. The slider writer prints `CTRL VK_F6` as `Ctrl+F6`.

## Sliders

A slider moves through `stops` or by `rate` per second while held. It can drive shape keys,
mesh scale or piece positions along a limb. The default is 1 for mesh scale and 0 otherwise.
`Slider::write` writes the slider block.

## Looks

A look applies its choices in one step unless it declares `steps`. In that case only the
steps apply. A step can list choices or group alternatives. Each group uses the first
alternative whose `when` condition holds.

## Handling faults

`Controls::faults` pairs a source node with a `Wrong` value. `Wrong::is_read` indicates
whether Stave used the input despite the fault. For example, `Figure` conflicts with a
reserved word but can still name a switch.

Check faults before applying a control. An invalid `when` can leave it unconditional.
[Edit the source](DIALECT.md#edits) to avoid dropping invalid fields from a partial read.

`Intent::unread` lists unsupported keys and malformed blocks. `Intent::ahead` identifies
unknown texture names. Your application checks image availability, key conflicts and
stale saved choices.

## Editing a description

`Author` represents one immutable snapshot. Read the updated text into a new view after an edit.
Source spans refer to the original description and use UTF-8 byte offsets.
For partial snippets, `findings()` allows a missing `format`. To validate a complete file,
also run `stave_schema::validate(&intent.tree)`.

| Method | Result |
| --- | --- |
| `findings()` | Cached syntax, schema, control and condition diagnostics in source order. Includes original declaration spans and spelling suggestions when available. |
| `diagnostics()` | An owned copy of the findings. |
| `editorial()` | Unused conditions and problems with mesh references. Use when another tool checks materials. |
| `audit()` | Unused conditions and materials, missing or unchecked targets, and cycles in `over` or `like`. |
| `symbols()` | Declared names for completion. |
| `uses(symbol)` | Borrowed occurrences from the lazy reference index, including the declaration. |
| `references(symbol)` | An owned copy of those occurrences. |
| `repeated()` | Groups of identical decoded condition strings in first-use order. |

With incomplete export data, Stave can confirm known references but leaves unresolved
export targets unchecked. `audit` skips unused material warnings in that case.

The full audit follows `like` and `over` from known material uses, including exported runs.
`UnusedMaterial` covers unreachable declarations, including isolated chains and cycles.
`Finding::risks_loss` flags cases where rebuilding from the model could discard data.

### Recheck after an edit

Parse each new description with `Intent::read`. Pass the current game facts and export.
If the export stays the same, prepare it once and reuse it across edits.

```rust
use stave_controls::{Author, Given, PreparedExport};
use stave_intent::Intent;
use stave_records::Kind;

let given = Given::default();
let source = Kind::Export.header() + "[option.hat]\nvariable='cap'\n";
let export = PreparedExport::read(&source);
let old = Intent::read("[option.hat]\n");
let view = Author::with_export(&old, &given, &export);
assert!(view.findings().is_empty());

let text = "[option.hat]\nchoicse=[]\n";
let next = Intent::read(text);
let updated = view.recheck_with_export(&next, &given, &export);
assert_eq!(updated.findings()[0].span.of(text), "choicse");
```

| Input | Prepare the export with |
| --- | --- |
| Source text | `PreparedExport::read` |
| Existing parse, including a fragment | `PreparedExport::from_parsed` |
| Checked export file | `PreparedExport::from_file` |

Prepare again after any change to the export, including a comment. Check `is_versioned()`
and `records().unread` before assuming the inventory is complete.

For `Controls::read`, pass `&export.given(&given)` to share the option identities.
`Given::identity` uses the first matching option table in source order, ignoring ASCII case.
Values can come from an inline or nested table. Stave accepts TOML integers that fit in
`i32`, including hexadecimal values and digit separators. If the table is absent, Stave
uses the supplied facts. It skips malformed fields in an existing table.

`recheck` and `recheck_with_export` keep the old view usable. Their `into_recheck` variants
consume it and can move unchanged controls. Both paths report locations in the new text.
Call `editorial` or `audit` separately for reference checks. See
[reuse rules](DESIGN.md#editing-a-description) for what triggers a fresh check.

### Rename a symbol

`rename` supports conditions, named choices, switches, pieces, materials and meshes.
A choice is identified by its switch and name. The editor updates choice content, labels, defaults,
look steps and conditions while preserving captions and numeric uses.

Supply the export for switch, piece and mesh renames, and for choices with exported values.
For a material rename, pass the paired export whenever one exists. A description-only material
rename can succeed while leaving stale references in exported runs and resource readers.
A switch rename preserves its underlying variable. Qualified piece names, ambiguous targets,
reserved names, collisions and changes in condition meaning can cause a refusal.

[Save the description and export together](BOUNDARIES.md#save-an-edit-safely).
Check references in profiles, other mods, assets and import history separately.

### Extract a condition

```rust
use stave_controls::{Author, Given};
use stave_intent::Intent;

let source = "[option.hat]\n[piece.a]\nwhen = 'not hat'\n[piece.b]\ncut = 'not hat'\n";
let intent = Intent::read(source);
let view = Author::read(&intent, &Given::default(), None);
let groups = view.repeated();
let changed = view.extract(groups[0][0], "bare").unwrap();
assert!(changed.description.contains("[when]\nbare = 'not hat'"));
```

`extract` replaces every exact use of the selected condition. It can reuse a definition with the
requested name if the definition has the same meaning. A definition cannot depend on another
named condition.
