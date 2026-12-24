// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use file_version::Versions;

use crate::{read, spelled, written_seed, Build, Cells, Declared, Fault, Fields, Float, Inline, Layout, Spell, Spelled, Table, Text, TextureName, Written};

#[derive(Debug, Clone, PartialEq)]
struct Thing {
    key: String,
    name: String,
    count: u32,
    layout: Layout,
    texture: TextureName,
    build: Build,
    ratio: Float,
    points: Vec<(String, Vec<i64>)>,
    marks: BTreeMap<String, u32>,
}

#[derive(Debug, Default, PartialEq)]
struct Things(Vec<Thing>);

impl Table for Things {
    const DECLARED: Declared = Declared { file: "things.toml", versions: Versions::new(3, 3), game: true };

    fn read(text: &Text<'_>) -> Things {
        Things(text.rows(&["thing"], thing))
    }
}

impl Written for Things {
    const HEAD: &'static str = "SPDX-License-Identifier: GPL-3.0-or-later\n\nThings, generated.";

    fn spell(&self, spell: &mut Spell) {
        for t in &self.0 {
            spell.table(&["thing", &t.key]);
            spell.value("name", &t.name);
            spell.value("count", &t.count);
            spell.value("layout", &t.layout);
            spell.value("texture", &t.texture);
            spell.value("build", &t.build);
            spell.value("ratio", &t.ratio);
            spell.rows("points", t.points.iter().map(|(label, at)| Cells(vec![label, at])));
            spell.value("marks", &Inline(t.marks.iter().map(|(k, v)| (k.as_str(), v as &dyn Spelled)).collect()));
        }
    }
}

struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn word(&mut self) -> String {
        const LETTERS: &[char] = &['a', 'z', '0', '-', '_', ' ', '"', '\\', 'é', '头', '\n', '.'];
        (0..1 + self.next() % 8).map(|_| LETTERS[(self.next() % LETTERS.len() as u64) as usize]).collect()
    }
}

fn things(seed: u64, n: usize) -> Things {
    let mut s = Seeded(seed);
    let mut out: Vec<Thing> = (0..n)
        .map(|k| Thing {
            key: format!("{}{k}", s.word()),
            name: s.word(),
            count: s.next() as u32,
            layout: Layout::new((0..1 + s.next() % 5).map(|_| (s.next() % 4000) as u32).chain([1])).unwrap(),
            texture: TextureName::new(s.next() as u32),
            build: Build::new(s.next()),
            ratio: Float::new(f64::from_bits(s.next() >> 2) * if s.next() & 1 == 0 { 1.0 } else { -1.0 }),
            points: (0..s.next() % 3).map(|_| (s.word(), (0..3).map(|_| s.next() as i64 / 7).collect())).collect(),
            marks: (0..s.next() % 3).map(|_| (s.word(), s.next() as u32)).collect(),
        })
        .collect();
    out.sort_by(|a, b| a.key.cmp(&b.key));
    Things(out)
}

fn thing(key: &str, f: Fields<'_, '_>) -> Result<Thing, Fault> {
    let mut points = Vec::new();
    for row in f.node("points").ok_or_else(|| f.fault("no points"))?.items()? {
        let cells: Vec<_> = row.items()?.collect();
        let [label, at] = cells.as_slice() else { return Err(row.fault("not a point")) };
        points.push((label.read()?, at.read()?));
    }
    let mut marks = BTreeMap::new();
    for (mark, n) in f.node("marks").ok_or_else(|| f.fault("no marks"))?.fields()?.entries() {
        marks.insert(mark.to_string(), n.read()?);
    }
    Ok(Thing { key: key.to_string(), name: f.need("name")?, count: f.need("count")?, layout: f.need("layout")?, texture: f.need("texture")?, build: f.need("build")?, ratio: f.need("ratio")?, points, marks })
}

fn of(text: &str) -> crate::Read<Things> {
    read::<Things>(text, Some("g"))
}

#[test]
fn spelled_rows_read_back_as_themselves_and_read_rows_spell_back_as_their_bytes() {
    for seed in 1..40 {
        let rows = things(seed, (seed % 9) as usize);
        let text = spelled(&rows, Some("g"));
        let back = written_seed::<Things>(&text, Some("g"));
        assert_eq!(back, Ok(rows), "{seed}\n{text}");
    }
}

#[test]
fn a_faulty_row_is_left_out_alone_and_said_once_at_its_line() {
    let rows = things(7, 5);
    let text = spelled(&rows, Some("g"));
    let second = |from: &str, to: &str| text.replacen(from, to, 2).replacen(to, from, 1);
    let cases = [
        (second("count = ", "count = \"x\" #"), "count"),
        (second("ratio = ", "extra = 1\nratio = "), "extra"),
        (second("ratio = ", "count = 1\nratio = "), "count"),
        (second("ratio = ", "ratio = 1x #"), "ratio"),
        (second("ratio = ", "what\nratio = "), "what"),
    ];
    for (text, at) in cases {
        let back = of(&text);
        assert_eq!(back.value.0.len(), rows.0.len() - 1, "{at}");
        assert!(!back.value.0.iter().any(|t| t.key == rows.0[1].key), "{at}");
        let [fault] = back.faults.as_slice() else { panic!("{at}: {:?}", back.faults) };
        assert!(text.lines().nth(fault.line as usize - 1).unwrap().starts_with(at), "{fault}");
    }
}

#[test]
fn a_value_no_reader_takes_anywhere_is_a_fault() {
    let rows = things(3, 2);
    let text = spelled(&rows, Some("g"));
    for (add, said) in [("left = 1\n", "`left`"), ("thing.note = 1\n", "`thing.note`"), ("[aside.x]\nn = 1\n", "`aside`")] {
        let back = of(&text.replace("game = \"g\"\n", &format!("game = \"g\"\n{add}")));
        assert_eq!(back.value.0.len(), 2, "{add}");
        assert!(back.faults.iter().any(|f| f.what.contains(said)), "{add}: {:?}", back.faults);
    }
}

#[test]
fn a_part_of_another_readers_text_hands_each_row_back_with_what_it_read_or_the_faults_that_leave_it_out() {
    let rows = things(7, 3);
    let whole = spelled(&rows, Some("g"));
    let text = whole.replacen("version = 3\n", "version = \"mine\"\nstray = 1\n", 1).replacen("ratio = ", "extra = 1\nratio = ", 2).replacen("extra = 1\n", "", 1);
    let part = Text::part(&text);
    let read = part.root().node("thing").expect("the part holds its rows").each(thing);
    let keys: Vec<&str> = read.iter().map(|(key, _)| *key).collect();
    assert_eq!(keys, rows.0.iter().map(|t| t.key.as_str()).collect::<Vec<_>>());
    assert_eq!((read[0].1.as_ref().ok(), read[2].1.as_ref().ok()), (Some(&rows.0[0]), Some(&rows.0[2])));
    let faults = read[1].1.as_ref().expect_err("the row states a key nothing reads");
    assert!(faults.len() == 1 && text.lines().nth(faults[0].line as usize - 1) == Some("extra = 1"), "{faults:?}");
    assert!(part.finish(()).faults.is_empty(), "a part keeps no row's fault and judges no other key");
}

#[test]
fn a_table_of_another_game_or_an_unreadable_version_reads_no_row() {
    let text = spelled(&things(5, 3), Some("g"));
    for text in [text.replace("game = \"g\"", "game = \"h\""), text.replace("version = 3", "version = 2"), text.replace("version = 3\n", "")] {
        let back = of(&text);
        assert!(back.value.0.is_empty() && !back.faults.is_empty(), "{:?}", back.faults);
    }
}
