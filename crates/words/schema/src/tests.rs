// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

const JSON: &str = include_str!("../overtone.mod.schema.json");

fn resolved<'a>(root: &'a serde_json::Value, node: &'a serde_json::Value) -> &'a serde_json::Value {
    match node.get("$ref").and_then(|r| r.as_str()) {
        Some(path) => {
            let name = path.strip_prefix("#/definitions/").expect("a local definition");
            resolved(root, &root["definitions"][name])
        }
        None => node,
    }
}

fn node_of<'a>(root: &'a serde_json::Value, start: &'a serde_json::Value, shape: &Shape) -> &'a serde_json::Value {
    let mut at = start;
    for (i, seg) in shape.path.iter().enumerate() {
        let inside = resolved(root, at);
        at = match seg {
            Seg::Lit(name) => &inside["properties"][*name],
            Seg::Number | Seg::Name => &inside["additionalProperties"],
        };
        let last = i + 1 == shape.path.len();
        let repeated = match shape.path.get(i + 1) {
            Some(Seg::Number | Seg::Name) => false,
            _ => last && shape.double,
        } || (!last && resolved(root, at).get("items").is_some());
        if repeated {
            at = &resolved(root, at)["items"];
        }
    }
    resolved(root, at)
}

fn children(shapes: &[Shape], shape: &Shape) -> Vec<&'static str> {
    let depth = shape.path.len();
    shapes
        .iter()
        .filter(|other| other.path.starts_with(shape.path))
        .filter(|other| match other.path.get(depth + 1) {
            None => other.path.len() == depth + 1,
            Some(seg) => other.path.len() == depth + 2 && matches!(seg, Seg::Number | Seg::Name),
        })
        .filter_map(|other| match other.path[depth] {
            Seg::Lit(name) => Some(name),
            _ => None,
        })
        .collect()
}

fn named_below(shapes: &[Shape], shape: &Shape) -> bool {
    shapes.iter().any(|other| {
        other.path.len() == shape.path.len() + 1 && other.path.starts_with(shape.path) && matches!(other.path[shape.path.len()], Seg::Name)
    })
}

fn declared(node: &serde_json::Value) -> Vec<String> {
    let mut out: Vec<String> = node["properties"]
        .as_object()
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default();
    out.sort();
    out
}

fn held_to(root: &serde_json::Value, start: &serde_json::Value, preamble: &Keys, shapes: &[Shape]) {
    let start = resolved(root, start);
    let mut want: Vec<String> = preamble.named().map(|(k, _)| k.to_string()).collect();
    want.extend(shapes.iter().filter_map(|s| match s.path.first() {
        Some(Lit(top)) => Some(top.to_string()),
        _ => None,
    }));
    want.sort();
    want.dedup();
    assert_eq!(declared(start), want);
    for shape in shapes {
        let node = node_of(root, start, shape);
        let mut want: Vec<String> = shape.keys.named().map(|(k, _)| k.to_string()).collect();
        want.extend(children(shapes, shape).into_iter().map(String::from));
        if matches!(shape.keys.free, Free::Wear(_)) {
            want.push(String::from("wear"));
        }
        want.sort();
        want.dedup();
        assert_eq!(declared(node), want, "{:?}", shape.path);
        match shape.keys.free {
            Free::None if named_below(shapes, shape) => assert!(node["additionalProperties"].is_object(), "{:?}", shape.path),
            Free::None | Free::Wear(_) | Free::Words(_) => assert_eq!(node["additionalProperties"], serde_json::json!(false), "{:?}", shape.path),
            Free::Any(_) => assert!(node["additionalProperties"].is_object(), "{:?}", shape.path),
        }
        assert_eq!(patterned(node), matches!(shape.keys.free, Free::Words(_)).then(word_keys), "{:?}", shape.path);
    }
}

#[test]
fn a_condition_is_a_when_anywhere_a_pieces_cut_and_any_key_of_the_condition_block() {
    assert!(holds_a_condition("part.body", "when") && holds_a_condition("piece.x", "cut") && holds_a_condition("when", "bare"));
    assert!(!holds_a_condition("look.Out", "cut") && !holds_a_condition("piece.x.y", "cut") && !holds_a_condition("piece.x", "material"));
}

#[test]
fn the_json_schema_an_editor_reads_is_the_table() {
    let root: serde_json::Value = serde_json::from_str(JSON).unwrap();
    held_to(&root, &root, &PREAMBLE_NAMED, SHAPES_NAMED);
    let words: Vec<&str> = texture_words::TextureWord::ALL.iter().map(|word| word.key()).collect();
    let mut wear: Vec<&str> = std::iter::once("over").chain(words.iter().copied()).collect();
    wear.sort_unstable();
    assert_eq!(declared(&root["definitions"]["wear"]), wear);
    assert_eq!(patterned(&root["definitions"]["wear"]), Some(word_keys()));
    assert_eq!(shapes::TEXTURE_WORDS.iter().map(|(word, _)| *word).collect::<Vec<_>>(), words);
}

fn word_keys() -> String {
    let mut others: Vec<&str> = crate::named_anywhere().filter(|key| texture_words::TextureWord::of_key(key).is_none() && texture_words::TextureWord::spelled(key)).collect();
    others.sort_unstable();
    others.dedup();
    format!("^(?!(?:{})$){}", others.join("|"), texture_words::SPELLED)
}

fn patterned(node: &serde_json::Value) -> Option<String> {
    let patterns = node["patternProperties"].as_object()?;
    let (pattern, schema) = patterns.iter().next().filter(|_| patterns.len() == 1)?;
    (schema["$ref"] == "#/definitions/role").then(|| pattern.clone())
}
