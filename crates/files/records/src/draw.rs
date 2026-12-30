// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;

use stave_doc::{Id, Tree};

use crate::{pair, Component, Mesh};

/// A declaration in the original tree. Both present variants retain the node for key and value spans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field<T> {
    Absent,
    Malformed(Id),
    Value(Id, T),
}

impl<T> Field<T> {
    fn read(id: Option<Id>, decode: impl FnOnce(Id) -> Option<T>) -> Self {
        match id {
            None => Self::Absent,
            Some(id) => decode(id).map_or(Self::Malformed(id), |value| Self::Value(id, value)),
        }
    }

    /// The original node, including a malformed value. Absent fields have no node.
    pub fn id(&self) -> Option<Id> {
        match self {
            Self::Absent => None,
            Self::Malformed(id) | Self::Value(id, _) => Some(*id),
        }
    }

    /// Take the decoded value. Returns none for absent or malformed fields.
    pub fn value(self) -> Option<T> {
        match self {
            Self::Value(_, value) => Some(value),
            _ => None,
        }
    }
}

fn string<'a>(tree: &Tree<'a>, id: Option<Id>) -> Field<Cow<'a, str>> {
    Field::read(id, |at| tree.string(at))
}

fn unsigned(tree: &Tree<'_>, id: Option<Id>) -> Field<u32> {
    Field::read(id, |at| u32::try_from(tree.integer(at)?).ok())
}

impl Mesh {
    /// The declared vertex count in the same tree. A non-integer or out-of-range value is malformed.
    pub fn vertex_count(&self, tree: &Tree<'_>) -> Field<u32> {
        unsigned(tree, tree.get(self.table, "vertices"))
    }
}

/// One stream in a mesh's buffers or a named source. An invalid override still has its own row.
#[derive(Debug)]
pub struct Stream<'t> {
    pub table: Id,
    pub key: &'t str,
    pub file: Field<Cow<'t, str>>,
    pub format: Field<Cow<'t, str>>,
    pub stride: Field<u32>,
}

/// Visit a buffers table or a named source in the original tree. Retain bad rows for diagnosis.
/// A non-table has no streams.
///
/// ```
/// use stave_records::{streams, File, Kind};
/// let source = Kind::Export.header() + "[mesh.a.buffers]\nindex={file='i',stride=0}";
/// let file = File::read(Kind::Export, &source).unwrap();
/// let export = file.export().unwrap();
/// let buffers = export.only().unwrap().buffers.unwrap();
/// let index = streams(file.tree(), buffers).next().unwrap();
/// assert_eq!(index.stride.value(), Some(0));
/// ```
pub fn streams<'t>(tree: &'t Tree<'_>, table: Id) -> impl Iterator<Item = Stream<'t>> + 't {
    let table = tree.is_table(table).then_some(table);
    table.into_iter().flat_map(move |id| tree.entries(id)).map(move |(key, table)| {
        Stream {
            table, key,
            file: string(tree, tree.get(table, "file")),
            format: string(tree, tree.get(table, "format")),
            stride: unsigned(tree, tree.get(table, "stride")),
        }
    })
}

/// Which list a component states. Runs name pieces and layers name layers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawKind {
    Run,
    Layer,
}

/// A draw in the original array, counting even malformed siblings. Its range addresses the mod's index stream.
#[derive(Debug, PartialEq, Eq)]
pub struct Draw<'a> {
    pub table: Id,
    pub ordinal: usize,
    pub name: Field<Cow<'a, str>>,
    pub source: Field<Cow<'a, str>>,
    pub material: Field<Cow<'a, str>>,
    pub range: Field<[u32; 2]>,
}

/// Read `at` on a run or layer from the original tree. A present value must be two unsigned integers.
pub fn draw_range(tree: &Tree<'_>, table: Id) -> Field<[u32; 2]> {
    Field::read(tree.get(table, "at"), |id| pair(tree, id))
}

impl crate::Run {
    /// Attach the original `at` site to this run's projected range without decoding either integer.
    /// Use the unchanged projection and its own tree. A present but invalid pair is malformed.
    pub fn range_field(&self, tree: &Tree<'_>) -> Field<[u32; 2]> {
        Field::read(tree.get(self.table, "at"), |_| self.range)
    }
}

impl Component {
    /// Visit every row in the same tree. A malformed container returns its node and no iterator.
    /// A non-table item keeps its ordinal and has no fields.
    ///
    /// ```
    /// use stave_records::{DrawKind, File, Kind};
    /// let source = Kind::Export.header() + "[mesh.a.component.0]\nlayers=[{layer='A',at=[0,3]}]";
    /// let file = File::read(Kind::Export, &source).unwrap();
    /// let export = file.export().unwrap();
    /// let part = &export.only().unwrap().components[0];
    /// let mut layers = part.draws(file.tree(), DrawKind::Layer).value().unwrap();
    /// assert_eq!(layers.next().unwrap().range.value(), Some([0, 3]));
    /// ```
    pub fn draws<'t, 'a>(&self, tree: &'t Tree<'a>, kind: DrawKind) -> Field<impl Iterator<Item = Draw<'a>> + 't> {
        self.rows(tree, kind, |table| draw_range(tree, table))
    }

    /// Visit the original run rows with the ranges from this unchanged projection. Non-table
    /// siblings keep their ordinals. Returns the same container errors as `Self::draws`.
    pub fn projected_runs<'t, 'a>(&'t self, tree: &'t Tree<'a>) -> Field<impl Iterator<Item = Draw<'a>> + 't> {
        let mut runs = self.runs.iter().peekable();
        self.rows(tree, DrawKind::Run, move |table| {
            match runs.next_if(|run| run.table == table) {
                Some(run) => run.range_field(tree),
                None => draw_range(tree, table),
            }
        })
    }

    fn rows<'t, 'a>(&self, tree: &'t Tree<'a>, kind: DrawKind, mut range: impl FnMut(Id) -> Field<[u32; 2]> + 't)
        -> Field<impl Iterator<Item = Draw<'a>> + 't>
    {
        let (key, name) = match kind {
            DrawKind::Run => ("runs", "piece"),
            DrawKind::Layer => ("layers", "layer"),
        };
        Field::read(tree.get(self.table, key), |list| {
            crate::array(tree, list).map(|list| tree.children(list).enumerate().map(move |(ordinal, table)| {
                Draw {
                    table, ordinal,
                    name: string(tree, tree.get(table, name)),
                    source: string(tree, tree.get(table, "source")),
                    material: string(tree, tree.get(table, "material")),
                    range: range(table),
                }
            }))
        })
    }
}

/// Append one inline stream value, escaping both strings. Accepts any stride including zero.
/// The caller supplies the path and the format and decides whether to emit the row.
///
/// ```
/// let mut row = String::from("index = ");
/// stave_records::write_stream(&mut row, "i.buf", "R16_UINT", 0);
/// assert_eq!(row, r#"index = { file = "i.buf", format = "R16_UINT", stride = 0 }"#);
/// ```
pub fn write_stream(out: &mut String, file: &str, format: &str, stride: u32) {
    use std::fmt::Write;
    out.push_str("{ file = ");
    stave_doc::quote_into(out, file);
    out.push_str(", format = ");
    stave_doc::quote_into(out, format);
    write!(out, ", stride = {stride} }}").unwrap();
}

/// Append the first two fields of a run, quoting its piece. The caller supplies braces and extras.
/// All ranges are spellable. This does not check buffer bounds.
///
/// ```
/// let mut row = String::from("{ ");
/// stave_records::write_run_fields(&mut row, "Hat", [1, 3]);
/// row.push_str(", cut = true }");
/// assert_eq!(row, r#"{ piece = "Hat", at = [1, 3], cut = true }"#);
/// ```
pub fn write_run_fields(out: &mut String, piece: &str, [first, count]: [u32; 2]) {
    use std::fmt::Write;
    out.push_str("piece = ");
    stave_doc::quote_into(out, piece);
    write!(out, ", at = [{first}, {count}]").unwrap();
}

/// Append `first` and `count` for a replacement or vertex group range. All ranges are spellable.
/// The caller supplies braces and decides whether to add fields such as `buffer`.
pub fn write_range_fields(out: &mut String, [first, count]: [u32; 2]) {
    use std::fmt::Write;
    write!(out, "first = {first}, count = {count}").unwrap();
}
