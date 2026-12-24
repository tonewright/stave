// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

/// Where each line of a text starts, to say which line a byte is on.
pub struct Lines(Vec<usize>);

impl Lines {
    /// The lines of `text`.
    pub fn of(text: &str) -> Lines {
        Lines(std::iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1)).collect())
    }

    /// The 0-based line the byte at `byte` is on.
    pub fn at(&self, byte: usize) -> u32 {
        (self.0.partition_point(|start| *start <= byte) - 1) as u32
    }
}
