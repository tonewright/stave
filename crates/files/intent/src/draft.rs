// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;
use std::collections::BTreeSet;

use stave_doc::{Conflict, Document, Edits, Id, Shape, Tree};

use crate::{is_option_key, Intent};

/// A draft that cannot be expanded without guessing or replacing a second spelling.
#[derive(Debug, PartialEq, Eq)]
pub enum DraftError {
    Syntax,
    Version,
    Choice(Id),
    Collision(Id),
    Edit(Conflict),
}

impl From<Conflict> for DraftError {
    fn from(why: Conflict) -> Self {
        Self::Edit(why)
    }
}

impl<'a> Intent<'a> {
    /// Expand ordered choice records and single `show` or `still` strings for format 98. Rejects
    /// conflicting names, mixed lists, damaged text and other versions. Check the result as an ordinary description.
    ///
    /// ```
    /// use stave_intent::Intent;
    /// let draft = Intent::read("format = 98\n[option.Hair]\nchoices = [{name='Short'}, {name='Long',show='Coat'}]\n");
    /// let text = draft.expand().unwrap();
    /// let read = Intent::read(&text);
    /// assert_eq!(read.tree.texts(read.options[0].choices.unwrap()), ["Short", "Long"]);
    /// assert_eq!(read.tree.texts(read.options[0].content[0].show.unwrap()), ["Coat"]);
    /// ```
    pub fn expand(&self) -> Result<Cow<'a, str>, DraftError> {
        let t = &self.tree;
        if !t.faults().is_empty() {
            return Err(DraftError::Syntax);
        }
        if self.format.is_some_and(|id| t.integer(id) != Some(stave_schema::FORMAT.into())) {
            return Err(DraftError::Version);
        }
        let mut edits = Edits::new(&self.doc, t);
        for at in self.rules.iter().filter_map(|r| r.still) {
            single(t, at, &mut edits);
        }
        for opt in &self.options {
            for c in &opt.content {
                for id in [c.show, c.still].into_iter().flatten() {
                    single(t, id, &mut edits);
                }
            }
            let Some(list) = opt.choices else { continue };
            if !t.children(list).any(|at| t.is_table(at)) {
                continue;
            }
            if t.shape(list) != Shape::Array || t.made(list) != stave_doc::Made::Inline {
                return Err(DraftError::Choice(list));
            }
            let mut used = BTreeSet::new();
            for at in t.children(list) {
                let key = t.get(at, "name").ok_or(DraftError::Choice(at))?;
                let name = t.string(key).ok_or(DraftError::Choice(key))?;
                if !stave_condition::words::is_choice_name(&name) || is_option_key(&name) || name.chars().any(char::is_control) {
                    return Err(DraftError::Choice(key));
                }
                if !used.insert(name.clone()) || t.get(opt.table, &name).is_some() ||
                    opt.content.iter().any(|c| t.key(c.table) == name) {
                    return Err(DraftError::Collision(key));
                }
                if t.len(at) > 1 {
                    let body = content(t.text(at))?;
                    edits.set(opt.table, &[&name], &body);
                }
                edits.replace(at, t.text(key));
            }
        }
        if edits.is_empty() && edits.failure().is_none() {
            return Ok(Cow::Borrowed(t.source()));
        }
        Ok(Cow::Owned(edits.try_apply()?))
    }
}

fn single(tree: &Tree<'_>, at: Id, edits: &mut Edits<'_, '_>) {
    if tree.shape(at) == Shape::String {
        edits.replace(at, format!("[{}]", tree.text(at)));
    }
}

fn content(value: &str) -> Result<String, DraftError> {
    let source = format!("c={value}");
    let doc = Document::parse(&source);
    let t = Tree::of(&doc);
    let mut edits = Edits::new(&doc, &t);
    let at = t.get(t.root(), "c").ok_or(DraftError::Syntax)?;
    edits.remove(t.get(at, "name").ok_or(DraftError::Syntax)?);
    for id in ["show", "still"].iter().filter_map(|k| t.get(at, k)) {
        single(&t, id, &mut edits);
    }
    Ok(edits.try_apply()?[2..].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowering_keeps_order_comments_and_quoted_names_and_is_idempotent() {
        let draft = "format=98\r\n[option.x]\r\nchoices=[{name='Z',show='A'}, # here\r\n {still='B',name='A.B',wear.hat='Silk'}]\r\n";
        let expanded = Intent::read(draft).expand().unwrap();
        assert!(expanded.contains("choices=['Z', # here\r\n 'A.B']"));
        let it = Intent::read(&expanded);
        assert!(it.unread.is_empty());
        let choices = &it.options[0].content;
        assert_eq!(it.key(choices[1].table), "A.B");
        assert_eq!(it.tree.texts(choices[1].still.unwrap()), ["B"]);
        assert_eq!(it.string(choices[1].wear[0]).unwrap(), "Silk");
        assert!(matches!(it.expand(), Ok(Cow::Borrowed(_))));
        let rule = "[[rule]]\nwhen='x'\nstill='Smile'\n";
        assert_eq!(Intent::read(rule).expand().unwrap(), rule.replace("'Smile'", "['Smile']"));
        let plain = "[option.x]\non.show = 'Hat' # keep\n";
        assert_eq!(Intent::read(plain).expand().unwrap(), plain.replace("'Hat'", "['Hat']"));
    }

    #[test]
    fn lowering_never_replaces_content_or_infers_order() {
        for tail in ["[{name='A'},'B']", "[{name='A'},{name='A'}]", "[{name='A'}]\nA.show='Hat'", "[{name='kind'}]", "[{show='A'}]"] {
            assert!(Intent::read(&format!("[option.x]\nchoices={tail}")).expand().is_err());
        }
        assert!(Intent::read("[[option.x.choices]]\nname='A'\n").expand().is_err());
        assert_eq!(Intent::read("format=99").expand(), Err(DraftError::Version));
    }
}
