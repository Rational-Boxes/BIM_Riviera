// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Riviera contributors

//! Suggestions and flags to review (`SUGGESTIONS_UI.md`): problems the duplication engine finds,
//! each quantified and located, with the remedies it offers. The window shows them in a banner
//! at the bottom of the views, most severe first; scripts and agents use the same commands.
//!
//! - **Severity order** (decided): model errors, code violations, underflows, fit warnings, then
//!   advisories; within a severity, the newest first.
//! - **Dismissing** hides an item, not the problem: the dismissal is stored with the model with
//!   the item's substance (severity, elements affected, magnitude), and the item returns only
//!   when there is something new to say: a higher severity, more elements, a larger magnitude,
//!   or the problem resolved and come back (resolved items' dismissals are pruned after every
//!   edit).
//! - **Applying** a remedy changes the model in one undo step; the problem is then recomputed.
//!
//! Sources so far: unit arrays (`modular_units.rs`) — free stretches that do not divide into
//! whole bays (fit warnings) and arrays whose followed path has become shorter than a bay
//! (overruns, graduated by the model's tolerance); planar arrays (`planar_arrays.rs`) — copies
//! partly outside their region with no policy chosen, and axes whose pitch leaves space over.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::id::ElementId;
use crate::store::Store;
use crate::txn::Transaction;

pub const DISMISSED_KEY: &str = "rxd:suggestion_dismissals";

/// How serious an item is, in queue order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    ModelError,
    CodeViolation,
    Underflow,
    FitWarning,
    Advisory,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Severity::ModelError => "Model error",
            Severity::CodeViolation => "Code violation",
            Severity::Underflow => "Underflow",
            Severity::FitWarning => "Fit warning",
            Severity::Advisory => "Advisory",
        }
    }
}

/// A remedy the user can apply.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Remedy {
    pub id: String,
    pub label: String,
    /// What it is predicted to do.
    pub effect: String,
}

/// One item to review.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Suggestion {
    /// Stable while the problem lasts: its source, element and place.
    pub id: String,
    pub severity: Severity,
    /// A short title for the banner.
    pub title: String,
    /// The evidence: what was found, where, by how much.
    pub detail: String,
    /// The elements affected (selected when it is reviewed).
    pub element_ids: Vec<ElementId>,
    /// The size of the problem in its own unit (metres over, remainder …), for dismissals.
    pub magnitude: f64,
    pub remedies: Vec<Remedy>,
    /// Dismissed, and nothing new since.
    #[serde(default)]
    pub dismissed: bool,
}

/// What a dismissal remembers: the item's substance when it was dismissed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Dismissal {
    pub severity: Severity,
    pub elements: usize,
    pub magnitude: f64,
}

fn project(store: &Store) -> Option<&crate::element::Element> {
    store.iter().find(|e| e.class == "IfcProject")
}

fn dismissals(store: &Store) -> BTreeMap<String, Dismissal> {
    project(store).and_then(|p| p.param(DISMISSED_KEY)).and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default()
}

fn write_dismissals(txn: &mut Transaction<'_>, d: &BTreeMap<String, Dismissal>) -> Result<()> {
    let id = project(txn.store()).map(|e| e.id()).ok_or_else(|| Error::new("project.missing", "the model has no project"))?;
    let v = if d.is_empty() { serde_json::Value::Null } else { serde_json::to_value(d).expect("serialises") };
    txn.modify(id, |e| {
        if v.is_null() {
            e.params.remove(DISMISSED_KEY);
        } else {
            e.params.insert(DISMISSED_KEY.into(), v);
        }
    })
}

/// Whether an item says something new since its dismissal.
fn is_new(s: &Suggestion, d: &Dismissal) -> bool {
    s.severity < d.severity || s.element_ids.len() > d.elements || s.magnitude > d.magnitude + 1e-6
}

/// Every source's items, unordered and unmarked.
fn sources(store: &Store) -> Vec<Suggestion> {
    let mut out = crate::modular_units::suggestions(store);
    out.extend(crate::planar_arrays::suggestions(store));
    out.extend(crate::fire_codes::suggestions(store));
    out.extend(crate::sprinkler_grids::suggestions(store));
    out
}

/// Every item as the model is now, in queue order, dismissed ones marked.
pub fn all(store: &Store) -> Vec<Suggestion> {
    let mut out = sources(store);
    let d = dismissals(store);
    for s in &mut out {
        s.dismissed = d.get(&s.id).is_some_and(|x| !is_new(s, x));
    }
    // Most severe first; within a severity the newest (the highest element id) first.
    out.sort_by(|a, b| a.severity.cmp(&b.severity).then_with(|| b.element_ids.iter().max().cmp(&a.element_ids.iter().max())).then_with(|| a.id.cmp(&b.id)));
    out
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListParams {
    /// Include dismissed items (default false: only those to show).
    #[serde(default)]
    pub include_dismissed: bool,
}

/// `suggestions.list`.
pub(crate) fn list(store: &Store, p: Option<ListParams>) -> Result<Vec<Suggestion>> {
    let all_dismissed = p.unwrap_or_default().include_dismissed;
    Ok(all(store).into_iter().filter(|s| all_dismissed || !s.dismissed).collect())
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ItemParams {
    pub id: String,
}

/// `suggestions.dismiss`: hides an item until it has something new to say.
pub(crate) fn dismiss(txn: &mut Transaction<'_>, p: ItemParams) -> Result<()> {
    let s = all(txn.store()).into_iter().find(|s| s.id == p.id).ok_or_else(|| Error::new("suggestion.not_found", format!("no suggestion {}", p.id)))?;
    let mut d = dismissals(txn.store());
    d.insert(s.id, Dismissal { severity: s.severity, elements: s.element_ids.len(), magnitude: s.magnitude });
    write_dismissals(txn, &d)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ApplyParams {
    pub id: String,
    /// One of the item's remedies.
    pub remedy: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Applied {
    /// What the remedy did.
    pub done: String,
    /// The items to review now.
    pub remaining: Vec<Suggestion>,
}

/// `suggestions.apply`: applies one of an item's remedies.
pub(crate) fn apply(txn: &mut Transaction<'_>, p: ApplyParams) -> Result<Applied> {
    let s = all(txn.store()).into_iter().find(|s| s.id == p.id).ok_or_else(|| Error::new("suggestion.not_found", format!("no suggestion {}", p.id)))?;
    if !s.remedies.iter().any(|r| r.id == p.remedy) {
        return Err(Error::new("suggestion.no_remedy", format!("{} offers no remedy {}", s.id, p.remedy)));
    }
    let done = if s.id.starts_with("planar.") {
        crate::planar_arrays::apply_remedy(txn, &s, &p.remedy)?
    } else if s.id.starts_with("fire.") {
        crate::fire_codes::apply_remedy(txn, &s, &p.remedy)?
    } else if s.id.starts_with("sprinkler.") {
        crate::sprinkler_grids::apply_remedy(txn, &s, &p.remedy)?
    } else {
        crate::modular_units::apply_remedy(txn, &s, &p.remedy)?
    };
    prune(txn)?;
    let remaining = list(txn.store(), None)?;
    Ok(Applied { done, remaining })
}

/// Drops the dismissals of items that are no longer there, so a problem that is resolved and
/// comes back is shown again: called inside every editing transaction before it commits.
pub(crate) fn prune(txn: &mut Transaction<'_>) -> Result<()> {
    let d = dismissals(txn.store());
    if d.is_empty() {
        return Ok(());
    }
    let now: Vec<String> = sources(txn.store()).into_iter().map(|s| s.id).collect();
    let kept: BTreeMap<String, Dismissal> = d.iter().filter(|(k, _)| now.contains(k)).map(|(k, v)| (k.clone(), v.clone())).collect();
    if kept.len() != d.len() {
        write_dismissals(txn, &kept)?;
    }
    Ok(())
}
