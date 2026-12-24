// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{Standing, Versions};

const STEPPED: Versions = Versions::new(4, 2);
const UNSTATED_ONE: Versions = Versions::new(4, 1).unstated_as(1);

#[test]
fn a_number_stands_by_where_it_falls_against_oldest_and_version() {
    assert_eq!(STEPPED.judge(Some(4)), Standing::Current);
    assert_eq!(STEPPED.judge(Some(3)), Standing::Stepped(3));
    assert_eq!(STEPPED.judge(Some(2)), Standing::Stepped(2));
    assert_eq!(STEPPED.judge(Some(1)), Standing::Behind(1));
    assert_eq!(STEPPED.judge(Some(5)), Standing::Newer(5));
    assert_eq!(STEPPED.judge(None), Standing::Unstated);
    let read_at = |said: Option<u32>| STEPPED.read_at(STEPPED.judge(said));
    assert_eq!([4, 3, 1, 5].map(|v| read_at(Some(v))), [Some(4), Some(3), None, None]);
    assert_eq!(read_at(None), None);
}

#[test]
fn a_file_stating_none_reads_as_its_unstated_version() {
    assert_eq!(UNSTATED_ONE.judge(None), Standing::Stepped(1));
    assert_eq!(Versions::new(4, 1).unstated_as(4).judge(None), Standing::Current);
    assert_eq!(UNSTATED_ONE.judge(Some(5)), Standing::Newer(5));
}

#[test]
#[should_panic(expected = "oldest version is above its own")]
fn a_reader_whose_oldest_is_above_its_own_is_refused() {
    let _ = Versions::new(std::hint::black_box(2), 3);
}

#[test]
#[should_panic(expected = "does not take")]
fn a_file_stating_none_reading_as_a_version_its_reader_does_not_take_is_refused() {
    let _ = Versions::new(4, 2).unstated_as(std::hint::black_box(1));
}

#[test]
fn a_readable_standing_is_the_version_it_reads_as_and_any_other_has_one_wording_naming_what_the_build_reads() {
    let read = |versions: Versions, standing| versions.read("format", standing);
    assert_eq!(read(STEPPED, Standing::Current), Ok(4));
    assert_eq!(read(STEPPED, Standing::Stepped(2)), Ok(2));
    assert_eq!(read(STEPPED, Standing::Newer(5)).unwrap_err().standing(), Standing::Newer(5));
    assert_eq!(read(STEPPED, Standing::Behind(1)).unwrap_err().to_string(), "states format 1, older than this build reads; this build reads format 2 to 4");
    assert_eq!(read(STEPPED, Standing::Newer(5)).unwrap_err().to_string(), "states format 5, which a newer build wrote; this build reads format 2 to 4");
    let only = Versions::new(26, 26);
    assert_eq!(read(only, Standing::Unstated).unwrap_err().to_string(), "states no format; this build reads format 26");
    assert_eq!(read(only, Standing::Garbled).unwrap_err().to_string(), "states a format that is no number; this build reads format 26");
}

#[test]
fn only_the_current_and_an_older_readable_version_read_and_only_a_newer_one_is_kept() {
    assert!(Standing::Current.reads() && Standing::Stepped(2).reads());
    for unreadable in [Standing::Behind(1), Standing::Newer(5), Standing::Unstated, Standing::Garbled] {
        assert!(!unreadable.reads(), "{unreadable:?}");
    }
    for standing in [Standing::Current, Standing::Stepped(2), Standing::Behind(1), Standing::Unstated, Standing::Garbled] {
        assert!(!standing.kept(), "{standing:?}");
    }
    assert!(Standing::Newer(5).kept());
}
