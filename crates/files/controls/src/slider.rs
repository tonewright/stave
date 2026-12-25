// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_condition::words::is_own_name;
use stave_doc::{key_of, quote, quoted, Id, Out};
use stave_intent::Intent;
use stave_wording::Wording;
use xxmi_key::Key;

use crate::{Controls, Wrong};

/// A `[slider.<variable>]`: a value a player moves freely between two ends.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Slider {
    /// Its table in the description; none for one no description states yet.
    pub table: Option<Id>,
    pub variable: String,
    /// `name`: what a screen calls it.
    pub name: Wording,
    /// `hint`: a line shown under it.
    pub hint: Wording,
    /// `range`: its ends as written; none where the mod sets no limit.
    pub range: Option<(f64, f64)>,
    /// `default`: where it rests; unstated, where its drives change nothing.
    pub default: f64,
    /// `stops`: the values a press moves it through; empty where a held key moves it by `rate`.
    pub stops: Vec<f64>,
    /// `drives`: what it moves, each once and in one order.
    pub drives: Vec<Drive>,
    pub key: Option<Key>,
    pub back: Option<Key>,
    /// `rate`: how far a held key moves it in a second.
    pub rate: Option<f64>,
}

/// What a slider moves.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Drive {
    /// A shape key of the mod, by name.
    ShapeKey(String),
    /// The mesh's scale.
    MeshScale,
    /// Pieces rolled along the limb they are worn on.
    Pull(Pull),
}

/// The pieces of one garment a slider pulls.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pull {
    pub pieces: Vec<String>,
    /// The side of a pair, where they are one.
    pub side: Option<Side>,
    /// Whether they roll from the limb's far end.
    pub from_end: bool,
}

/// One side of a character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    Left,
    Right,
}

const SIDES: &[&str] = &["left", "right"];
const ENDS: &[&str] = &["end"];

impl Side {
    /// Its word in a description.
    pub fn word(self) -> &'static str {
        SIDES[self as usize]
    }

    /// The side `word` spells.
    pub fn of_word(word: &str) -> Option<Side> {
        [Side::Left, Side::Right].into_iter().find(|side| side.word() == word)
    }
}

impl Slider {
    /// It as a block of a description, written at the end of `out`. It reads back as itself where its numbers are finite
    /// and each pull has a piece.
    pub fn write(&self, out: &mut String) {
        out.head(&format!("slider.{}", key_of(&self.variable)), false);
        let list = |values: &[f64]| format!("[{}]", values.iter().map(|value| stave_doc::float(*value)).collect::<Vec<_>>().join(", "));
        if let Some((low, high)) = self.range {
            out.line("range  ", &list(&[low, high]));
        }
        out.line("default", &stave_doc::float(self.default));
        if !self.stops.is_empty() {
            out.line("stops  ", &list(&self.stops));
        }
        if !self.drives.is_empty() {
            out.line("drives ", &format!("[{}]", self.drives.iter().map(Drive::spelled).collect::<Vec<_>>().join(", ")));
        }
        for (key, chord) in [("key    ", &self.key), ("back   ", &self.back)] {
            if let Some(chord) = chord {
                out.line(key, &quote(&xxmi_key::printed(chord)));
            }
        }
        if let Some(rate) = self.rate {
            out.line("rate   ", &stave_doc::float(rate));
        }
        for (key, said) in [("name   ", &self.name), ("hint   ", &self.hint)] {
            if let Some(said) = said.spelled() {
                out.line(key, &said);
            }
        }
    }
}

impl Drive {
    /// The one stated at `at`, one of a slider's `drives`; none where it is none a slider has.
    pub fn read(intent: &Intent<'_>, at: Id) -> Option<Drive> {
        Controls::default().drive(intent, at)
    }

    /// It as one of a slider's `drives` is written.
    pub fn spelled(&self) -> String {
        match self {
            Drive::ShapeKey(name) => format!("{{ shapekey = {} }}", quote(name)),
            Drive::MeshScale => String::from("{ mesh_scale = true }"),
            Drive::Pull(pull) => {
                let pieces = quoted(&pull.pieces);
                let side = pull.side.map(|side| format!(", side = {}", quote(side.word()))).unwrap_or_default();
                let from = if pull.from_end { format!(", from = {}", quote(ENDS[0])) } else { String::new() };
                format!("{{ pull = {pieces}{side}{from} }}")
            }
        }
    }
}

impl Controls {
    pub(crate) fn slider(&mut self, intent: &Intent<'_>, table: Id) {
        let variable = intent.key(table).to_string();
        if is_own_name(&variable) {
            return self.fault(table, Wrong::OwnName(variable));
        }
        let mut out = Slider { table: Some(table), variable, ..Slider::default() };
        let mut default = None;
        for (key, at) in intent.tree.entries(table) {
            match key {
                "range" => out.range = self.range(intent, at),
                "default" => default = self.number(intent, at),
                "stops" => out.stops = self.list(intent, at).unwrap_or_default().into_iter().filter_map(|one| self.number(intent, one)).collect(),
                "drives" => out.drives = self.drives(intent, at),
                "key" => out.key = self.one_chord(intent, at),
                "back" => out.back = self.one_chord(intent, at),
                "rate" => out.rate = self.number(intent, at),
                "name" => out.name = self.wording(intent, at),
                "hint" => out.hint = self.wording(intent, at),
                _ => {}
            }
        }
        out.default = default.unwrap_or(if out.drives.contains(&Drive::MeshScale) { 1.0 } else { 0.0 });
        self.sliders.push(out);
    }

    fn range(&mut self, intent: &Intent<'_>, at: Id) -> Option<(f64, f64)> {
        let ends: Vec<Option<f64>> = intent.tree.children(at).map(|one| intent.tree.float(one).or_else(|| intent.tree.integer(one).map(|whole| whole as f64))).collect();
        match ends.as_slice() {
            [Some(low), Some(high)] if low.is_finite() && high.is_finite() => Some((*low, *high)),
            _ => {
                self.fault(at, Wrong::NoRange);
                None
            }
        }
    }

    fn drives(&mut self, intent: &Intent<'_>, at: Id) -> Vec<Drive> {
        let mut out: Vec<Drive> = self.list(intent, at).unwrap_or_default().into_iter().filter_map(|one| self.drive(intent, one)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    fn drive(&mut self, intent: &Intent<'_>, one: Id) -> Option<Drive> {
        let tree = &intent.tree;
        if let Some(name) = tree.get(one, "shapekey") {
            self.table(intent, one, &["shapekey"])?;
            return self.text(intent, name).map(Drive::ShapeKey);
        }
        if tree.get(one, "mesh_scale").and_then(|at| tree.boolean(at)) == Some(true) {
            self.table(intent, one, &["mesh_scale"])?;
            return Some(Drive::MeshScale);
        }
        let Some(pulled) = tree.get(one, "pull") else {
            self.fault(one, Wrong::NoDrive);
            return None;
        };
        self.table(intent, one, &["pull", "side", "from"])?;
        let pieces = if intent.string(pulled).is_some() { vec![self.text(intent, pulled)?] } else { self.every(intent, pulled, |out, at| out.text(intent, at))? };
        if pieces.is_empty() {
            self.fault(pulled, Wrong::NoDrive);
            return None;
        }
        let side = self.among(intent, tree.get(one, "side"), SIDES)?.and_then(Side::of_word);
        let from_end = self.among(intent, tree.get(one, "from"), ENDS)?.is_some();
        Some(Drive::Pull(Pull { pieces, side, from_end }))
    }

    fn among(&mut self, intent: &Intent<'_>, at: Option<Id>, words: &'static [&'static str]) -> Option<Option<&'static str>> {
        let Some(at) = at else { return Some(None) };
        let said = intent.string(at).and_then(|said| words.iter().find(|word| **word == said).copied());
        if said.is_none() {
            self.fault(at, Wrong::NotAmong { said: crate::shape::said(intent, at), words });
        }
        said.map(Some)
    }
}

#[cfg(test)]
mod tests;
