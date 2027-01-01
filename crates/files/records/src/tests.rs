// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{Error, File, Kind, Keeps};

#[test]
fn rejected_records_keep_the_location_from_their_parse() {
    let bad = Kind::Import.header() + "derive = 'bad'";
    let failure = File::read_located(Kind::Import, &bad).err().unwrap();
    assert_eq!(failure.reason, File::read(Kind::Import, &bad).err().unwrap());
    assert_eq!(failure.missing, None);
    let at = failure.span.unwrap();
    assert_eq!(at.of(&bad), "'bad'");
    assert_eq!(File::read_located(Kind::Export, "").err().unwrap().missing, Some("export"));
    let version = "export = 'bad'";
    let failure = File::read_located(Kind::Export, version).err().unwrap();
    assert_eq!(failure.missing, None);
    assert_eq!(failure.span.unwrap().of(version), "'bad'");
    let duplicate = Kind::Profile.header() + "serial = 1\nserial = 2";
    let failure = File::read_located(Kind::Profile, &duplicate).err().unwrap();
    let Error::Syntax(fault) = failure.reason else { panic!("expected syntax error") };
    assert_eq!(failure.span, Some(fault.span));
    let malformed = "chosen = 0";
    let at = File::read_legacy_state_located(malformed).err().unwrap().span.unwrap();
    assert_eq!(at.of(malformed), "0");
}

fn export(rest: &str) -> String {
    Kind::Export.header() + rest
}

#[test]
fn the_version_is_checked_before_and_after_a_batch() {
    for kind in [Kind::State, Kind::Profile, Kind::Import, Kind::Export] {
        let (key, versions) = kind.versions();
        let source = format!("{key} = {}\n", versions.version() + 1);
        assert!(matches!(File::read(kind, &source), Err(Error::Version(_))));
        let source = format!("{}derive = 1\n", kind.header());
        let file = File::from_parsed(kind, stave_doc::Parsed::read(&source)).unwrap();
        assert_eq!(file.version(), versions.version());
        assert_eq!(file.edit(|_| {}).unwrap(), source);
        assert!(file.edit(|e| { e.set(file.tree().root(), &[key], "100"); }).is_err());
    }
    let newest = Kind::Import.versions().1.version();
    let import = File::read(Kind::Import, "version=1\nderive=7\n").unwrap();
    let root = import.tree().root();
    assert_eq!(import.edit(|e| { e.set(root, &["version"], &newest.to_string()); }), Err(Error::ChangedVersion));
    assert!(matches!(import.edit(|e| e.remove(import.tree().get(root, "derive").unwrap())), Err(Error::Field(_))));
    assert!(matches!(File::read(Kind::Import, &Kind::Import.header()), Err(Error::Field(_))));
    assert!(File::read(Kind::Profile, "[drawn]\nselected=[{id='a'},").is_err());
}

#[test]
fn chosen_values_keep_precision_and_clear_the_previous_position() {
    let s = "[chosen]\r\nHat=0 # keep\r\n[at]\r\nhat=2\r\n[shape]\r\nX=0.25\r\n";
    let out = File::read(Kind::State, s).unwrap().choose("HAT", 0.125, None).unwrap();
    assert_eq!(out, s.replace("Hat=0", "Hat=0.125").replace("hat=2\r\n", ""));
    let st = File::read(Kind::State, &out).unwrap().state().unwrap();
    assert_eq!(st.chosen["hat"], 0.125);
    assert_eq!(st.shape, [("X".into(), 0.25)]);
    assert!(st.at.is_empty());
    for text in ["chosen=[1]\n", "at=[1]\n[chosen]\n''=0\n"] {
        let file = File::read(Kind::State, text).unwrap();
        assert_eq!(file.choose("", 3.0, Some(2)), Err(Error::Conflict(stave_doc::Conflict::Blocked)));
    }
    let file = File::read(Kind::State, "[chosen]\n''=0\n").unwrap();
    assert_eq!(file.choose("", 3.0, None).unwrap(), "[chosen]\n''=3\n");
    for text in ["[chosen.Hat]\nextra=1", "[at.Hat]\nextra=1", "[chosen]\nhat=[1]"] {
        assert!(File::read(Kind::State, text).unwrap().choose("hat", 1.0, None).is_err());
    }
}

#[test]
fn selections_keep_the_first_mod_and_its_look() {
    let s = "serial='8'\nhide=[' A ','A']\nface_wheel=['Smile']\n[drawn]\nselected=[{id='m',pieces=['p','p']},{id='m'}]\n\
             [preset.Sky]\nslot=8\nselected=[{id='m',look='Day',state={x=1}}]\n[[group]]\nmods=[{id='m',rests=true}]\n\
             [mix.A]\ngame=[[0,42]]\n";
    let p = File::read(Kind::Profile, s).unwrap().profile().unwrap();
    assert_eq!(p.serial, 8);
    assert_eq!(p.drawn.len(), 1);
    assert_eq!(p.drawn[0].pieces.as_ref().unwrap(), &["p"]);
    assert_eq!(p.presets[0].selected[0].keeps, Keeps::Look("Day".into()));
    assert_eq!(p.presets[0].slot, Some(8));
    assert!(p.groups[0].rests.contains("m"));
    assert_eq!(p.mixes[0].game, [[0, 42]]);
    assert_eq!(p.slots.unwrap()[0], "Smile");
    assert_eq!(p.hidden.len(), 1);
}

#[test]
fn older_imports_keep_their_evidence_when_a_conflict_changes() {
    let s = "version=10\nderive=7\n[picks]\nslots=[{mesh='a',place='b',replaces=[1,2]}]\n\
             [[conflict]]\nat='k'\nkind='word'\nours='x' # keep\ntheirs='y'\n";
    let file = File::read(Kind::Import, s).unwrap();
    let import = file.import().unwrap();
    assert_eq!(import.picks[0].replaces, [1, 2]);
    let out = file.edit(|e| { e.set(import.conflicts[0].table, &["ours"], "'z'"); }).unwrap();
    assert_eq!(out, s.replace("'x'", "'z'"));
}

#[test]
fn an_export_edit_reaches_a_run_through_a_quoted_mesh() {
    let s = &export("[mesh.'a.b'.component.4]\nreplaces={first=1,count=2}\nruns=[{piece='Hat',at=[3,6]}] # keep\n\
             [[mesh.'a.b'.pass]]\nwhen='x'\n[shader.'a.hlsl']\nunknown=true\n");
    let file = File::read(Kind::Export, s).unwrap();
    let export = file.export().unwrap();
    let mesh = export.only().unwrap();
    assert_eq!(mesh.passes.len(), 1);
    assert_eq!(mesh.components[0].replaces, Some([1, 2]));
    let run = &mesh.components[0].runs[0];
    assert_eq!(run.range, Some([3, 6]));
    let out = file.edit(|e| e.replace(run.piece.unwrap(), "'Cap'")).unwrap();
    assert_eq!(out, s.replace("'Hat'", "'Cap'"));
}

#[test]
fn a_new_state_can_start_with_a_position_and_an_exact_value() {
    let source = Kind::State.header();
    let out = File::read(Kind::State, &source).unwrap().choose("Hair", 2.5, Some(4)).unwrap();
    let state = File::read(Kind::State, &out).unwrap().state().unwrap();
    assert_eq!(state.chosen["hair"], 2.5);
    assert_eq!(state.at["hair"], 4);
}

#[test]
fn malformed_export_blocks_are_reported_at_their_keys_and_remain_editable() {
    let s = &export("[mesh.a.component.wrong]\n[mesh.a.component.7]\nreplaces={count=3}\n");
    let file = File::read(Kind::Export, s).unwrap();
    let export = file.export().unwrap();
    let t = file.tree();
    assert_eq!(export.unread.iter().map(|&id| t.key(id)).collect::<Vec<_>>(), ["wrong", "replaces"]);
    let out = file.edit(|edits| {
        edits.rekey(export.unread[0], "1");
        edits.set(export.unread[1], &["first"], "0");
    }).unwrap();
    assert!(File::read(Kind::Export, &out).unwrap().export().unwrap().unread.is_empty());
}

#[test]
fn stream_overrides_keep_their_declarations_even_when_malformed() {
    use crate::{streams, Field};
    let text = &export("[mesh.a]\nvertices=-1\n[mesh.a.buffers]\nposition={file='p',stride=12}\n\
        index={file='i',format='R16_UINT',stride=0}\n[mesh.a.source.alt]\nindex={file=3,stride=4294967296}\n");
    let file = File::read(Kind::Export, text).unwrap();
    let t = file.tree();
    let export = file.export().unwrap();
    assert!(export.unread.is_empty());
    let mesh = export.only().unwrap();
    assert!(matches!(mesh.vertex_count(t), Field::Malformed(_)));
    let mut base = streams(t, mesh.buffers.unwrap());
    let position = base.next().unwrap();
    assert_eq!(position.key, "position");
    assert_eq!(position.format, Field::Absent);
    assert_eq!(position.stride.value(), Some(12));
    let index = base.next().unwrap();
    assert_eq!(index.stride.value(), Some(0));
    assert_eq!(index.format.value().as_deref(), Some("R16_UINT"));
    assert!(matches!(index.file, Field::Value(_, std::borrow::Cow::Borrowed("i"))));
    let alternate = streams(t, mesh.sources[0]).next().unwrap();
    assert_eq!(alternate.key, "index");
    assert!(matches!(alternate.stride, Field::Malformed(_)));
    let Field::Malformed(id) = alternate.file else { panic!() };
    assert_eq!(t.key_span(id).of(text), "file");
    assert_eq!(t.span(id).of(text), "3");
}

#[test]
fn draw_ranges_keep_bad_rows_and_count_their_original_positions() {
    use crate::{DrawKind, Field};
    let text = &export("[mesh.a.component.0]\nreplaces={first=17,count=6}\n\
        runs=[{piece='p',at=[0x10,+3],material='m'}]\n\
        layers=[0,{layer='a',at=[-1,2]}, {layer='a',source='alt',at=[1_024, # row\n 3,]},\
        {at=[1,2,3]}, {at=[4294967296,1]}, {at=[1]}, {at=[0,4294967295]}]\n\
        [mesh.a.component.1]\nlayers={bad={layer='a'}}\n");
    let file = File::read(Kind::Export, text).unwrap();
    let t = file.tree();
    let export = file.export().unwrap();
    assert!(export.unread.is_empty());
    let parts = &export.only().unwrap().components;
    let run = parts[0].draws(t, DrawKind::Run).value().unwrap().next().unwrap();
    assert_eq!(run.range.value(), Some([16, 3]));
    assert_eq!(run.range.value(), parts[0].runs[0].range);
    assert_eq!(run.name.value().as_deref(), Some("p"));
    assert_eq!(run.material.value().as_deref(), Some("m"));
    let layers: Vec<_> = parts[0].draws(t, DrawKind::Layer).value().unwrap().collect();
    assert_eq!(layers[0].name, Field::Absent);
    for i in [1, 3, 4, 5] {
        assert!(matches!(layers[i].range, Field::Malformed(_)));
    }
    assert_eq!(layers[2].ordinal, 2);
    assert_eq!(layers[2].range.value(), Some([1024, 3]));
    assert_eq!(t.text(layers[2].source.id().unwrap()), "'alt'");
    assert_eq!(layers[6].range.value(), Some([0, u32::MAX]));
    assert!(matches!(parts[1].draws(t, DrawKind::Run), Field::Absent));
    let Field::Malformed(id) = parts[1].draws(t, DrawKind::Layer) else { panic!() };
    assert_eq!(t.key(id), "layers");
}

#[test]
fn a_state_batch_preserves_order_spelling_and_unrelated_positions() {
    use crate::StateEdit::*;
    let text = "[chosen]\r\nHat=0 # keep\r\nsize=0.25\r\n[at]\r\nhat=1\r\nSize=2\r\nother=3\r\n[shape]\r\nx=1\r\n";
    let f = File::read(Kind::State, text).unwrap();
    let values = [Switch("hat", 2), Slider("SIZE", 1.0)];
    let kept = text.replace("Hat=0", "Hat=2").replace("size=0.25", "size=1.0");
    assert_eq!(f.edit_state(&values).unwrap(), kept);
    let out = f.edit_state(&[values[0], values[1], Position("Hat", Some(0)), Position("size", None)]).unwrap();
    assert_eq!(out, kept.replace("hat=1", "hat=0").replace("Size=2\r\n", ""));
    let out = f.edit_state(&[values[0], values[1], ClearPositions]).unwrap();
    assert_eq!(out, kept.replace("[at]\r\nhat=1\r\nSize=2\r\nother=3\r\n", ""));
    assert_eq!(f.edit_state(&[]).unwrap(), text);
}

#[test]
fn new_and_existing_state_keys_share_one_edit_in_each_spelling() {
    use crate::StateEdit::*;
    for text in ["chosen={X=1}\nat={x=2,y=3}\n", "chosen.X=1\nat.x=2\nat.y=3\n", "[chosen]\nX=1\n[at]\nx=2\ny=3\n", ""] {
        let file = File::read(Kind::State, text).unwrap();
        let out = file.edit_state(&[Switch("x", 5), Slider("y", 1.25), Switch("a.b", -1),
            Position("x", None), Position("z", Some(4)), Position("y", None)]).unwrap();
        let back = File::read(Kind::State, &out).unwrap().state().unwrap();
        assert_eq!(back.chosen, [("x".into(), 5.0), ("y".into(), 1.25), ("a.b".into(), -1.0)].into());
        assert_eq!(back.at, [("z".into(), 4)].into());
    }
}

#[test]
fn invalid_state_requests_refuse_the_whole_batch_at_the_offending_operation() {
    use crate::StateEdit::*;
    let file = File::read(Kind::State, "[chosen]\nCap=0\ncap=1\n[at]\nfuture='keep'\n").unwrap();
    for change in [Switch("cap", 2), Slider("b", f64::NAN), Slider("A", 0.5), ClearPositions, Position("future", None)] {
        let failure = file.edit_state(&[Switch("a", 1), change]).unwrap_err();
        assert_eq!(failure.operation, Some(1));
    }
    for changes in [[Position("p", None), ClearPositions], [ClearPositions, Position("p", Some(0))],
                    [Position("p", None), Position("P", Some(3))]] {
        assert_eq!(file.edit_state(&changes).unwrap_err().operation, Some(1));
    }
    for text in ["[at]\na=1\nA=2\n", "[AT]\nx=1\n", "[at]\nx=1\n[At]\ny=1\n", "at=1\n"] {
        let file = File::read(Kind::State, text).unwrap();
        assert_eq!(file.edit_state(&[Switch("x", 1), ClearPositions]).unwrap_err().operation, Some(1));
    }
    let file = File::read(Kind::State, "[Chosen]\na=1\n").unwrap();
    assert_eq!(file.edit_state(&[Switch("a", 0)]).unwrap_err().operation, Some(0));
    let file = File::read(Kind::State, "[chosen]\nF='bad'\nf=1\n").unwrap();
    let id = file.tree().path(file.tree().root(), &["chosen", "f"]).unwrap();
    assert_eq!(file.choose("F", 1.0, None), Err(Error::Field(id)));
    let profile = File::read(Kind::Profile, "").unwrap();
    assert_eq!(profile.edit_state(&[]).unwrap_err().reason, Error::WrongKind);
}

#[test]
fn written_streams_round_trip_quoted_paths_and_source_overrides() {
    let mut text = export("[mesh.m.source.alt]\nindex       = ");
    let file = "dir\\a\"b.buf";
    crate::write_stream(&mut text, file, "R32_UINT", 0);
    assert!(text.ends_with(r#"index       = { file = "dir\\a\"b.buf", format = "R32_UINT", stride = 0 }"#));
    let record = File::read(Kind::Export, &text).unwrap();
    let export = record.export().unwrap();
    let stream = crate::streams(record.tree(), export.only().unwrap().sources[0]).next().unwrap();
    assert_eq!(stream.file.value().as_deref(), Some(file));
    assert_eq!(stream.format.value().as_deref(), Some("R32_UINT"));
    assert_eq!(stream.stride.value(), Some(0));
}

#[test]
fn inserted_positions_use_plain_rows_while_choose_keeps_the_neighbour_alignment() {
    use crate::StateEdit::*;
    let text = "[chosen]\nx=1\n[at]\nlong_name = 0\n";
    let file = File::read(Kind::State, text).unwrap();
    let changed = file.edit_state(&[Position("a.b", Some(4)), Position("x", Some(3))]).unwrap();
    assert_eq!(changed, format!("{text}'a.b' = 4\nx = 3\n"));
    assert_eq!(file.choose("x", 1.0, Some(3)).unwrap(), format!("{text}x         = 3\n"));
    let file = File::read(Kind::State, "").unwrap();
    assert_eq!(file.edit_state(&[Position("a.b", Some(4))]).unwrap(), "[at]\n'a.b' = 4\n");
}

#[test]
fn clearing_positions_keeps_standalone_comments() {
    use crate::StateEdit::ClearPositions;
    let src = "[at]\r\n# one\r\nx=1\r\n\r\n# keep for shape\r\n[shape]\r\nother=2\r\n";
    let out = File::read(Kind::State, src).unwrap().edit_state(&[ClearPositions]).unwrap();
    assert_eq!(out, "# one\r\n\r\n# keep for shape\r\n[shape]\r\nother=2\r\n");
}

#[test]
fn a_malformed_vertex_count_is_still_a_declaration() {
    let text = export("[mesh.a]\nvertices=1\n[mesh.b]\nvertices=-1\n");
    let file = File::read(Kind::Export, &text).unwrap();
    let export = file.export().unwrap();
    assert_eq!(export.only().unwrap().vertices, Some(1));
    assert_eq!(export.meshes.iter().filter(|m| m.vertex_count(file.tree()).id().is_some()).count(), 2);
}

#[test]
fn removing_inline_positions_keeps_comments_beside_surviving_keys() {
    use crate::StateEdit::Position;
    for text in ["at={x=1,\n# keep\n z=3}\n", "at={\n x=1, y=2,\n# keep\n z=3\n}\n",
                 "at={z=3, x=1,\n# keep\n y=2}\n"] {
        let file = File::read(Kind::State, text).unwrap();
        let out = file.edit_state(&[Position("x", None), Position("y", None)]).unwrap();
        assert!(out.contains("# keep\n"), "{out}");
        assert_eq!(File::read(Kind::State, &out).unwrap().state().unwrap().at, [("z".into(), 3)].into());
    }
}

#[test]
fn option_identities_require_tables_and_keep_valid_siblings() {
    let source = &export("[option]\nbad=1\n[option.hat]\nvalues=[1,2]\n[option.Hat.values]\na=0x10\nb=1_000\n");
    let file = File::read(Kind::Export, source).unwrap();
    let mut options = crate::options(file.tree());
    let (key, hat) = options.next().unwrap();
    assert_eq!(key, "hat");
    assert!(hat.values.is_empty());
    let (key, other) = options.next().unwrap();
    assert_eq!(key, "Hat");
    assert_eq!(other.values, [("a".to_owned(), 16), ("b".to_owned(), 1000)]);
    assert!(options.next().is_none());
    let source = export("option=[{variable='x'}]");
    let file = File::read(Kind::Export, &source).unwrap();
    assert_eq!(crate::options(file.tree()).count(), 0);
}

#[test]
fn a_comma_on_a_later_line_belongs_to_the_removed_item() {
    use crate::StateEdit::Position;
    for gap in ["\n , ", "\n# note\n , ", " # attached\n, ", ",\n "] {
        let src = format!("at={{x=1,\n y=2{gap}z=3}}\n");
        let file = File::read(Kind::State, &src).unwrap();
        for remove in ["y", "z"] {
            let out = file.edit_state(&[Position(remove, None), Position("w", Some(6))]).unwrap();
            assert_eq!(out.contains("# note"), gap.contains("# note"));
            let at = File::read(Kind::State, &out).unwrap().state().unwrap().at;
            assert_eq!(at.len(), 3);
            assert!(!at.contains_key(remove));
            assert_eq!(at["w"], 6);
        }
    }
}

#[test]
fn shared_fields_leave_optional_export_data_and_order_to_the_writer() {
    let mut source = export("[mesh.a.component.0]\nreplaces = { ");
    crate::write_range_fields(&mut source, [7, 9]);
    source.push_str(", buffer = 2 }\nruns = [0, { ");
    crate::write_run_fields(&mut source, "a\"\\b", [0, 3]);
    source.push_str(", cut = true }, {at=false}, {}]");
    assert!(source.ends_with("replaces = { first = 7, count = 9, buffer = 2 }\nruns = [0, { piece = \"a\\\"\\\\b\", at = [0, 3], cut = true }, {at=false}, {}]"));
    let file = File::read(Kind::Export, &source).unwrap();
    let t = file.tree();
    let export = file.export().unwrap();
    let part = &export.only().unwrap().components[0];
    assert_eq!(part.replaces, Some([7, 9]));
    assert_eq!(part.runs.len(), 3);
    let mut draws = part.projected_runs(t).value().unwrap();
    assert!(part.projected_runs(t).value().unwrap().eq(part.draws(t, crate::DrawKind::Run).value().unwrap()));
    assert_eq!(draws.next().unwrap().table, export.unread[0]);
    for (i, run) in part.runs.iter().enumerate() {
        let draw = draws.next().unwrap();
        assert_eq!(draw.ordinal, i + 1);
        assert_eq!(draw.range, run.range_field(t));
    }
    assert_eq!(part.runs[0].range, Some([0, 3]));
    assert_eq!(t.string(part.runs[0].piece.unwrap()).unwrap(), "a\"\\b");
    let crate::Field::Malformed(id) = part.runs[1].range_field(t) else { panic!() };
    assert_eq!(t.span(id).of(&source), "false");
    assert_eq!(part.runs[2].range_field(t), crate::Field::Absent);
}
