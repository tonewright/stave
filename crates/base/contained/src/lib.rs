// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A path an untrusted source names, a mod's own file's, an archive's entry or a shared mod's, kept one file inside the
//! folder it is read from or written into, on every OS. An absolute path is refused, whatever root it lies under.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use unicode_normalization::UnicodeNormalization;

#[cfg(test)]
mod tests;

/// What Windows refuses in a name, the separators among them.
pub const FORBIDDEN: &str = r#"<>:"/\|?*"#;

/// The longest one name may be, in bytes: what every OS's file systems take.
pub const LONGEST_NAME: usize = 255;

const RESERVED: [&str; 33] = [
    "CON", "PRN", "AUX", "NUL", "COM0", "LPT0", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2",
    "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9", "CONIN$", "CONOUT$", "CLOCK$", "COM\u{b9}", "COM\u{b2}",
    "COM\u{b3}", "LPT\u{b9}", "LPT\u{b2}", "LPT\u{b3}",
];

/// Why a named path would not stay one file inside its folder on some OS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// It starts at a root or a share.
    Rooted,
    /// A colon, which Windows reads as a drive, another stream of a file or a device.
    Colon,
    /// It climbs out of its folder with `..`.
    Climbs,
    /// A part Windows reads as a device, as `CON` or `aux.dds`.
    Device,
    /// A part ending in a dot or a space, which Windows drops, so two names are one file.
    Trailing,
    /// A part holding a control character or one Windows refuses in a name.
    Forbidden,
    /// A part longer than [`LONGEST_NAME`].
    LongName,
    /// It names no file at all.
    Nothing,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Refused::Rooted => "a path from a root or a share, out of the mod's folder",
            Refused::Colon => "a path on a drive, a stream or a device, out of the mod's folder",
            Refused::Climbs => "a path out of the mod's folder",
            Refused::Device => "a device, not a file",
            Refused::Trailing => "a name ending in a dot or a space, which Windows drops",
            Refused::Forbidden => "a name holding a character Windows refuses",
            Refused::LongName => "a name longer than 255 bytes",
            Refused::Nothing => "a path of nothing",
        })
    }
}

/// `relative`, its parts parted by `/` or `\`, folded to its names joined with `/`, a `..` that stays inside taken back;
/// or why it would not stay one file inside its folder. For a path named from a file inside the folder, as an include.
pub fn inside(relative: &str) -> Result<String, Refused> {
    named(relative, true)
}

/// `name` as [`inside`] folds it, but refused at any `..`: for a name read as written against a folder its caller
/// chooses, as an archive's entry or a shared file, where a climb that stays inside the name may leave the folder.
pub fn plain(name: &str) -> Result<String, Refused> {
    named(name, false)
}

/// `relative`, a path a mod's own file names from its folder, as itself where it stays on that folder's drive: refused
/// where it starts at a root or a share, holds a colon or has a part Windows reads as a device; `..` may climb out.
pub fn local(relative: &str) -> Result<&str, Refused> {
    if relative.starts_with(['/', '\\']) {
        return Err(Refused::Rooted);
    }
    if relative.contains(':') {
        return Err(Refused::Colon);
    }
    match relative.split(['/', '\\']).any(device) {
        true => Err(Refused::Device),
        false => Ok(relative),
    }
}

/// `part`, a key an untrusted source names that stands as a folder's or a file's name, as itself where it is one name
/// that stays inside any folder on every OS; or why it is not: a separator, a drive, a `..`, a device or the like.
pub fn name(part: &str) -> Result<&str, Refused> {
    match part.contains(['/', '\\']) {
        true => Err(Refused::Forbidden),
        false => named(part, false).map(|_| part),
    }
}

fn named(relative: &str, climbs: bool) -> Result<String, Refused> {
    if relative.starts_with(['/', '\\']) {
        return Err(Refused::Rooted);
    }
    if relative.contains(':') {
        return Err(Refused::Colon);
    }
    let mut kept: Vec<&str> = Vec::new();
    for part in relative.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." if !climbs || kept.pop().is_none() => return Err(Refused::Climbs),
            ".." => {}
            _ if part.ends_with(['.', ' ']) => return Err(Refused::Trailing),
            _ if part.chars().any(|c| c.is_control() || FORBIDDEN.contains(c)) => return Err(Refused::Forbidden),
            _ if part.len() > LONGEST_NAME => return Err(Refused::LongName),
            _ if device(part) => return Err(Refused::Device),
            _ => kept.push(part),
        }
    }
    match kept.is_empty() {
        true => Err(Refused::Nothing),
        false => Ok(kept.join("/")),
    }
}

/// Whether Windows reads the name `part` as a device rather than a file, whatever its extension.
pub fn device(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or_default().trim_end();
    RESERVED.iter().any(|name| stem.eq_ignore_ascii_case(name))
}

/// Two names that would be one place on some OS.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Clash {
    /// Two files, told apart only by case or by Unicode's composed and decomposed spellings.
    Twins(String, String),
    /// A name that is a file and a folder of another file.
    FileAndFolder(String),
}

/// Where two of `names`, each spelled as [`plain`] folds it, would be one place on some OS; `None` where none would.
pub fn clash<'a>(names: impl IntoIterator<Item = &'a str>) -> Option<Clash> {
    let (mut files, mut folders) = (BTreeMap::new(), BTreeSet::new());
    for name in names {
        let folded = fold(name);
        let mut at = folded.as_str();
        while let Some((above, _)) = at.rsplit_once('/') {
            folders.insert(above.to_string());
            at = above;
        }
        if let Some(first) = files.insert(folded, name) {
            return Some(Clash::Twins(first.to_string(), name.to_string()));
        }
    }
    files.iter().find(|(folded, _)| folders.contains(*folded)).map(|(_, name)| Clash::FileAndFolder(name.to_string()))
}

fn fold(name: &str) -> String {
    name.nfc().collect::<String>().to_uppercase().to_lowercase()
}
