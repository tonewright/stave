// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::skip::{basic, literal};
use crate::{Id, Span, Tree};

pub(super) fn changed((src, nl): (&str, &str), tree: &Tree<'_>, container: Id, (cut, added): (&[u32], &[&str]), out: &mut Vec<(Span, String)>) {
    let span = tree.span(container);
    let items = items(src, span);
    let gone: Vec<bool> = items.iter().map(|s| {
        cut.get(cut.partition_point(|&at| at < s.from)).is_some_and(|&at| at < s.to)
    }).collect();
    let Some(last) = gone.iter().rposition(|gone| !gone) else {
        if commented(src, span) {
            return emptied((src, nl), span, &items, added, out);
        }
        let whole = match (added, tree.is_table(container)) {
            ([], true) => String::from("{}"),
            ([], false) => String::from("[]"),
            _ => format!("{{ {} }}", added.join(", ")),
        };
        return out.push((span, whole));
    };
    let mut i = 0;
    while i < items.len() {
        if !gone[i] {
            i += 1;
            continue;
        }
        let first = i;
        while i < items.len() && gone[i] {
            i += 1;
        }
        let next = items.get(i);
        let from = items[first].from;
        let end = items[i - 1].to;
        let to = next.map_or(end, |s| s.from);
        let keep_lines = own_line(src, span, items[first]).is_some() || commented(src, Span { from, to });
        if keep_lines {
            remove_items(src, span, &items[first..i], out);
        } else if next.is_some() {
            out.push((Span { from, to }, String::new()));
        } else {
            let previous = items[first - 1];
            if commented(src, Span { from: previous.to, to: from }) || !added.is_empty() && own_line(src, span, previous).is_some() {
                remove_items(src, span, &items[first..i], out);
            } else {
                out.push((Span { from: previous.to, to: end }, String::new()));
            }
        }
    }
    if !added.is_empty() {
        after((src, nl), span, items[last], added, out);
    }
}

/// Whether the brackets `span` holds hold a comment.
pub(super) fn commented(src: &str, span: Span) -> bool {
    span.of(src).lines().any(|line| crate::uncommented::comment(line).is_some())
}

/// Where a line goes before the bracket that closes `span`, and whether the line above it has yet to end.
pub(super) fn before_close(src: &str, span: Span) -> (usize, bool) {
    let close = (span.to as usize).saturating_sub(1);
    let line = src[..close].rfind('\n').map_or(0, |p| p + 1);
    match line > span.from as usize && src[line..close].trim().is_empty() {
        true => (line, false),
        false => (close, true),
    }
}

fn remove_items(src: &str, span: Span, items: &[Span], out: &mut Vec<(Span, String)>) {
    for item in items {
        let line = own_line(src, span, *item);
        let mut cut = line.unwrap_or(*item);
        if let Some(comma) = separator(src, span, item.to).filter(|&at| at >= cut.to) {
            let gap = Span { from: cut.to, to: comma };
            if line.is_none() && gap.of(src).trim().is_empty() {
                let rest = &src[comma as usize + 1..span.to as usize];
                cut.to = span.to - rest.trim_start_matches(' ').len() as u32;
            } else {
                out.push((Span { from: comma, to: comma + 1 }, String::new()));
            }
        }
        out.push((cut, String::new()));
    }
}

fn separator(src: &str, span: Span, at: u32) -> Option<u32> {
    let mut rest = &src[at as usize..span.to as usize];
    loop {
        rest = rest.trim_start();
        if !rest.starts_with('#') {
            return rest.starts_with(',').then_some(span.to - rest.len() as u32);
        }
        rest = rest.split_once('\n')?.1;
    }
}

fn emptied((src, nl): (&str, &str), span: Span, items: &[Span], added: &[&str], out: &mut Vec<(Span, String)>) {
    remove_items(src, span, items, out);
    if !added.is_empty() {
        let (at, lead) = before_close(src, span);
        let lines: String = added.iter().map(|entry| format!("  {entry},{nl}")).collect();
        out.push((Span::new(at, at), format!("{}{lines}", if lead { nl } else { "" })));
    }
}

fn after((src, nl): (&str, &str), container: Span, item: Span, added: &[&str], out: &mut Vec<(Span, String)>) {
    let at = Span { from: item.to, to: item.to };
    let Some(line) = own_line(src, container, item) else {
        return out.push((at, added.iter().map(|entry| format!(", {entry}")).collect()));
    };
    let comma = src[item.to as usize..line.to as usize].trim_start().starts_with(',');
    if !comma {
        out.push((at, String::from(",")));
    }
    let indent = &src[line.from as usize..item.from as usize];
    let mut lines: String = added.iter().map(|entry| format!("{indent}{entry},{nl}")).collect();
    if !comma {
        lines.truncate(lines.len() - nl.len() - 1);
        lines.push_str(nl);
    }
    out.push((Span { from: line.to, to: line.to }, lines));
}

fn own_line(src: &str, container: Span, item: Span) -> Option<Span> {
    let before = &src[container.from as usize..item.from as usize];
    let prefix = before.trim_end_matches(|c: char| c != '\n' && c.is_whitespace());
    if !prefix.ends_with('\n') {
        return None;
    }
    let start = container.from as usize + prefix.len();
    let end = item.to as usize + src[item.to as usize..container.to as usize].find('\n')?;
    let rest = src[item.to as usize..end].trim();
    let rest = rest.strip_prefix(',').unwrap_or(rest).trim();
    (rest.is_empty() || rest.starts_with('#')).then(|| Span::new(start, end + 1))
}

fn items(src: &str, span: Span) -> Vec<Span> {
    let b = src.as_bytes();
    let (mut at, end) = (span.from as usize + 1, (span.to as usize).saturating_sub(1));
    let mut out = Vec::new();
    let (mut depth, mut start, mut to) = (0usize, None::<usize>, 0usize);
    while at < end {
        let c = b[at];
        match c {
            b'#' => {
                while at < end && b[at] != b'\n' {
                    at += 1;
                }
                continue;
            }
            b',' if depth == 0 => {
                out.extend(start.take().map(|s| Span::new(s, to)));
                at += 1;
                continue;
            }
            _ if c.is_ascii_whitespace() => {
                at += 1;
                continue;
            }
            _ => {}
        }
        start.get_or_insert(at);
        at = match c {
            b'"' => basic(&b[..end], at),
            b'\'' => literal(&b[..end], at),
            b'[' | b'{' => {
                depth += 1;
                at + 1
            }
            b']' | b'}' => {
                depth = depth.saturating_sub(1);
                at + 1
            }
            _ => at + 1,
        };
        to = at;
    }
    out.extend(start.map(|s| Span::new(s, to)));
    out
}
