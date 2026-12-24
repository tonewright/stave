// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The languages a name may be shown in, listed once, and the one reading of a locale tag; no strings, so a
//! translation moves nothing that reads a tag.

#[cfg(test)]
mod tests;

/// Counts and the form each language counts them in, as JSON, for a host in another language to hold its own rules to.
pub const PLURAL_CASES: &str = include_str!("../plurals.json");

/// One language a name may be shown in, English the first and the fallback.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Locale(usize);

/// The language whose shapes a Han character a locale reads takes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Han {
    Chinese,
    Japanese,
    Korean,
}

/// A script a reader of a locale may keep as an author wrote it, a name in any other read in English.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Script {
    Han,
    Hangul,
}

#[derive(Clone, Copy)]
enum Plural {
    OneIsOne,
    OneIsOneManyMillions,
    OneUpToOneManyMillions,
    Uncounted,
    EastSlavic,
}

struct Written {
    tag: &'static str,
    name: &'static str,
    english: &'static str,
    countries: &'static [&'static str],
    plural: Plural,
    han: Han,
    keeps: &'static [Script],
}

// The list in the description's JSON schema is written from this one by `STAVE_BLESS=1` and held to it by a test.
const LOCALES: [Written; 8] = [
    Written { tag: "en", name: "English", english: "English", countries: &[], plural: Plural::OneIsOne, han: Han::Chinese, keeps: &[] },
    Written { tag: "zh-CN", name: "简体中文", english: "Chinese", countries: &["cn"], plural: Plural::Uncounted, han: Han::Chinese, keeps: &[Script::Han, Script::Hangul] },
    Written { tag: "ko", name: "한국어", english: "Korean", countries: &["kr"], plural: Plural::Uncounted, han: Han::Korean, keeps: &[Script::Hangul] },
    Written { tag: "ja", name: "日本語", english: "Japanese", countries: &["jp"], plural: Plural::Uncounted, han: Han::Japanese, keeps: &[Script::Han] },
    Written { tag: "de", name: "Deutsch", english: "German", countries: &[], plural: Plural::OneIsOne, han: Han::Chinese, keeps: &[] },
    Written { tag: "fr", name: "Français", english: "French", countries: &[], plural: Plural::OneUpToOneManyMillions, han: Han::Chinese, keeps: &[] },
    Written { tag: "es", name: "Español", english: "Spanish", countries: &[], plural: Plural::OneIsOneManyMillions, han: Han::Chinese, keeps: &[] },
    Written { tag: "uk", name: "Українська", english: "Ukrainian", countries: &["ua"], plural: Plural::EastSlavic, han: Han::Chinese, keeps: &[] },
];

/// How many locales there are, each numbered below it.
pub const LOCALE_COUNT: usize = LOCALES.len();

fn base(tag: &str) -> String {
    tag.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase()
}

impl Locale {
    /// The source every other language is translated from, and what a string no other language has reads.
    pub const ENGLISH: Locale = Locale(0);

    /// The locale a tag names: the one of that tag, else the first of the tag's language (`zh-TW` reads `zh-CN`),
    /// else English.
    pub fn of(tag: &str) -> Locale {
        Locale::named(tag).unwrap_or(Locale::ENGLISH)
    }

    /// The locale a tag names, as [`Locale::of`] reads it, a country's code authors write for its language
    /// ([`Locale::countries`]) read as that language; none for a language not listed.
    pub fn named(tag: &str) -> Option<Locale> {
        let exact = LOCALES.iter().position(|one| one.tag.eq_ignore_ascii_case(tag));
        let said = base(tag);
        let language = |one: &Written| base(one.tag) == said || one.countries.contains(&said.as_str());
        exact.or_else(|| LOCALES.iter().position(language)).map(Locale)
    }

    /// The locale numbered `index`, as [`Locale::index`] numbers it; English for a number past the last.
    pub fn at(index: u32) -> Locale {
        let index = index as usize;
        if index < LOCALE_COUNT {
            Locale(index)
        } else {
            Locale::ENGLISH
        }
    }

    /// Its number, below [`LOCALE_COUNT`].
    pub fn index(self) -> u32 {
        self.0 as u32
    }

    /// Its tag, as a host names the locale.
    pub fn tag(self) -> &'static str {
        LOCALES[self.0].tag
    }

    /// Its language, the tag's base in lower case (`zh` for `zh-CN`).
    pub fn language(self) -> String {
        base(self.tag())
    }

    /// Its language's own name, as a picker of languages shows it (`简体中文`).
    pub fn name(self) -> &'static str {
        LOCALES[self.0].name
    }

    /// Its language's name in English (`Chinese` for `zh-CN`).
    pub fn english(self) -> &'static str {
        LOCALES[self.0].english
    }

    /// The countries' codes authors write for its language and [`Locale::named`] reads as it (`cn` for `zh-CN`).
    pub fn countries(self) -> &'static [&'static str] {
        LOCALES[self.0].countries
    }

    /// How it reads a Han character.
    pub fn han(self) -> Han {
        LOCALES[self.0].han
    }

    /// Whether its reader keeps a name in `script` as an author wrote it.
    pub fn keeps(self, script: Script) -> bool {
        LOCALES[self.0].keeps.contains(&script)
    }

    /// The plural form a count of `n` takes, as CLDR's rule for its language reads a whole number: `one`, `few`, `many`
    /// or `other`. A string that lacks the form reads its `other` (`many`, in French, is a million's).
    pub fn form(self, n: u64) -> &'static str {
        let millions = n != 0 && n.is_multiple_of(1_000_000);
        match LOCALES[self.0].plural {
            Plural::OneIsOne | Plural::OneIsOneManyMillions if n == 1 => "one",
            Plural::OneUpToOneManyMillions if n <= 1 => "one",
            Plural::OneIsOneManyMillions | Plural::OneUpToOneManyMillions if millions => "many",
            Plural::EastSlavic if n % 10 == 1 && n % 100 != 11 => "one",
            Plural::EastSlavic if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) => "few",
            Plural::EastSlavic => "many",
            _ => "other",
        }
    }

    /// Every locale, English first, in the order a name stated by language falls back in.
    pub fn all() -> impl Iterator<Item = Locale> {
        (0..LOCALE_COUNT).map(Locale)
    }
}
