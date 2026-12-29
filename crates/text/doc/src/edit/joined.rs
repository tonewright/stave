// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use super::{inline, up, Conflict, Edits, Rank, Splice};
use crate::{Id, Made, Parsed, Span, Tree};

impl Edits<'_, '_> {
    /// The file with every change in it. `None` where two changes do not go together: one inside what another takes away,
    /// one name given twice, or one that could not be made. `None` too where what is written does not read.
    pub fn apply(self) -> Option<String> {
        self.try_apply().ok()
    }

    /// Apply all edits, reporting the cause when a change cannot be made or the result does not read.
    pub fn try_apply(self) -> Result<String, Conflict> {
        let (out, written) = self.assemble()?;
        if !written.is_empty() {
            checked(&out, &written)?;
        }
        Ok(out)
    }

    /// Check the output and pass its parsed views to a file reader. Either check can refuse the batch.
    pub fn try_apply_with<T, E: From<Conflict>>(self, read: impl FnOnce(Parsed<'_>) -> Result<T, E>) -> Result<(String, T), E> {
        let (out, written) = self.assemble()?;
        let result = read(checked(&out, &written)?)?;
        Ok((out, result))
    }

    fn assemble(mut self) -> Result<(String, Vec<Span>), Conflict> {
        if let Some(why) = self.failure {
            return Err(why);
        }
        if self.meet() {
            return Err(Conflict::Overlap);
        }
        if self.collide() {
            return Err(Conflict::NameTaken);
        }
        if !self.pending.is_empty() {
            let mentions = Tree::mentions_of(self.doc, self.pending.iter().copied());
            for id in std::mem::take(&mut self.pending) {
                for &span in &mentions[&id] {
                    self.splice(span, Rank::Line, self.renamed[&id].clone());
                }
            }
        }
        self.place();
        if let Some(why) = self.failure {
            return Err(why);
        }
        self.place_inline();
        joined(self.doc.source(), self.splices).ok_or(Conflict::Overlap)
    }

    fn meet(&self) -> bool {
        let inside = |id: Id, of: &BTreeSet<Id>| up(self.tree, id).any(|at| of.contains(&at));
        let below = |id: Id, of: &BTreeSet<Id>| up(self.tree, id).skip(1).any(|at| of.contains(&at));
        self.replaced.iter().chain(self.renamed.keys()).any(|&id| inside(id, &self.removed) || below(id, &self.replaced))
            || self.filled.iter().any(|&id| inside(id, &self.removed) || inside(id, &self.replaced))
            || self.removed.iter().any(|&id| below(id, &self.replaced))
            || self.renamed.keys().any(|id| self.replaced.contains(id) && self.tree.made(*id) != Made::Inline)
    }

    fn collide(&self) -> bool {
        let taken: BTreeSet<(Id, &str)> = self.taken.iter().map(|(table, name)| (*table, name.as_str())).collect();
        let tables: BTreeSet<Id> = taken.iter().map(|(table, _)| *table).collect();
        let stays = |id: &Id| !self.removed.contains(id) && !self.renamed.contains_key(id);
        taken.len() < self.taken.len()
            || self.new.iter().any(|(table, name)| taken.contains(&(*table, name.as_str())))
            || tables.iter().any(|&table| self.tree.children(table).filter(stays).any(|held| taken.contains(&(table, self.tree.key(held)))))
    }

    fn place_inline(&mut self) {
        let mut cuts = std::mem::take(&mut self.cuts);
        cuts.sort_unstable();
        cuts.dedup();
        let containers: BTreeSet<Id> = cuts.iter().map(|(container, _)| *container).chain(self.added.iter().map(|(container, _)| *container)).collect();
        let mut out = Vec::new();
        for container in containers.into_iter().filter(|&id| !up(self.tree, id).any(|at| self.removed.contains(&at) || self.replaced.contains(&at))) {
            let gone: Vec<u32> = cuts.iter().filter(|(of, _)| *of == container).map(|(_, anchor)| *anchor).collect();
            let added: Vec<&str> = self.added.iter().filter(|(of, _)| *of == container).map(|(_, entry)| entry.as_str()).collect();
            inline::changed((self.doc.source(), self.nl), self.tree, container, (&gone, &added), &mut out);
        }
        out.into_iter().for_each(|(span, text)| self.splice(span, Rank::Line, text));
    }
}

fn checked<'a>(source: &'a str, written: &[Span]) -> Result<Parsed<'a>, Conflict> {
    let parsed = Parsed::read(source);
    let new = |span: Span| {
        let next = written.partition_point(|w| w.to <= span.from);
        written.get(next).is_some_and(|w| w.from < span.to.max(span.from + 1))
    };
    if parsed.tree.faults().iter().any(|fault| new(fault.span)) {
        return Err(Conflict::InvalidOutput);
    }
    Ok(parsed)
}

fn joined(src: &str, mut splices: Vec<Splice>) -> Option<(String, Vec<Span>)> {
    let mark = if src.starts_with('\u{feff}') { '\u{feff}'.len_utf8() as u32 } else { 0 };
    let mut inserted: Vec<u32> = splices.iter().filter(|s| s.span.is_empty()).map(|s| s.span.from).collect();
    inserted.sort_unstable();
    for s in &mut splices {
        let above = inserted.get(inserted.partition_point(|at| *at <= s.above));
        if above.is_none_or(|at| *at > s.span.from) {
            s.span.from = s.above;
        }
        s.span = Span { from: s.span.from.max(mark), to: s.span.to.max(mark) };
    }
    splices.sort_by_key(|s| (s.span.from, !s.span.is_empty(), s.rank, std::cmp::Reverse(s.span.to)));
    let mut kept: Vec<(Span, String)> = Vec::with_capacity(splices.len());
    let mut last: Option<usize> = None;
    for Splice { span, text, .. } in splices {
        if let Some((outer, over)) = last.map(|at| &mut kept[at]) {
            let inside = span.from > outer.from || (span.from == outer.from && !span.is_empty());
            if inside && span.from < outer.to {
                if span.is_empty() || !over.is_empty() || (span.to > outer.to && !text.is_empty()) {
                    return None;
                }
                outer.to = outer.to.max(span.to);
                continue;
            }
        }
        if !span.is_empty() {
            last = Some(kept.len());
        }
        kept.push((span, text));
    }
    let mut out = String::with_capacity(src.len() + kept.iter().map(|(_, text)| text.len()).sum::<usize>());
    let (mut written, mut at) = (Vec::new(), 0usize);
    for (span, text) in &kept {
        out.push_str(&src[at..span.from as usize]);
        let own = text.trim_start_matches(['\r', '\n']).len();
        if own > 0 {
            written.push(Span::new(out.len() + text.len() - own, out.len() + text.len()));
        }
        out.push_str(text);
        at = span.to as usize;
    }
    out.push_str(&src[at..]);
    Some((out, written))
}
