// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;
use stave_doc::{Id, Shape, Tree};

/// A constraint of the description schema that the statement did not meet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expected {
    Key(Option<&'static str>),
    KeyPattern(&'static str),
    Required(&'static str),
    Type(&'static Value),
    Constant(&'static Value),
    Among(&'static Value),
    Pattern(&'static str),
    Bound(&'static str, &'static Value),
    Alternative(&'static str, &'static Value),
}

/// The offending statement or, for a missing key, its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    pub at: Id,
    pub expected: Expected,
}

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(super::JSON_SCHEMA).unwrap());
static PATTERNS: LazyLock<BTreeMap<&str, Regex>> = LazyLock::new(|| {
    fn collect(rule: &'static Value, out: &mut BTreeMap<&'static str, Regex>) {
        match rule {
            Value::Object(map) => {
                if let Some(p) = rule["pattern"].as_str() {
                    out.entry(p).or_insert_with(|| Regex::new(p).unwrap());
                }
                for v in map.values() {
                    collect(v, out);
                }
            }
            Value::Array(values) => values.iter().for_each(|v| collect(v, out)),
            _ => {}
        }
    }
    let mut patterns = BTreeMap::new();
    collect(&SCHEMA, &mut patterns);
    patterns
});

/// Check the complete file against the editor's schema. Syntax faults remain on the tree.
pub fn validate(tree: &Tree<'_>) -> Vec<Violation> {
    let mut out = Vec::new();
    check(tree, tree.root(), &SCHEMA, &mut out, &[]);
    out
}

/// A schema result tied to its source tree. Rechecking never keeps an older tree alive.
pub struct Validation<'t, 'a> {
    tree: &'t Tree<'a>,
    violations: Vec<Violation>,
}

impl<'t, 'a> Validation<'t, 'a> {
    /// Check all statements once.
    pub fn new(tree: &'t Tree<'a>) -> Self {
        Self { tree, violations: validate(tree) }
    }

    /// The violations in schema traversal order, with node IDs in this tree.
    pub fn violations(&self) -> &[Violation] {
        &self.violations
    }

    /// Skip unchanged valid subtrees. Syntax faults in either version force a full check.
    pub fn recheck<'n, 's>(&self, tree: &'n Tree<'s>) -> Validation<'n, 's> {
        if !self.tree.faults().is_empty() || !tree.faults().is_empty() {
            return Validation::new(tree);
        }
        let reuse = self.unchanged(tree);
        let mut violations = Vec::new();
        check(tree, tree.root(), &SCHEMA, &mut violations, &reuse);
        Validation { tree, violations }
    }

    fn unchanged(&self, tree: &Tree<'_>) -> Vec<bool> {
        let old = self.tree;
        let mut invalid = vec![false; old.count()];
        for fault in &self.violations {
            invalid[fault.at.index()] = true;
        }
        let mut pairs = vec![(old.root(), tree.root())];
        let mut next = 0;
        while next < pairs.len() {
            let (a, b) = pairs[next];
            next += 1;
            if old.shape(a) != tree.shape(b) {
                continue;
            }
            let children = || old.children(a).zip(tree.children(b));
            if old.is_table(a) && (old.len(a) != tree.len(b) || children().any(|(x, y)| old.key(x) != tree.key(y))) {
                let by_key: BTreeMap<_, _> = old.entries(a).collect();
                pairs.extend(tree.entries(b).filter_map(|(key, y)| by_key.get(key).map(|&x| (x, y))));
            } else {
                pairs.extend(children());
            }
        }
        let mut reuse = vec![false; tree.count()];
        for (a, b) in pairs.into_iter().rev() {
            reuse[b.index()] = !invalid[a.index()] && old.shape(a) == tree.shape(b) && match tree.shape(b) {
                Shape::Array | Shape::Table => old.len(a) == tree.len(b) &&
                    old.children(a).zip(tree.children(b)).all(|(x, y)| old.key(x) == tree.key(y) && reuse[y.index()]),
                _ => old.text(a) == tree.text(b),
            };
        }
        reuse
    }
}

fn has_type(shape: Shape, kind: &Value) -> bool {
    match kind.as_str() {
        Some("object") => shape == Shape::Table,
        Some("array") => shape == Shape::Array,
        Some("integer") => shape == Shape::Integer,
        Some("number") => matches!(shape, Shape::Integer | Shape::Float),
        Some("boolean") => shape == Shape::Boolean,
        Some("string") => shape == Shape::String,
        _ => kind.as_array().is_some_and(|kinds| kinds.iter().any(|k| has_type(shape, k))),
    }
}

fn check(t: &Tree<'_>, at: Id, r: &'static Value, out: &mut Vec<Violation>, reuse: &[bool]) {
    if reuse.get(at.index()) == Some(&true) {
        return;
    }
    if let Some(reference) = r["$ref"].as_str() {
        return check(t, at, SCHEMA.pointer(&reference[1..]).unwrap(), out, reuse);
    }
    let shape = t.shape(at);
    if let Some(kind) = r.get("type") {
        if !has_type(shape, kind) {
            out.push(Violation { at, expected: Expected::Type(kind) });
            return;
        }
    }
    let same = |v: &Value| match shape {
        Shape::String => t.string(at).is_some_and(|s| Some(s.as_ref()) == v.as_str()),
        Shape::Boolean => t.boolean(at).is_some_and(|b| Some(b) == v.as_bool()),
        Shape::Integer => t.integer(at).is_some_and(|n| Some(n) == v.as_i64()),
        _ => false,
    };
    if let Some(v) = r.get("const").filter(|v| !same(v)) {
        out.push(Violation { at, expected: Expected::Constant(v) });
    }
    if r["enum"].as_array().is_some_and(|items| !items.iter().any(same)) {
        out.push(Violation { at, expected: Expected::Among(&r["enum"]) });
    }
    let mut bound = |key, n: f64| {
        if let Some(limit) = r[key].as_f64() {
            let ok = match key {
                "maximum" | "maxItems" => n <= limit,
                "exclusiveMinimum" => n > limit,
                "multipleOf" => n % limit == 0.0,
                _ => n >= limit,
            };
            if !ok {
                out.push(Violation { at, expected: Expected::Bound(key, &r[key]) });
            }
        }
    };
    match shape {
        Shape::Table => {
            bound("minProperties", t.len(at) as f64);
            object(t, at, r, out, reuse);
        }
        Shape::Array => {
            bound("minItems", t.len(at) as f64);
            bound("maxItems", t.len(at) as f64);
            if let Some(item) = r.get("items") {
                for id in t.children(at) {
                    check(t, id, item, out, reuse);
                }
            }
        }
        Shape::Integer | Shape::Float => {
            if let Some(n) = t.float(at) {
                for key in ["minimum", "maximum", "exclusiveMinimum", "multipleOf"] {
                    bound(key, n);
                }
            }
        }
        Shape::String if r.get("minLength").is_some() || r.get("pattern").is_some() => {
            if let Some(s) = t.string(at) {
                bound("minLength", s.chars().count() as f64);
                if let Some(p) = r["pattern"].as_str().filter(|p| !PATTERNS[p].is_match(&s)) {
                    out.push(Violation { at, expected: Expected::Pattern(p) });
                }
            }
        }
        _ => {}
    }
    for key in ["anyOf", "oneOf", "allOf"] {
        let Some(options) = r[key].as_array() else { continue };
        let start = out.len();
        let mut matches = 0;
        let mut best = Vec::new();
        for option in options {
            // A child valid under one alternative may be invalid under a different one.
            check(t, at, option, out, &[]);
            if key == "allOf" {
                continue;
            }
            if out.len() == start {
                matches += 1;
                if key == "anyOf" {
                    break;
                }
            } else if out[start..].iter().any(|v| v.at != at) && (best.is_empty() || out.len() - start < best.len()) {
                best = out[start..].to_vec();
            }
            out.truncate(start);
        }
        if key != "allOf" && matches != 1 {
            if matches == 0 && !best.is_empty() {
                out.extend(best);
            } else {
                out.push(Violation { at, expected: Expected::Alternative(key, &r[key]) });
            }
        }
    }
}

fn object(t: &Tree<'_>, at: Id, r: &'static Value, out: &mut Vec<Violation>, reuse: &[bool]) {
    let mut require = |list: &'static Value| {
        for name in list.as_array().into_iter().flatten().filter_map(Value::as_str) {
            if t.get(at, name).is_none() {
                out.push(Violation { at, expected: Expected::Required(name) });
            }
        }
    };
    require(&r["required"]);
    if let Some(deps) = r["dependencies"].as_object() {
        for (key, list) in deps {
            if t.get(at, key).is_some() {
                require(list);
            }
        }
    }
    let props = &r["properties"];
    let additional = &r["additionalProperties"];
    let pattern = r["propertyNames"]["pattern"].as_str();
    let role = r["patternProperties"].as_object().and_then(|map| map.values().next());
    for (name, id) in t.entries(at) {
        if let Some(p) = pattern.filter(|p| !PATTERNS[p].is_match(name)) {
            out.push(Violation { at: id, expected: Expected::KeyPattern(p) });
        }
        if let Some(rule) = props.get(name) {
            check(t, id, rule, out, reuse);
        } else if let Some(rule) = role.filter(|_| texture_words::TextureWord::spelled(name) &&
            (texture_words::TextureWord::of_key(name).is_some() || !super::named_anywhere().any(|k| k == name))) {
            check(t, id, rule, out, reuse);
        } else if additional == false {
            let suggestion = props.as_object().and_then(|p| super::correction(name, p.keys().map(String::as_str)));
            out.push(Violation { at: id, expected: Expected::Key(suggestion) });
        } else if additional.is_object() {
            check(t, id, additional, out, reuse);
        }
    }
}
