// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! BLAKE3 in one spelling: a digest is the first 16 bytes of BLAKE3's output, written as 32 lowercase hex, the first
//! 32 characters of `blake3`'s own hex. A digest written into a file is compared with what a later build makes, so
//! the spelling never changes.

use std::fmt;
use std::io::Read;

#[cfg(test)]
mod tests;

/// A digest: 128 bits, shown as 32 lowercase hex.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sum([u8; 16]);

impl Sum {
    fn cut(hash: blake3::Hash) -> Self {
        let mut sum = [0u8; 16];
        sum.copy_from_slice(&hash.as_bytes()[..16]);
        Self(sum)
    }

    /// Its 16 bytes, in the order its hex spells them.
    pub fn bytes(self) -> [u8; 16] {
        self.0
    }

    /// The digest whose bytes are `bytes`, as another language that made it hands them over.
    pub const fn from_bytes(bytes: [u8; 16]) -> Sum {
        Sum(bytes)
    }
}

impl fmt::Display for Sum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

/// A digest from its one spelling, 32 lowercase hex.
impl std::str::FromStr for Sum {
    type Err = ();

    fn from_str(text: &str) -> Result<Sum, ()> {
        let nibble = |digit: u8| match digit {
            b'0'..=b'9' => Some(digit - b'0'),
            b'a'..=b'f' => Some(digit - b'a' + 10),
            _ => None,
        };
        let digits = text.as_bytes();
        if digits.len() != 32 {
            return Err(());
        }
        let mut sum = [0u8; 16];
        for (byte, pair) in sum.iter_mut().zip(digits.chunks(2)) {
            *byte = nibble(pair[0]).zip(nibble(pair[1])).map(|(high, low)| high << 4 | low).ok_or(())?;
        }
        Ok(Sum(sum))
    }
}

/// A digest under way: parts taken in order, read with [`Hasher::sum`]; parts fed apart sum as their bytes together.
#[derive(Debug, Default, Clone)]
pub struct Hasher(blake3::Hasher);

impl Hasher {
    /// A digest of nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// `bytes` taken next.
    pub fn update(&mut self, bytes: &[u8]) -> &mut Self {
        self.0.update(bytes);
        self
    }

    /// The digest of what was taken.
    pub fn sum(&self) -> Sum {
        Sum::cut(self.0.finalize())
    }
}

/// The digest of `bytes`.
pub fn of(bytes: &[u8]) -> Sum {
    Sum::cut(blake3::hash(bytes))
}

/// The digest of everything `reader` yields, read a block at a time.
pub fn read(reader: impl Read) -> std::io::Result<Sum> {
    let mut hasher = blake3::Hasher::new();
    hasher.update_reader(reader)?;
    Ok(Sum::cut(hasher.finalize()))
}

/// A 32-byte key derived from `material` for the one purpose `context` names: BLAKE3's key derivation, so two
/// purposes never share a key.
pub fn derived(context: &str, material: &[u8]) -> [u8; 32] {
    blake3::derive_key(context, material)
}

/// [`derived`] for one `context`, its context taken once rather than with each material.
#[derive(Debug, Clone)]
pub struct Deriving(blake3::Hasher);

impl Deriving {
    /// The derivation for the purpose `context` names.
    pub fn new(context: &str) -> Self {
        Deriving(blake3::Hasher::new_derive_key(context))
    }

    /// This derivation with `bytes` taken first, so the key of a material is that of `bytes` and the material together.
    pub fn then(&self, bytes: &[u8]) -> Deriving {
        let mut hasher = self.0.clone();
        hasher.update(bytes);
        Deriving(hasher)
    }

    /// The key [`derived`] gives `material` under this context.
    pub fn of(&self, material: &[u8]) -> [u8; 32] {
        let mut hasher = self.0.clone();
        hasher.update(material);
        *hasher.finalize().as_bytes()
    }
}

/// Whether two secrets are the same, taking as long wherever they differ.
pub fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |differs, (x, y)| differs | (x ^ y)) == 0
}

/// The digest of `bytes` under `key`, which only a holder of the key can make: BLAKE3's keyed mode.
pub fn keyed(key: &[u8; 32], bytes: &[u8]) -> Sum {
    Sum::cut(blake3::keyed_hash(key, bytes))
}
