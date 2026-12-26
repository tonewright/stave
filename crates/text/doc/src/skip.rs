// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a run of bytes nothing reads ends, looked for a word at a time: most of a file is the inside of its strings.

const ONES: u64 = 0x0101_0101_0101_0101;
const HIGH: u64 = 0x8080_8080_8080_8080;

#[inline]
pub(crate) fn count<const N: usize>(b: &[u8], marks: &[u8; N]) -> usize {
    const LOW: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    let zero = |x: u64| !(((x & LOW) + LOW) | x | LOW) >> 7;
    let (words, rest) = b.as_chunks::<8>();
    let mut n = 0usize;
    for word in words {
        let w = u64::from_le_bytes(*word);
        let hits = marks.iter().map(|c| zero(w ^ (ONES * u64::from(*c)))).sum::<u64>();
        n += (hits.wrapping_mul(ONES) >> 56) as usize;
    }
    n + rest.iter().filter(|c| marks.contains(c)).count()
}

/// The first of `marks` in `b` from `at`, or `b`'s end.
#[inline]
pub(crate) fn to<const N: usize>(b: &[u8], at: usize, marks: [u8; N]) -> usize {
    let mut at = at.min(b.len());
    while let Some((word, _)) = b[at..].split_first_chunk::<8>() {
        let word = u64::from_le_bytes(*word);
        // A borrow marks bytes above a hit, never below one, so the lowest mark is right.
        let hits = marks.iter().fold(0, |hits, mark| {
            let x = word ^ (ONES * u64::from(*mark));
            hits | (x.wrapping_sub(ONES) & !x)
        }) & HIGH;
        if hits != 0 {
            return at + (hits.trailing_zeros() / 8) as usize;
        }
        at += 8;
    }
    while at < b.len() && !marks.contains(&b[at]) {
        at += 1;
    }
    at
}

/// Past the literal string opening at `at`: its closing quote, else the end of its line.
pub(crate) fn literal(b: &[u8], at: usize) -> usize {
    closed(b, to(b, at + 1, [b'\'', b'\n']), b'\'')
}

/// Past the basic string opening at `at`: its closing quote, else the end of its line.
pub(crate) fn basic(b: &[u8], at: usize) -> usize {
    let mut i = to(b, at + 1, [b'"', b'\\', b'\n']);
    while b.get(i) == Some(&b'\\') {
        i = to(b, i + 2, [b'"', b'\\', b'\n']);
    }
    closed(b, i, b'"')
}

fn closed(b: &[u8], at: usize, quote: u8) -> usize {
    at + usize::from(b.get(at) == Some(&quote))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_counts_include_adjacent_breaks_and_an_incomplete_last_word() {
        let bytes = b"\n\nabc\r\n\n\n123456\n\n\n\n\n\n\n\n\nend";
        for end in 0..=bytes.len() {
            let input = &bytes[..end];
            assert_eq!(count(input, b"\n"), input.iter().filter(|&&b| b == b'\n').count());
        }
    }

    #[test]
    fn the_first_mark_is_found_at_any_place_beside_any_byte() {
        for before in 0..20 {
            for beside in 0..=255u8 {
                for text in [vec![beside; before], [vec![beside; before], vec![b'"', beside, b'"', b'\n']].concat()] {
                    let first = text.iter().position(|c| [b'"', b'\\', b'\n'].contains(c)).unwrap_or(text.len());
                    assert_eq!(to(&text, 0, [b'"', b'\\', b'\n']), first, "{before} {beside}");
                }
            }
        }
    }

    #[test]
    fn a_string_ends_past_its_quote_or_with_its_line_and_an_escape_never_ends_it() {
        for (text, end) in [("\"a\" b", 3), (r#""a\"b\\" c"#, 8), ("\"open\nb\"", 5), ("\"a\\", 3), ("\"", 1)] {
            assert_eq!(basic(text.as_bytes(), 0), end, "{text}");
        }
        for (text, end) in [("'a\\' b", 4), ("'open\nb'", 5), ("'", 1)] {
            assert_eq!(literal(text.as_bytes(), 0), end, "{text}");
        }
    }
}
