# Controls

**Status:** built, 2026-12-24. What a player changes in a mod, as its description states it: switches, sliders and looks, the values behind a choice's name, and what is told when one does not read.

`stave-controls` reads them all at once (`Controls::read`), as a switch's `when` may name any other. It says what is
stated. What a press then does to a running mod, and what a choice draws, is its host's.

## What a caller gives

| Given | Without it |
| :--- | :--- |
| the mod's export, which holds each switch's variable and the value of each named choice | a key is its own variable, and a choice stands for what the next section says |
| the figures of the mod's object, and the forms its game ships | a condition's `Figure` reads as a record's does ([CONDITIONS](CONDITIONS.md#figure)) |

## A switch's choices

1. Choices written as numbers, in quotes or not and in any form TOML has, stand for those numbers.
2. Named choices stand for the values the export gives them; with none given, for their places from 0, but `on` for 1 and
   `off` for 0 where those are the two.
3. A switch that states no choices is one of `on` and `off`.
4. Numbers and names do not mix. Such a switch, one of no choices, and one an export gives no value for a choice, is left
   out for the first of these told of it, and nothing else of its table is read.
5. `default` is a choice or any number, as a mod may start where no press returns. Unstated, it is `on` for a switch that
   states no choices, else the first choice.

The rest of its keys: `kind` is what moves it in the mod, and where none is stated a switch with a `key` cycles and any
other is the mod's menu's. `names` calls a named choice by its name alone, and one of numbers, or of `on` and `off`, by its
number too. `also` are the variables the same press moves, a shorter list holding its last value; as a value stands for its
place, a rider with one that does not read is left out.

## Keys

`key` and `back` are chords as a keyboard prints them (`Ctrl+F6`, `Numpad7`), one or a list; the first is the one a screen
shows. The loader's words (`NO_CTRL VK_UP`) read too and are written as the first form. A slider takes one each way.

## Sliders

A slider states its ends (`range`), where it rests, what it drives (a shape key, the mesh's scale, pieces it pulls along
a limb) and how a key moves it: through `stops`, or by `rate` a second while held. One that states no `default` rests
where it changes nothing: 1 where it scales the mesh, else 0. `Slider::write` writes one as a block.

## Looks

A look with no `steps` is one step of the choices beside its own keys. A step is a table of choices, or a list of pieces
of which the first whose `when` holds is worn, or a list of such lists, each worn so. One that states steps wears what they
hold alone.

## What is told

1. **Whatever a control states that is not read as written is a `Fault`**: its place in the text and what is wrong. The
   rest of the control reads on without it.
2. **What reads and was likely not meant is one too**: a figure the object lacks, a condition that holds at the figures it
   is not, a switch called `Figure`.
3. **A key its block does not take, and a block that is no table, is in `Intent::unread`**, as for every other block, so a
   host shows both lists.
4. A condition that does not read leaves its `when` as if unstated, so a host that would sooner draw nothing than press
   where it should not looks at the faults first.
5. Three things need more than the description, and are a host's to tell: a picture that is not in the mod, two controls
   on one key, and a loadout naming a choice that is gone.

## What holds it

The rules above, a case each, and every control of a library read ([COMPARE](COMPARE.md)). On 2026-12-24 the 7,747
switches, 676 sliders and 1,042 looks of every mod in one with an export, 1,019 of them, were the same as Overtone's
reader had them; the bases its imports keep were read here and not compared.
