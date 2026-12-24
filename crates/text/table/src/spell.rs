// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt::Write;

use crate::{AssetPath, Build, Builds, Declared, Float, Layout, NameKey, TailName, TextureName, Tier};

/// The canonical writer of a written table: its header comment, its version, `game`, then its rows as the caller hands
/// them in key order, each value in its one spelling, so the same rows are the same bytes.
pub struct Spell {
    out: String,
}

impl Spell {
    pub(crate) fn new(declared: &Declared, key: &str, head: &str, game: Option<&str>, size: usize) -> Spell {
        let mut spell = Spell { out: String::with_capacity(size.max(4096)) };
        for line in head.lines() {
            match line.is_empty() {
                true => spell.out.push('\n'),
                false => spell.comment(line),
            }
        }
        spell.out.push('\n');
        spell.value(key, &declared.versions.version());
        if let Some(game) = game.filter(|_| declared.game) {
            spell.value("game", &game);
        }
        spell
    }

    /// Lines with no head of their own, its headers and values in the one spelling: lines to add to a table kept by
    /// hand, or a record that spells its own head and version.
    pub fn block() -> Spell {
        Spell { out: String::new() }
    }

    /// `[a.b]`, after a blank line.
    pub fn table(&mut self, path: &[&str]) {
        self.header(path, "[", "]");
    }

    /// `[[a.b]]`, after a blank line.
    pub fn item(&mut self, path: &[&str]) {
        self.header(path, "[[", "]]");
    }

    fn header(&mut self, path: &[&str], open: &str, close: &str) {
        self.out.push('\n');
        self.out.push_str(open);
        for (n, key) in path.iter().enumerate() {
            if n > 0 {
                self.out.push('.');
            }
            stave_doc::key_into(&mut self.out, key);
        }
        self.out.push_str(close);
        self.out.push('\n');
    }

    /// `# ` and each line of `text`.
    pub fn comment(&mut self, text: &str) {
        for line in text.lines() {
            self.out.push_str("# ");
            self.out.push_str(line);
            self.out.push('\n');
        }
    }

    /// `key = value`.
    pub fn value(&mut self, key: &str, value: &dyn Spelled) {
        self.aligned(key, 0, value);
    }

    /// `key = value`, the key padded to `width` so a run of values lines up.
    pub fn aligned(&mut self, key: &str, width: usize, value: &dyn Spelled) {
        let start = self.out.len();
        stave_doc::key_into(&mut self.out, key);
        let spelled = self.out[start..].chars().count();
        self.out.extend(std::iter::repeat_n(' ', width.saturating_sub(spelled)));
        self.out.push_str(" = ");
        value.spell(&mut self.out);
        self.out.push('\n');
    }

    /// `key = [`, each row on a line of its own, `]`.
    pub fn rows<R: Spelled>(&mut self, key: &str, rows: impl IntoIterator<Item = R>) {
        stave_doc::key_into(&mut self.out, key);
        self.out.push_str(" = [\n");
        for row in rows {
            self.out.push_str("  ");
            row.spell(&mut self.out);
            self.out.push_str(",\n");
        }
        self.out.push_str("]\n");
    }

    pub fn finish(self) -> String {
        self.out
    }
}

/// A value as a table spells it on one line.
pub trait Spelled {
    fn spell(&self, out: &mut String);

    /// The value's spelling on its own, for an edit that sets it.
    fn spelling(&self) -> String {
        let mut out = String::new();
        self.spell(&mut out);
        out
    }
}

impl Spelled for str {
    fn spell(&self, out: &mut String) {
        stave_doc::quote_into(out, self);
    }
}

impl Spelled for String {
    fn spell(&self, out: &mut String) {
        self.as_str().spell(out);
    }
}

impl Spelled for bool {
    fn spell(&self, out: &mut String) {
        out.push_str(if *self { "true" } else { "false" });
    }
}

macro_rules! shown {
    ($($t:ty),*) => {$(
        impl Spelled for $t {
            fn spell(&self, out: &mut String) {
                _ = write!(out, "{self}");
            }
        }
    )*};
}

shown!(u32, i64, Float);

impl Spelled for u64 {
    // TOML's integers are i64: a larger count is spelled as the largest one a reader takes.
    fn spell(&self, out: &mut String) {
        i64::try_from(*self).unwrap_or(i64::MAX).spell(out);
    }
}

// An f32's shortest digits, at most nine, are also those of the f64 they read as, so its own Debug spells what `Float`
// spells for that f64.
impl Spelled for f32 {
    fn spell(&self, out: &mut String) {
        match self.is_finite() {
            true => _ = write!(out, "{self:?}"),
            false => Float::new(f64::from(*self)).spell(out),
        }
    }
}

macro_rules! quoted {
    ($($t:ty),*) => {$(
        impl Spelled for $t {
            fn spell(&self, out: &mut String) {
                _ = write!(out, "\"{self}\"");
            }
        }
    )*};
}

quoted!(Layout, TextureName, Build, Tier, TailName, NameKey, AssetPath, blake3_digest::Sum);

impl Spelled for Builds {
    fn spell(&self, out: &mut String) {
        match self.get() {
            [one] => one.spell(out),
            several => several.spell(out),
        }
    }
}

impl<T: Spelled> Spelled for [T] {
    fn spell(&self, out: &mut String) {
        out.push('[');
        for (n, item) in self.iter().enumerate() {
            if n > 0 {
                out.push_str(", ");
            }
            item.spell(out);
        }
        out.push(']');
    }
}

impl<T: Spelled, const N: usize> Spelled for [T; N] {
    fn spell(&self, out: &mut String) {
        self.as_slice().spell(out);
    }
}

impl<T: Spelled> Spelled for Vec<T> {
    fn spell(&self, out: &mut String) {
        self.as_slice().spell(out);
    }
}

impl<T: Spelled + ?Sized> Spelled for &T {
    fn spell(&self, out: &mut String) {
        (**self).spell(out);
    }
}

/// Values of several types as one array, `[a, b, c]`.
pub struct Cells<'r>(pub Vec<&'r dyn Spelled>);

impl Spelled for Cells<'_> {
    fn spell(&self, out: &mut String) {
        self.0.spell(out);
    }
}

/// Values under their keys as one inline table, `{ a = x, b = y }`, in the order handed.
pub struct Inline<'r>(pub Vec<(&'r str, &'r dyn Spelled)>);

impl Spelled for Inline<'_> {
    fn spell(&self, out: &mut String) {
        inline(out, self.0.iter().map(|(key, value)| (move |out: &mut String| stave_doc::key_into(out, key), value)));
    }
}

/// Values by number as one inline table, each under a letter and its number, `{ r0 = a, r4 = b }`, in the order handed;
/// the letter is one a bare key starts with.
#[derive(Clone)]
pub struct Numbered<I>(pub char, pub I);

impl<I: Iterator<Item = (u32, V)> + Clone, V: Spelled> Spelled for Numbered<I> {
    fn spell(&self, out: &mut String) {
        let letter = self.0;
        debug_assert!(letter.is_ascii_alphabetic());
        inline(out, self.1.clone().map(|(at, value)| (move |out: &mut String| _ = write!(out, "{letter}{at}"), value)));
    }
}

/// The number a key [`Numbered`] spells under `letter` names: its digits as a number is spelled, none where it is not
/// one.
pub fn numbered(letter: char, key: &str) -> Option<u32> {
    let digits = key.strip_prefix(letter)?;
    let spelled = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && (digits == "0" || !digits.starts_with('0'));
    spelled.then(|| digits.parse().ok()).flatten()
}

fn inline<K: Fn(&mut String), V: Spelled>(out: &mut String, entries: impl Iterator<Item = (K, V)>) {
    let mut entries = entries.peekable();
    if entries.peek().is_none() {
        out.push_str("{}");
        return;
    }
    out.push_str("{ ");
    for (n, (key, value)) in entries.enumerate() {
        if n > 0 {
            out.push_str(", ");
        }
        key(out);
        out.push_str(" = ");
        value.spell(out);
    }
    out.push_str(" }");
}
