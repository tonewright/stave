// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{Id, Tree};

/// A sink for a file's text, a header or an entry at a time.
pub trait Out {
    /// A table's header, `[name]`, or `[[name]]` where `doubled`.
    fn head(&mut self, name: &str, doubled: bool);
    /// One `key = value` entry; `key` may carry the padding that lines entries up.
    fn line(&mut self, key: &str, value: &str);
    /// One entry whose value is an array, one item to a line.
    fn list(&mut self, key: &str, items: &[String]);
}

impl Out for String {
    fn head(&mut self, name: &str, doubled: bool) {
        self.push_str(if doubled { "\n[[" } else { "\n[" });
        self.push_str(name);
        self.push_str(if doubled { "]]\n" } else { "]\n" });
    }

    fn line(&mut self, key: &str, value: &str) {
        self.push_str(key);
        self.push_str(" = ");
        self.push_str(value);
        self.push('\n');
    }

    fn list(&mut self, key: &str, items: &[String]) {
        self.push_str(key);
        self.push_str(" = [\n");
        for item in items {
            self.push_str("  ");
            self.push_str(item);
            self.push_str(",\n");
        }
        self.push_str("]\n");
    }
}

/// The table `table` of `tree` written under `[name]`, or `[[name]]` where `doubled`: a line for each key it holds,
/// its value as the file spells it on one line, and a key the file dots (`inputs.ps-t0 = …`) dotted again.
pub fn table(out: &mut impl Out, tree: &Tree<'_>, table: Id, name: &str, doubled: bool) {
    out.head(name, doubled);
    for (key, at) in tree.entries(table) {
        entry(out, tree, &crate::toml_key(key), at);
    }
}

/// One entry of a table, `key` as spelled and its value at `at`, written as [`table`] writes each.
pub fn entry(out: &mut impl Out, tree: &Tree<'_>, key: &str, at: Id) {
    match tree.made(at) {
        crate::Made::Dotted => tree.entries(at).for_each(|(sub, held)| entry(out, tree, &format!("{key}.{}", crate::toml_key(sub)), held)),
        _ => out.line(key, &tree.spelled(at)),
    }
}

/// A file's text on one line, as a message quotes it: `[name] key = value, key = [item, item]`.
#[derive(Default)]
pub struct Line {
    said: String,
    headed: bool,
}

impl Line {
    /// The line written.
    pub fn said(self) -> String {
        self.said
    }

    fn entry(&mut self, entry: &str) {
        if !self.said.is_empty() {
            self.said.push_str(if self.headed { " " } else { ", " });
        }
        self.said.push_str(entry);
        self.headed = false;
    }
}

impl Out for Line {
    fn head(&mut self, name: &str, doubled: bool) {
        let (open, close) = if doubled { ("[[", "]]") } else { ("[", "]") };
        self.entry(&format!("{open}{name}{close}"));
        self.headed = true;
    }

    fn line(&mut self, key: &str, value: &str) {
        self.entry(&format!("{} = {value}", key.trim_end()));
    }

    fn list(&mut self, key: &str, items: &[String]) {
        self.entry(&format!("{} = [{}]", key.trim_end(), items.join(", ")));
    }
}

#[cfg(test)]
mod tests {
    use super::{Line, Out};

    #[test]
    fn a_line_says_each_header_then_its_entries_apart_by_commas() {
        let mut line = Line::default();
        line.head("look.Beach", false);
        line.line("key    ", "\"F5\"");
        line.list("steps", &[String::from("{ hat = 1 }"), String::from("{ hat = 0 }")]);
        line.head("rule", true);
        line.line("when", "'hat is 1'");
        assert_eq!(line.said(), "[look.Beach] key = \"F5\", steps = [{ hat = 1 }, { hat = 0 }], [[rule]] when = 'hat is 1'");
    }
}
