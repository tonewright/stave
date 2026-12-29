// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};

use stave_condition::words::{words, Role};
use stave_doc::{Id, Made, Span};
use stave_intent::Site;

use super::{Author, Finding, Issue};

/// A name in a description. Switch keys ignore ASCII case, choice and condition names match exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Symbol<'s> {
    Switch(&'s str),
    Piece(&'s str),
    Material(&'s str),
    Mesh(&'s str),
    Condition(&'s str),
    Choice { switch: &'s str, choice: &'s str },
}

/// How the description states a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usage {
    Key,
    Value,
    Word,
    Before,
}

/// One occurrence of a name in the description. Word spans include any quotes inside the condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reference {
    pub at: Id,
    pub span: Span,
    pub usage: Usage,
}

#[derive(Debug, Ord, PartialOrd, Eq, PartialEq)]
enum Space {
    Condition,
    Switch,
    Choice(String),
    Piece,
    Material,
    Mesh,
}

impl Space {
    fn symbol<'s>(&'s self, name: &'s str) -> Symbol<'s> {
        match self {
            Self::Condition => Symbol::Condition(name),
            Self::Switch => Symbol::Switch(name),
            Self::Choice(switch) => Symbol::Choice { switch, choice: name },
            Self::Piece => Symbol::Piece(name),
            Self::Material => Symbol::Material(name),
            Self::Mesh => Symbol::Mesh(name),
        }
    }
}

#[derive(Default)]
struct Entry {
    declaration: Option<Id>,
    found: Vec<Reference>,
}

#[derive(Default)]
pub(super) struct Index {
    names: BTreeMap<Space, BTreeMap<String, Entry>>,
    groups: BTreeMap<String, Vec<Id>>,
}

impl Index {
    fn entry(&mut self, space: Space, name: &str) -> &mut Entry {
        self.names.entry(space).or_default().entry(name.to_owned()).or_default()
    }

    fn get(&self, symbol: Symbol<'_>) -> Option<&Entry> {
        match symbol {
            Symbol::Condition(s) => self.names.get(&Space::Condition)?.get(s),
            Symbol::Switch(s) => self.names.get(&Space::Switch)?.get(&s.to_ascii_lowercase()),
            Symbol::Choice { switch, choice } => self.names.get(&Space::Choice(switch.to_ascii_lowercase()))?.get(choice),
            Symbol::Piece(s) => self.names.get(&Space::Piece)?.get(s),
            Symbol::Material(s) => self.names.get(&Space::Material)?.get(s),
            Symbol::Mesh(s) => self.names.get(&Space::Mesh)?.get(s),
        }
    }

    fn build(a: &Author<'_, '_>) -> Self {
        let it = a.intent;
        let t = &it.tree;
        let mut index = Index::default();
        let key = |at| Reference { at, span: t.key_span(at), usage: Usage::Key };
        let value = |at| Reference { at, span: t.span(at), usage: Usage::Value };
        let mut declare = |space, at| {
            let e = index.entry(space, t.key(at));
            e.declaration = Some(at);
            e.found.push(key(at));
        };
        for &at in &it.named {
            declare(Space::Condition, at);
        }
        for m in &it.materials {
            declare(Space::Material, m.table);
        }
        for m in &it.meshes {
            declare(Space::Mesh, m.table);
        }
        let mut variables = BTreeMap::<String, Vec<String>>::new();
        for opt in &it.options {
            let Some(s) = a.controls.switch_called(it.key(opt.table)) else { continue };
            let name = s.key.to_ascii_lowercase();
            let e = index.entry(Space::Switch, &name);
            e.declaration = Some(opt.table);
            e.found.push(key(opt.table));
            variables.entry(s.variable.to_ascii_lowercase()).or_default().push(name.clone());
            let Some(list) = opt.choices else { continue };
            let choices = index.names.entry(Space::Choice(name)).or_default();
            for at in t.children(list) {
                if let Some(choice) = t.string(at) {
                    let e = choices.entry(choice.into_owned()).or_default();
                    e.declaration = Some(at);
                    e.found.push(value(at));
                }
            }
            if let Some(at) = opt.default {
                if let Some(e) = t.string(at).and_then(|s| choices.get_mut(s.as_ref())) {
                    e.found.push(value(at));
                }
            }
            let labels = opt.stated.iter().filter(|&&id| t.key(id) == "names").flat_map(|&id| t.children(id));
            for at in labels.chain(opt.content.iter().map(|c| c.table)) {
                if let Some(e) = choices.get_mut(t.key(at)) {
                    e.found.push(key(at));
                }
            }
        }
        for &at in it.looks.iter().flat_map(|l| &l.wears) {
            let name = t.key(at).to_ascii_lowercase();
            index.entry(Space::Switch, &name).found.push(key(at));
            if let Some(choices) = index.names.get_mut(&Space::Choice(name)) {
                if let Some(e) = t.string(at).and_then(|s| choices.get_mut(s.as_ref())) {
                    e.found.push(value(at));
                }
            }
        }
        for id in it.card.iter().flat_map(|c| &c.sections).filter_map(|s| s.controls) {
            for (at, name) in it.listed(id) {
                if a.controls.switch_called(&name).is_some() {
                    index.entry(Space::Switch, &name.to_ascii_lowercase()).found.push(value(at));
                }
            }
        }
        let params = it.materials.iter().filter_map(|m| m.params)
            .chain(it.renders.iter().filter_map(|r| r.params)).chain(it.passes.iter().filter_map(|p| p.params));
        for lane in params.flat_map(|at| t.children(at)) {
            let rows = t.children(lane).filter_map(|id| t.get(id, "value"));
            for at in std::iter::once(lane).chain(rows) {
                if let Some(name) = t.string(at) {
                    if a.controls.switch_called(&name).is_some_and(|s| s.key == name) {
                        index.entry(Space::Switch, &name.to_ascii_lowercase()).found.push(value(at));
                    }
                }
            }
        }
        for (site, at) in it.conditions() {
            let Some(text) = it.string(at) else { continue };
            let tokens = words(&text);
            let mut offsets = None;
            for (i, word) in tokens.iter().enumerate() {
                let mut record = |e: &mut Entry| {
                    let positions = offsets.get_or_insert_with(|| t.string_offsets(at));
                    if let Some(span) = positions.as_ref().and_then(|span| span(word.at.clone())) {
                        e.found.push(Reference { at, span, usage: Usage::Word });
                    }
                };
                if word.role == Role::Variable {
                    if site != Site::Definition && tokens.get(i + 1).is_none_or(|next| matches!(next.text, "and" | "or" | ")")) {
                        if let Some(e) = index.names.get_mut(&Space::Condition).and_then(|m| m.get_mut(word.text)) {
                            record(e);
                            continue;
                        }
                    }
                    if let Some(e) = index.names.get_mut(&Space::Switch).and_then(|m| m.get_mut(&word.text.to_ascii_lowercase())) {
                        record(e);
                    }
                } else if word.role == Role::Value {
                    let Some(of) = word.of else { continue };
                    if i > 0 && of == stave_condition::draw::DRAW && tokens[i - 1].text == stave_condition::draw::HAS {
                        continue;
                    }
                    let variable = a.controls.words.variable(of).to_ascii_lowercase();
                    for switch in variables.get(&variable).into_iter().flatten() {
                        if let Some(e) = index.names.get_mut(&Space::Choice(switch.clone())).and_then(|m| m.get_mut(word.text)) {
                            record(e);
                        }
                    }
                }
            }
            if site != Site::Definition {
                index.groups.entry(text.into_owned()).or_default().push(at);
            }
        }
        for at in it.components.iter().filter_map(|p| p.mesh).chain(it.removes.iter().chain(&it.adjusts).filter_map(|p| p.mesh)) {
            if let Some(name) = it.string(at) {
                index.entry(Space::Mesh, &name).found.push(value(at));
            }
        }
        let bindings = it.options.iter().flat_map(|o| &o.stated).chain(it.looks.iter().flat_map(|l| &l.stated));
        for &id in bindings.filter(|&&id| t.key(id) == "drawn") {
            for (at, name) in it.listed(id) {
                index.entry(Space::Mesh, &name).found.push(value(at));
            }
        }
        let materials = it.components.iter().filter_map(|p| p.material).chain(it.pieces.iter().filter_map(|p| p.material))
            .chain(it.adjusts.iter().flat_map(|a| a.carries.iter().copied()).filter(|&id| t.key(id) == "material"))
            .chain(it.layers.iter().filter_map(|p| p.material)).chain(it.wears().map(|id| t.get(id, "over").unwrap_or(id)))
            .chain(it.materials.iter().flat_map(|m| [m.over, m.like]).flatten());
        for at in materials {
            if let Some(name) = it.string(at) {
                index.entry(Space::Material, &name).found.push(value(at));
            }
        }
        use stave_intent::Names;
        for (kind, id) in it.namings() {
            match kind {
                Names::Part => {}
                Names::Piece => {
                    let e = index.entry(Space::Piece, t.key(id));
                    e.declaration = Some(id);
                    e.found.push(key(id));
                }
                Names::Wear => {
                    let name = t.key(id);
                    index.entry(Space::Piece, name).found.push(key(id));
                    if let Some(e) = index.names.get_mut(&Space::Material).and_then(|m| m.get_mut(name)) {
                        e.found.push(key(id));
                    }
                }
                _ => for (at, name) in it.listed(id) {
                    let (name, r) = if kind == Names::Before {
                        let Some(name) = name.strip_prefix("before ") else { continue };
                        (name, Reference { usage: Usage::Before, ..value(at) })
                    } else {
                        (name.as_ref(), value(at))
                    };
                    index.entry(Space::Piece, name).found.push(r);
                }
            }
        }
        let mut mentions = BTreeMap::<Id, Vec<Span>>::new();
        for e in index.names.values().flat_map(|m| m.values()) {
            for r in &e.found {
                if r.usage != Usage::Key {
                    continue;
                }
                let repeated = match t.made(r.at) {
                    Made::Inline | Made::Root => false,
                    Made::Header => t.children(r.at).any(|id| matches!(t.made(id), Made::Header | Made::Implicit | Made::Dotted)),
                    Made::Implicit | Made::Dotted => true,
                };
                if repeated {
                    mentions.entry(r.at).or_default();
                }
            }
        }
        if !mentions.is_empty() {
            for (at, span) in stave_doc::Tree::key_spans(&it.doc, &mentions.keys().copied().collect::<Vec<_>>()) {
                if span != t.key_span(at) {
                    mentions.get_mut(&at).unwrap().push(span);
                }
            }
        }
        for e in index.names.values_mut().flat_map(|m| m.values_mut()) {
            for i in 0..e.found.len() {
                let r = e.found[i];
                if r.usage == Usage::Key {
                    e.found.extend(mentions.get(&r.at).into_iter().flatten().map(|&span| Reference { span, ..r }));
                }
            }
            e.found.sort_by_key(|r| r.span.from);
        }
        index
    }
}

impl Author<'_, '_> {
    fn index(&self) -> &Index {
        self.index.get_or_init(|| Index::build(self))
    }

    /// Declared symbols for completion, in stable order. Switch keys are folded.
    pub fn symbols(&self) -> impl Iterator<Item = Symbol<'_>> {
        self.index().names.iter().flat_map(|(space, names)| {
            names.iter().filter(|(_, e)| e.declaration.is_some()).map(move |(name, _)| space.symbol(name))
        })
    }

    /// Borrow all occurrences, including each repeated spelling of a dotted key. Unknown names yield an empty slice.
    pub fn uses(&self, symbol: Symbol<'_>) -> &[Reference] {
        self.index().get(symbol).map_or(&[], |e| &e.found)
    }

    /// An owned copy of `uses` for callers who need it past the lifetime of the author view.
    pub fn references(&self, symbol: Symbol<'_>) -> Vec<Reference> {
        self.uses(symbol).to_vec()
    }

    pub(super) fn occurrences(&self, symbol: Symbol<'_>) -> Vec<Reference> {
        self.uses(symbol).iter().copied().filter(|r| r.usage != Usage::Key || self.intent.tree.key_span(r.at) == r.span).collect()
    }

    /// Identical condition texts used more than once, in first-use order. Definitions are excluded.
    pub fn repeated(&self) -> Vec<Vec<Id>> {
        let mut repeated: Vec<_> = self.index().groups.values().filter(|group| group.len() > 1).cloned().collect();
        repeated.sort_by_key(|group| self.intent.tree.span(group[0]).from);
        repeated
    }

    pub(super) fn same(&self, text: &str) -> &[Id] {
        self.index().groups.get(text).map_or(&[], Vec::as_slice)
    }
}

impl Author<'_, '_> {
    /// Check declarations and their targets separately from syntax and type checks. Missing export facts
    /// leave mesh names unchecked. A named condition used nowhere is advisory.
    pub fn audit(&self) -> Vec<Finding> {
        self.check_references(true)
    }

    /// Check unused conditions and mesh references when a native validator handles materials.
    /// Missing export facts leave mesh names unchecked. Rename checks are unchanged.
    pub fn editorial(&self) -> Vec<Finding> {
        self.check_references(false)
    }

    fn check_references(&self, include_materials: bool) -> Vec<Finding> {
        let t = &self.intent.tree;
        let mut out = Vec::new();
        let exported = self.export.as_ref().filter(|e| e.is_versioned());
        let index = self.index();
        for entry in index.names.get(&Space::Condition).into_iter().flat_map(|m| m.values()) {
            if let Some(at) = entry.declaration {
                if entry.found.iter().all(|r| r.usage == Usage::Key) && self.controls.named.contains_key(t.key(at)) {
                    out.push(Finding::new(t.key_span(at), Issue::UnusedCondition, None));
                }
            }
        }
        if include_materials {
            self.check_materials(index, exported, &mut out);
        }
        if let Some(entries) = index.names.get(&Space::Mesh) {
            let mut meshes = BTreeSet::new();
            let mut complete = false;
            if let Some(prepared) = exported {
                let export = prepared.records();
                complete = export.unread.is_empty();
                meshes.extend(export.meshes.iter().map(|mesh| prepared.tree().key(mesh.table)));
            }
            for (name, entry) in entries {
                if meshes.contains(name.as_str()) {
                    continue;
                }
                let suggestion = stave_schema::correction(name, meshes.iter().copied());
                for r in &entry.found {
                    let issue = if complete { Issue::MissingMesh } else { Issue::UncheckedMesh };
                    out.push(Finding::new(r.span, issue, suggestion));
                }
            }
        }
        out.sort_by_key(|f| f.span.from);
        out
    }

    fn check_materials(&self, index: &Index, exported: Option<&super::PreparedExport<'_>>, out: &mut Vec<Finding>) {
        let t = &self.intent.tree;
        let Some(entries) = index.names.get(&Space::Material) else { return };
        let declared = &self.intent.materials;
        let mut materials = BTreeSet::new();
        let mut worn = None;
        let mut complete = false;
        if let Some(prepared) = exported {
            let tree = prepared.tree();
            let export = prepared.records();
            complete = export.unread.is_empty();
            for mesh in &export.meshes {
                materials.extend(mesh.materials.iter().map(|&id| tree.key(id)));
            }
            if !declared.is_empty() {
                worn = prepared.worn();
            }
        }
        let local: BTreeMap<_, _> = declared.iter().enumerate().map(|(i, m)| (t.key(m.table), i)).collect();
        materials.extend(local.keys().copied());
        let mut links = BTreeMap::new();
        let edges: Vec<_> = declared.iter().map(|m| {
            [m.over, m.like].map(|id| {
                let at = id?;
                links.insert(at, m.like == id);
                let name = t.string(at)?;
                if id == m.over && matches!(name.as_ref(), "game" | "neutral" | "own") {
                    return None;
                }
                Some((at, *local.get(name.as_ref())?))
            })
        }).collect();
        let mut roots = Vec::new();
        for (name, e) in entries {
            if let Some(worn) = worn {
                if let Some(&i) = local.get(name.as_str()) {
                    let direct = e.found.iter().any(|r| Some(r.at) != e.declaration && !links.contains_key(&r.at));
                    if direct || worn.contains(name.as_str()) {
                        roots.push(i);
                    }
                }
            }
            let mut suggestion = None;
            for r in &e.found {
                let issue = if links.get(&r.at) == Some(&true) && !local.contains_key(name.as_str()) {
                    Issue::MissingMaterial
                } else if materials.contains(name.as_str()) || matches!(name.as_str(), "game" | "neutral")
                    || name == "own" && t.key(r.at) == "over" {
                    continue;
                } else if complete {
                    Issue::MissingMaterial
                } else {
                    Issue::UncheckedMaterial
                };
                let suggested = *suggestion.get_or_insert_with(|| stave_schema::correction(name, materials.iter().copied()));
                out.push(Finding::new(r.span, issue, suggested));
            }
        }
        if worn.is_some() {
            let mut used = vec![false; edges.len()];
            while let Some(i) = roots.pop() {
                if !used[i] {
                    used[i] = true;
                    roots.extend(edges[i].iter().flatten().map(|&(_, next)| next));
                }
            }
            for (material, used) in declared.iter().zip(used) {
                if !used {
                    out.push(Finding::new(t.key_span(material.table), Issue::UnusedMaterial, None));
                }
            }
        }
        for relation in 0..2 {
            let mut seen = vec![None; edges.len()];
            for &start in local.values() {
                let mut i = start;
                while seen[i].is_none() {
                    seen[i] = Some(start);
                    let Some((at, next)) = edges[i][relation] else { break };
                    if seen[next] == Some(start) {
                        let mut finding = Finding::new(t.span(at), Issue::CircularMaterial, None);
                        finding.first = edges[next][relation].map(|(first, _)| t.span(first));
                        out.push(finding);
                        break;
                    }
                    i = next;
                }
            }
        }
    }
}
