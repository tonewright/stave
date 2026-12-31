// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};
use std::hash::Hash;

use tacet::{Compare, Condition, Cube, Diagram, Reach, Values};

use crate::choices::folded;

/// The states a mod's switches reach, which its conditions are compared within: each variable a switch or one of its
/// riders steps, among the values it steps. A variable none steps is free: the mod may move it by other means, so it
/// holds any integer.
#[derive(Debug, Clone, Default)]
pub struct Space {
    steps: BTreeMap<String, Steps>,
    reach: Reach,
    pressed: Vec<Pressed>,
}

#[derive(Debug, Clone)]
struct Steps {
    declared: String,
    values: Vec<i32>,
}

#[derive(Debug, Clone)]
struct Pressed {
    switch: String,
    moves: BTreeSet<String>,
    positions: Vec<Vec<(String, i32)>>,
}

/// A switch as a space reads it: the variable a press moves with its value at each position, and those it moves beside
/// it. A list shorter than another holds its last value at every later position.
#[derive(Debug, Clone)]
pub struct Stepped<'a> {
    pub variable: &'a str,
    pub values: &'a [i32],
    pub also: Vec<(&'a str, &'a [i32])>,
}

impl<'a> Stepped<'a> {
    /// Each variable it moves, its own first, with the values it steps.
    pub fn moves(&self) -> impl Iterator<Item = (&'a str, &'a [i32])> + '_ {
        std::iter::once((self.variable, self.values)).chain(self.also.iter().copied())
    }

    /// The value at a position, repeating the last one for shorter lists. Empty lists have no value.
    pub fn held(values: &[i32], at: usize) -> Option<i32> {
        values.get(at).or(values.last()).copied()
    }

    fn pressed(&self) -> Pressed {
        let longest = self.moves().map(|(_, values)| values.len()).max().unwrap_or(0);
        let position = |at: usize| self.moves().filter_map(|(variable, values)| Some((variable.to_ascii_lowercase(), Self::held(values, at)?))).collect();
        Pressed { switch: self.variable.to_ascii_lowercase(), moves: self.moves().map(|(variable, _)| variable.to_ascii_lowercase()).collect(), positions: (0..longest).map(position).collect() }
    }
}

impl Space {
    /// Each `(variable, values)` steps that variable through those values, besides any other entry for it; one with no
    /// values steps nothing.
    pub fn new<'a>(steps: impl IntoIterator<Item = (&'a str, &'a [i32])>) -> Self {
        let mut out: BTreeMap<String, Steps> = BTreeMap::new();
        for (variable, values) in steps.into_iter().filter(|(_, values)| !values.is_empty()) {
            let held = out.entry(variable.to_ascii_lowercase()).or_insert_with(|| Steps { declared: variable.to_string(), values: Vec::new() });
            let mut met: BTreeSet<i32> = held.values.iter().copied().collect();
            held.values.extend(values.iter().copied().filter(|value| met.insert(*value)));
        }
        let reach = Reach::new(out.iter().map(|(variable, steps)| (variable.clone(), steps.values.iter().copied())));
        Self { steps: out, reach, pressed: Vec::new() }
    }

    /// The space a mod's switches and their riders step, each switch's positions kept for [`Self::nearest`].
    pub fn of(switches: &[Stepped<'_>]) -> Self {
        let pressed: Vec<Pressed> = switches.iter().map(Stepped::pressed).collect();
        let mut movers: BTreeMap<&str, usize> = BTreeMap::new();
        pressed.iter().flat_map(|p| &p.moves).for_each(|variable| *movers.entry(variable).or_default() += 1);
        let alone = |p: &Pressed| p.moves.len() > 1 && p.moves.iter().all(|variable| movers[variable.as_str()] == 1);
        let kept: Vec<bool> = pressed.iter().map(alone).collect();
        let pressed = pressed.into_iter().zip(kept).filter_map(|(p, kept)| kept.then_some(p)).collect();
        Self { pressed, ..Self::new(switches.iter().flat_map(Stepped::moves)) }
    }

    /// This space with `variables`, which something besides the switches writes (a look's steps), held to no switch's
    /// positions.
    pub fn written<'v>(mut self, variables: impl IntoIterator<Item = &'v str>) -> Self {
        let written: BTreeSet<String> = variables.into_iter().map(str::to_ascii_lowercase).collect();
        self.pressed.retain(|p| p.moves.is_disjoint(&written));
        self
    }

    /// Each variable stepped, as the mod declares it, and its values in the order the switches give them.
    pub fn steps(&self) -> impl Iterator<Item = (&str, &[i32])> {
        self.steps.values().map(|steps| (steps.declared.as_str(), steps.values.as_slice()))
    }

    /// The states reached, over `variables` alone: each one stepped among its values, every other free. Each variable is
    /// stepped apart from the rest, so a question about diagrams has the same answer over the variables they test.
    pub fn over<'v>(&self, variables: impl IntoIterator<Item = &'v str>) -> Diagram<bool> {
        self.reach.over(variables.into_iter().map(folded))
    }

    /// The cover of where `a` holds among the states reached: one for every `a` that agrees with it there, a single
    /// empty cube where it holds at all of them and no cube where it holds at none.
    pub fn cover(&self, a: &Diagram<bool>) -> Vec<Cube> {
        a.cover(&self.over(a.support()))
    }

    /// `a` written from its [`Self::cover`]: `None` where it holds at every state reached.
    pub fn covered(&self, a: &Diagram<bool>) -> Option<Condition> {
        Condition::within(a, &self.over(a.support()))
    }

    /// The values `variable` is stepped through, in the order its switches give them; `None` where none steps it.
    pub fn values(&self, variable: &str) -> Option<&[i32]> {
        self.steps.get(folded(variable).as_ref()).map(|steps| steps.values.as_slice())
    }

    /// Whether `a` holds at no state reached.
    pub fn never(&self, a: &Diagram<bool>) -> bool {
        self.reach.never(a)
    }

    /// Whether `a` holds at every state reached.
    pub fn always(&self, a: &Diagram<bool>) -> bool {
        self.never(&a.not())
    }

    /// Whether `a` and `b` give the same at every state reached.
    pub fn same<T: Clone + Eq + Hash>(&self, a: &Diagram<T>, b: &Diagram<T>) -> bool {
        if a == b {
            return true;
        }
        let agree = a.apply(b, |x, y| x == y);
        agree.is_always() || self.always(&agree)
    }

    /// A state of the reach where `a` holds, by case-folded name: each variable `a` tests; none where `a` holds at no
    /// state of it.
    pub fn witness(&self, a: &Diagram<bool>) -> Option<BTreeMap<String, i32>> {
        let held = a.and(&self.over(a.support()));
        let path = held.path_to(|leaf| *leaf)?;
        Some(path.into_iter().map(|(variable, from, to)| (variable.to_string(), self.pick(variable, from, to))).collect())
    }

    /// What a state where `a` holds moves from `from`, by case-folded name, a switch of [`Self::of`] at `from` or one of
    /// its positions with its riders; each variable kept where `a` still holds, switches first; none where it holds at
    /// none.
    pub fn nearest(&self, a: &Diagram<bool>, from: &BTreeMap<String, i32>) -> Option<BTreeMap<String, i32>> {
        let was = |variable: &str| from.get(variable).or_else(|| from.iter().find(|(name, _)| name.eq_ignore_ascii_case(variable)).map(|(_, value)| value)).copied().unwrap_or(0);
        let mut tested: BTreeSet<String> = a.support().into_iter().map(str::to_ascii_lowercase).collect();
        let touched: Vec<&Pressed> = self.pressed.iter().filter(|p| !p.moves.is_disjoint(&tested)).collect();
        tested.extend(touched.iter().flat_map(|p| p.moves.iter().cloned()));
        let at = |position: &mut dyn Iterator<Item = (&str, i32)>| position.fold(Diagram::always(), |all, (v, n)| all.and(&Diagram::compare(v, Compare::Eq, n)));
        let held_by = |p: &Pressed| p.positions.iter().fold(at(&mut p.moves.iter().map(|v| (v.as_str(), was(v)))), |any, position| any.or(&at(&mut position.iter().map(|(v, n)| (v.as_str(), *n)))));
        let joint = touched.iter().fold(Diagram::always(), |all, p| all.and(&held_by(p)));
        let mut held = a.and(&self.over(tested.iter().map(String::as_str))).and(&joint);
        let switches = touched.iter().map(|p| &p.switch);
        let pinned: Vec<&String> = switches.chain(tested.iter().filter(|v| !touched.iter().any(|p| p.switch == **v))).collect();
        for variable in pinned {
            let kept = held.and(&Diagram::within(variable, &Values::of([was(variable)])));
            if !kept.is_never() {
                held = kept;
            }
        }
        let path = held.path_to(|leaf| *leaf)?;
        Some(path.into_iter().map(|(variable, low, high)| (variable.to_string(), self.pick(variable, low, high))).filter(|(variable, value)| was(variable) != *value).collect())
    }

    fn pick(&self, variable: &str, from: i64, to: i64) -> i32 {
        let inside = |v: i64| from <= v && v < to;
        let held = |v: i64| i32::try_from(v.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).unwrap_or_default();
        match self.values(variable) {
            Some(values) => values.iter().copied().find(|v| inside(i64::from(*v))).unwrap_or_default(),
            None if inside(0) => 0,
            None if to <= 0 => held(to - 1),
            None => held(from),
        }
    }
}

#[cfg(test)]
mod tests;
