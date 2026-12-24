// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::Edits;
use crate::spell::toml_key;
use crate::{Document, Made, Span, Tree};

pub(super) struct Opened {
    at: Option<u32>,
    header: String,
    lines: String,
}

impl Edits<'_, '_> {
    pub(super) fn open(&mut self, at: Option<u32>, header: String, key: &str, value: &str) {
        let source = format!("x = {value}");
        let doc = Document::parse(&source);
        let tree = Tree::of(&doc);
        let table = tree.get(tree.root(), "x").filter(|&t| tree.made(t) == Made::Inline && tree.is_table(t));
        let (header, lines) = match table {
            Some(t) => {
                let mut lines = String::new();
                tree.entries(t).for_each(|(k, held)| crate::out::entry(&mut lines, &tree, &toml_key(k), held));
                (format!("{header}.{}", toml_key(key)), lines.replace('\n', self.nl))
            }
            None => (header, format!("{} = {value}{}", toml_key(key), self.nl)),
        };
        match self.opened.iter_mut().find(|o| o.at == at && o.header == header) {
            Some(o) => o.lines.push_str(&lines),
            None => self.opened.push(Opened { at, header, lines }),
        }
    }

    pub(super) fn place_opened(&mut self) {
        let nl = self.nl;
        let mut tail = String::new();
        for o in std::mem::take(&mut self.opened) {
            match o.at {
                Some(at) => self.splices.push((Span { from: at, to: at }, format!("[{}]{nl}{}{nl}", o.header, o.lines))),
                None => tail.push_str(&format!("{nl}[{}]{nl}{}", o.header, o.lines)),
            }
        }
        if !tail.is_empty() {
            let bare = self.doc.source().trim().is_empty();
            self.append(if bare { tail.trim_start() } else { &tail });
        }
    }
}
