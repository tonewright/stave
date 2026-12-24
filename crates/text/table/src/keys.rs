// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// A mesh's index counts in draw order, spelled `a-b-c`; a part of no indices adds nothing to any part's range, so
/// none is kept, and a layout holds at least one part.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Layout(Vec<u32>);

impl Layout {
    /// The layout of `counts`, those of zero dropped; `None` where none is left.
    pub fn new(counts: impl IntoIterator<Item = u32>) -> Option<Layout> {
        let counts: Vec<u32> = counts.into_iter().filter(|&n| n != 0).collect();
        (!counts.is_empty()).then_some(Layout(counts))
    }

    pub fn counts(&self) -> &[u32] {
        &self.0
    }
}

impl fmt::Display for Layout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (n, count) in self.0.iter().enumerate() {
            if n > 0 {
                f.write_str("-")?;
            }
            write!(f, "{count}")?;
        }
        Ok(())
    }
}

impl FromStr for Layout {
    type Err = ();

    /// Counts joined by `-`, each in plain decimal; a zero is read and dropped.
    fn from_str(text: &str) -> Result<Layout, ()> {
        let counts: Vec<u32> = text.split('-').map(decimal).collect::<Option<_>>().ok_or(())?;
        Layout::new(counts).ok_or(())
    }
}

fn decimal(text: &str) -> Option<u32> {
    let plain = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) && (text == "0" || !text.starts_with('0'));
    plain.then(|| text.parse().ok()).flatten()
}

/// The hash a mod names a game texture by, spelled as eight lowercase hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TextureName(u32);

/// A build of a game, spelled as sixteen lowercase hex digits and read from one to sixteen, as older files
/// spelled it unpadded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Build(u64);

impl TextureName {
    pub fn new(hash: u32) -> TextureName {
        TextureName(hash)
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

impl Build {
    pub const fn new(build: u64) -> Build {
        Build(build)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

fn hex(text: &str, digits: std::ops::RangeInclusive<usize>) -> Option<u64> {
    let plain = digits.contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    plain.then(|| u64::from_str_radix(text, 16).ok()).flatten()
}

impl FromStr for TextureName {
    type Err = ();

    fn from_str(text: &str) -> Result<TextureName, ()> {
        hex(text, 8..=8).map(|n| TextureName(n as u32)).ok_or(())
    }
}

impl fmt::Display for TextureName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:08x}", self.0)
    }
}

impl FromStr for Build {
    type Err = ();

    fn from_str(text: &str) -> Result<Build, ()> {
        hex(text, 1..=16).map(Build).ok_or(())
    }
}

impl fmt::Display for Build {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

/// The builds of a game a row holds on, at least one, each once and ascending: one spelled as a build, several as
/// their list. Two compare as those lists do.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Builds(Vec<Build>);

impl Builds {
    /// The builds of `builds`; `None` where it holds none.
    pub fn new(builds: impl IntoIterator<Item = Build>) -> Option<Builds> {
        let mut builds: Vec<Build> = builds.into_iter().collect();
        builds.sort();
        builds.dedup();
        (!builds.is_empty()).then_some(Builds(builds))
    }

    pub fn get(&self) -> &[Build] {
        &self.0
    }

    /// `rows` with those alike but for their build stated once, each where its first stood with the builds it holds
    /// on: two are alike where their `K` is equal, a row of no build joins none, and rows alike on one build stay as
    /// many. The order is the caller's, sorted for the same rows to be the same bytes.
    pub fn once<R, K: Ord>(rows: impl IntoIterator<Item = (R, K, Option<Build>)>) -> Vec<(R, Option<Builds>)> {
        let mut out: Vec<(R, Vec<Build>)> = Vec::new();
        let mut held: BTreeMap<K, Vec<usize>> = BTreeMap::new();
        for (row, alike, build) in rows {
            let Some(build) = build else {
                out.push((row, Vec::new()));
                continue;
            };
            let stated = held.entry(alike).or_default();
            match stated.iter().find(|at| !out[**at].1.contains(&build)) {
                Some(&at) => out[at].1.push(build),
                None => {
                    stated.push(out.len());
                    out.push((row, vec![build]));
                }
            }
        }
        out.into_iter().map(|(row, builds)| (row, Builds::new(builds))).collect()
    }

    /// `row` put on `out` once for each of these builds, `on` stating the build on it.
    pub fn each<R: Clone>(&self, row: R, out: &mut Vec<R>, on: impl Fn(&mut R, Build)) {
        let Some((last, earlier)) = self.0.split_last() else { return };
        for build in earlier {
            let mut one = row.clone();
            on(&mut one, *build);
            out.push(one);
        }
        let mut row = row;
        on(&mut row, *last);
        out.push(row);
    }
}

/// A number a table states with a fraction, spelled in the shortest form that reads back as the same `f64`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Float(f64);

impl Float {
    pub fn new(x: f64) -> Float {
        Float(x)
    }

    pub fn get(self) -> f64 {
        self.0
    }
}

impl fmt::Display for Float {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let x = self.0;
        match (x.is_nan(), x.is_infinite()) {
            (true, _) => f.write_str("nan"),
            (_, true) => f.write_str(if x > 0.0 { "inf" } else { "-inf" }),
            _ => write!(f, "{x:?}"),
        }
    }
}

/// Which encoding of the game's textures a session drew, spelled `sd`, `hd` or `uhd`: a texture's hash is its tier's
/// alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    Sd,
    Hd,
    Uhd,
}

impl Tier {
    /// Every tier, lowest first.
    pub const ALL: [Tier; 3] = [Tier::Sd, Tier::Hd, Tier::Uhd];

    /// As a table spells it.
    pub fn word(self) -> &'static str {
        match self {
            Tier::Sd => "sd",
            Tier::Hd => "hd",
            Tier::Uhd => "uhd",
        }
    }

    /// From the number a host gives it: 1 SD, 2 HD, 3 UHD.
    pub fn numbered(number: u32) -> Option<Tier> {
        Tier::ALL.get(usize::try_from(number).ok()?.checked_sub(1)?).copied()
    }

    /// The number a host gives it, as [`Tier::numbered`] reads it.
    pub fn number(self) -> u32 {
        self as u32 + 1
    }

    /// From its spelling, in any case.
    pub fn of(word: &str) -> Option<Tier> {
        Tier::ALL.into_iter().find(|t| t.word().eq_ignore_ascii_case(word))
    }
}

impl FromStr for Tier {
    type Err = ();

    fn from_str(text: &str) -> Result<Tier, ()> {
        Tier::of(text).ok_or(())
    }
}

impl fmt::Display for Tier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

/// A texture's tail as a table names it: the first 64 bits of its digest, spelled as sixteen lowercase hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TailName(u64);

impl TailName {
    pub const fn new(tail: u64) -> TailName {
        TailName(tail)
    }

    /// The name of the tail whose whole digest is `tail`: its first 64 bits.
    pub fn of(tail: &blake3_digest::Sum) -> TailName {
        let sum = tail.bytes();
        TailName(u64::from_be_bytes([sum[0], sum[1], sum[2], sum[3], sum[4], sum[5], sum[6], sum[7]]))
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

impl FromStr for TailName {
    type Err = ();

    fn from_str(text: &str) -> Result<TailName, ()> {
        hex(text, 16..=16).map(TailName).ok_or(())
    }
}

impl fmt::Display for TailName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

/// A name of the game's files kept as a key and never as text, sixteen lowercase hex digits: where a shipped row must
/// recognise an asset or a migration an old name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NameKey(u64);

// Frozen: migration lists hold keys of names already published, so the context word, the digest and its first
// 64 bits never change.
const NAME_KEY: &str = "overtone 2026-11-22 a name of the game's files";

static NAME_KEYS: std::sync::LazyLock<blake3_digest::Deriving> = std::sync::LazyLock::new(|| blake3_digest::Deriving::new(NAME_KEY));

impl NameKey {
    /// The key of `name`, spelled exactly as given: the first 64 bits of BLAKE3's key derivation over it.
    pub fn of(name: &str) -> NameKey {
        NameKey::of_bytes(name.as_bytes())
    }

    /// The key of `parts` joined and in lower case, as [`AssetPath::key`] keys a path, with nothing allocated for a
    /// name of up to 256 bytes: what a reader keys each name of the game's files by.
    pub fn of_lowered(parts: &[&str]) -> NameKey {
        lowered(parts, NameKey::of_bytes)
    }

    /// The keys of names under the prefix `parts` joined, the prefix lowered and taken once: `NameKeys::of` a
    /// name's rest is the [`NameKey::of_lowered`] of the prefix's parts and the rest.
    pub fn under(parts: &[&str]) -> NameKeys {
        lowered(parts, |bytes| NameKeys(NAME_KEYS.then(bytes)))
    }

    fn of_bytes(bytes: &[u8]) -> NameKey {
        NameKey::of_sum(NAME_KEYS.of(bytes))
    }

    fn of_sum(sum: [u8; 32]) -> NameKey {
        NameKey(u64::from_be_bytes([sum[0], sum[1], sum[2], sum[3], sum[4], sum[5], sum[6], sum[7]]))
    }
}

/// The keys of the names under one prefix, from [`NameKey::under`].
#[derive(Debug, Clone)]
pub struct NameKeys(blake3_digest::Deriving);

impl NameKeys {
    /// The key of the name the prefix and `rest` spell together, in lower case.
    pub fn of(&self, rest: &str) -> NameKey {
        lowered(&[rest], |bytes| NameKey::of_sum(self.0.of(bytes)))
    }
}

fn lowered<T>(parts: &[&str], then: impl FnOnce(&[u8]) -> T) -> T {
    let (mut short, mut long) = ([0u8; 256], Vec::new());
    let len = parts.iter().map(|part| part.len()).sum::<usize>();
    let out: &mut [u8] = match short.get_mut(..len) {
        Some(out) => out,
        None => {
            long.resize(len, 0);
            &mut long
        }
    };
    let mut at = 0;
    for part in parts {
        out[at..at + part.len()].copy_from_slice(part.as_bytes());
        at += part.len();
    }
    out.make_ascii_lowercase();
    then(out)
}

impl FromStr for NameKey {
    type Err = ();

    fn from_str(text: &str) -> Result<NameKey, ()> {
        hex(text, 16..=16).map(NameKey).ok_or(())
    }
}

impl fmt::Display for NameKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

/// The XXMI loader's dHash of a texture's picture as a table names it, sixteen lowercase hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DHash(u64);

impl DHash {
    pub const fn new(dhash: u64) -> DHash {
        DHash(dhash)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

impl FromStr for DHash {
    type Err = ();

    fn from_str(text: &str) -> Result<DHash, ()> {
        hex(text, 16..=16).map(DHash).ok_or(())
    }
}

impl fmt::Display for DHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

/// An asset as the game names its package, `/Game/…/T_Skin_D`: compared as Unreal compares names, letter by
/// letter whatever their case.
#[derive(Debug, Clone)]
pub struct AssetPath(Box<str>);

impl AssetPath {
    /// The path `text` spells: a `/`, then folders and a name holding no `.` or `\`; none for any other text.
    pub fn new(text: &str) -> Option<AssetPath> {
        let plain = text.len() > 1 && text.starts_with('/') && !text.ends_with('/') && !text.contains(['.', '\\', '"']) && !text.chars().any(char::is_control);
        plain.then(|| AssetPath(text.into()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// What follows `folder` and its `/` in this path, as Unreal compares names, whatever their case; none where it
    /// lies outside `folder`.
    pub fn under(&self, folder: &str) -> Option<&str> {
        let folder = folder.trim_end_matches('/');
        let rest = self.0.get(folder.len()..)?.strip_prefix('/')?;
        self.0[..folder.len()].eq_ignore_ascii_case(folder).then_some(rest)
    }

    /// Its spelling in lower case, as Unreal compares names.
    pub fn lowered(&self) -> String {
        self.folded().map(char::from).collect()
    }

    /// Its name key, of its spelling in lower case, so two spellings of one asset share it.
    pub fn key(&self) -> NameKey {
        NameKey::of_lowered(&[self.as_str()])
    }

    fn folded(&self) -> impl Iterator<Item = u8> + '_ {
        self.0.bytes().map(|b| b.to_ascii_lowercase())
    }
}

impl PartialEq for AssetPath {
    fn eq(&self, other: &AssetPath) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl Eq for AssetPath {}

impl PartialOrd for AssetPath {
    fn partial_cmp(&self, other: &AssetPath) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AssetPath {
    fn cmp(&self, other: &AssetPath) -> std::cmp::Ordering {
        self.folded().cmp(other.folded())
    }
}

impl std::hash::Hash for AssetPath {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.folded().for_each(|b| state.write_u8(b));
    }
}

impl FromStr for AssetPath {
    type Err = ();

    fn from_str(text: &str) -> Result<AssetPath, ()> {
        AssetPath::new(text).ok_or(())
    }
}

impl fmt::Display for AssetPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
