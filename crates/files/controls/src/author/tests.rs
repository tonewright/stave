// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{FaultKind, Span};
use stave_intent::Intent;
use stave_records::{File, Kind};

use super::{Author, Issue, PreparedExport, Refusal, Symbol, Usage};
use crate::{Given, Wrong};

fn export(rest: &str) -> String {
    Kind::Export.header() + rest
}

#[test]
fn diagnostics_keep_the_first_key_and_point_through_escapes_at_the_bad_word() {
    let source = r#"name = "old"
name = "new"
[finish.Glow]
like = "oil"
rim = { widht = 0.3 }
[option.hat]
kind = "cycl"
[piece.coat]
when = "hat and \u0068ta"
cut = "hat is offf"
[part.coat]
sheen = "a.dds"
"#;
    let it = Intent::read(source);
    let list = Author::read(&it, &Given::default(), None).diagnostics();
    let spans: Vec<_> = list.iter().map(|f| f.span.of(source)).collect();
    assert_eq!(spans, ["name", "widht", "\"cycl\"", r"\u0068ta", "offf", "sheen"]);
    assert_eq!(list[0].issue, Issue::Syntax(FaultKind::KeyTwice));
    assert_eq!(list[0].first, Some(Span { from: 0, to: 4 }));
    assert_eq!(list[1].suggestion.as_deref(), Some("width"));
    assert_eq!(list[2].suggestion.as_deref(), Some("cycle"));
    assert!(matches!(list[3].issue, Issue::Condition(Wrong::Condition(_))));
    assert_eq!(list[3].suggestion.as_deref(), Some("hat"));
    assert_eq!(list[4].suggestion.as_deref(), Some("off"));
    assert_eq!(list[5].issue, Issue::Ahead);
}

#[test]
fn missing_facts_are_unchecked_and_a_supplied_empty_figure_list_is_a_fact() {
    let it = Intent::read("[option.hair]\nchoices = ['Short', 'Long']\n[piece.x]\nwhen = 'Figure is Ice'\n");
    let list = Author::read(&it, &Given::default(), None).diagnostics();
    assert_eq!(list.iter().map(|f| &f.issue).collect::<Vec<_>>(), [&Issue::UncheckedValues, &Issue::UncheckedFigure]);
    assert!(list.iter().all(|f| !f.risks_loss()));
    let export = "[option.hair]\nvalues = { Short = 3, Long = 7 }\n";
    let supplied = Given::default().figured(vec![], vec![]);
    let checked = Author::read(&it, &supplied, Some(export)).diagnostics();
    let view = Author::read(&it, &Given::default(), None);
    assert_eq!(view.findings(), list);
    let revised = view.recheck(&it, &supplied, Some(export));
    assert_eq!(revised.findings(), checked);
    assert_eq!(revised.recheck(&it, &Given::default(), None).findings(), list);
    assert_eq!(checked.len(), 1);
    assert!(matches!(checked[0].issue, Issue::Condition(Wrong::NoFigure(_))));
}

#[test]
fn a_choice_rename_reaches_each_use_and_its_export_and_leaves_captions_and_other_switches_alone() {
    let source = r#"name = 'Long'
[option.Hair]
choices = ['Short', 'Long']
default = 'Long'
names.Long = "Long"
Long.show = ["Long"]
Long.hint = "Long"
[option.Coat]
choices = ["Long", "Short"]
[look.Beach]
steps = [[{ HAIR = 'Long', Coat = 'Long' }]]
[when]
both = 'Hair is Long and Coat is Long'
[piece.'trim.001']
cut = "\u0048air in [Long, Long]" # Long
"#;
    let export = "[option.hair]\nvariable = '$x'\nvalues = { Short = 1, Long = 7 } # Long\n";
    let it = Intent::read(source);
    let given = Given::default();
    let editor = Author::read(&it, &given, Some(export));
    let choice = Symbol::Choice { switch: "hair", choice: "Long" };
    let found = editor.references(choice);
    assert_eq!(found.iter().filter(|r| r.usage == Usage::Word).count(), 3);
    assert_eq!(found.iter().filter(|r| r.usage == Usage::Key).count(), 3);
    let changed = editor.rename(choice, "Very long").unwrap();
    let expected = source.replace("'Short', 'Long'", "'Short', 'Very long'").replace("= 'Long'\nnames.Long", "= 'Very long'\nnames.\"Very long\"")
        .replace("Long.show", "\"Very long\".show").replace("Long.hint", "\"Very long\".hint").replace("HAIR = 'Long'", "HAIR = 'Very long'")
        .replace("Hair is Long", "Hair is \"Very long\"").replace("[Long, Long]", r#"[\"Very long\", \"Very long\"]"#);
    assert_eq!(changed.description, expected);
    assert_eq!(changed.export, Some(export.replace("Long = 7", "\"Very long\" = 7")));
    assert_eq!(editor.rename(choice, "Short"), Err(Refusal::Taken));
    assert_eq!(editor.rename(choice, "default"), Err(Refusal::InvalidName));
}

#[test]
fn a_named_condition_can_be_extracted_and_renamed_without_touching_a_comparison_or_a_caption() {
    let source = "[option.hat]\r\n[piece.a]\r\nwhen = 'not hat' # hat\r\n[piece.b]\r\ncut = \"not hat\"\r\n[mesh.m]\r\nwhen = 'bare is 2'\r\n";
    let it = Intent::read(source);
    let given = Given::default();
    let editor = Author::read(&it, &given, None);
    let selected = it.pieces[0].when.unwrap();
    assert_eq!(editor.repeated(), [vec![selected, it.pieces[1].cut.unwrap()]]);
    for name in ["and", "Figure", "Draw", "HAT", "@x", "two words"] {
        assert!(editor.extract(selected, name).is_err());
    }
    let changed = editor.extract(selected, "bare").unwrap();
    assert!(changed.description.contains("when = 'bare' # hat\r\n"));
    let after = Intent::read(&changed.description);
    let editor = Author::read(&after, &given, None);
    assert_eq!(editor.extract(after.pieces[0].when.unwrap(), "nested"), Err(Refusal::InvalidCondition(after.pieces[0].when.unwrap())));
    let changed = editor.rename(Symbol::Condition("bare"), "uncovered").unwrap();
    assert_eq!(changed.description, format!("{}\r\n[when]\r\nuncovered = 'not hat'\r\n", source.replace("not hat", "uncovered")));
}

#[test]
fn a_cut_accepts_a_boolean_but_other_non_text_conditions_are_reported() {
    let source = "[piece.a]\ncut = false\nwhen = 42\n[piece.b]\ncut = 123\n";
    let it = Intent::read(source);
    let found = Author::read(&it, &Given::default(), None).diagnostics();
    assert_eq!(found.iter().map(|f| f.span.of(source)).collect::<Vec<_>>(), ["42", "123"]);
}

#[test]
fn known_choice_values_need_the_export_text_to_move_with_the_choice() {
    let it = Intent::read("[option.hair]\nchoices = ['Short', 'Long']\n");
    let export = "[option.hair.values]\nShort = 2\nLong = 5\n";
    let given = Given::default().exported(&stave_doc::Tree::of(&stave_doc::Document::parse(export)));
    let choice = Symbol::Choice { switch: "hair", choice: "Long" };
    assert_eq!(Author::read(&it, &given, None).rename(choice, "Tall"), Err(Refusal::NeedsExport));
    let out = Author::read(&it, &given, Some(export)).rename(choice, "Tall").unwrap();
    assert_eq!(out.export, Some(export.replace("Long", "Tall")));
    let invalid = "[option.hair.values]\nLong = 'bad'\n";
    let view = Author::read(&it, &Given::default(), Some(invalid));
    assert_eq!(view.rename(choice, "Tall"), Err(Refusal::InvalidExport));
}

#[test]
fn an_existing_name_can_be_reused_only_for_the_same_condition() {
    let source = "[option.hat]\n[when]\nbare = 'not hat'\nworn = 'hat'\n[piece.a]\nwhen = 'not hat'\n";
    let it = Intent::read(source);
    let editor = Author::read(&it, &Given::default(), None);
    let selected = it.pieces[0].when.unwrap();
    assert_eq!(editor.extract(selected, "worn"), Err(Refusal::Taken));
    let out = editor.extract(selected, "bare").unwrap();
    assert_eq!(out.description, source.replace("when = 'not hat'", "when = 'bare'"));
}

#[test]
fn a_rename_cannot_exchange_one_broken_look_for_another() {
    let it = Intent::read("[option.x]\nchoices = ['on', 'A', 'B']\n[look.a]\nx = true\n[look.b]\nx = 'New'\n");
    let editor = Author::read(&it, &Given::default(), None);
    assert_eq!(editor.rename(Symbol::Choice { switch: "x", choice: "on" }, "New"), Err(Refusal::ChangedMeaning));
}

#[test]
fn schema_checks_reach_nested_values_and_keep_suggestions() {
    let source = "[finish.Sun]\nlike='oil'\nrim={width=-1, colour='bad'}\nsparkle={points=5}\n";
    let it = Intent::read(source);
    let list = Author::read(&it, &Given::default(), None).diagnostics();
    assert_eq!(list.iter().map(|f| f.span.of(source)).collect::<Vec<_>>(), ["-1", "'bad'", "5"]);
    assert!(list.iter().all(|f| matches!(f.issue, Issue::Schema(_))));
}

#[test]
fn the_index_connects_a_switch_to_its_look_card_and_condition_while_preserving_its_variable() {
    let source = "[option.Hat]\n[look.Warm]\nhat='on'\n[[card.section]]\ncontrols=['HAT']\n[piece.X]\nwhen='Hat'\n[material.Silk]\nparams.x='Hat'\nparams.y=[{when='Hat',value='Hat'}]\n";
    let it = Intent::read(source);
    let e = &export("[option.Hat]\nvariable='hat_saved'\n");
    let a = Author::read(&it, &Given::default(), Some(e));
    let hat = Symbol::Switch("hat");
    assert_eq!(a.uses(hat).len(), 7);
    assert!(a.symbols().any(|s| s == hat));
    let out = a.rename(hat, "Cap").unwrap();
    assert_eq!(out.description, source.replace("Hat", "Cap").replace("hat", "Cap").replace("HAT", "Cap"));
    assert_eq!(out.export, Some(e.replace("Hat", "Cap")));
    assert_eq!(Author::read(&it, &Given::default(), None).rename(hat, "Cap"), Err(Refusal::NeedsExport));
}

#[test]
fn paired_asset_renames_do_not_touch_free_text_or_unrelated_keys() {
    let s = "[piece.Hat]\nmaterial='Blue'\n[material.Blue]\nover='own'\n[adjust.x]\nmaterial='Blue'\n[mesh.m]\n[part.1]\nmesh='m'\n[option.x]\ndrawn=['m']\non.show=['Hat']\n[look.Out]\ndrawn=['m']\n[[rule]]\nwhen='x'\nwear.Hat={over='Blue'}\n";
    let e = &export("[mesh.m]\nname='Hat'\ntwo_exports={piece='Hat'}\n[mesh.m.component.0]\nruns=[{piece='Hat',material='Blue'}]\nlayers=[{material='Blue'}]\n[[mesh.m.resource]]\nreaders=[{material='Blue'}]\n");
    let it = Intent::read(s);
    let a = Author::read(&it, &Given::default(), Some(e));
    let out = a.rename(Symbol::Piece("Hat"), "Cap").unwrap();
    assert_eq!(out.description, s.replace("Hat", "Cap"));
    assert_eq!(out.export.unwrap(), e.replace("piece='Hat'", "piece=\"Cap\""));
    let out = a.rename(Symbol::Material("Blue"), "Red").unwrap();
    assert_eq!(out.description, s.replace("Blue", "Red"));
    assert_eq!(out.export.unwrap(), e.replace("'Blue'", "\"Red\""));
    let out = a.rename(Symbol::Mesh("m"), "body").unwrap();
    assert_eq!(out.description, s.replace("mesh.m", "mesh.body").replace("'m'", "'body'"));
    assert_eq!(out.export.unwrap(), e.replace("mesh.m", "mesh.body"));
    for key in ["layers", "readers"] {
        let bad = e.replace(&format!("{key}=[{{material='Blue'}}]"), &format!("{key}={{stray={{material='Blue'}}}}"));
        let a = Author::read(&it, &Given::default(), Some(&bad));
        assert_eq!(a.rename(Symbol::Material("Blue"), "Red"), Err(Refusal::InvalidExport));
    }
    let newer = e.replace(&export(""), "export=999\n");
    let a = Author::read(&it, &Given::default(), Some(&newer));
    assert_eq!(a.rename(Symbol::Piece("Hat"), "Cap"), Err(Refusal::InvalidExport));
}

#[test]
fn the_audit_separates_missing_facts_from_missing_targets_and_finds_cycles() {
    let s = "[option.x]\n[when]\nunused='x'\n[material.Red]\nlike='Blue'\n[material.Blue]\nlike='Red'\n[part.1]\nmaterial='Rde'\nmesh='other'\n";
    let it = Intent::read(s);
    let view = Author::read(&it, &Given::default(), None);
    let list = view.audit();
    assert_eq!(list.iter().map(|f| &f.issue).collect::<Vec<_>>(),
        [&Issue::UnusedCondition, &Issue::CircularMaterial, &Issue::UncheckedMaterial, &Issue::UncheckedMesh]);
    assert!(list[1].first.is_some());
    assert_eq!(view.editorial(), [list[0].clone(), list[3].clone()]);
    let export = export("[mesh.main]\n");
    let view = Author::read(&it, &Given::default(), Some(&export));
    let list = view.audit();
    assert_eq!(list.iter().map(|f| &f.issue).collect::<Vec<_>>(), [
        &Issue::UnusedCondition, &Issue::UnusedMaterial, &Issue::CircularMaterial, &Issue::UnusedMaterial,
        &Issue::MissingMaterial, &Issue::MissingMesh,
    ]);
    assert_eq!(view.editorial(), [list[0].clone(), list[5].clone()]);
}

#[test]
fn an_incomplete_export_can_confirm_uses_but_cannot_rule_them_out() {
    let it = Intent::read("[material.Blue]\n[part.1]\nmesh='main'\n[part.2]\nmesh='other'\nmaterial='Red'\n");
    let export = &export("[mesh.main.component.bad]\nruns=[{material='Blue'}]\n");
    let view = Author::read(&it, &Given::default(), Some(export));
    let findings = view.audit();
    assert_eq!(findings.iter().map(|f| &f.issue).collect::<Vec<_>>(), [&Issue::UncheckedMesh, &Issue::UncheckedMaterial]);
}

#[test]
fn an_asset_rename_refuses_qualified_targets_and_unsupported_versions() {
    let source = "[piece.Hat]\n[layer.a]\non='body/Hat'\n";
    let it = Intent::read(source);
    let export = &export("[mesh.m.component.0]\nruns=[{piece='Hat'}]\n");
    let a = Author::read(&it, &Given::default(), Some(export));
    assert_eq!(a.rename(Symbol::Piece("Hat"), "Cap"), Err(Refusal::Ambiguous));
    let it = Intent::read("format=999\n[piece.Hat]\n");
    let a = Author::read(&it, &Given::default(), Some(export));
    assert_eq!(a.rename(Symbol::Piece("Hat"), "Cap"), Err(Refusal::InvalidVersion));
}

#[test]
fn a_wear_target_cannot_change_which_exported_asset_it_names() {
    let source = "[option.x]\non.wear.Blue={diffuse='x'}\n";
    for (symbol, declaration, run) in [
        (Symbol::Material("Blue"), "[material.Blue]", "piece='Blue'"),
        (Symbol::Piece("Blue"), "[piece.Blue]", "piece='Blue',material='Blue'"),
        (Symbol::Material("Blue"), "[material.Blue]", "piece='Red'"),
        (Symbol::Piece("Blue"), "[piece.Blue]", "piece='Blue',material='Red'"),
    ] {
        let s = format!("{source}{declaration}\n");
        let e = export(&format!("[mesh.m.component.0]\nruns=[{{{run}}}]\n"));
        let it = Intent::read(&s);
        let a = Author::read(&it, &Given::default(), Some(&e));
        assert_eq!(a.rename(symbol, "Red"), Err(Refusal::Ambiguous));
    }
}

#[test]
fn a_new_switch_key_keeps_the_old_variable_even_without_a_previous_option_table() {
    let it = Intent::read("[option.Hat]\n[piece.Hat]\nwhen='Hat'\n");
    for export in [&export(""), &export("[option.Hat]\n")] {
        let view = Author::read(&it, &Given::default(), Some(export));
        let out = view.rename(Symbol::Switch("Hat"), "Cap").unwrap();
        let text = out.export.unwrap();
        let t = stave_doc::Tree::of(&stave_doc::Document::parse(&text));
        assert_eq!(t.string(t.path(t.root(), &["option", "Cap", "variable"]).unwrap()).unwrap(), "Hat");
    }
}

#[test]
fn the_index_includes_reopened_parent_keys_in_nested_headers() {
    for source in [
        "[option.Hat]\n[option.Hat.on]\nshow=['Hat']\n[option.Hat.off]\n",
        "[option.Hat]\non.show=['X']\n[option.Hat.on.wear]\nX='Blue'\n",
    ] {
        let it = Intent::read(source);
        assert!(it.tree.faults().is_empty());
        let view = Author::read(&it, &Given::default(), None);
        let uses = view.uses(Symbol::Switch("Hat"));
        assert_eq!(uses.len(), source.matches("option.Hat").count());
        assert!(uses.iter().all(|r| r.span.of(source) == "Hat"));
    }
}

#[test]
fn material_use_follows_both_links_from_description_and_export_roots() {
    let source = "[material.Leaf]\n[material.Middle]\nover='Leaf'\n[material.Top]\nlike='Middle'\n\
        [material.Side]\nlike='Leaf'\n[material.Fork]\nlike='Side'\nover='Middle'\n";
    let exported = &export("[mesh.m.component.0]\nruns=[{material='Top'}]\n");
    let unused = |s: &str, e: &str| {
        let it = Intent::read(s);
        let a = Author::read(&it, &Given::default(), Some(e));
        a.audit().iter().filter(|f| f.issue == Issue::UnusedMaterial).map(|f| {
            assert!(!f.risks_loss());
            f.span.of(s).to_string()
        }).collect::<Vec<_>>()
    };
    assert_eq!(unused(source, &export("")), ["Leaf", "Middle", "Top", "Side", "Fork"]);
    assert_eq!(unused(source, exported), ["Side", "Fork"]);
    let worn = format!("{source}[[rule]]\nwear.Hat={{over='Fork'}}\n");
    assert_eq!(unused(&worn, &export("")), ["Top"]);
    assert!(unused(&worn, exported).is_empty());
    let local = "[material.Top]\nlike='own'\nover='neutral'\n[material.own]\n[material.neutral]\n";
    assert_eq!(unused(local, exported), ["neutral"]);
}

#[test]
fn rechecking_uses_the_new_spans_vocabulary_names_and_game_facts() {
    let source = "[option.hat]\n[when]\nready='hat'\n[piece.Blue]\nwhen='ready and hta'\ncut='Figure is Ice'\n";
    let it = Intent::read(source);
    let unknown = Given::default();
    let given = Given::default().figured(vec![], vec![]);
    let before = Author::read(&it, &unknown, None);
    let moved = format!("# longer\n{}", source.replace("'ready and hta'", r#""ready and \u0068ta""#));
    let next = Intent::read(&moved);
    let fresh = Author::read(&next, &unknown, None);
    assert_eq!(before.recheck(&next, &unknown, None).findings(), fresh.findings());
    assert_eq!(before.findings()[0].span.of(source), "hta");
    let updated = before.recheck(&next, &unknown, None);
    assert_eq!(updated.findings()[0].span.of(&moved), r"\u0068ta");
    assert_eq!(updated.findings(), fresh.findings());
    for (text, facts) in [
        (source.to_string(), &given),
        (source.replace("[option.hat]", "[option.hta]"), &unknown),
        (source.replace("ready='hat'", "other='hat'"), &unknown),
        (source.replace("ready='hat'", "ready='missing'"), &unknown),
        (source.replace("hta", "hat"), &unknown),
        (source.replace("[piece.Blue]", "[piece.Blue]\n[piece.Blue]"), &unknown),
    ] {
        let revised = Intent::read(&text);
        let incremental = updated.recheck(&revised, facts, None);
        let full = Author::read(&revised, facts, None);
        assert_eq!(incremental.findings(), full.findings(), "{text}");
        assert_eq!(incremental.audit(), full.audit(), "{text}");
    }
}

#[test]
fn rechecks_share_controls_only_while_their_inputs_and_node_ids_match() {
    let source = "[option.Hat]\nchoices=['Cap','Hood']\ndefault='Cap'\n[when]\nready='Hat is Cap'\n\
        [slider.size]\ndefault=0.25\n[look.Day]\nHat='Cap'\n[mesh.body]\nscale=1\n";
    let given = Given::default();
    let export = &export("[option.Hat]\nvalues={Cap=3,Hood=7}\n");
    let it = Intent::read(source);
    let view = Author::read(&it, &given, Some(export));
    let _ = view.findings();
    let check = |text: &str, facts: &Given, paired: &str, shared| {
        let it = Intent::read(text);
        let prepared = PreparedExport::read(paired);
        let next = view.recheck_with_export(&it, facts, &prepared);
        let full = Author::read(&it, facts, Some(paired));
        assert_eq!(std::ptr::eq(view.controls(), next.controls()), shared, "{text}");
        assert_eq!(next.controls().switches, full.controls().switches);
        assert_eq!(next.controls().sliders, full.controls().sliders);
        assert_eq!(next.controls().looks, full.controls().looks);
        assert_eq!(next.controls().faults, full.controls().faults);
        assert_eq!(next.findings(), full.findings());
        assert_eq!(next.audit(), full.audit());
    };
    check(&format!("# moving the spans\n{source}"), &given, export, true);
    check(&source.replace("scale=1", "scale=1.5"), &given, export, true);
    check(source, &given, &format!("{export}[mesh.body]\n"), true);
    for changed in [
        source.replace("default='Cap'", "default='Hood'"),
        source.replace("Hat is Cap", "Hat is Hood"),
        source.replace("0.25", "0.75"),
        source.replace("Hat='Cap'", "Hat='Hood'"),
        format!("name='moved'\n{source}"),
        format!("{source}scale=2\n"),
    ] {
        check(&changed, &given, export, false);
    }
    check(source, &given, &export.replace("Cap=3", "Cap=9"), false);
    check(source, &Given::default().figured(vec![], vec![]), export, false);
}

#[test]
fn partial_rebuilds_refresh_dependent_switches_and_looks() {
    let source = "[option.hat]\nchoices=['Cap','Hood']\ndefault='Cap'\n\
        [option.coat]\nwhen='hat is Hood'\n[when]\nready='hat is Hood'\n[look.Day]\nhat='Hood'\n\
        [piece.body]\nwhen='ready or hat is Hood'\n";
    let given = Given::default();
    let before = Intent::read(source);
    for text in [
        source.replace("default='Cap'", "default='Hood'"),
        source.replace("'Cap','Hood'", "'Hood','Cap'"),
        source.replace("'Cap','Hood'", "'Cap','Brim'"),
        source.replace("choices=['Cap','Hood']", "choices=[]"),
        source.replace("when='hat is Hood'", "when='hat is Cap'"),
        source.replace("when='hat is Hood'", "when='ready'"),
        source.replace("when='hat is Hood'", "when='missing'"),
        source.replace("ready='hat is Hood'", "ready='hat is Cap'"),
        source.replace("[option.coat]", "[option.belt]\n[option.coat]"),
        source.replace("[option.coat]", "[option.HAT]\nkey='F4'\n[option.coat]"),
        source.replace("[option.hat]", "[option.cap]"),
        source.replace("default='Cap'", "default='Brim'"),
    ] {
        let after = Intent::read(&text);
        let fresh = Author::read(&after, &given, None);
        let view = Author::read(&before, &given, None);
        let _ = view.findings();
        let kept = view.recheck(&after, &given, None);
        let moved = view.into_recheck(&after, &given, None);
        for edited in [kept, moved] {
            let (a, b) = (edited.controls(), fresh.controls());
            assert_eq!(a.switches, b.switches, "{text}");
            assert_eq!(a.stuck, b.stuck, "{text}");
            assert_eq!(a.looks, b.looks, "{text}");
            assert_eq!(a.named, b.named, "{text}");
            assert!(a.words.same_vocabulary(&b.words), "{text}");
            assert_eq!(a.faults, b.faults, "{text}");
            assert_eq!(edited.findings(), fresh.findings(), "{text}");
            assert_eq!(edited.audit(), fresh.audit(), "{text}");
        }
    }
}

#[test]
fn consuming_a_view_moves_unchanged_switches_and_respects_other_owners() {
    let before = Intent::read("[option.a]\nchoices=[0,1]\ndefault=0\n[option.b]\n");
    let given = Given::default();
    let view = Author::read(&before, &given, None);
    let choices = view.controls().switches[1].choices.as_ptr();
    let changed = Intent::read("[option.a]\nchoices=[0,2]\ndefault=0\n[option.b]\n");
    let moved = view.into_recheck(&changed, &given, None);
    assert_eq!(choices, moved.controls().switches[1].choices.as_ptr());
    let shared = moved.recheck(&changed, &given, None);
    let updated = Intent::read("[option.a]\nchoices=[0,2]\ndefault=2\n[option.b]\n");
    let next = moved.into_recheck(&updated, &given, None);
    assert_eq!(next.controls().switches[0].default, 2);
    assert_eq!(shared.controls().switches[0].default, 0);
}

#[test]
fn replacing_choices_preserves_other_sources_of_steps_and_rechecks_cached_expressions() {
    let given = Given::default();
    for (extra, export) in [
        ("", "[option.a]\nvariable='mode'\n"),
        ("", "[option.a]\nvariable='mode'\n[option.b]\nvariable='Mode'\n"),
        ("also=[{variable='MODE',values=[4,5]}]\n", "[option.a]\nvariable='mode'\n"),
    ] {
        let source = format!("[option.a]\nchoices=['Cap','Hood']\n[option.b]\nchoices=[0,7]\n{extra}\
            [piece.one]\nwhen='a is Hood'\n");
        let text = source.replace("Hood']", "Brim']");
        let before = Intent::read(&source);
        let after = Intent::read(&text);
        let old = Author::read(&before, &given, Some(export));
        let _ = old.findings();
        let _ = old.controls().words.space();
        let fresh = Author::read(&after, &given, Some(export));
        let kept = old.recheck(&after, &given, Some(export));
        assert_eq!(old.controls().words.value("mode", "Hood"), Some(1));
        for next in [kept, old.into_recheck(&after, &given, Some(export))] {
            assert!(next.controls().words.same_vocabulary(&fresh.controls().words));
            assert_eq!(next.controls().words.values("mode"), fresh.controls().words.values("mode"));
            assert_eq!(next.findings(), fresh.findings());
            assert!(next.findings().iter().any(|f| matches!(f.issue, Issue::Condition(_))));
        }
    }
}

#[test]
fn views_share_one_export_until_its_bytes_change() {
    let text = &export("[mesh.m.component.0]\nruns=[{piece='Hat'}]\n");
    let file = File::read(Kind::Export, text).unwrap();
    let prepared = PreparedExport::from_file(file).unwrap();
    assert!(prepared.is_versioned());
    let now = Kind::Export.versions().1.version();
    for version in [now.to_string(), format!("{now:#x}"), (now - 1).to_string(), (now + 1).to_string(), format!("'{now}'"), "true".into(), "-1".into()] {
        let source = format!("export={version}\n");
        assert_eq!(PreparedExport::read(&source).is_versioned(), File::read(Kind::Export, &source).is_ok());
    }
    assert!(PreparedExport::from_file(File::read(Kind::State, "").unwrap()).is_err());
    let old = Intent::read("[piece.Hat]\n[mesh.m]\nscale=1\n");
    let new = Intent::read("[piece.Hat]\n[mesh.m]\nscale=2\n");
    let given = Given::default();
    let original = Author::with_export(&old, &given, &prepared);
    let retained = original.recheck_with_export(&new, &given, &prepared);
    let moved = original.into_recheck_with_export(&new, &given, &prepared);
    let symbol = Symbol::Piece("Hat");
    let fresh = Author::read(&new, &given, Some(text));
    for view in [&retained, &moved] {
        assert_eq!(view.audit(), fresh.audit());
        assert_eq!(view.uses(symbol), fresh.uses(symbol));
        assert_eq!(view.rename(symbol, "Cap"), fresh.rename(symbol, "Cap"));
        let export = view.export.as_ref().unwrap();
        assert!(std::ptr::eq(export.tree(), prepared.tree()));
        assert!(std::ptr::eq(export.records(), prepared.records()));
    }
    for source in [format!("# shifted\n{text}"), text.replace(&export(""), "export=999\n"), text.replace(&export(""), "")] {
        let changed = PreparedExport::read(&source);
        let next = retained.recheck_with_export(&new, &given, &changed);
        let full = Author::read(&new, &given, Some(&source));
        assert_eq!(next.rename(symbol, "Cap"), full.rename(symbol, "Cap"));
        assert_eq!(next.audit(), full.audit());
    }
    drop(prepared);
    assert_eq!(moved.rename(symbol, "Cap").unwrap().export.unwrap(), text.replace("'Hat'", "\"Cap\""));
}
