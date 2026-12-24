// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use file_version::{Standing, Versions};

use crate::{head, Document, Tree};

/// What the `key` at the head of `text` says to a reader taking `versions`: the one reading of
/// a version a file in the dialect states, a value that is no whole number garbled.
pub fn stated_version(versions: &Versions, text: &str, key: &str) -> Standing {
    let head = Document::parse(&text[..head(text)]);
    stated_version_in(versions, &Tree::of(&head), key)
}

/// The same judgement of the root's `key` in a tree already read.
pub fn stated_version_in(versions: &Versions, tree: &Tree<'_>, key: &str) -> Standing {
    match tree.get(tree.root(), key) {
        Some(said) => tree.integer(said).and_then(|n| u32::try_from(n).ok()).map_or(Standing::Garbled, |v| versions.judge(Some(v))),
        None => versions.judge(None),
    }
}

#[cfg(test)]
mod tests {
    use file_version::{Standing, Versions};

    use super::{stated_version, stated_version_in};
    use crate::{Document, Tree};

    #[test]
    fn a_files_head_key_is_judged_by_its_versions() {
        let file = Versions::new(3, 2);
        let head = |text: &str| stated_version(&file, &format!("# f\n{text}\n[row]\nversion = 9\n"), "version");
        assert_eq!(head("version = 0x2"), Standing::Stepped(2));
        assert_eq!(head(""), Standing::Unstated);
        for garbled in ["version = \"3\"", "version = 3.0", "version = -1"] {
            assert_eq!(head(garbled), Standing::Garbled, "{garbled}");
        }
        let doc = Document::parse("format = 4\nversion = 2\n");
        assert_eq!(stated_version_in(&file, &Tree::of(&doc), "format"), Standing::Newer(4));
    }
}
