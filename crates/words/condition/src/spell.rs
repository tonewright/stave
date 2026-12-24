// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use tacet::{Condition, Diagram, Values};

use crate::draw::{self, DRAW, HAS};
use crate::figure::{self, UNTOLD};
use crate::look::is_figure;
use crate::words::{is_number, spelled_choice, words, Role, Word};
use crate::Choices;

/// How a condition is written, from what it means within the options: the cover of where it holds, each literal the
/// shortest way the option's choices allow, in option order, one several alternatives share written once before them.
/// `never` where it holds at no state they reach, `None` where it holds at every one.
pub fn spell(c: &Condition, choices: &Choices) -> Option<String> {
    written(c.meaning(), choices)
}

/// `text` with each variable `ask` renames, in this language; `None` where `ask` renames none. A new name is written as
/// given, so it is one [`is_name`](crate::words::is_name) takes.
pub fn renamed(text: &str, ask: &mut dyn FnMut(&str) -> Option<String>) -> Option<String> {
    respelled(text, |w| (w.role == Role::Variable).then(|| ask(w.text)).flatten())
}

/// A condition with every choice of the option written `key` a term tests respelled by `to` (the choice as the condition
/// spells it, unquoted, to its new spelling); `None` where nothing changed.
///
/// Values only, in one pass, so two choices trading names cannot meet: a variable or a `[when]` name that happens to
/// be spelled like a choice is left as it is. A choice is quoted where it must be, as [`spell`] writes one.
pub fn choices_respelled(text: &str, key: &str, to: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let ours = |w: &Word| w.role == Role::Value && w.of.is_some_and(|of| of.eq_ignore_ascii_case(key));
    respelled(text, |w| ours(w).then(|| to(w.text)).flatten().map(|new| if is_number(&new) { new } else { spelled_choice(&new) }))
}

fn respelled(text: &str, mut to: impl FnMut(&Word) -> Option<String>) -> Option<String> {
    let mut out = String::with_capacity(text.len() + 16);
    let mut kept = None;
    for w in words(text) {
        if let Some(new) = to(&w) {
            out.push_str(&text[kept.unwrap_or(0)..w.at.start]);
            out.push_str(&new);
            kept = Some(w.at.end);
        }
    }
    kept.map(|kept| out + &text[kept..])
}

type OptionOrder = Vec<(usize, String, i64)>;
type Ranged = Vec<(i64, Vec<String>)>;

// Past this many alternatives from one cube, its ranges are written in brackets rather than multiplied out.
const SPREAD: usize = 64;

fn bracketed(each: &mut Ranged) {
    if each.len() > 1 {
        let any: Vec<String> = each.iter().map(|(_, words)| words.join(" and ")).collect();
        *each = vec![(each[0].0, vec![format!("({})", any.join(" or "))])];
    }
}

fn written(when: &Diagram<bool>, choices: &Choices) -> Option<String> {
    let cubes = choices.space().cover(when);
    if cubes.is_empty() {
        return Some(String::from("never"));
    }
    if cubes.iter().any(Vec::is_empty) {
        return None;
    }
    let mut said: Vec<(OptionOrder, Vec<String>)> = Vec::new();
    for cube in &cubes {
        let mut alternatives: Vec<(OptionOrder, Vec<String>)> = vec![(Vec::new(), Vec::new())];
        let mut literals: Vec<(usize, &str, &Values)> = cube.iter().map(|(var, set)| (choices.rank(var), var.as_str(), set)).collect();
        literals.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
        let mut each: Vec<Ranged> = literals.iter().map(|(_, var, set)| literal(var, set, choices)).collect();
        if each.iter().try_fold(1usize, |all, one| all.checked_mul(one.len()).filter(|all| *all <= SPREAD)).is_none() {
            each.iter_mut().for_each(bracketed);
        }
        for ((rank, var, _), each) in literals.into_iter().zip(each) {
            alternatives = alternatives
                .iter()
                .flat_map(|(key, words)| {
                    each.iter().map(move |(first, word)| {
                        let mut key = key.clone();
                        key.push((rank, var.to_string(), *first));
                        let mut words = words.clone();
                        if !word.is_empty() {
                            words.push(word.join(" and "));
                        }
                        (key, words)
                    })
                })
                .collect();
        }
        said.extend(alternatives);
    }
    said.sort();
    said.dedup_by(|a, b| a.1 == b.1);
    Some(factored(said.into_iter().map(|(_, words)| words).collect()).spelled())
}

enum Said {
    Word(String),
    All(Vec<Said>),
    Any(Vec<Said>),
}

impl Said {
    fn spelled(&self) -> String {
        match self {
            Said::Word(word) => word.clone(),
            Said::All(each) => each.iter().map(|s| if let Said::Any(_) = s { format!("({})", s.spelled()) } else { s.spelled() }).collect::<Vec<_>>().join(" and "),
            Said::Any(each) => each.iter().map(Said::spelled).collect::<Vec<_>>().join(" or "),
        }
    }
}

fn factored(clauses: Vec<Vec<String>>) -> Said {
    let mut met: HashMap<&str, usize> = HashMap::new();
    let mut holders: Vec<(&str, Vec<usize>)> = Vec::new();
    for (at, words) in clauses.iter().enumerate() {
        for word in words {
            let next = holders.len();
            let index = *met.entry(word.as_str()).or_insert(next);
            if index == next {
                holders.push((word.as_str(), Vec::new()));
            }
            if holders[index].1.last() != Some(&at) {
                holders[index].1.push(at);
            }
        }
    }
    let mut free: Vec<usize> = holders.iter().map(|(_, at)| at.len()).collect();
    let mut taken = vec![false; clauses.len()];
    let mut any: Vec<(usize, Said)> = Vec::new();
    while let Some(shared) = (0..holders.len()).filter(|i| free[*i] > 1).min_by_key(|i| (usize::MAX - free[*i], *i)) {
        let (word, at) = &holders[shared];
        let with: Vec<usize> = at.iter().copied().filter(|at| !taken[*at]).collect();
        let mut rests = Vec::new();
        for &at in &with {
            taken[at] = true;
            for other in &clauses[at] {
                free[met[other.as_str()]] -= 1;
            }
            rests.push(clauses[at].iter().filter(|w| w.as_str() != *word).cloned().collect::<Vec<_>>());
        }
        let word = Said::Word((*word).to_string());
        any.push((with[0], if rests.iter().any(Vec::is_empty) { word } else { all(vec![word, factored(rests)]) }));
    }
    any.extend(clauses.iter().enumerate().filter(|(at, _)| !taken[*at]).map(|(at, words)| (at, all(words.iter().cloned().map(Said::Word).collect()))));
    any.sort_by_key(|(at, _)| *at);
    let mut any: Vec<Said> = any.into_iter().map(|(_, said)| said).collect();
    if any.len() == 1 { any.remove(0) } else { Said::Any(any) }
}

fn all(each: Vec<Said>) -> Said {
    let mut flat: Vec<Said> = each.into_iter().flat_map(|said| if let Said::All(inner) = said { inner } else { vec![said] }).collect();
    if flat.len() == 1 { flat.remove(0) } else { Said::All(flat) }
}

fn literal(var: &str, set: &Values, choices: &Choices) -> Ranged {
    if let Some(name) = draw::named(var) {
        let test = format!("{} {} {}", DRAW, HAS, spelled_choice(name));
        return vec![(0, vec![if set.contains(1) { test } else { format!("not {test}") }])];
    }
    let key = choices.key(var);
    let value = |v: i32| choices.spelled(var, v);
    let Some(every) = choices.values(var) else { return if is_figure(var) { untold(key, set, &value) } else { free(key, set) } };
    let held: Vec<i32> = every.iter().copied().filter(|v| set.contains(*v)).collect();
    let first = held.iter().copied().min().map_or(i64::MIN, i64::from);
    if is_figure(var) {
        let held = figure::whole_names(choices, held);
        let not: Vec<i32> = every.iter().copied().filter(|v| !held.contains(v)).collect();
        let side = if held.contains(&UNTOLD) { &not } else { &held };
        let said = figure::spelled_set(choices, side);
        let words = match (held.contains(&UNTOLD), said.as_slice()) {
            (true, [one]) => format!("{key} is not {one}"),
            (true, _) => format!("{key} not in [{}]", said.join(", ")),
            (false, [one]) => format!("{key} is {one}"),
            (false, _) => format!("{key} in [{}]", said.join(", ")),
        };
        return vec![(first, vec![words])];
    }
    let words = match (held.len(), choices.toggle(var)) {
        (1, Some((on, _))) if held[0] == on => vec![key.to_string()],
        (1, Some(_)) if every.len() == 2 => vec![format!("not {key}")],
        (1, _) => vec![format!("{key} is {}", value(held[0]))],
        (n, _) if n + 1 == every.len() => vec![format!("{key} is not {}", value(every.iter().copied().find(|v| !held.contains(v)).unwrap_or_default()))],
        _ => {
            let mut sorted = every.to_vec();
            sorted.sort_unstable();
            let at = sorted.iter().position(|v| *v == held.iter().copied().min().unwrap_or_default()).unwrap_or_default();
            let run = sorted.get(at..at + held.len()).is_some_and(|run| run.iter().all(|v| held.contains(v)));
            match (run, at == 0, at + held.len() == sorted.len()) {
                (true, true, false) => vec![format!("{key} <= {}", sorted[at + held.len() - 1])],
                (true, false, true) => vec![format!("{key} >= {}", sorted[at])],
                _ => vec![format!("{key} in [{}]", held.iter().map(|v| value(*v)).collect::<Vec<_>>().join(", "))],
            }
        }
    };
    vec![(first, words)]
}

fn untold(key: &str, set: &Values, value: &dyn Fn(i32) -> String) -> Ranged {
    if let Some(holes) = set.holes() {
        let named: Vec<String> = holes.iter().map(|v| value(*v as i32)).collect();
        let words = match named.as_slice() {
            [one] => format!("{key} is not {one}"),
            _ => format!("{key} not in [{}]", named.join(", ")),
        };
        return vec![(i64::MIN, vec![words])];
    }
    let ranges = set.ranges();
    let few = ranges.iter().all(|(from, to)| *from != i64::MIN && *to != i64::MAX && to - from <= 8) && ranges.iter().map(|(from, to)| to - from).sum::<i64>() <= 8;
    if !few {
        return free(key, set);
    }
    let held: Vec<i32> = ranges.iter().flat_map(|(from, to)| *from..*to).map(|v| v as i32).collect();
    let words = match held.as_slice() {
        [one] => format!("{key} is {}", value(*one)),
        _ => format!("{key} in [{}]", held.iter().map(|v| value(*v)).collect::<Vec<_>>().join(", ")),
    };
    vec![(ranges[0].0, vec![words])]
}

fn free(key: &str, set: &Values) -> Ranged {
    if let Some(holes) = set.holes() {
        return vec![(i64::MIN, holes.into_iter().map(|v| format!("{key} is not {v}")).collect())];
    }
    let ranges = set.ranges();
    let small = |(from, to): &(i64, i64)| *from != i64::MIN && *to != i64::MAX && to - from <= 8;
    if ranges.len() > 1 && ranges.iter().all(small) {
        let each: Vec<String> = ranges.iter().flat_map(|(from, to)| *from..*to).map(|v| v.to_string()).collect();
        return vec![(ranges[0].0, vec![format!("{key} in [{}]", each.join(", "))])];
    }
    ranges
        .into_iter()
        .map(|(from, to)| {
            let words = match (from, to) {
                (i64::MIN, i64::MAX) => Vec::new(),
                (i64::MIN, to) => vec![format!("{key} < {to}")],
                (from, i64::MAX) => vec![format!("{key} >= {from}")],
                (from, to) if to == from + 1 => vec![format!("{key} is {from}")],
                (from, to) if to - from <= 8 => vec![format!("{key} in [{}]", (from..to).map(|v| v.to_string()).collect::<Vec<_>>().join(", "))],
                (from, to) => vec![format!("{key} >= {from}"), format!("{key} < {to}")],
            };
            (from, words)
        })
        .collect()
}

#[cfg(test)]
mod tests;
