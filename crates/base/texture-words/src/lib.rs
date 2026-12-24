// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The closed set of words a game's texture is named by, role or input, one for every game: each game's
//! table says which it has and whether each is a role or an input there.

#[cfg(test)]
mod tests;

const TELLING: usize = 4;

/// A word a game's texture is named by in a description.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TextureWord {
    Diffuse,
    Lightmap,
    Normalmap,
    Materialmap,
    Cutoutmap,
    Specialmap,
    Glow,
    Fx,
    Highlight,
    Glowmask,
    Glowgradient,
    Wenginefx,
    Matcap,
    Ramp,
    Sparkle,
    Wetnoise,
    Pattern,
    Star,
    Faceshadow,
    Hairuv,
    Hairramp,
    Hairnoise,
    Eyeglow,
    Eyehighlight,
    Noise,
    Fur,
    Effectmask,
}

impl TextureWord {
    /// Every word, in the order a description's keys list them.
    pub const ALL: [TextureWord; 27] = [
        TextureWord::Diffuse,
        TextureWord::Lightmap,
        TextureWord::Normalmap,
        TextureWord::Materialmap,
        TextureWord::Cutoutmap,
        TextureWord::Specialmap,
        TextureWord::Glow,
        TextureWord::Fx,
        TextureWord::Highlight,
        TextureWord::Glowmask,
        TextureWord::Glowgradient,
        TextureWord::Wenginefx,
        TextureWord::Matcap,
        TextureWord::Ramp,
        TextureWord::Sparkle,
        TextureWord::Wetnoise,
        TextureWord::Pattern,
        TextureWord::Star,
        TextureWord::Faceshadow,
        TextureWord::Hairuv,
        TextureWord::Hairramp,
        TextureWord::Hairnoise,
        TextureWord::Eyeglow,
        TextureWord::Eyehighlight,
        TextureWord::Noise,
        TextureWord::Fur,
        TextureWord::Effectmask,
    ];

    /// The spelling a file writes, which never changes; a person's language reads it through its host's strings.
    pub const fn key(self) -> &'static str {
        match self {
            TextureWord::Diffuse => "diffuse",
            TextureWord::Lightmap => "lightmap",
            TextureWord::Normalmap => "normalmap",
            TextureWord::Materialmap => "materialmap",
            TextureWord::Cutoutmap => "cutoutmap",
            TextureWord::Specialmap => "specialmap",
            TextureWord::Glow => "glow",
            TextureWord::Fx => "fx",
            TextureWord::Highlight => "highlight",
            TextureWord::Glowmask => "glowmask",
            TextureWord::Glowgradient => "glowgradient",
            TextureWord::Wenginefx => "wenginefx",
            TextureWord::Matcap => "matcap",
            TextureWord::Ramp => "ramp",
            TextureWord::Sparkle => "sparkle",
            TextureWord::Wetnoise => "wetnoise",
            TextureWord::Pattern => "pattern",
            TextureWord::Star => "star",
            TextureWord::Faceshadow => "faceshadow",
            TextureWord::Hairuv => "hairuv",
            TextureWord::Hairramp => "hairramp",
            TextureWord::Hairnoise => "hairnoise",
            TextureWord::Eyeglow => "eyeglow",
            TextureWord::Eyehighlight => "eyehighlight",
            TextureWord::Noise => "noise",
            TextureWord::Fur => "fur",
            TextureWord::Effectmask => "effectmask",
        }
    }

    /// The word a file spells `key`; `None` for a key outside the set.
    pub fn of_key(key: &str) -> Option<TextureWord> {
        TextureWord::ALL.into_iter().find(|word| word.key() == key)
    }

    /// The word of four letters or more that `key` misspells by one slip; `None` for a key of the set or one no such
    /// word is that near.
    pub fn nearest(key: &str) -> Option<TextureWord> {
        if TextureWord::of_key(key).is_some() {
            return None;
        }
        TextureWord::ALL.into_iter().find(|word| word.key().len() >= TELLING && one_slip(key, word.key()))
    }

    /// Whether `key` is spelled as a texture's word, of the set or not yet: lower-case letters and digits, a letter
    /// first, and never a register's spelling, `t` and its number.
    pub fn spelled(key: &str) -> bool {
        let register = key.strip_prefix('t').is_some_and(|number| number.bytes().all(|b| b.is_ascii_digit()));
        key.bytes().next().is_some_and(|b| b.is_ascii_lowercase()) && key.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) && !register
    }
}

/// [`TextureWord::spelled`] as a regular expression an editor's schema matches a key by.
pub const SPELLED: &str = "(?!t[0-9]*$)[a-z][a-z0-9]*$";

/// Whether `key` is `word` or `word` misspelled by one slip: a letter wrong, missing or extra, or two letters swapped.
pub fn one_slip(key: &str, word: &str) -> bool {
    slips(key, word) <= 1
}

fn slips(a: &str, b: &str) -> usize {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut rows = vec![vec![0; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in rows[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let mut best = (rows[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1])).min(rows[i - 1][j] + 1).min(rows[i][j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = best;
        }
    }
    rows[a.len()][b.len()]
}
