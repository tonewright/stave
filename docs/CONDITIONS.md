# Conditions

**Status:** built, 2026-12-24. The language a mod's files write a condition in: how it is read, how it is spelled, what `Figure` and `Draw` say, and what "the same" means between two.

`stave-condition` holds it: one reader and one writer for a description, its records and a tool's messages. What a
condition is once read, and its algebra, is Tacet's (`Condition`, `Diagram`). Which keys hold one is `stave-schema`'s
(`CONDITIONS`).

## The words

| Written | Holds where |
| :--- | :--- |
| `hair is Long`, `hair is not Long` | the switch `hair` is, or is not, at its choice `Long` |
| `hair in [Long, Short]`, `hair not in [Long]` | it is at one of them, or at none |
| `hat` | the switch `hat`, whose choices are `on` and `off`, is on |
| `length >= Knee`, `size < 3` | its value compares so: `<`, `<=`, `>`, `>=`, and `==`, `!=` for `is`, `is not` |
| `bare_legs` | the condition named `bare_legs` under `[when]` does |
| `not hat`, `hat and tie`, `hat or tie`, `(...)` | as they say: `not` binds tightest, then `and`, then `or` |
| `never` | nowhere |
| `Figure is Ice`, `Figure in [Ice, Storm]` | the body is in that figure |
| `Draw has glowmask` | the game's draw binds a texture of that name |

1. **A switch is named by its key**, whatever its case; a choice and a name from `[when]` as they are written, letter for
   letter. A word that is no switch is a variable of the mod, compared by number.
2. **A choice is written by its name or its number**, in quotes of either kind where it holds a space or is a word of the
   language. A choice's name never reads as a number, so the two cannot meet.
3. **A name from `[when]` stands for its condition where it stands alone.** With a comparison after it, the word is a
   variable. A `[when]` condition names no other. One named as a switch takes that switch's bare form, so whoever writes a
   description names none so.
4. **Brackets nest to any depth and lists run to any length, and what a text comes to is bounded**: 128 variables, 4,096
   tests of its diagram and 4,096 alternatives, each many times the most a real library holds. Past one it is refused in
   milliseconds: a few hundred bytes could otherwise ask for millions, or overflow a small stack.
5. **What does not read is refused with its place**, the bytes at fault, or the end where it stops too early.
   `words` gives the words of a text that does not read too, for an editor to colour and complete.

## Figure

1. `Figure` is compared with names only, by `is` and `in`. The names are a caller's to supply: the figures of the
   object's table and the forms its game ships. A name may stand for several, and holds at each.
2. **A body no figure is told for holds what every figure does**, so nothing drawn waits for the game to say. A figure
   whose name a form has too is not asked, as the form answers for it.
3. A name nobody supplied holds nowhere and is told as a doubt; so is a condition that holds at the figures it is *not*,
   as a figure the game gains later would hold too.
4. With no table at all, as in a record, a form is `Form` and its id in six hex digits, and the usual look is `Usual`.

## Draw

`Draw has <name>` is a test of one draw. Every condition reads with one; which may hold it is its reader's to say. A
switch or a piece refuses it (`tests_draw`), and a layer or a pass takes it joined to the rest by `and` alone, never under
a `not` or an `or` (`parted`).

## How one is spelled

The writer starts from where a condition holds, not from how it was written, so two that mean the same are spelled the
same:

1. Only the states the mod's switches reach count. One that holds at all of them is written as nothing, one that holds
   at none as `never`.
2. The switches stand in the order the description lists them, each literal the shortest its choices allow: `hat`,
   `not hat`, `is`, `is not` where one choice is left out, `<=` or `>=` for a run from an end, else `in`.
3. What several alternatives share is written once before them: `hat and (hair is Long or tie)`. Ranges that would
   multiply past 64 alternatives stay in brackets.
4. `Figure` is written as the figures it holds in, or, where the usual look is among them, as those it does not.

A choice whose name would read as another value (a number, or one two choices share) is written by its value.

A rename changes the words it names and no other byte (`renamed`, `choices_respelled`).

## The same

Two conditions are the same where they hold at the same states of those the switches reach (`Space`). A variable no
switch steps may hold any integer, since the mod may move it by other means. So `hair is not Short` and `hair is Long`
are the same for a switch of two choices and differ for one of three.

## What holds it

- Conditions made at random in every spelling, against a plain walk of what each says at every state.
- Texts of random words, each read or refused at a place inside it.
- The rules above, a case each, the bounds on a thread of 512 KB.
- Every condition of a real library read and spelled as the build before does ([COMPARE](COMPARE.md)).
