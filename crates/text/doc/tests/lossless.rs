// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! P1: what comes out is what went in.
//!
//! The property the whole crate rests on. A reader that is merely *nearly*
//! lossless is worse than none, because the byte it drops is one somebody
//! typed and the file it rewrites is the only copy.
//!
//! Fuzzed rather than sampled: a sample is written by whoever holds the
//! mistaken model, and agrees with it.

use stave_doc::{Document, Kind};

/// Every structural byte of the dialect, and three characters that are not one
/// byte — a real library holds `テクスチャ.ini` and folder names in Korean.
const ALPHABET: &[&str] = &[
    "[", "]", "[[", "]]", "{", "}", "'", "\"", "#", ";", "=", ".", ",", "\n", "\r\n", " ", "\t",
    "\\", "a", "Z", "0", "13", "mesh", "component", "when", "テ", "é", "—",
];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

fn nonsense(rng: &mut Rng) -> String {
    let len = (rng.next() % 60) as usize;
    let mut out = String::new();
    for _ in 0..len {
        out.push_str(ALPHABET[(rng.next() as usize) % ALPHABET.len()]);
    }
    out
}

fn tiles(doc: &Document<'_>) -> bool {
    let mut at = 0u32;
    for (_, node) in doc.nodes() {
        if node.span.from != at {
            return false;
        }
        at = node.span.to;
    }
    at as usize == doc.source().len()
}

#[test]
fn nonsense_survives_a_round_trip_unchanged() {
    let mut rng = Rng(0x0DDB1A5E5BADF00D);
    for _ in 0..20_000 {
        let src = nonsense(&mut rng);
        let doc = Document::parse(&src);
        assert!(tiles(&doc), "the nodes do not tile {src:?}");
        assert_eq!(doc.render(), src, "round trip changed {src:?}");
    }
}

#[test]
fn the_shapes_a_real_file_is_made_of_survive_it_too() {
    for src in [
        "",
        "\n\n\n",
        "\r\n\r\n",
        "format = 13",
        "format = 13\n",
        "[[mesh]]\nname = \"Body\"\n",
        "[mesh.component.0.sheets.when.'\\cx\\key == 1']\nps-t3 = \"a/b.dds\"\n",
        "draw = [\n  { at = [0, 10], when = 'a == 1' },\n]\n",
        "draw = [\n  # why\n  { at = [0, 10] },\n]\n",
        "# a note\n; another\n",
        "  indented = 1\n",
        "trailing = 1   \n",
        "comment = 1 # and a note\n",
        "[open\nnext = 1\n",
        "a = 'unterminated\nb = 1\n",
        "a = ]]]]\nb = 1\n",
        "[[mesh]\nb = 1\n",
        "ps-t0 = \"大世界大招/Textures/3_0.dds\"\n",
        "= 1\n",
        "key =\n",
        "[]\n",
        "[[]]\n",
    ] {
        let doc = Document::parse(src);
        assert!(tiles(&doc), "the nodes do not tile {src:?}");
        assert_eq!(doc.render(), src, "round trip changed {src:?}");
    }
}

#[test]
fn a_file_of_one_very_long_line_is_still_one_node() {
    let src = format!("draw = [{}]\n", "0, ".repeat(50_000));
    let doc = Document::parse(&src);
    assert_eq!(doc.len(), 1);
    assert_eq!(doc.kind(0), Some(Kind::Entry));
    assert_eq!(doc.render(), src);
}

#[test]
fn an_array_left_open_ends_with_the_file_rather_than_hanging() {
    let src = "draw = [\n  { at = [0, 1] },\n";
    let doc = Document::parse(src);
    assert_eq!(doc.render(), src);
    assert!(tiles(&doc));
}

#[test]
#[ignore = "needs OVERTONE_LIBRARY"]
fn every_file_in_a_real_library_renders_its_own_bytes() {
    let Ok(root) = std::env::var("OVERTONE_LIBRARY") else {
        return;
    };
    let mut seen = 0usize;
    let mut bytes = 0usize;
    let mut stack = vec![std::path::PathBuf::from(root)];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let path = e.path();
            if e.file_type().map(|k| k.is_dir()).unwrap_or(false) {
                stack.push(path);
                continue;
            }
            let kept = ["overtone.mod.toml", "export.toml", "import.toml", "observed.toml", "state.toml", "overtone.profile.toml"];
            let ours = path.file_name().is_some_and(|n| kept.iter().any(|k| n == *k));
            if !ours {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let doc = Document::parse(&text);
            assert!(tiles(&doc), "the nodes do not tile {}", path.display());
            assert_eq!(doc.render(), text, "round trip changed {}", path.display());
            seen += 1;
            bytes += text.len();
        }
    }
    println!("  {seen} files, {bytes} bytes, every one of them byte-identical");
    assert!(seen > 100, "only {seen} files were found; is the path right?");
}
