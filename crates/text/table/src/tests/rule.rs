// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::sync::Arc;

use file_version::Versions;

use crate::{edited, opening, read, refers, Cache, Declared, Fault, Float, Judged, Numbered, Revision, Source, Spell, Spelled, Table, Text};

#[derive(Debug, Default, PartialEq)]
struct Ns(Vec<u32>);

impl Table for Ns {
    const DIGESTED: bool = true;
    const DECLARED: Declared = Declared { file: "t.toml", versions: Versions::new(2, 2), game: true };

    fn read(text: &Text<'_>) -> Ns {
        Ns(text.rows(&["row"], |_, f| f.need::<u32>("n")))
    }
}

#[derive(Debug, Default, PartialEq)]
struct Kept(Vec<u32>);

impl Table for Kept {
    const DECLARED: Declared = Declared { file: "k.toml", versions: Versions::new(2, 1).unstated_as(1), game: false };

    fn read(text: &Text<'_>) -> Kept {
        Kept(text.rows(&["row"], |_, f| f.need::<u32>("n")))
    }
}

fn faulted(text: &str) -> Vec<String> {
    read::<Ns>(text, Some("g")).faults.into_iter().map(|f| f.what).collect()
}

#[test]
fn a_table_states_its_version_and_its_game_or_faults() {
    assert!(faulted("version = 2\ngame = \"g\"\n").is_empty());
    assert_eq!(faulted("game = \"g\"\n"), ["states no version; this build reads version 2"]);
    assert_eq!(faulted("version = 1\ngame = \"g\"\n"), ["states version 1, older than this build reads; this build reads version 2"]);
    assert_eq!(faulted("version = 3\ngame = \"g\"\n[row.a]\nn = 1\n"), ["states version 3, which a newer build wrote; this build reads version 2"]);
    assert_eq!(faulted("version = \"2\"\ngame = \"g\"\n"), ["states a version that is no number; this build reads version 2"]);
    assert_eq!(faulted("version = 2\ngame = \"h\"\n"), ["is a table of h, not of g"]);
    assert_eq!(faulted("version = 2\ngame = \"h\"\n[row.a]\nn = 1\n"), ["is a table of h, not of g"]);
    assert_eq!(faulted("version = 2\n"), ["states no `game`"]);
    assert!(read::<Ns>("version = 2\ngame = \"h\"\n", None).faults.is_empty());
}

#[test]
fn a_table_kept_by_hand_reads_a_text_stating_no_version_as_its_unstated_one_and_is_refused_whole_for_a_fault() {
    assert_eq!(read::<Kept>("[row.a]\nn = 1\n", None).whole(), Ok(Kept(vec![1])));
    assert_eq!(read::<Kept>("version = 2\n[row.a]\nn = 1\n[row.b]\nm = 1\n", None).whole(), Err("k.toml: line 4: states no `n`".into()));
    assert_eq!(read::<Kept>("version = 3\n", None).whole(), Err("k.toml: line 1: states version 3, which a newer build wrote; this build reads version 1 to 2".into()));
    assert_eq!(read::<Kept>("version = 0\n[row.a]\nn = 1\n", None).whole(), Err("k.toml: line 1: states version 0, older than this build reads; this build reads version 1 to 2".into()));
}

#[test]
fn a_table_reads_as_its_values_by_key_and_one_holding_a_value_of_another_type_is_a_fault() {
    let text = Text::open("version = 2\ngame = \"g\"\nby = { b = 2, a = 1 }\nbad = { a = 1, b = \"x\" }\n", &Ns::DECLARED, Some("g"));
    let root = text.root();
    assert_eq!(root.get::<BTreeMap<String, u32>>("by"), Ok(Some(BTreeMap::from([("a".into(), 1), ("b".into(), 2)]))));
    assert_eq!(root.get::<BTreeMap<String, u32>>("bad"), Err(Fault::at(4, "`bad` is not a table of values by key")));
}

#[derive(Debug, Default, PartialEq)]
struct Formatted(Option<String>);

impl Table for Formatted {
    const DECLARED: Declared = Declared { file: "f.toml", versions: Versions::new(1, 1), game: false };
    const VERSION_KEY: &'static str = "format";

    fn read(text: &Text<'_>) -> Formatted {
        Formatted(text.root().get("version").unwrap_or_default())
    }
}

#[test]
fn a_table_states_its_version_under_its_own_key_and_its_rows_may_hold_version() {
    assert_eq!(read::<Formatted>("format = 1\nversion = \"2.0\"\n", None).whole(), Ok(Formatted(Some("2.0".into()))));
    assert!(read::<Formatted>("version = \"2.0\"\n", None).whole().is_err());
    assert_eq!(opening::<Formatted>("F."), "# F.\n\nformat = 1\n");
    let edited = edited::<Formatted>("version = \"2.0\"\n", |tree, edits| edits.remove(tree.get(tree.root(), "version").unwrap())).unwrap();
    assert_eq!(edited, "format = 1\n");
}

#[test]
fn a_table_kept_by_hand_is_changed_in_place_and_states_its_version_once_anything_changes() {
    assert_eq!(opening::<Kept>("Mine."), "# Mine.\n\nversion = 2\n");
    let text = "# mine\n[row.a]\nn = 1  # one\n";
    assert_eq!(edited::<Kept>(text, |_, _| {}).as_deref(), Some(text));
    let mut row = Spell::block();
    row.table(&["row", "b"]);
    row.value("n", &2u32);
    let changed = edited::<Kept>(text, |_, edits| edits.append_lines(&row.finish())).unwrap();
    assert!(changed.starts_with("version = 2\n# mine\n[row.a]\nn = 1  # one\n"), "{changed}");
    assert_eq!(read::<Kept>(&changed, None).whole(), Ok(Kept(vec![1, 2])));
}

#[test]
fn an_f32_is_spelled_as_the_shortest_number_that_reads_back_as_it() {
    let mut spell = Spell::block();
    spell.value("r", &0.02f32);
    spell.value("one", &1.0f32);
    assert_eq!(spell.finish(), "r = 0.02\none = 1.0\n");
    for bits in (0..=u32::MAX).step_by(65_521).chain([0x8000_0000, 0x0000_0001, 0x7f80_0000, 0xff80_0000, 0x7fc0_0001]) {
        let x = f32::from_bits(bits);
        let (mut own, mut widened) = (String::new(), String::new());
        x.spell(&mut own);
        Float::new(x.to_string().parse().unwrap_or(f64::NAN)).spell(&mut widened);
        assert_eq!(own, widened, "{bits:x}");
    }
}

#[test]
fn values_by_number_are_an_inline_table_under_a_letter_and_each_number() {
    let spelled = |rows: &[(u32, u32)]| {
        let mut out = String::new();
        Numbered('r', rows.iter().copied()).spell(&mut out);
        out
    };
    assert_eq!((spelled(&[(0, 7), (12, 9)]), spelled(&[])), (String::from("{ r0 = 7, r12 = 9 }"), String::from("{}")));
    assert_eq!([crate::numbered('r', "r12"), crate::numbered('b', "r12")], [Some(12), None]);
}

#[test]
fn an_aligned_value_pads_its_spelled_key_to_the_width_and_a_longer_key_not_at_all() {
    let mut spell = Spell::block();
    spell.aligned("at", 6, &1u32);
    spell.aligned("a b", 6, &2u32);
    spell.aligned("theirs", 6, &3u32);
    spell.aligned("longer_key", 6, &4u32);
    assert_eq!(spell.finish(), "at     = 1\n\"a b\"  = 2\ntheirs = 3\nlonger_key = 4\n");
}

#[test]
fn a_lenient_reader_takes_what_reads_and_passes_over_the_rest() {
    let text = Text::part("n = 1\nword = \"a\"\nrows = [{ n = 2 }, 3, { n = 4 }]\n");
    let root = text.root();
    assert_eq!((root.lenient::<u32>("n"), root.lenient::<u32>("word"), root.lenient::<u32>("none")), (Some(1), None, None));
    let rows: Vec<Option<u32>> = root.node("rows").unwrap().lenient_tables().iter().map(|row| row.lenient("n")).collect();
    assert_eq!(rows, [Some(2), Some(4)]);
    assert!(root.node("word").unwrap().lenient_tables().is_empty());
}

#[test]
fn a_u64_reads_from_zero_and_one_past_toml_s_largest_whole_number_is_spelled_as_it() {
    let text = Text::part("big = 9223372036854775807\nzero = 0\nbelow = -1\n");
    let root = text.root();
    assert_eq!((root.lenient::<u64>("big"), root.lenient::<u64>("zero"), root.lenient::<u64>("below")), (Some(i64::MAX as u64), Some(0), None));
    let mut spell = Spell::block();
    spell.value("n", &(i64::MAX as u64 + 1));
    assert_eq!(spell.finish(), "n = 9223372036854775807\n");
}

#[test]
fn a_value_passed_over_is_no_fault_and_one_left_unread_is() {
    let text = Text::open("version = 2\ngame = \"g\"\nnewer = { a = 1 }\nleft = 1\n", &Ns::DECLARED, Some("g"));
    text.root().node("newer").unwrap().pass();
    assert_eq!(text.finish(()).faults, [Fault::at(4, "states `left`, which nothing reads")]);
}

#[test]
fn a_section_that_faults_is_its_one_fault_and_one_that_reads_leaves_its_unread_keys_said() {
    let text = Text::open("version = 2\ngame = \"g\"\nc = 3\n[a]\nn = \"x\"\nm = 1\n[b]\nn = 1\nm = 1\nl = 1\n", &Ns::DECLARED, Some("g"));
    let root = text.root();
    let both = |f: crate::Fields<'_, '_>| Ok((f.need::<u32>("n")?, f.need::<u32>("m")?));
    assert_eq!(text.kept(root.section("a", both).transpose().unwrap()), None);
    assert_eq!(root.section("b", both), Ok(Some((1, 1))));
    assert_eq!(root.section("c", both).unwrap_err(), Fault::at(3, "`c` is not a table"));
    assert_eq!(text.finish(()).faults, [Fault::at(5, "`a.n` is not a whole number of at most 4294967295"), Fault::at(10, "states `b.l`, which nothing reads")]);
}

#[test]
fn a_fault_passes_a_staged_table_over_and_keeps_a_seed_or_a_written_one_read_and_said() {
    let text = "version = 2\ngame = \"g\"\n[row.a]\nn = 1\n[row.b]\nn = \"x\"\n[row.c]\nm = 1\n";
    let said = "t.toml: line 6: `row.b.n` is not a whole number of at most 4294967295; line 7: states no `n`";
    for source in [Source::Seed, Source::Written] {
        assert_eq!(read::<Ns>(text, Some("g")).judged(source), Judged::Use { value: Ns(vec![1]), said: Some(said.into()) });
    }
    assert_eq!(read::<Ns>(text, Some("g")).judged(Source::Staged), Judged::PassedOver(said.into()));
    let newer = |source| read::<Ns>("version = 3\ngame = \"g\"\n[row.a]\nn = 1\n", Some("g")).judged(source);
    assert!(matches!(newer(Source::Written), Judged::Newer(said) if said.ends_with("left as it is")));
    assert!(matches!(newer(Source::Staged), Judged::Newer(said) if said.ends_with("passed over for the seeds")));
}

#[test]
fn a_tables_digest_moves_with_what_it_states_and_never_with_how() {
    let digest = |text: &str| Text::open(text, &Ns::DECLARED, Some("g")).digest();
    let one = digest("version = 2\ngame = \"g\"\n[row.a]\nn = 1\nm = [1, 2]\n");
    assert_eq!(digest("# a comment\ngame = 'g'\nversion = 0x2\n\n[row.a]\nm = [ 1,2 ]  # m\nn = 1\n"), one);
    assert_eq!(digest("version = 2\ngame = \"g\"\nrow.a.n = 1\nrow.a.m = [1, 2]\n"), one);
    assert_ne!(digest("version = 2\ngame = \"g\"\n[row.a]\nn = 1\nm = [2, 1]\n"), one);
    assert_ne!(digest("version = 2\ngame = \"g\"\n[row.a]\nn = \"1\"\nm = [1, 2]\n"), one);
}

#[test]
fn cached_judgements_follow_the_requested_source_in_either_order() {
    let game = Some("g");
    for text in ["version=2\ngame='g'\nextra=1\n[row.a]\nn=7\n", "version=3\ngame='g'\n"] {
        let cache = Cache::<Ns>::new();
        let get = |source| cache.get(game, text, Revision::of(text), source);
        for source in [Source::Written, Source::Staged, Source::Written, Source::Staged, Source::Seed] {
            let fresh = crate::Held::<Ns>::read(game, text, source);
            let actual = if source == Source::Seed { cache.seed(game, text) } else { get(source) };
            assert_eq!(actual.judged(), fresh.judged());
            assert_eq!(actual.table(), fresh.table());
            assert_eq!(actual.digest(), fresh.digest());
            assert!(actual.digest().is_some());
        }
    }
}

#[test]
fn a_cache_parses_once_a_revision_and_lets_a_new_revision_replace_the_old() {
    let cache: Cache<Ns> = Cache::new();
    let text = |n: u32| format!("version = 2\ngame = \"g\"\n[row.a]\nn = {n}\n");
    let get = |game: &str, n: u32, revision: u64| cache.get(Some(game), &text(n), Revision::Number(revision), Source::Seed);
    let any = cache.get(None, &text(1), Revision::Number(1), Source::Seed);
    assert_eq!(any.table(), &Ns(vec![1]));
    assert_eq!(get("", 1, 1).table(), &Ns(vec![]));
    let first = get("g", 1, 1);
    assert!(Arc::ptr_eq(&first, &get("g", 9, 1)));
    assert_eq!(get("h", 2, 1).table(), &Ns(vec![]));
    assert_eq!(get("g", 3, 2).table(), &Ns(vec![3]));
    assert_eq!(get("g", 4, 1).table(), &Ns(vec![4]));
    assert_eq!(first.table(), &Ns(vec![1]));
    let seed: &'static str = "version = 2\ngame = \"g\"\n[row.a]\nn = 5\n";
    assert!(Arc::ptr_eq(&cache.seed(Some("g"), seed), &cache.seed(Some("g"), seed)));
}

#[test]
fn a_key_a_table_refers_to_that_the_other_does_not_hold_is_a_fault_at_its_line() {
    let faults = refers([("aalto", 3), ("nobody", 9)], |key| key == "aalto", "object of objects.toml");
    assert_eq!(faults, [Fault::at(9, "names `nobody`, which is no object of objects.toml")]);
}
