// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a file means after edits, against the same edits made to a plain table of keys: files and edits made at random.

use std::collections::BTreeMap;

use stave_doc::{Conflict, Document, Edits, Id, Tree};

type Path = Vec<String>;

const KEYS: [&str; 5] = ["a", "b", "c", "d", "e"];

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }

    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Table(Vec<Held>),
    Array(Vec<i64>),
    Integer(i64),
}

#[derive(Clone, Debug, PartialEq)]
struct Held {
    key: String,
    was: Option<Path>,
    value: Value,
}

#[derive(Clone, Debug, PartialEq)]
enum Meaning {
    Table(BTreeMap<String, Meaning>),
    Array(Vec<i64>),
    Integer(i64),
}

fn meaning(value: &Value) -> Meaning {
    match value {
        Value::Table(held) => Meaning::Table(held.iter().map(|h| (h.key.clone(), meaning(&h.value))).collect()),
        Value::Array(items) => Meaning::Array(items.clone()),
        Value::Integer(n) => Meaning::Integer(*n),
    }
}

fn read(value: &toml::Value) -> Meaning {
    match value {
        toml::Value::Table(held) => Meaning::Table(held.iter().map(|(k, v)| (k.clone(), read(v))).collect()),
        toml::Value::Array(items) => Meaning::Array(items.iter().map(|i| i.as_integer().unwrap()).collect()),
        other => Meaning::Integer(other.as_integer().unwrap()),
    }
}

fn without_empty_tables(meaning: Meaning) -> Meaning {
    match meaning {
        Meaning::Table(held) => Meaning::Table(held.into_iter().map(|(k, v)| (k, without_empty_tables(v))).filter(|(_, v)| *v != Meaning::Table(BTreeMap::new())).collect()),
        other => other,
    }
}

fn made_up(rng: &mut Rng, path: &Path) -> Value {
    let keys = if path.is_empty() { 1 + rng.below(3) } else { rng.below(4) };
    let held = KEYS.iter().take(keys).map(|key| {
        let was: Path = path.iter().cloned().chain([key.to_string()]).collect();
        let value = match rng.below(10) {
            0..=4 if path.len() < 3 => made_up(rng, &was),
            5 | 6 => Value::Array((10..10 + rng.below(3) as i64).collect()),
            _ => Value::Integer(rng.below(9) as i64),
        };
        Held { key: key.to_string(), was: Some(was), value }
    });
    Value::Table(held.collect())
}

fn inline(rng: &mut Rng, value: &Value) -> String {
    let lined = rng.one_in(3);
    let (between, end) = if lined { ("\n  ", "\n") } else { (" ", " ") };
    let listed = |open: &str, items: Vec<String>, close: &str| match items.is_empty() {
        true => format!("{open}{close}"),
        false => format!("{open}{between}{}{end}{close}", items.join(&format!(",{between}"))),
    };
    match value {
        Value::Integer(n) => n.to_string(),
        Value::Array(items) => listed("[", items.iter().map(i64::to_string).collect(), "]"),
        Value::Table(held) => listed("{", held.iter().map(|h| format!("{} = {}", h.key, inline(rng, &h.value))).collect(), "}"),
    }
}

fn entries<'v>(rng: &mut Rng, (head, dotted): (&str, &str), held: &'v [Held], out: &mut String, below: &mut Vec<(String, &'v Value)>) {
    for h in held {
        let key = format!("{dotted}{}", h.key);
        match &h.value {
            Value::Table(_) if dotted.is_empty() && rng.one_in(3) => below.push((format!("{head}{key}"), &h.value)),
            Value::Table(inner) if !inner.is_empty() && rng.one_in(2) => entries(rng, (head, &format!("{key}.")), inner, out, below),
            value => out.push_str(&format!("{key} = {}{}\n", inline(rng, value), if rng.one_in(5) { " # note" } else { "" })),
        }
    }
}

fn block(rng: &mut Rng, name: &str, value: &Value, out: &mut String) {
    let Value::Table(held) = value else { unreachable!() };
    let head = if name.is_empty() { String::new() } else { format!("{name}.") };
    let (mut own, mut below) = (String::new(), Vec::new());
    entries(rng, (&head, ""), held, &mut own, &mut below);
    if !name.is_empty() && (!own.is_empty() || below.is_empty() || rng.one_in(3)) {
        out.push_str(&format!("{}[{name}]\n", if rng.one_in(3) { "" } else { "\n" }));
    }
    out.push_str(&own);
    below.into_iter().for_each(|(name, value)| block(rng, &name, value, out));
}

#[derive(Clone, Debug)]
enum Change {
    Set(Path, Path, &'static str),
    Remove(Path),
    Rename(Path, &'static str),
    Copy(Path, &'static str),
    Push(Path, i64),
    RemoveItem(Path, i64),
    Append,
}

fn nodes(value: &Value, out: &mut Vec<(Path, Value)>) {
    let Value::Table(held) = value else { return };
    for h in held {
        out.push((h.was.clone().unwrap(), h.value.clone()));
        nodes(&h.value, out);
    }
}

fn change(rng: &mut Rng, nodes: &[(Path, Value)]) -> Change {
    let (path, value) = nodes[rng.below(nodes.len())].clone();
    let key = KEYS[rng.below(KEYS.len())];
    match (rng.below(6), &value) {
        (0 | 1, _) => {
            let table = if matches!(value, Value::Table(_)) { path } else { Vec::new() };
            let keys = (0..1 + rng.below(2)).map(|_| KEYS[rng.below(KEYS.len())].to_string()).collect();
            Change::Set(table, keys, ["70", "[70]", "{ z = 70 }"][rng.below(3)])
        }
        (2, _) if path.last().is_some_and(|was| was != key) => Change::Rename(path, key),
        (3, Value::Table(_)) => Change::Copy(path, key),
        (3, _) => Change::Append,
        (4, Value::Array(items)) if !items.is_empty() => Change::RemoveItem(path, items[rng.below(items.len())]),
        (_, Value::Array(_)) => Change::Push(path, 20),
        _ => Change::Remove(path),
    }
}

fn node<'v>(value: &'v mut Value, path: &[String]) -> Option<&'v mut Value> {
    if path.is_empty() {
        return Some(value);
    }
    let (table, at) = place(value, path)?;
    Some(&mut table[at].value)
}

fn place<'v>(value: &'v mut Value, path: &[String]) -> Option<(&'v mut Vec<Held>, usize)> {
    let Value::Table(held) = node(value, &path[..path.len() - 1])? else { return None };
    let at = held.iter().position(|h| h.was.as_deref() == Some(path))?;
    Some((held, at))
}

fn anew(value: &Value) -> Value {
    match value {
        Value::Table(held) => Value::Table(held.iter().map(|h| Held { key: h.key.clone(), was: None, value: anew(&h.value) }).collect()),
        other => other.clone(),
    }
}

fn add(held: &mut Vec<Held>, key: &str, value: Value) -> Option<()> {
    let free = held.iter().all(|h| h.key != key);
    free.then(|| held.push(Held { key: key.to_string(), was: None, value }))
}

fn made(change: &Change, value: &mut Value, first: &Value) -> Option<()> {
    let table = |value| match value {
        &mut Value::Table(ref mut held) => Some(held),
        _ => None,
    };
    match change {
        Change::Set(at, keys, to) => {
            let mut held = table(node(value, at)?)?;
            let mut was = at.clone();
            for (n, key) in keys.iter().enumerate() {
                was.push(key.clone());
                let found = held.iter().position(|h| h.was.as_ref() == Some(&was) || (h.was.is_none() && h.key == *key));
                let found = match found {
                    Some(found) => found,
                    None => {
                        add(held, key, Value::Table(Vec::new()))?;
                        held.len() - 1
                    }
                };
                if n + 1 == keys.len() {
                    held[found].value = match *to {
                        "70" => Value::Integer(70),
                        "[70]" => Value::Array(vec![70]),
                        _ => Value::Table(vec![Held { key: String::from("z"), was: None, value: Value::Integer(70) }]),
                    };
                    return Some(());
                }
                held = table(&mut held[found].value)?;
            }
        }
        Change::Remove(at) => {
            let (held, at) = place(value, at)?;
            held.remove(at);
        }
        Change::Rename(at, key) => {
            let (held, at) = place(value, at)?;
            if held.iter().enumerate().any(|(n, h)| n != at && h.key == *key) {
                return None;
            }
            held[at].key = key.to_string();
        }
        Change::Copy(at, key) => {
            let copy = anew(node(&mut first.clone(), at)?);
            add(place(value, at)?.0, key, copy)?;
        }
        Change::Push(at, item) => match node(value, at)? {
            Value::Array(items) => items.push(*item),
            _ => return None,
        },
        Change::RemoveItem(at, item) => match node(value, at)? {
            Value::Array(items) => _ = items.remove(items.iter().position(|i| i == item)?),
            _ => return None,
        },
        Change::Append => add(table(value)?, "f", Value::Table(vec![Held { key: String::from("q"), was: None, value: Value::Integer(1) }]))?,
    }
    Some(())
}

fn edit(change: &Change, tree: &Tree<'_>, edits: &mut Edits<'_, '_>) -> bool {
    let at = |path: &Path| -> Id { tree.path(tree.root(), &path.iter().map(String::as_str).collect::<Vec<_>>()).unwrap() };
    match change {
        Change::Set(table, keys, to) => return edits.set(at(table), &keys.iter().map(String::as_str).collect::<Vec<_>>(), to),
        Change::Remove(path) => edits.remove(at(path)),
        Change::Rename(path, key) => edits.rename(at(path), key),
        Change::Copy(path, key) => return edits.duplicate(at(path), key),
        Change::Push(path, item) => edits.push(at(path), &item.to_string()),
        Change::RemoveItem(path, item) => edits.remove(tree.children(at(path)).find(|i| tree.integer(*i) == Some(*item)).unwrap()),
        Change::Append => edits.append("\n[f]\nq = 1\n"),
    }
    true
}

fn wanted(first: &Value, changes: &mut dyn Iterator<Item = &Change>) -> Option<Meaning> {
    let mut value = first.clone();
    for change in changes {
        made(change, &mut value, first)?;
    }
    Some(without_empty_tables(meaning(&value)))
}

#[test]
fn edits_mean_what_the_same_changes_to_a_plain_table_do_or_are_refused_and_one_alone_never_is() {
    let (mut held, mut refused) = (0, 0);
    for seed in 1..=6_000u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let first = made_up(&mut rng, &Vec::new());
        let mut src = String::new();
        block(&mut rng, "", &first, &mut src);
        match rng.below(6) {
            0 => src = src.replace('\n', "\r\n"),
            1 => src.truncate(src.trim_end().len()),
            2 => src.insert(0, '\u{feff}'),
            _ => {}
        }
        let mut at = Vec::new();
        nodes(&first, &mut at);
        let changes: Vec<Change> = (0..1 + rng.below(3)).map(|_| change(&mut rng, &at)).collect();
        let doc = Document::parse(&src);
        let tree = Tree::of(&doc);
        assert!(tree.faults().is_empty(), "{src}");
        let mut edits = Edits::new(&doc, &tree);
        if !changes.iter().all(|change| edit(change, &tree, &mut edits)) {
            assert!(!edits.is_empty() && edits.apply().is_none(), "{src:?} {changes:?}");
            continue;
        }
        let (Some(one), Some(other)) = (wanted(&first, &mut changes.iter()), wanted(&first, &mut changes.iter().rev())) else { continue };
        if one != other {
            continue;
        }
        let Some(out) = edits.apply() else {
            assert!(changes.len() > 1, "{src:?} {changes:?}");
            refused += 1;
            continue;
        };
        let theirs: toml::Value = toml::from_str(&out).unwrap_or_else(|why| panic!("{why}\n{src:?} {changes:?}\n{out:?}"));
        assert_eq!(without_empty_tables(read(&theirs)), one, "{src:?} {changes:?}\n{out:?}");
        held += 1;
    }
    assert!(held > 3_500 && refused * 50 < held, "{held} held, {refused} refused");
}

#[test]
fn checked_edits_offer_only_valid_output_and_honor_reader_refusals() {
    let doc = Document::parse("a=1\n");
    let tree = Tree::of(&doc);
    let mut edits = Edits::new(&doc, &tree);
    edits.append("a=2\n");
    assert_eq!(edits.try_apply_with(|_| -> Result<(), Conflict> { panic!() }), Err(Conflict::InvalidOutput));
    let mut edits = Edits::new(&doc, &tree);
    edits.replace(tree.get(tree.root(), "a").unwrap(), "2");
    let result = edits.try_apply_with(|parsed| {
        let (doc, tree) = parsed.into_parts();
        assert_eq!(doc.source(), "a=2\n");
        assert_eq!(tree.integer(tree.get(tree.root(), "a").unwrap()), Some(2));
        Err::<(), _>(Conflict::Blocked)
    });
    assert_eq!(result, Err(Conflict::Blocked));
}
