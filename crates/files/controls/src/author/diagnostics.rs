// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use stave_doc::{FaultKind, Id, Span};
use stave_intent::Site;
use stave_schema::correction;

use super::Author;
use crate::Wrong;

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

impl Author<'_, '_> {
    /// Findings in source order. Missing facts leave references unchecked. Suggestions never change the text.
    pub fn diagnostics(&self) -> Vec<Finding> {
        self.findings().to_vec()
    }

    /// Borrow the findings of this immutable view. Only the first call checks the file.
    pub fn findings(&self) -> &[Finding] {
        self.findings.get_or_init(|| self.check())
    }

    fn check(&self) -> Vec<Finding> {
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
        for (site, at) in it.condition_sites() {
            let Some(text) = it.string(at) else {
                if site == Site::Other {
                    out.push(self.problem(at, &Wrong::NotText, false));
                }
                continue;
            };
            if site == Site::Other {
                crate::checked(&text, &self.controls.words, &self.controls.named, &self.given, |wrong| {
                    out.push(self.problem(at, &wrong, false));
                });
            }
            if !self.given.tells_figures() && stave_condition::figure::mentions(&text, &self.controls.words) {
                out.push(Finding::new(tree.span(at), Issue::UncheckedFigure, None));
            }
        }
        for switch in &self.controls.switches {
            if switch.is_called() && self.given.identity(&switch.key).is_none_or(|id| id.values.is_empty()) {
                out.push(Finding::new(tree.key_span(switch.table), Issue::UncheckedValues, None));
            }
        }
        let reported: std::collections::BTreeSet<_> = out.iter().map(|f| f.span.from).collect();
        for fault in stave_schema::validate(tree) {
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
            out.push(Finding::new(span, Issue::Schema(fault.expected), suggestion));
        }
        out.sort_by_key(|finding| finding.span.from);
        out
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
