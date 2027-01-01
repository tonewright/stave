// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::JSON_SCHEMA as JSON;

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
    assert!(holds_a_condition("piece.'coat.long'", "cut"));
    assert!(holds_a_condition(r#"piece."a\".b""#, "cut"));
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

#[test]
fn the_editor_offers_the_words_and_lists_the_control_reader_takes() {
    let root: serde_json::Value = serde_json::from_str(JSON).unwrap();
    let defs = &root["definitions"];
    let option = &defs["option22"]["properties"];
    assert_eq!(option["kind"]["enum"], serde_json::json!(KINDS));
    assert_eq!(resolved(&root, &option["does"])["items"]["enum"], serde_json::json!(DOES));
    assert_eq!(option["choices"]["minItems"], 1);
    let rider = &option["also"]["items"];
    assert_eq!(rider["required"], serde_json::json!(["variable", "values"]));
    assert_eq!(rider["properties"]["values"]["minItems"], 1);
    let sorted = |keys: &[&str]| {
        let mut keys: Vec<String> = keys.iter().map(|k| k.to_string()).collect();
        keys.sort();
        keys
    };
    assert_eq!(declared(rider), sorted(RIDER));
    let drive = &defs["drive"]["properties"];
    assert_eq!(drive["side"]["enum"], serde_json::json!(SIDES));
    assert_eq!(drive["from"]["const"], ENDS[0]);
}

#[test]
fn validation_uses_the_published_version_and_accepts_rule_targets_and_the_forms_of_inputs_and_parameters() {
    let source = &format!("format={}\n[[rule]]\nwhen='x'\nwear.Hat='Silk'\n[pass.fx]\ninputs.cs-cb1=false\ninputs.cs-cb2={{game='ps-cb3'}}\ninputs.cs-t1=[{{when='x',value={{file='Grains.buf',stride=48}}}},{{when='y',value={{worn='diffuse'}}}}]\nunknown=['cs-cb1']\n[material.Jet]\ninputs.ps-t1={{scene='depth'}}\ninputs.vs-t2={{file='Grains.buf',stride=48}}\nparams={{x0={{time=1.0,plus=100.0}},y0={{frames=1}},z0={{step=1.0,most=0.1}}}}\n[layer.Jet]\non='Body'\nmaterial='Jet'\nvertices=3\nafter='scene'\n", crate::FORMAT);
    let tree = stave_doc::Tree::of(&stave_doc::Document::parse(source));
    let errors = crate::validate(&tree);
    assert!(errors.iter().all(|v| matches!(v.expected, crate::Expected::Required(_)) && tree.key(v.at) == "fx"), "{errors:?}");
}

#[test]
fn strict_validation_checks_required_fields_bounds_and_collection_types() {
    use crate::Expected;
    let source = "format=1\n[option.x]\nchoices=[]\non.show=[3]\n[finish.M]\nrim={width=0}\n[material.Jet]\ninputs.vs-t2={file='Grains.buf',stride=50}\n[pass.fx]\ninputs.cs-t2={scene='depth'}\n";
    let tree = stave_doc::Tree::of(&stave_doc::Document::parse(source));
    let errors = crate::validate(&tree);
    assert!(errors.iter().any(|e| matches!(e.expected, Expected::Constant(_))));
    assert!(errors.iter().any(|e| matches!(e.expected, Expected::Bound("minItems", _))));
    assert!(errors.iter().any(|e| matches!(e.expected, Expected::Bound("exclusiveMinimum", _))));
    assert!(errors.iter().any(|e| matches!(e.expected, Expected::Bound("multipleOf", _)) && tree.text(e.at) == "50"));
    assert!(errors.iter().any(|e| matches!(e.expected, Expected::Key(_)) && tree.key(e.at) == "scene"));
    assert!(errors.iter().any(|e| matches!(e.expected, Expected::Type(_)) && tree.text(e.at) == "3"));
    assert!(errors.iter().any(|e| matches!(e.expected, Expected::Alternative("anyOf", _))));
}

#[test]
fn rechecking_matches_a_full_validation_after_structural_and_value_edits() {
    use crate::{Validation, validate};
    use stave_doc::{Document, Tree};
    let versions = [
        "format=NOW\n[option.x]\nchoices=['A','B']\nA.show=['X']\n[mesh.a]\nscale=1\n",
        "format=NOW\n[mesh.a]\nscale=1\n[option.x]\nchoices=['A','B']\nA.show=['X']\n",
        "format=NOW\n[option.y]\n[option.x]\nchoices=['A','B']\nA.show=[0]\n[mesh.a]\nscale=1\n",
        "format=NOW\n[option.x]\nchoices=[]\nA.show=[0]\n[mesh.a]\nscale=1\n",
        "format=NOW\n[option.x]\nchoices=[]\nA.show=[0]\n[mesh.a]\nscale='bad'\n",
        "format=1\n[option.x]\nchoices=['A',3]\nA.show=[0]\n",
        "format=NOW\n[option.x]\nchoices=[1,2]\n[option.x]\nchoices=[0]\n",
        "format=NOW\noption={x={choices=['A','B']}}\n",
        "format=NOW\n[[rule]]\nwhen='x'\n[[rule]]\nwhen=5\n",
        "format=NOW\n[[rule]]\nwhen=5\n[[rule]]\nwhen='x'\n",
        "[option.x]\nchoices=['A','B']\nA.show=['X']\n",
    ].map(|text| text.replace("NOW", &crate::FORMAT.to_string()));
    let trees: Vec<_> = versions.iter().map(|s| Tree::of(&Document::parse(s))).collect();
    for a in &trees {
        let old = Validation::new(a);
        for b in &trees {
            let new = old.recheck(b);
            assert_eq!(new.violations(), validate(b), "{} to {}", a.source(), b.source());
            assert_eq!(new.recheck(a).violations(), old.violations());
        }
    }
}
