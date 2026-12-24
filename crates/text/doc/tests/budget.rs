// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::time::Instant;

use stave_doc::{Document, Id, Tree, Value};

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

impl Counting {
    fn count() {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
    }
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        Self::count();
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new: usize) -> *mut u8 {
        Self::count();
        System.realloc(ptr, layout, new)
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn counting<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let before = ALLOCATIONS.with(Cell::get);
    let out = f();
    (out, ALLOCATIONS.with(Cell::get) - before)
}

fn a_mesh(n: usize) -> String {
    let mut out = format!(
        "\n[[mesh]]\nname          = \"Mod/Body{n}\"\nvertices      = 53368\nvertex_groups = 323\n"
    );
    for c in 0..7 {
        out.push_str(&format!(
            "\n[mesh.component.{c}]\nreplaces      = {{ first = {}, count = {} }}\nvertex_groups = {{ first = {}, count = 22 }}\ndraw = [\n",
            c * 1000,
            900,
            c * 30
        ));
        for d in 0..4 {
            out.push_str(&format!(
                "  {{ at = [{}, {}], when = 'cape < 2 and break == 0 or cape < 2 and breakmode == 1' }},\n",
                d * 100,
                90
            ));
        }
        out.push_str("]\n");
        out.push_str(&format!(
            "\n[mesh.component.{c}.sheets]\nps-t0 = \"Textures/{c}_0.dds\"\nps-t1 = \"Textures/{c}_1.dds\"\n"
        ));
    }
    out
}

fn corpus(files: usize) -> Vec<String> {
    (0..files)
        .map(|f| {
            let mut out = String::from("format = 13\nid     = \"18d3a98a92eefcd4009a\"\nname   = \"a/Mod\"\nfolders = [\"\"]\n");
            for m in 0..3 {
                out.push_str(&a_mesh(f * 3 + m));
            }
            out
        })
        .collect()
}

fn parsing_a_file_allocates_once() {
    let text = a_mesh(0);
    let _ = Document::parse(&text);

    let (doc, allocations) = counting(|| Document::parse(&text));
    assert_eq!(doc.render(), text);
    assert_eq!(allocations, 1, "parsing allocated {allocations} times");
}

fn building_a_tree_allocates_twice() {
    let text = format!("{}
[option.hair]
choices = [0, 1]
0.show = [\"a\", \"b\"]
1 = {{ show = [\"c\"], wear.3 = {{ diffuse = \"x.dds\" }} }}
", a_mesh(0));
    let doc = Document::parse(&text);
    let _ = Tree::of(&doc);

    let (tree, allocations) = counting(|| Tree::of(&doc));
    assert!(tree.faults().is_empty());
    assert_eq!(tree.len(tree.root()), 2);
    assert_eq!(allocations, 2, "building a tree allocated {allocations} times");
}

fn reading_what_was_parsed_allocates_nothing() {
    let text = a_mesh(0);
    let doc = Document::parse(&text);

    let (found, allocations) = counting(|| {
        let mut runs = 0usize;
        let mut sheets = 0usize;
        for (node, header) in doc.headers() {
            let last = header.segments().last().unwrap_or("");
            if last == "sheets" {
                sheets += doc.under(node).count();
                continue;
            }
            if let Some(draw) = doc.get(node, "draw") {
                runs += Value::of(draw.value).array().map(|a| a.count()).unwrap_or(0);
            }
        }
        (runs, sheets)
    });
    assert_eq!(found, (28, 14));
    assert_eq!(allocations, 0, "reading allocated {allocations} times");
}

fn an_untouched_render_allocates_nothing() {
    let text = a_mesh(0);
    let doc = Document::parse(&text);
    let (out, allocations) = counting(|| doc.render().len());
    assert_eq!(out, text.len());
    assert_eq!(allocations, 0);
}

fn a_listing_reads_two_keys_and_allocates_nothing() {
    let files = corpus(20);
    let docs: Vec<Document> = files.iter().map(|t| Document::parse(t)).collect();

    let (names, allocations) = counting(|| {
        let mut names = 0usize;
        for doc in &docs {
            for (_, entry) in doc.preamble() {
                if entry.key == "name" || entry.key == "id" {
                    names += Value::of(entry.value).as_str().map(|s| s.len()).unwrap_or(0);
                }
            }
        }
        names
    });
    assert!(names > 0);
    assert_eq!(allocations, 0, "a listing allocated {allocations} times");
}

#[test]
fn a_read_stays_inside_its_allocation_budget() {
    parsing_a_file_allocates_once();
    building_a_tree_allocates_twice();
    reading_what_was_parsed_allocates_nothing();
    an_untouched_render_allocates_nothing();
    a_listing_reads_two_keys_and_allocates_nothing();
}

fn widest(tree: &Tree<'_>, id: Id) -> usize {
    let own = if tree.is_table(id) { tree.len(id) } else { 0 };
    tree.children(id).map(|c| widest(tree, c)).fold(own, usize::max)
}

#[test]
#[ignore = "needs OVERTONE_LIBRARY"]
fn what_a_real_library_costs_to_parse() {
    let Ok(root) = std::env::var("OVERTONE_LIBRARY") else {
        return;
    };
    let mut files: Vec<String> = Vec::new();
    let mut stack = vec![std::path::PathBuf::from(root)];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let path = e.path();
            if e.file_type().map(|k| k.is_dir()).unwrap_or(false) {
                stack.push(path);
            } else if path.to_string_lossy().ends_with(".mod.toml") {
                if let Ok(text) = std::fs::read_to_string(&path) {
                    files.push(text);
                }
            }
        }
    }
    let bytes: usize = files.iter().map(|t| t.len()).sum();
    let mb = bytes as f64 / 1_048_576.0;

    let at = Instant::now();
    let mut nodes = 0usize;
    for text in &files {
        nodes += Document::parse(text).len();
    }
    let took = at.elapsed();

    let (_, allocations) = counting(|| {
        for text in &files {
            std::hint::black_box(Document::parse(text).len());
        }
    });
    let docs: Vec<Document> = files.iter().map(|t| Document::parse(t)).collect();
    let at = Instant::now();
    for doc in &docs {
        std::hint::black_box(Tree::of(doc).faults().len());
    }
    let built = at.elapsed();
    let narrow: Vec<&Document> = docs.iter().filter(|doc| {
        let tree = Tree::of(doc);
        widest(&tree, tree.root()) <= 32
    }).collect();
    let (_, tree_allocations) = counting(|| {
        for doc in &narrow {
            std::hint::black_box(Tree::of(doc).faults().len());
        }
    });

    println!(
        "  {} files, {bytes} bytes, {nodes} nodes: {took:.2?}, {:.0} MB/s, {allocations} allocations; trees {built:.2?}, {tree_allocations} allocations over {} narrow",
        files.len(),
        mb / took.as_secs_f64(),
        narrow.len()
    );
    assert!(files.len() > 100, "only {} files", files.len());
    assert_eq!(allocations, files.len(), "one allocation a file, and no more");
    assert_eq!(tree_allocations, 2 * narrow.len(), "two allocations a tree of tables of 32 keys or fewer, and no more");
}
