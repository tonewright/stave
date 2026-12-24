// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

const DAY: usize = "1979-05-27".len();

pub(super) fn end(b: &[u8], start: usize, token: usize, limit: usize) -> usize {
    let clock = |at: usize| at + 3 <= limit && b[at].is_ascii_digit() && b[at + 1].is_ascii_digit() && b[at + 2] == b':';
    if token - start != DAY || !day(&b[start..token]) || token >= limit || b[token] != b' ' || !clock(token + 1) {
        return token;
    }
    let rest = b[token + 1..limit].iter().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b':' | b'.' | b'+' | b'-'));
    token + 1 + rest.count()
}

pub(super) fn valid(text: &str) -> bool {
    let b = text.as_bytes();
    match b.split_at_checked(DAY) {
        Some((date, rest)) if day(date) => match rest {
            [] => true,
            [b'T' | b't' | b' ', time @ ..] => clock(time).is_some_and(offset),
            _ => false,
        },
        _ => clock(b).is_some_and(<[u8]>::is_empty),
    }
}

fn day(b: &[u8]) -> bool {
    let [y @ .., b'-', m1, m2, b'-', d1, d2] = b else { return false };
    let (Some(year), Some(month), Some(day)) = (number(y), number(&[*m1, *m2]), number(&[*d1, *d2])) else { return false };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    y.len() == 4 && (1..=days).contains(&day)
}

fn clock(b: &[u8]) -> Option<&[u8]> {
    let rest = pair(b, 23)?;
    let rest = pair(rest.strip_prefix(b":")?, 59)?;
    let Some(rest) = rest.strip_prefix(b":") else { return Some(rest) };
    let rest = pair(rest, 60)?;
    let Some(fraction) = rest.strip_prefix(b".") else { return Some(rest) };
    let digits = fraction.iter().take_while(|c| c.is_ascii_digit()).count();
    (digits > 0).then(|| &fraction[digits..])
}

fn offset(b: &[u8]) -> bool {
    match b {
        [] | [b'Z' | b'z'] => true,
        [b'+' | b'-', rest @ ..] => pair(rest, 23).and_then(|rest| pair(rest.strip_prefix(b":")?, 59)).is_some_and(<[u8]>::is_empty),
        _ => false,
    }
}

fn pair(b: &[u8], most: u32) -> Option<&[u8]> {
    let (digits, rest) = b.split_at_checked(2)?;
    number(digits).filter(|n| *n <= most).map(|_| rest)
}

fn number(b: &[u8]) -> Option<u32> {
    b.iter().try_fold(0u32, |n, c| c.is_ascii_digit().then(|| n * 10 + u32::from(c - b'0')))
}
