// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Read, select and write localized labels. A label can be absent, a single string,
//! or a table of translations keyed by language.

use stave_doc::{quote, toml_key, Id, Tree};
use stave_locale::Locale;

mod choices;

pub use choices::ChoiceNames;

/// What a description states a thing is called.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Wording(Said);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
enum Said {
    #[default]
    Nothing,
    One(String),
    ByTag(Vec<(String, String)>),
}

impl Wording {
    /// What the value at `at` states: a text, or a table of texts by language tag; a blank text states nothing.
    pub fn read(tree: &Tree<'_>, at: Id) -> Wording {
        if !tree.is_table(at) {
            return tree.string(at).map(|said| Wording::from(said.into_owned())).unwrap_or_default();
        }
        let texts = tree.entries(at).filter_map(|(tag, said)| Some((tag.to_string(), tree.string(said)?.into_owned())));
        Wording::by_tag(texts.filter(|(_, said)| !said.trim().is_empty()).collect())
    }

    fn by_tag(texts: Vec<(String, String)>) -> Wording {
        Wording(if texts.is_empty() { Said::Nothing } else { Said::ByTag(texts) })
    }

    /// Whether it states nothing.
    pub fn is_empty(&self) -> bool {
        self.0 == Said::Nothing
    }

    /// Whether it is texts by language.
    pub fn is_by_language(&self) -> bool {
        matches!(self.0, Said::ByTag(_))
    }

    /// Its one text; none where it is texts by language.
    pub fn one(&self) -> Option<&str> {
        match &self.0 {
            Said::One(said) => Some(said),
            _ => None,
        }
    }

    /// The text a reader of `locale` is shown: their language's, else English's, else the first in the order
    /// `stave-locale` lists, else the first by tag.
    pub fn shown(&self, locale: Locale) -> Option<&str> {
        let Said::ByTag(texts) = &self.0 else { return self.one() };
        let listed = [locale, Locale::ENGLISH].into_iter().chain(Locale::all()).find_map(|one| entry(texts, one));
        let at = listed.or_else(|| (0..texts.len()).min_by_key(|at| texts[*at].0.to_lowercase()))?;
        Some(&texts[at].1)
    }

    /// The text where nobody reads it, as a finding, a log line or an index has no reader: English's, else as
    /// [`Self::shown`] falls back.
    pub fn without_reader(&self) -> Option<&str> {
        self.shown(Locale::ENGLISH)
    }

    /// The text a rename by a reader of `locale` moves: its one text, or that language's under a tag [`speaks`] it.
    pub fn own(&self, locale: Locale) -> Option<&str> {
        match &self.0 {
            Said::ByTag(texts) => own_entry(texts, locale).map(|at| texts[at].1.as_str()),
            _ => self.one(),
        }
    }

    /// Every text it states.
    pub fn texts(&self) -> impl Iterator<Item = &str> {
        self.one().into_iter().chain(self.by_language().map(|(_, said)| said))
    }

    /// Its texts by language, each by its tag as written; none for one text.
    pub fn by_language(&self) -> impl Iterator<Item = (&str, &str)> {
        let by_tag: &[(String, String)] = if let Said::ByTag(texts) = &self.0 { texts } else { &[] };
        by_tag.iter().map(|(tag, said)| (tag.as_str(), said.as_str()))
    }

    /// It with a reader of `locale` calling it `name`, or no longer calling it anything: one text becomes another, and
    /// texts by language have that language's one entry moved, under the tag it has or else the locale's own.
    pub fn renamed(&self, locale: Locale, name: Option<&str>) -> Wording {
        let Said::ByTag(texts) = &self.0 else { return name.map(Wording::from).unwrap_or_default() };
        let mut texts = texts.clone();
        match (name, own_entry(&texts, locale)) {
            (Some(name), Some(at)) => texts[at].1 = name.to_string(),
            (Some(name), None) => texts.push((locale.tag().to_string(), name.to_string())),
            (None, Some(at)) => _ = texts.remove(at),
            (None, None) => {}
        }
        Wording::by_tag(texts)
    }

    /// It as a description writes it; none where it states nothing.
    pub fn spelled(&self) -> Option<String> {
        match &self.0 {
            Said::Nothing => None,
            Said::One(said) => Some(quote(said)),
            Said::ByTag(texts) => {
                let said: Vec<String> = texts.iter().map(|(tag, said)| format!("{} = {}", toml_key(tag), quote(said))).collect();
                Some(format!("{{ {} }}", said.join(", ")))
            }
        }
    }
}

impl From<String> for Wording {
    fn from(said: String) -> Wording {
        Wording(if said.trim().is_empty() { Said::Nothing } else { Said::One(said) })
    }
}

impl From<&str> for Wording {
    fn from(said: &str) -> Wording {
        Wording::from(said.to_string())
    }
}

/// Whether a description's `tag` is `locale`'s own: its tag, its bare language or a country's code for that
/// (`zh-CN`, `zh`, `cn`), never another region's of it (`zh-TW`).
pub fn speaks(tag: &str, locale: Locale) -> bool {
    rank(tag, locale) < REGIONAL
}

const REGIONAL: u8 = 3;

fn rank(tag: &str, locale: Locale) -> u8 {
    match () {
        _ if tag.replace('_', "-").eq_ignore_ascii_case(locale.tag()) => 0,
        _ if tag.eq_ignore_ascii_case(&locale.language()) => 1,
        _ if !tag.contains(['-', '_']) && Locale::named(tag) == Some(locale) => 2,
        _ if Locale::named(tag) == Some(locale) => REGIONAL,
        _ => u8::MAX,
    }
}

fn entry(texts: &[(String, String)], locale: Locale) -> Option<usize> {
    (0..texts.len()).filter(|at| rank(&texts[*at].0, locale) <= REGIONAL).min_by_key(|at| (rank(&texts[*at].0, locale), texts[*at].0.to_lowercase()))
}

fn own_entry(texts: &[(String, String)], locale: Locale) -> Option<usize> {
    entry(texts, locale).filter(|at| speaks(&texts[*at].0, locale))
}

#[cfg(test)]
mod tests;
