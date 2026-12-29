// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;
use std::sync::Arc;

use fx_hash::FxMap;
use stave_doc::{FaultKind, Id, Span};
use stave_intent::{Intent, Site};
use stave_schema::{correction, Validation};

use super::{Author, PreparedExport};
use crate::{Controls, Given, Wrong};

/// What a reader found at one place, without conflating a future word with a misspelling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Issue {
    Syntax(FaultKind),
    Schema(stave_schema::Expected),
    UnusedCondition,
    MissingMaterial,
    MissingMesh,
    CircularMaterial,
    UncheckedMesh,
    UncheckedMaterial,
    UnusedMaterial,
    Unread,
    Ahead,
    Control(Wrong),
    Condition(Wrong),
    UncheckedFigure,
    UncheckedValues,
    Drape(String),
}

/// One finding in the description, with an earlier declaration and a unique spelling suggestion when available.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub span: Span,
    pub first: Option<Span>,
    pub issue: Issue,
    pub suggestion: Option<String>,
}

impl Finding {
    pub(super) fn new(span: Span, issue: Issue, suggestion: Option<&str>) -> Self {
        Self { span, first: None, issue, suggestion: suggestion.map(String::from) }
    }

    /// Whether a rewrite from just the facts read risks dropping what was stated here.
    pub fn risks_loss(&self) -> bool {
        match &self.issue {
            Issue::UnusedCondition | Issue::UnusedMaterial | Issue::UncheckedMaterial | Issue::UncheckedMesh | Issue::UncheckedFigure | Issue::UncheckedValues => false,
            Issue::Control(wrong) | Issue::Condition(wrong) => !wrong.is_read(),
            _ => true,
        }
    }
}

type Expressions<'a> = FxMap<Cow<'a, str>, Expression>;

pub(super) struct Checked<'t, 'a> {
    schema: Validation<'t, 'a>,
    conditions: Expressions<'a>,
    findings: Vec<Finding>,
}

#[derive(Clone)]
struct Expression {
    wrongs: Box<[Wrong]>,
    unchecked: bool,
}

impl<'t, 'a> Author<'t, 'a> {
    /// Check a new snapshot, reusing valid subtrees and condition results where their inputs still match.
    /// A cold view or damaged syntax falls back to fresh checks. Findings refer only to the new source.
    ///
    /// ```
    /// use stave_controls::{Author, Given};
    /// use stave_intent::Intent;
    /// let given = Given::default();
    /// let first = Intent::read("format=98\n[option.hat]\n");
    /// let view = Author::read(&first, &given, None);
    /// assert!(view.findings().is_empty());
    /// let next = Intent::read("format=98\n[option.hat]\nchoicse=[]\n");
    /// let revised = view.recheck(&next, &given, None);
    /// assert_eq!(revised.findings()[0].suggestion.as_deref(), Some("choices"));
    /// ```
    pub fn recheck<'n, 's>(&self, intent: &'n Intent<'s>, given: &Given, export: Option<&'s str>) -> Author<'n, 's> {
        Self::revised(self.intent, &self.given, &mut self.controls.clone(), self.findings.get(), intent, given, export.map(PreparedExport::read))
    }

    /// Check the next description, moving unchanged switches when this view owns them.
    /// The same faults as [`Self::recheck`] are reported on the new view.
    ///
    /// ```
    /// use stave_controls::{Author, Given};
    /// use stave_intent::Intent;
    /// let given = Given::default();
    /// let first = Intent::read("format=98\n[option.hat]\ndefault='on'\n[option.coat]\n");
    /// let view = Author::read(&first, &given, None);
    /// let second = Intent::read("format=98\n[option.hat]\ndefault='off'\n[option.coat]\n");
    /// let view = view.into_recheck(&second, &given, None);
    /// assert_eq!(view.controls().switch_called("hat").unwrap().default, 0);
    /// ```
    pub fn into_recheck<'n, 's>(mut self, intent: &'n Intent<'s>, given: &Given, export: Option<&'s str>) -> Author<'n, 's> {
        Self::revised(self.intent, &self.given, &mut self.controls, self.findings.get(), intent, given, export.map(PreparedExport::read))
    }

    /// Recheck beside a prepared export, retaining this view. Syntax or version faults suppress identities.
    pub fn recheck_with_export<'n, 's>(&self, intent: &'n Intent<'s>, given: &Given, export: &PreparedExport<'s>) -> Author<'n, 's> {
        Self::revised(self.intent, &self.given, &mut self.controls.clone(), self.findings.get(), intent, given, Some(export.clone()))
    }

    /// Recheck beside a prepared export, moving eligible controls. Syntax or version faults suppress identities.
    pub fn into_recheck_with_export<'n, 's>(mut self, intent: &'n Intent<'s>, given: &Given, export: &PreparedExport<'s>) -> Author<'n, 's> {
        Self::revised(self.intent, &self.given, &mut self.controls, self.findings.get(), intent, given, Some(export.clone()))
    }

    fn revised<'n, 's>(
        before: &Intent<'_>, facts: &Given, controls: &mut Arc<Controls>, checked: Option<&Checked<'_, '_>>,
        intent: &'n Intent<'s>, given: &Given, export: Option<PreparedExport<'s>>,
    ) -> Author<'n, 's> {
        let next = Author::snapshot(intent, given, export, |given| {
            if facts == given {
                super::updated_controls(before, intent, given, controls)
            } else {
                Arc::new(Controls::read(intent, given))
            }
        });
        let previous = checked.filter(|_| before.tree.faults().is_empty() && intent.tree.faults().is_empty());
        let conditions = previous.filter(|_| {
            Arc::ptr_eq(controls, &next.controls) ||
                (facts.tells_figures() == next.given.tells_figures() && controls.words.same_vocabulary(&next.controls.words)
                    && definitions(before).eq(definitions(intent)))
        });
        next.findings.get_or_init(|| next.check(previous.map(|p| &p.schema), conditions.map(|p| &p.conditions)));
        next
    }

    /// Findings in source order. Missing facts leave references unchecked. Suggestions never change the text.
    pub fn diagnostics(&self) -> Vec<Finding> {
        self.findings().to_vec()
    }

    /// Borrow the findings of this immutable view. Only the first call checks the file.
    pub fn findings(&self) -> &[Finding] {
        &self.findings.get_or_init(|| self.check(None, None)).findings
    }

    fn check(&self, previous: Option<&Validation<'_, '_>>, past: Option<&Expressions<'_>>) -> Checked<'t, 'a> {
        let it = self.intent;
        let tree = &it.tree;
        let mut out = Vec::new();
        for fault in tree.faults() {
            let mut finding = Finding::new(fault.span, Issue::Syntax(fault.kind), None);
            finding.first = tree.first_statement(fault.span);
            out.push(finding);
        }
        for &at in &it.unread {
            out.push(Finding::new(tree.key_span(at), Issue::Unread, it.suggestion(at)));
        }
        for &at in &it.ahead {
            out.push(Finding::new(tree.key_span(at), Issue::Ahead, None));
        }
        if let Err((at, why)) = it.drapes() {
            out.push(Finding::new(tree.span(at), Issue::Drape(why), None));
        }
        for fault in &self.controls.faults {
            out.push(self.problem(fault.at, &fault.wrong, true));
        }
        let mut conditions = FxMap::default();
        for (site, at) in it.condition_sites() {
            let Some(text) = it.string(at) else {
                if site == Site::Other {
                    out.push(self.problem(at, &Wrong::NotText, false));
                }
                continue;
            };
            let mentions = |s: &str| !self.given.tells_figures() && stave_condition::figure::mentions(s, &self.controls.words);
            let unchecked = if site == Site::Other {
                let checked = conditions.entry(text).or_insert_with_key(|text| {
                    if let Some(found) = past.and_then(|m| m.get(text.as_ref())) {
                        return found.clone();
                    }
                    let mut wrongs = Vec::new();
                    match stave_condition::check(text, &self.controls.words, &self.controls.named) {
                        Err(fault) => wrongs.push(Wrong::Condition(fault)),
                        Ok(doubts) if self.given.tells_figures() => crate::report_doubts(doubts, |why| wrongs.push(why)),
                        Ok(_) => {}
                    }
                    Expression { wrongs: wrongs.into_boxed_slice(), unchecked: mentions(text) }
                });
                out.extend(checked.wrongs.iter().map(|why| self.problem(at, why, false)));
                checked.unchecked
            } else {
                mentions(&text)
            };
            if unchecked {
                out.push(Finding::new(tree.span(at), Issue::UncheckedFigure, None));
            }
        }
        for switch in &self.controls.switches {
            if switch.is_called() && self.given.identity(&switch.key).is_none_or(|id| id.values.is_empty()) {
                out.push(Finding::new(tree.key_span(switch.table), Issue::UncheckedValues, None));
            }
        }
        let reported: std::collections::BTreeSet<_> = out.iter().map(|f| f.span.from).collect();
        let schema = match previous {
            Some(schema) => schema.recheck(tree),
            None => Validation::new(tree),
        };
        for fault in schema.violations() {
            use stave_schema::Expected;
            let at = fault.at;
            if at == tree.root() && fault.expected == Expected::Required("format") {
                continue;
            }
            let key = tree.key_span(at);
            let value = tree.span(at);
            if reported.contains(&key.from) || reported.contains(&value.from) {
                continue;
            }
            let span = match fault.expected {
                Expected::Key(_) | Expected::KeyPattern(_) | Expected::Required(_) => key,
                _ if tree.is_table(at) => key,
                _ => value,
            };
            let suggestion = match fault.expected {
                Expected::Key(s) => s,
                _ => None,
            };
            out.push(Finding::new(span, Issue::Schema(fault.expected.clone()), suggestion));
        }
        out.sort_by_key(|finding| finding.span.from);
        Checked { schema, conditions, findings: out }
    }

    fn condition_suggestion(&self, at: Id, fault: &stave_condition::Fault) -> Option<&str> {
        use stave_condition::words::{words, Role};
        let text = self.intent.string(at)?;
        let word = words(&text).into_iter().find(|word| word.at == fault.at)?;
        let choices = &self.controls.words;
        match word.role {
            Role::Value => {
                let names = choices.names(choices.variable(word.of?))?;
                correction(word.text, names.iter().map(|(name, _)| name.as_str()))
            }
            Role::Variable => {
                let toggles = self.controls.switches.iter().filter(|s| choices.toggle(&s.variable).is_some());
                let definitions = self.controls.named.keys().filter(|_| !self.intent.named.contains(&at));
                correction(word.text, toggles.map(|s| s.key.as_str()).chain(definitions.map(String::as_str)))
            }
            _ => None,
        }
    }

    fn problem(&self, at: Id, wrong: &Wrong, control: bool) -> Finding {
        let tree = &self.intent.tree;
        let span = match wrong {
            Wrong::Condition(fault) => tree.string_offsets(at).and_then(|span| span(fault.at.clone())).unwrap_or(tree.span(at)),
            Wrong::Unread | Wrong::NoSwitch(_) | Wrong::Stuck(_) | Wrong::BesideSteps => tree.key_span(at),
            Wrong::NoChoice { said, .. } if tree.key(at) == said => tree.key_span(at),
            _ => tree.span(at),
        };
        let suggestion = match wrong {
            Wrong::Condition(fault) => self.condition_suggestion(at, fault),
            Wrong::NotAmong { said, words } => correction(said, words.iter().copied()),
            Wrong::NoSwitch(said) => correction(said, self.controls.switches.iter().map(|s| s.key.as_str())),
            Wrong::NoChoice { switch, said } => self.controls.switch_called(switch)
                .and_then(|s| correction(said, s.choices.iter().map(|c| c.spelled.as_str()))),
            _ => None,
        };
        Finding::new(span, if control { Issue::Control(wrong.clone()) } else { Issue::Condition(wrong.clone()) }, suggestion)
    }
}

fn definitions<'i>(it: &'i Intent<'_>) -> impl Iterator<Item = (&'i str, &'i str)> {
    it.named.iter().map(|&at| (it.key(at), it.text(at)))
}
