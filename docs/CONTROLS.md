# Controls and editing

**Status:** built, 2026-12-29. Reading switches, sliders and looks, diagnosing invalid controls and editing references with `stave-controls`.

Use `Controls::read` to inspect controls. Use `Author::read` when you also need diagnostics,
reference lookup or edits. Both take a parsed `Intent` and a `Given` with optional information
from the host. A condition can refer to a switch declared later in the file.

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

When export text is supplied, its option identities take precedence over the same keys in `Given`.
Passing empty figure and form lists explicitly tells Stave that the object has none.
See [figure conditions](CONDITIONS.md#figure).

## A switch's choices

A switch is an `[option.<key>]` table. A key press, a menu or an external variable can control it.

| Declaration | Values without an export | Default if omitted |
| --- | --- | --- |
| No `choices` field | `on` = 1, `off` = 0 | `on` |
| `choices = ["off", "on"]` | `off` = 0, `on` = 1 | `off` |
| `choices = ["Short", "Long"]` | Zero-based positions | `Short` |
| `choices = [2, 4]` | The stated integers | `2` |

An export can assign different values to named choices. Numeric choices keep their values,
including quoted integer strings. `default` accepts a choice or a number. A mod may start at
a value that the user cannot reach by cycling.

An empty list, mixed names and numbers, or an incomplete export mapping can leave a switch
in `Controls::stuck`. The reader reports the first error in the choice list and skips the rest
of that switch's settings. It retains enough information to parse conditions that reference
the switch. Overtone holds it at its default.

- `kind` determines how a switch moves. Without an explicit kind, a switch with a key cycles
  and a switch without one uses the menu.
- `names` supplies display labels. Use the choice name, or a number for numeric and on/off choices.
- `also` moves additional variables with the same press. A shorter value list repeats its final
  value. An invalid list leaves the additional variable at its default.

## Keys

Switches and looks accept one chord or a list of chords in `key` and `back`. The first chord
is the display binding. A slider accepts one chord in each direction.

Format 98 uses keyboard names such as `Ctrl+F6` and `Numpad7`. Use `-` for the main keyboard's
minus key and `Subtract` for the numeric keypad. Stave also reads legacy spellings such as
`NO_CTRL VK_UP` and `CTRL VK_F6`. The slider writer prints `CTRL VK_F6` as `Ctrl+F6`.

## Sliders

A slider defines its `range`, `default`, driven values and movement. A binding can step through
`stops` or move by `rate` per second while held. A slider can drive shape keys, mesh scale or the
position of pieces along a limb. The implicit default is 1 for mesh scale and 0 otherwise.
`Slider::write` serializes a slider as a block.

## Looks

A look without `steps` applies the choices next to its own settings as a single step.
With `steps`, only the choices in those steps apply. Each step can specify choices directly
or contain groups of alternatives. For each group, the first alternative whose `when` condition
holds supplies its choices.

## Handling faults

`Controls::faults` pairs a source node with a `Wrong` value. `Wrong::is_read` indicates whether
Stave still used the input. For example, a switch called `Figure` can be read but conflicts with
a reserved word. A malformed range or an invalid pull can be omitted from the parsed result.

An invalid `when` can leave a control effectively unconditional. Check the faults before applying
a control to a running mod. Rebuilding the file from a partial model can also discard invalid
fields. Use a [targeted edit](DIALECT.md#edits) to repair the source.

`Intent::unread` lists unsupported keys and blocks of the wrong shape. `Intent::ahead` identifies
texture words unknown to this build. The host checks external issues such as missing images,
binding conflicts and stale choices in a saved loadout.

## Editing a description

`Author` represents one immutable snapshot. Read the updated text into a new view after an edit.
Source spans refer to the original description and use UTF-8 byte offsets.
For partial snippets, `findings()` allows a missing `format`. To validate a complete file,
also run `stave_schema::validate(&intent.tree)`.

| Method | Result |
| --- | --- |
| `findings()` | Cached syntax, schema, control and condition diagnostics in source order. Includes original declaration spans and spelling suggestions when available. |
| `diagnostics()` | An owned copy of the findings. |
| `editorial()` | Unused conditions and mesh references when Audition checks materials. |
| `audit()` | Unused conditions and materials, missing or unchecked targets, and cycles in `over` or `like`. |
| `symbols()` | Declared names for completion. |
| `uses(symbol)` | Borrowed occurrences from the lazy reference index, including the declaration. |
| `references(symbol)` | An owned copy of those occurrences. |
| `repeated()` | Groups of identical decoded condition strings in first-use order. |

If the export contains unread blocks, the audit can confirm references it finds. It leaves unresolved
export targets unchecked and skips unused material warnings.

The audit starts from materials used by parts, pieces, adjustments, layers, wear targets and the
paired export. It follows both `like` and `over`. Each declaration it cannot reach receives an
`UnusedMaterial` advisory, including members of isolated chains and cycles. Review the findings
before deleting anything. Stave never removes declarations automatically.
`Finding::risks_loss` flags cases where rewriting from the parsed facts could discard information.

### Recheck after an edit

Keep the previous view until the new one has been checked. Pass the current game facts and
export each time. The new view borrows the new description and export. You can drop the old
view as soon as `recheck` returns.

Prepare an export with `PreparedExport::read`, `from_file` for a checked export or `from_parsed`
for an existing parse including a fragment. `prepared.given(&facts)` shares identities with
`Controls::read`. `Given::identity` uses the first table per ASCII-folded key. An absent table falls
back to caller facts. Invalid fields in an existing table are skipped. Pass the snapshot to
`Author::with_export`, then `recheck_with_export` or
`into_recheck_with_export`. Prepare again whenever the export bytes change, even for a comment.
Check `is_versioned()` and `records().unread` before relying on a complete inventory.

```rust
use stave_controls::{Author, Given};
use stave_intent::Intent;

let given = Given::default();
let old = Intent::read("format=98\n[option.hat]\n");
let view = Author::read(&old, &given, None);
assert!(view.findings().is_empty());

let text = "format=98\n[option.hat]\nchoicse=[]\n";
let next = Intent::read(text);
let updated = view.recheck(&next, &given, None);
assert_eq!(updated.findings()[0].span.of(text), "choicse");
```

Read each revision with `Intent::read`. A mesh scale edit can reuse all controls. After an
option edit, Stave reuses unchanged switches when their inputs and node IDs still match.
When one switch has its own variable, Stave can update just that variable's choices.
It resolves dependent conditions and looks against the new choices. A change to `when`
alone leaves the vocabulary intact.

Use `view.into_recheck(&next, &given, None)` if you can give up the old view. This lets
Stave move unchanged switches instead of copying them. A default change can update a
single switch in place if no other view shares the controls. Both methods return a new
view and report the same findings. Pass the current export in place of `None` if available.

If the previous view has findings cached, Stave skips valid, unchanged schema subtrees and
reuses expression checks when the vocabulary and named conditions still match. Syntax errors
in either version force a fresh check. Locations and suggestions always refer to the new text.
Call `audit()` separately for reference checks.

### Rename a symbol

`rename` supports conditions, named choices, switches, pieces, materials and meshes.
A choice is identified by its switch and name. The editor updates choice content, labels, defaults,
look steps and conditions while preserving captions and numeric uses.

Supply the export for switch, piece and mesh renames, and for choices with exported values.
For a material rename, pass the paired export whenever one exists. A description-only material
rename can succeed while leaving stale references in exported runs and resource readers.
A switch rename preserves its underlying variable. Qualified piece names, ambiguous targets,
reserved names, collisions and changes in condition meaning can cause a refusal.

Apply the returned description and changed export together. The host owns the transaction and
any references in profiles, other mods, assets or import history.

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
