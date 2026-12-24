// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Shape, Tree};

pub(crate) fn of(tree: &Tree<'_>) -> blake3_digest::Sum {
    let mut out = Vec::with_capacity(tree.source().len());
    one(tree, tree.root(), &mut out);
    blake3_digest::of(&out)
}

fn sized(out: &mut Vec<u8>, tag: u8, bytes: &[u8]) {
    out.push(tag);
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
}

fn one(tree: &Tree<'_>, id: Id, out: &mut Vec<u8>) {
    match tree.shape(id) {
        Shape::Table => {
            let mut keys: Vec<(&str, Id)> = tree.entries(id).collect();
            keys.sort_by(|a, b| a.0.cmp(b.0));
            out.push(b'{');
            for (key, child) in keys {
                sized(out, b'k', key.as_bytes());
                one(tree, child, out);
            }
            out.push(b'}');
        }
        Shape::Array => {
            out.push(b'[');
            for child in tree.children(id) {
                one(tree, child, out);
            }
            out.push(b']');
        }
        Shape::String => sized(out, b's', tree.string(id).unwrap_or_default().as_bytes()),
        Shape::Integer => {
            out.push(b'i');
            out.extend_from_slice(&tree.integer(id).unwrap_or_default().to_le_bytes());
        }
        Shape::Float => {
            let x = tree.float(id).unwrap_or(f64::NAN);
            out.push(b'f');
            out.extend_from_slice(&if x.is_nan() { f64::NAN } else { x }.to_bits().to_le_bytes());
        }
        Shape::Boolean => out.extend_from_slice(if tree.boolean(id) == Some(true) { b"t" } else { b"n" }),
        Shape::Other => sized(out, b'o', tree.text(id).as_bytes()),
    }
}
