// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Fault, FaultKind, Kind, Made, Parsed};

use crate::Error;

pub(crate) fn check_legacy(parsed: &Parsed<'_>) -> Result<(), Error> {
    let tree = parsed.tree();
    let doc = parsed.document();
    if !tree.faults().is_empty() {
        let mut faults = tree.faults().iter().peekable();
        let mut wildcard = false;
        for (at, node) in doc.nodes() {
            if node.kind == Kind::Header {
                wildcard = doc.header(at).is_some_and(|h| !h.double && h.name == "*");
            }
            // An unclosed collection under a rejected header can swallow the following section.
            if wildcard && node.unclosed {
                return Err(Error::Syntax(Fault { span: node.span, kind: FaultKind::BadValue }));
            }
            while let Some(&&fault) = faults.peek().filter(|f| f.span.from < node.span.to) {
                let allowed = match (fault.kind, node.kind) {
                    (FaultKind::Stray, Kind::Trivia) => {
                        let line = doc.text(at).trim_start_matches('\u{feff}').trim_start();
                        line.starts_with(';') || wildcard && !line.starts_with('[')
                    }
                    (FaultKind::BadKey, Kind::Header) => wildcard,
                    _ => false,
                };
                if !allowed {
                    return Err(Error::Syntax(fault));
                }
                faults.next();
            }
        }
        if let Some(&fault) = faults.next() {
            return Err(Error::Syntax(fault));
        }
    }
    let mut seen = [false; 3];
    for (name, id) in tree.entries(tree.root()) {
        let Some(slot) = ["chosen", "at", "shape"].iter().position(|k| name.eq_ignore_ascii_case(k)) else { continue };
        if seen[slot] || !tree.is_table(id) || tree.made(id) != Made::Header {
            return Err(Error::Field(id));
        }
        seen[slot] = true;
        if let Some(dotted) = tree.children(id).find(|&at| tree.made(at) != Made::Inline) {
            return Err(Error::Field(dotted));
        }
    }
    Ok(())
}
