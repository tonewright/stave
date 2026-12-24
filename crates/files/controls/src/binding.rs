// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{Id, Shape};
use stave_intent::Intent;
use xxmi_key::Key;

use crate::{Controls, Wrong};

/// What presses a switch or a look, and how a press steps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    /// `key`: the chords that step it forward, the one a screen shows first.
    pub forward: Vec<Key>,
    /// `back`: the chords that step it back.
    pub back: Vec<Key>,
    /// `wrap`: a press past its last position comes to its first, and back past its first to its last.
    pub wrap: bool,
    /// `smart`: a press steps from the position the mod stands at, wherever its last press left it.
    pub smart: bool,
    /// `drawn`: the meshes its keys are open for while one is drawn; empty where the mod being drawn is enough.
    pub drawn: Vec<String>,
}

impl Default for Binding {
    fn default() -> Self {
        Binding { forward: Vec::new(), back: Vec::new(), wrap: true, smart: true, drawn: Vec::new() }
    }
}

/// A `key` or `back` as a description writes `chords`: one as a text, several as a list.
pub fn chords(chords: &[Key]) -> String {
    let said: Vec<String> = chords.iter().map(|chord| stave_doc::quote(&xxmi_key::printed(chord))).collect();
    match said.as_slice() {
        [one] => one.clone(),
        all => format!("[{}]", all.join(", ")),
    }
}

impl Controls {
    pub(crate) fn bound(&mut self, intent: &Intent<'_>, binding: &mut Binding, at: Id) {
        match intent.key(at) {
            "key" => binding.forward = self.chords(intent, at),
            "back" => binding.back = self.chords(intent, at),
            "wrap" => binding.wrap = self.boolean(intent, at).unwrap_or(true),
            "smart" => binding.smart = self.boolean(intent, at).unwrap_or(true),
            "drawn" => binding.drawn = self.texts(intent, at),
            _ => {}
        }
    }

    fn chords(&mut self, intent: &Intent<'_>, at: Id) -> Vec<Key> {
        written(intent, at).into_iter().filter_map(|one| self.chord(intent, one)).collect()
    }

    pub(crate) fn one_chord(&mut self, intent: &Intent<'_>, at: Id) -> Option<Key> {
        let said = written(intent, at);
        said.iter().skip(1).for_each(|&more| self.fault(more, Wrong::SecondKey));
        said.first().and_then(|&one| self.chord(intent, one))
    }

    fn chord(&mut self, intent: &Intent<'_>, at: Id) -> Option<Key> {
        let said = intent.string(at);
        let key = said.as_deref().and_then(xxmi_key::read);
        if key.is_none() {
            self.fault(at, Wrong::NoKey(said.map_or_else(|| intent.text(at).to_string(), |said| said.into_owned())));
        }
        key
    }
}

fn written(intent: &Intent<'_>, at: Id) -> Vec<Id> {
    match intent.tree.shape(at) == Shape::Array && !intent.tree.is_empty(at) {
        true => intent.tree.children(at).collect(),
        false => vec![at],
    }
}
