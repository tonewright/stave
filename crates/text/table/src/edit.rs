// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Document, Edits, Tree};

use crate::{Spell, Table};

/// A new file of a table kept by hand: `head`'s comment lines, then its version.
pub fn opening<T: Table>(head: &str) -> String {
    Spell::new(&T::DECLARED, T::VERSION_KEY, head, None, 0).finish()
}

/// `text`, a table kept by hand, changed in place by the edits `change` makes over its tree,
/// so a person's comments and order stand; a change of anything states the table's version. `None` where the
/// edits do not go together, as [`Edits::apply`] says.
pub fn edited<T: Table>(text: &str, change: impl FnOnce(&Tree<'_>, &mut Edits<'_, '_>)) -> Option<String> {
    let doc = Document::parse(text);
    let tree = Tree::of(&doc);
    let mut edits = Edits::new(&doc, &tree);
    change(&tree, &mut edits);
    if !edits.is_empty() {
        edits.set_in_order(T::VERSION_KEY, &T::DECLARED.versions.version().to_string(), &[]);
    }
    edits.apply()
}
