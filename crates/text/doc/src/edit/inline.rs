// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{Id, Span, Tree};

pub(super) fn changed((src, nl): (&str, &str), tree: &Tree<'_>, container: Id, (cut, added): (&[u32], &[&str]), out: &mut Vec<(Span, String)>) {
    let span = tree.span(container);
    let items = items(src, span);
    let gone: Vec<bool> = items.iter().map(|s| cut.iter().any(|a| s.from <= *a && *a < s.to)).collect();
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
        let lines: Option<Vec<Span>> = (first..i).map(|n| own_line(src, span, items[n])).collect();
        match (lines, i < items.len()) {
            (Some(lines), _) => out.extend(lines.into_iter().map(|l| (l, String::new()))),
            (None, true) => out.push((Span { from: items[first].from, to: items[i].from }, String::new())),
            (None, false) => {
                let (stays, end) = (items[first - 1].to, items[i - 1].to);
                let cut = match commented(src, Span { from: stays, to: items[first].from }) {
                    true => Span { from: items[first].from, to: past_comma(src, span, end) },
                    false => Span { from: stays, to: end },
                };
                out.push((cut, String::new()));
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

fn emptied((src, nl): (&str, &str), span: Span, items: &[Span], added: &[&str], out: &mut Vec<(Span, String)>) {
    for item in items {
        out.push((own_line(src, span, *item).unwrap_or(Span { from: item.from, to: past_comma(src, span, item.to) }), String::new()));
    }
    if !added.is_empty() {
        let (at, lead) = before_close(src, span);
        let lines: String = added.iter().map(|entry| format!("  {entry},{nl}")).collect();
        out.push((Span::new(at, at), format!("{}{lines}", if lead { nl } else { "" })));
    }
}

fn past_comma(src: &str, span: Span, at: u32) -> u32 {
    let rest = &src[at as usize..span.to as usize];
    span.to - rest.trim_start().strip_prefix(',').map_or(rest, |rest| rest.trim_start_matches(' ')).len() as u32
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
    let start = src[..item.from as usize].rfind('\n').map(|p| p + 1)?;
    let end = item.to as usize + src[item.to as usize..].find('\n')?;
    if start <= container.from as usize || end >= container.to as usize || !src[start..item.from as usize].trim().is_empty() {
        return None;
    }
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
            b'"' | b'\'' => {
                let mut i = at + 1;
                while i < end && b[i] != c {
                    i += if c == b'"' && b[i] == b'\\' { 2 } else { 1 };
                }
                (i + 1).min(end)
            }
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
